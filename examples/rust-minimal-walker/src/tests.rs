//! End-to-end runnable example of `graph-harness` on a 2-tab async delivery core
//! (inspired by `retty`'s Scratchpad auto-submit + remote upload + version guard).
//!
//! Demonstrates:
//! 1. Tarjan `SCC == 1` check catching dead ends at design time.
//! 2. 5,000-step coverage-guided random walk across 2 tabs with virtual clock,
//!    fault injection (`RemoteUploadFailed`, `Unregister`), illegal-edge blast-radius
//!    bounds, bit-for-bit sibling tab isolation, and 100% graph edge coverage.
//! 3. Deliberately disabling the immutable `TargetGuard` check (`skip_guard_check = true`)
//!    so the walker catches the race bug automatically and `ddmin` shrinks it to <= 4 steps.

use crate::{
    CoverageWalker, EdgeSpec, GraphSpec, Rng, WalkChoice, check_no_dead_ends, shrink_minimal,
};

/// Blast-radius classification of emitted effects.
/// Illegal edges and fault edges must NEVER reach `L2ExternalTerminal`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BlastRadius {
    L1LocalNotice,
    L2ExternalTerminal,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Effect {
    StartRemoteUpload { tab: usize, guard: TargetGuard },
    PasteDraft { tab: usize },
    SendEnter { tab: usize },
    LocalNotice { tab: usize },
}

impl Effect {
    fn blast_radius(self) -> BlastRadius {
        match self {
            Effect::LocalNotice { .. } => BlastRadius::L1LocalNotice,
            Effect::StartRemoteUpload { .. }
            | Effect::PasteDraft { .. }
            | Effect::SendEnter { .. } => BlastRadius::L2ExternalTerminal,
        }
    }
}

/// Immutable version fence attached to every in-flight async/delayed task.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct TargetGuard {
    instance: u64,
    input_version: u64,
}

/// Macroscopic control modes (only 4 nodes — does NOT encode draft text length or file contents).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum PadNode {
    Unbound,
    Idle,
    StagingRemote,
    AwaitingEnter,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum PadEdge {
    Register,
    SendLocal,
    SendRemote,
    RemoteUploadDone,
    RemoteUploadFailed,
    ClockTick50ms,
    ManualTerminalType,
    Unregister,
}

const ALL_EDGES: [PadEdge; 8] = [
    PadEdge::Register,
    PadEdge::SendLocal,
    PadEdge::SendRemote,
    PadEdge::RemoteUploadDone,
    PadEdge::RemoteUploadFailed,
    PadEdge::ClockTick50ms,
    PadEdge::ManualTerminalType,
    PadEdge::Unregister,
];

fn delivery_graph() -> GraphSpec<PadNode, PadEdge> {
    GraphSpec {
        nodes: vec![
            PadNode::Unbound,
            PadNode::Idle,
            PadNode::StagingRemote,
            PadNode::AwaitingEnter,
        ],
        edges: vec![
            EdgeSpec {
                from: PadNode::Unbound,
                edge: PadEdge::Register,
                to: PadNode::Idle,
                is_fault: false,
            },
            EdgeSpec {
                from: PadNode::Idle,
                edge: PadEdge::SendLocal,
                to: PadNode::AwaitingEnter,
                is_fault: false,
            },
            EdgeSpec {
                from: PadNode::Idle,
                edge: PadEdge::SendRemote,
                to: PadNode::StagingRemote,
                is_fault: false,
            },
            EdgeSpec {
                from: PadNode::Idle,
                edge: PadEdge::ManualTerminalType,
                to: PadNode::Idle,
                is_fault: false,
            },
            EdgeSpec {
                from: PadNode::Idle,
                edge: PadEdge::Unregister,
                to: PadNode::Unbound,
                is_fault: true,
            },
            EdgeSpec {
                from: PadNode::StagingRemote,
                edge: PadEdge::RemoteUploadDone,
                to: PadNode::AwaitingEnter,
                is_fault: false,
            },
            EdgeSpec {
                from: PadNode::StagingRemote,
                edge: PadEdge::RemoteUploadFailed,
                to: PadNode::Idle,
                is_fault: true,
            },
            EdgeSpec {
                from: PadNode::StagingRemote,
                edge: PadEdge::ManualTerminalType,
                to: PadNode::Idle,
                is_fault: false,
            },
            EdgeSpec {
                from: PadNode::StagingRemote,
                edge: PadEdge::Unregister,
                to: PadNode::Unbound,
                is_fault: true,
            },
            EdgeSpec {
                from: PadNode::AwaitingEnter,
                edge: PadEdge::ClockTick50ms,
                to: PadNode::Idle,
                is_fault: false,
            },
            EdgeSpec {
                from: PadNode::AwaitingEnter,
                edge: PadEdge::ManualTerminalType,
                to: PadNode::Idle,
                is_fault: false,
            },
            EdgeSpec {
                from: PadNode::AwaitingEnter,
                edge: PadEdge::Unregister,
                to: PadNode::Unbound,
                is_fault: true,
            },
        ],
    }
}

