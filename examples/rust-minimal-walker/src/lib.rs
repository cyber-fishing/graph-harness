//! Zero-dependency minimal implementation of the `graph-harness` core toolkit:
//!
//! 1. Deterministic pseudo-random generator (`Rng`, SplitMix64) so every failure reproduces via `SEED`.
//! 2. Declarative program graph (`GraphSpec`) + Tarjan `SCC == 1` dead-end check (`check_no_dead_ends`).
//! 3. Coverage-guided graph walker (`CoverageWalker`): 90% novelty-weighted legal/fault edges + 10% illegal edges.
//! 4. Automatic delta-debugging reducer (`shrink_minimal`): shrinks long failing traces into 3-5 step minimal reproducers.

use std::collections::{BTreeMap, HashMap};
use std::fmt::Debug;
use std::hash::Hash;

/// Deterministic SplitMix64 generator. Zero dependencies, identical across platforms.
#[derive(Debug, Clone)]
pub struct Rng {
    state: u64,
}

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    pub fn gen_range(&mut self, upper: usize) -> usize {
        assert!(upper > 0, "gen_range upper bound must be > 0");
        (self.next_u64() as usize) % upper
    }

    /// Returns `true` with probability `percent / 100`.
    pub fn chance_percent(&mut self, percent: u64) -> bool {
        (self.next_u64() % 100) < percent
    }
}

/// One legal (or fault) directed edge in a macroscopic program graph.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EdgeSpec<N, E> {
    pub from: N,
    pub edge: E,
    pub to: N,
    /// Marks explicit fault injection edges (network drop, disconnect, disk error, etc.).
    pub is_fault: bool,
}

/// Declarative program graph: small set of macroscopic modes + explicit transitions.
#[derive(Debug, Clone)]
pub struct GraphSpec<N, E> {
    pub nodes: Vec<N>,
    pub edges: Vec<EdgeSpec<N, E>>,
}

impl<N, E> GraphSpec<N, E>
where
    N: Copy + Eq + Hash + Debug,
    E: Copy + Eq + Hash + Debug,
{
    pub fn outgoing(&self, from: N) -> Vec<EdgeSpec<N, E>> {
        self.edges
            .iter()
            .copied()
            .filter(|e| e.from == from)
            .collect()
    }

    pub fn expected_target(&self, from: N, edge: E) -> Option<N> {
        self.edges
            .iter()
            .find(|e| e.from == from && e.edge == edge)
            .map(|e| e.to)
    }
}