/// Pure I/O-free state for one terminal tab.
#[derive(Debug, Clone, PartialEq, Eq)]
struct TabState {
    registered: bool,
    instance: u64,
    input_version: u64,
    pending_upload: Option<TargetGuard>,
    /// Models a real network callback still on the wire even after local cancellation.
    wire_upload_callback: Option<TargetGuard>,
    pending_enter: Option<(TargetGuard, u64)>,
}

impl TabState {
    fn new() -> Self {
        Self {
            registered: false,
            instance: 0,
            input_version: 0,
            pending_upload: None,
            wire_upload_callback: None,
            pending_enter: None,
        }
    }

    fn current_guard(&self) -> TargetGuard {
        TargetGuard {
            instance: self.instance,
            input_version: self.input_version,
        }
    }
}

/// Pure 2-tab core: zero OS threads, zero wall clock, zero I/O.
#[derive(Debug, Clone)]
struct MultiTabCore {
    clock_ms: u64,
    tabs: [TabState; 2],
    /// Test-only bug switch: when `true`, simulates forgetting the `TargetGuard` check on upload callback.
    skip_guard_check: bool,
}

impl MultiTabCore {
    fn new(skip_guard_check: bool) -> Self {
        Self {
            clock_ms: 0,
            tabs: [TabState::new(), TabState::new()],
            skip_guard_check,
        }
    }

    /// ~10-line read-only projection from real core state to macroscopic graph node.
    fn observe(&self, tab: usize) -> PadNode {
        let t = &self.tabs[tab];
        if !t.registered {
            PadNode::Unbound
        } else if t.pending_upload.is_some() {
            PadNode::StagingRemote
        } else if t.pending_enter.is_some() {
            PadNode::AwaitingEnter
        } else {
            PadNode::Idle
        }
    }

    fn tab_snapshot(&self, tab: usize) -> TabState {
        self.tabs[tab].clone()
    }

    fn apply(&mut self, tab: usize, edge: PadEdge) -> Vec<Effect> {
        let mut effects = Vec::new();
        let t = &mut self.tabs[tab];
        match edge {
            PadEdge::Register => {
                if !t.registered {
                    t.registered = true;
                    t.instance += 1;
                    t.pending_upload = None;
                    t.pending_enter = None;
                }
            }
            PadEdge::SendLocal => {
                if t.registered && t.pending_upload.is_none() && t.pending_enter.is_none() {
                    let guard = t.current_guard();
                    t.pending_enter = Some((guard, self.clock_ms + 50));
                    effects.push(Effect::PasteDraft { tab });
                }
            }
            PadEdge::SendRemote => {
                if t.registered && t.pending_upload.is_none() && t.pending_enter.is_none() {
                    let guard = t.current_guard();
                    t.pending_upload = Some(guard);
                    t.wire_upload_callback = Some(guard);
                    effects.push(Effect::StartRemoteUpload { tab, guard });
                }
            }
            PadEdge::RemoteUploadDone => {
                let Some(cb_guard) = t.wire_upload_callback.take() else {
                    return effects;
                };
                let guard_ok = t.registered
                    && t.pending_upload == Some(cb_guard)
                    && cb_guard == t.current_guard();
                if guard_ok || (self.skip_guard_check && t.registered) {
                    t.pending_upload = None;
                    t.pending_enter = Some((t.current_guard(), self.clock_ms + 50));
                    effects.push(Effect::PasteDraft { tab });
                } else {
                    // Stale callback rejected safely (L1 local notice at most, zero L2 effect).
                    effects.push(Effect::LocalNotice { tab });
                }
            }
            PadEdge::RemoteUploadFailed => {
                if t.registered && t.pending_upload.take().is_some() {
                    t.wire_upload_callback = None;
                    effects.push(Effect::LocalNotice { tab });
                }
            }
            PadEdge::ClockTick50ms => {
                self.clock_ms += 50;
                if let Some((guard, fire_at)) = t.pending_enter
                    && self.clock_ms >= fire_at
                {
                    t.pending_enter = None;
                    if t.registered && guard == t.current_guard() {
                        effects.push(Effect::SendEnter { tab });
                    }
                }
            }
            PadEdge::ManualTerminalType => {
                if t.registered {
                    t.input_version += 1;
                    // User took over the terminal: cancel local pending states,
                    // while leaving any in-flight `wire_upload_callback` to arrive stale later.
                    t.pending_upload = None;
                    t.pending_enter = None;
                }
            }
            PadEdge::Unregister => {
                if t.registered {
                    t.registered = false;
                    t.instance += 1;
                    t.pending_upload = None;
                    t.pending_enter = None;
                }
            }
        }
        effects
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct RecordedStep {
    tab: usize,
    edge: PadEdge,
}

/// Replay a sequence of steps and check all graph + blast-radius + sibling invariants.
fn replay_and_check(
    graph: &GraphSpec<PadNode, PadEdge>,
    steps: &[RecordedStep],
    skip_guard_check: bool,
) -> Result<(), String> {
    let mut core = MultiTabCore::new(skip_guard_check);

    for (idx, &step) in steps.iter().enumerate() {
        let before_node = core.observe(step.tab);
        let sibling_tab = 1 - step.tab;
        let sibling_before = core.tab_snapshot(sibling_tab);

        let expected_target = graph.expected_target(before_node, step.edge);
        let effects = core.apply(step.tab, step.edge);

        // Global invariant 1: bit-for-bit sibling isolation.
        let sibling_after = core.tab_snapshot(sibling_tab);
        if sibling_after != sibling_before {
            return Err(format!(
                "第 {} 步触发兄弟标签串扰: 操作 Tab {} ({:?}) 改变了未触及的 Tab {}",
                idx + 1,
                step.tab,
                step.edge,
                sibling_tab
            ));
        }

        // Global invariant 2: observed node & blast radius must match graph contract.
        let after_node = core.observe(step.tab);
        match expected_target {
            Some(expected) => {
                if after_node != expected {
                    return Err(format!(
                        "第 {} 步合法边偏离图声明: Tab {} 在 {:?} 执行 {:?}，期望进入 {:?}，实际进入 {:?}",
                        idx + 1,
                        step.tab,
                        before_node,
                        step.edge,
                        expected,
                        after_node
                    ));
                }
                if step.edge == PadEdge::RemoteUploadFailed
                    && effects
                        .iter()
                        .any(|e| e.blast_radius() == BlastRadius::L2ExternalTerminal)
                {
                    return Err(format!(
                        "第 {} 步故障边越界: RemoteUploadFailed 产生了 L2 外部终端副作用 {:?}",
                        idx + 1,
                        effects
                    ));
                }
            }
            None => {
                if after_node != before_node {
                    return Err(format!(
                        "第 {} 步非法边撬动状态: Tab {} 在 {:?} 强行触发非法边 {:?}，状态误跳到 {:?}",
                        idx + 1,
                        step.tab,
                        before_node,
                        step.edge,
                        after_node
                    ));
                }
                if effects
                    .iter()
                    .any(|e| e.blast_radius() == BlastRadius::L2ExternalTerminal)
                {
                    return Err(format!(
                        "第 {} 步非法边突破爆炸半径: Tab {} 在 {:?} 触发 {:?} 产生了 L2 副作用 {:?}",
                        idx + 1,
                        step.tab,
                        before_node,
                        step.edge,
                        effects
                    ));
                }
            }
        }
    }

    Ok(())
}

#[test]
fn graph_has_no_dead_ends_and_rejects_broken_sink_graph() {
    let graph = delivery_graph();
    check_no_dead_ends(&graph).expect("delivery graph must satisfy SCC == 1");

    // Deliberately drop all exit edges from AwaitingEnter to verify Tarjan catches dead ends.
    let broken = GraphSpec {
        nodes: graph.nodes.clone(),
        edges: graph
            .edges
            .iter()
            .copied()
            .filter(|e| e.from != PadNode::AwaitingEnter)
            .collect(),
    };
    let err = check_no_dead_ends(&broken).expect_err("broken sink graph must fail SCC check");
    assert!(
        err.contains("死胡同") && err.contains("AwaitingEnter"),
        "unexpected error: {err}"
    );
}

#[test]
fn graph_guided_random_walk_5000_steps_with_sibling_isolation() {
    let seed: u64 = std::env::var("WALK_SEED")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(20260420);
    let total_steps: usize = std::env::var("WALK_STEPS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(5_000);

    let graph = delivery_graph();
    check_no_dead_ends(&graph).unwrap();

    let mut rng = Rng::new(seed);
    let mut walkers = [CoverageWalker::new(10), CoverageWalker::new(10)];
    let mut core = MultiTabCore::new(false);
    let mut trace = Vec::with_capacity(total_steps);

    for step_idx in 0..total_steps {
        let tab = rng.gen_range(2);
        let before_node = core.observe(tab);
        let sibling_before = core.tab_snapshot(1 - tab);

        let choice = walkers[tab].pick_next(&graph, &ALL_EDGES, before_node, &mut rng);
        let edge = match choice {
            WalkChoice::Legal { edge, .. } | WalkChoice::Illegal { edge } => edge,
        };
        trace.push(RecordedStep { tab, edge });

        let effects = core.apply(tab, edge);
        let after_node = core.observe(tab);

        assert_eq!(
            core.tab_snapshot(1 - tab),
            sibling_before,
            "SEED={seed} step={step_idx}: sibling tab mutated!"
        );

        match choice {
            WalkChoice::Legal {
                expected_to,
                is_fault,
                ..
            } => {
                assert_eq!(
                    after_node, expected_to,
                    "SEED={seed} step={step_idx}: legal edge {edge:?} from {before_node:?}"
                );
                if is_fault && edge == PadEdge::RemoteUploadFailed {
                    assert!(
                        effects
                            .iter()
                            .all(|e| e.blast_radius() != BlastRadius::L2ExternalTerminal)
                    );
                }
            }
            WalkChoice::Illegal { .. } => {
                assert_eq!(
                    after_node, before_node,
                    "SEED={seed} step={step_idx}: illegal edge {edge:?} mutated state"
                );
                assert!(
                    effects
                        .iter()
                        .all(|e| e.blast_radius() != BlastRadius::L2ExternalTerminal),
                    "SEED={seed} step={step_idx}: illegal edge {edge:?} caused L2 effect {effects:?}"
                );
            }
        }
    }

    // 100% graph edge coverage on both tabs!
    for (tab, walker) in walkers.iter().enumerate() {
        let uncovered = walker.uncovered_legal_edges(&graph);
        assert!(uncovered.is_empty(), "Tab {tab} 未覆盖边: {uncovered:?}");
        assert!(walker.total_legal_hits() > 0 && walker.total_illegal_hits() > 0);
    }

    // Replay the full trace from scratch to confirm 100% determinism.
    replay_and_check(&graph, &trace, false).unwrap();
}

#[test]
fn stale_guard_race_bug_caught_and_shrunk_by_ddmin() {
    let graph = delivery_graph();
    let mut rng = Rng::new(42);
    let mut walkers = [CoverageWalker::new(10), CoverageWalker::new(10)];
    let mut core = MultiTabCore::new(true); // Bug enabled: skips immutable TargetGuard check!
    let mut trace = Vec::new();
    let mut failure_msg = None;

    for _ in 0..2_000 {
        let tab = rng.gen_range(2);
        let before_node = core.observe(tab);
        let choice = walkers[tab].pick_next(&graph, &ALL_EDGES, before_node, &mut rng);
        let edge = match choice {
            WalkChoice::Legal { edge, .. } | WalkChoice::Illegal { edge } => edge,
        };
        trace.push(RecordedStep { tab, edge });
        let _ = core.apply(tab, edge);

        if let Err(err) = replay_and_check(&graph, &trace, true) {
            failure_msg = Some(err);
            break;
        }
    }

    let err = failure_msg.expect("walker must catch the stale-guard race bug automatically");
    assert!(
        err.contains("RemoteUploadDone"),
        "expected stale RemoteUploadDone failure, got: {err}"
    );
    assert!(
        trace.len() > 4,
        "initial random trace should be longer than minimal reproducer, got {} steps",
        trace.len()
    );

    // Shrink the long random trace automatically with ddmin!
    let minimal = shrink_minimal(&trace, 500, |candidate| {
        replay_and_check(&graph, candidate, true).is_err()
    });

    assert!(
        minimal.len() <= 5,
        "ddmin should shrink trace from {} steps to <= 5 steps, got {} steps: {:?}",
        trace.len(),
        minimal.len(),
        minimal
    );

    // Every step in the minimal reproducer belongs to a single tab (all sibling noise stripped).
    let guilty_tab = minimal[0].tab;
    assert!(
        minimal.iter().all(|s| s.tab == guilty_tab),
        "sibling tab noise remained in minimal reproducer: {minimal:?}"
    );
    assert_eq!(
        minimal.last().map(|s| s.edge),
        Some(PadEdge::RemoteUploadDone),
        "minimal reproducer must end with stale RemoteUploadDone: {minimal:?}"
    );

    // Prove 1-minimality: removing ANY single step stops reproducing the bug!
    for drop_idx in 0..minimal.len() {
        let mut shorter = minimal.clone();
        shorter.remove(drop_idx);
        assert!(
            replay_and_check(&graph, &shorter, true).is_ok(),
            "step {drop_idx} ({:?}) was redundant in {minimal:?}",
            minimal[drop_idx]
        );
    }

    // And confirm the fixed core (skip_guard_check = false) passes the exact same minimal sentinel!
    replay_and_check(&graph, &minimal, false)
        .expect("fixed core with immutable TargetGuard must pass the minimal regression sentinel");
}