/// Tarjan's strongly connected components check: verifies `SCC == 1` (no dead ends or isolated islands).
pub fn check_no_dead_ends<N, E>(graph: &GraphSpec<N, E>) -> Result<(), String>
where
    N: Copy + Eq + Hash + Debug,
    E: Copy + Eq + Hash + Debug,
{
    let n = graph.nodes.len();
    if n == 0 {
        return Err("程序图节点为空，无法校验连通性".to_string());
    }
    let idx_of: HashMap<N, usize> = graph
        .nodes
        .iter()
        .enumerate()
        .map(|(i, &node)| (node, i))
        .collect();

    let mut adj: Vec<Vec<usize>> = vec![Vec::new(); n];
    for e in &graph.edges {
        let Some(&u) = idx_of.get(&e.from) else {
            return Err(format!("边起点 {:?} 未在 nodes 列表中声明", e.from));
        };
        let Some(&v) = idx_of.get(&e.to) else {
            return Err(format!("边终点 {:?} 未在 nodes 列表中声明", e.to));
        };
        adj[u].push(v);
    }

    struct Tarjan<'a> {
        adj: &'a [Vec<usize>],
        index: usize,
        indices: Vec<Option<usize>>,
        lowlink: Vec<usize>,
        stack: Vec<usize>,
        on_stack: Vec<bool>,
        sccs: Vec<Vec<usize>>,
    }

    impl<'a> Tarjan<'a> {
        fn dfs(&mut self, v: usize) {
            self.indices[v] = Some(self.index);
            self.lowlink[v] = self.index;
            self.index += 1;
            self.stack.push(v);
            self.on_stack[v] = true;

            for &w in &self.adj[v] {
                if self.indices[w].is_none() {
                    self.dfs(w);
                    self.lowlink[v] = self.lowlink[v].min(self.lowlink[w]);
                } else if self.on_stack[w] {
                    self.lowlink[v] = self.lowlink[v].min(self.indices[w].unwrap());
                }
            }

            if Some(self.lowlink[v]) == self.indices[v] {
                let mut component = Vec::new();
                while let Some(w) = self.stack.pop() {
                    self.on_stack[w] = false;
                    component.push(w);
                    if w == v {
                        break;
                    }
                }
                self.sccs.push(component);
            }
        }
    }

    let mut tarjan = Tarjan {
        adj: &adj,
        index: 0,
        indices: vec![None; n],
        lowlink: vec![0; n],
        stack: Vec::new(),
        on_stack: vec![false; n],
        sccs: Vec::new(),
    };
    for v in 0..n {
        if tarjan.indices[v].is_none() {
            tarjan.dfs(v);
        }
    }

    if tarjan.sccs.len() == 1 {
        Ok(())
    } else {
        let groups: Vec<Vec<N>> = tarjan
            .sccs
            .iter()
            .map(|comp| comp.iter().map(|&i| graph.nodes[i]).collect())
            .collect();
        Err(format!(
            "[GRAPH-SCC FAIL] 程序图存在死胡同或不可达孤岛: 强连通分量数 = {} (期望 1)\n\
             - 分量列表: {:?}\n\
             - 修复指引: 为困在死胡同里的节点补充退出/取消/复位边，确保任意节点之间都能互达。",
            groups.len(),
            groups
        ))
    }
}

/// Choice made by `CoverageWalker` at one step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WalkChoice<N, E> {
    Legal {
        edge: E,
        expected_to: N,
        is_fault: bool,
    },
    Illegal {
        edge: E,
    },
}

/// Novelty-weighted graph walker (90% legal/fault edges, 10% illegal probes).
#[derive(Debug, Clone)]
pub struct CoverageWalker<N, E> {
    legal_hits: BTreeMap<(N, E), usize>,
    illegal_hits: BTreeMap<(N, E), usize>,
    illegal_probe_percent: u64,
}

impl<N, E> CoverageWalker<N, E>
where
    N: Copy + Ord + Eq + Hash + Debug,
    E: Copy + Ord + Eq + Hash + Debug,
{
    pub fn new(illegal_probe_percent: u64) -> Self {
        Self {
            legal_hits: BTreeMap::new(),
            illegal_hits: BTreeMap::new(),
            illegal_probe_percent,
        }
    }

    fn novelty_weight(hits: usize) -> usize {
        match hits {
            0 => 64,
            1 => 24,
            2 => 10,
            3..=5 => 4,
            _ => 1,
        }
    }

    /// Pick the next legal/fault or illegal edge from `current` using novelty weighting.
    pub fn pick_next(
        &mut self,
        graph: &GraphSpec<N, E>,
        all_edges: &[E],
        current: N,
        rng: &mut Rng,
    ) -> WalkChoice<N, E> {
        let legal = graph.outgoing(current);
        let illegal: Vec<E> = all_edges
            .iter()
            .copied()
            .filter(|e| !legal.iter().any(|le| le.edge == *e))
            .collect();

        let try_illegal = !illegal.is_empty() && rng.chance_percent(self.illegal_probe_percent);
        if try_illegal {
            let weights: Vec<usize> = illegal
                .iter()
                .map(|&e| Self::novelty_weight(*self.illegal_hits.get(&(current, e)).unwrap_or(&0)))
                .collect();
            let chosen = illegal[weighted_pick(&weights, rng)];
            *self.illegal_hits.entry((current, chosen)).or_insert(0) += 1;
            WalkChoice::Illegal { edge: chosen }
        } else {
            assert!(
                !legal.is_empty(),
                "节点 {:?} 没有合法出边，请先通过 check_no_dead_ends 校验程序图",
                current
            );
            let weights: Vec<usize> = legal
                .iter()
                .map(|le| {
                    Self::novelty_weight(*self.legal_hits.get(&(current, le.edge)).unwrap_or(&0))
                })
                .collect();
            let chosen = legal[weighted_pick(&weights, rng)];
            *self.legal_hits.entry((current, chosen.edge)).or_insert(0) += 1;
            WalkChoice::Legal {
                edge: chosen.edge,
                expected_to: chosen.to,
                is_fault: chosen.is_fault,
            }
        }
    }

    pub fn uncovered_legal_edges(&self, graph: &GraphSpec<N, E>) -> Vec<(N, E)> {
        graph
            .edges
            .iter()
            .filter(|e| self.legal_hits.get(&(e.from, e.edge)).copied().unwrap_or(0) == 0)
            .map(|e| (e.from, e.edge))
            .collect()
    }

    pub fn total_legal_hits(&self) -> usize {
        self.legal_hits.values().sum()
    }

    pub fn total_illegal_hits(&self) -> usize {
        self.illegal_hits.values().sum()
    }
}

fn weighted_pick(weights: &[usize], rng: &mut Rng) -> usize {
    let total: usize = weights.iter().sum();
    let mut ticket = rng.gen_range(total);
    for (idx, &w) in weights.iter().enumerate() {
        if ticket < w {
            return idx;
        }
        ticket -= w;
    }
    weights.len() - 1
}

/// Shrink a failing operation sequence into a 1-minimal reproducer using:
/// 1) prefix bisection, 2) `ddmin` chunk removal, 3) backward 1-minimal sweep.
pub fn shrink_minimal<Op: Clone>(
    ops: &[Op],
    max_probes: usize,
    fails: impl FnMut(&[Op]) -> bool,
) -> Vec<Op> {
    struct ProbeBudget<F> {
        used: usize,
        max: usize,
        fails: F,
    }

    impl<F> ProbeBudget<F> {
        fn exhausted(&self) -> bool {
            self.used >= self.max
        }

        fn check<Op>(&mut self, candidate: &[Op]) -> bool
        where
            F: FnMut(&[Op]) -> bool,
        {
            if self.exhausted() {
                return false;
            }
            self.used += 1;
            (self.fails)(candidate)
        }
    }

    let mut budget = ProbeBudget {
        used: 0,
        max: max_probes,
        fails,
    };

    if ops.is_empty() || !budget.check(ops) {
        return ops.to_vec();
    }

    // 1. Prefix bisection: find shortest failing prefix quickly.
    let mut lo = 1usize;
    let mut hi = ops.len();
    while lo < hi && !budget.exhausted() {
        let mid = lo + (hi - lo) / 2;
        if budget.check(&ops[..mid]) {
            hi = mid;
        } else {
            lo = mid + 1;
        }
    }
    let mut current = ops[..hi].to_vec();

    // 2. Classic ddmin chunk removal.
    let mut granularity = 2usize;
    while current.len() >= 2 && !budget.exhausted() {
        let chunk_size = current.len().div_ceil(granularity);
        let mut reduced = false;
        let mut start = 0usize;
        while start < current.len() && !budget.exhausted() {
            let end = (start + chunk_size).min(current.len());
            let mut candidate = Vec::with_capacity(current.len() - (end - start));
            candidate.extend_from_slice(&current[..start]);
            candidate.extend_from_slice(&current[end..]);
            if !candidate.is_empty() && budget.check(&candidate) {
                current = candidate;
                granularity = granularity.saturating_sub(1).max(2);
                reduced = true;
                break;
            }
            start = end;
        }
        if !reduced {
            if granularity >= current.len() {
                break;
            }
            granularity = (granularity * 2).min(current.len());
        }
    }

    // 3. Final backward 1-minimal sweep.
    let mut i = current.len();
    while i > 0 && !budget.exhausted() {
        i -= 1;
        if current.len() <= 1 {
            break;
        }
        let mut candidate = Vec::with_capacity(current.len() - 1);
        candidate.extend_from_slice(&current[..i]);
        candidate.extend_from_slice(&current[i + 1..]);
        if budget.check(&candidate) {
            current = candidate;
        }
    }

    current
}

#[cfg(test)]
mod tests;
