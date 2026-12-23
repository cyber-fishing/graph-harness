<div align="center">
  <img src="docs/public/graph-harness.svg" alt="graph-harness logo" width="104" height="104">

  <h1>graph-harness</h1>

  <p><strong>划清极小边界，让 AI 自由写代码，用程序图与全栈机械防线把复杂 Bug 自动撞出来。</strong></p>
  <p>一套从真实大型项目提炼的 AI 时代工程设计、大规模测试、Agent 评测可观测与多平台发布原则。</p>
  <p><em>Language-agnostic architecture boundaries, anti-tautology graph testing, 5-pillar UI auditing,<br>LLM agent evals &amp; observability, and living-project CI/release principles.</em></p>

  <p>
    <a href="https://cyber-fishing.github.io/graph-harness/"><img src="https://img.shields.io/badge/docs-VitePress%20Site-475896" alt="VitePress Docs Site"></a>
    <a href="docs/getting-started.md"><img src="https://img.shields.io/badge/handbook-4%20Parts%20%C2%B7%2014%20Chapters-2d3548" alt="4 Parts 14 Chapters"></a>
    <a href="skills/graph-harness/SKILL.md"><img src="https://img.shields.io/badge/AI%20Skill-ready-2e7d5b" alt="AI Skill Ready"></a>
    <a href="AGENTS.md"><img src="https://img.shields.io/badge/principles-language%20agnostic-556270" alt="Language Agnostic Principles"></a>
  </p>

  <p>
    <a href="https://cyber-fishing.github.io/graph-harness/">在线文档站</a> ·
    <a href="docs/getting-started.md">逻辑总览与 3 分钟上手</a> ·
    <a href="#核心逻辑四步咬合">核心逻辑</a> ·
    <a href="#14-篇分块原则导航">14 篇导航</a> ·
    <a href="skills/graph-harness/SKILL.md">AI Skill</a> ·
    <a href="templates/AGENTS.md">AGENTS 模板</a>
  </p>
</div>

---

## 为什么传统测试在 AI 时代不够用了？

只要软件同时出现并发、异步回调、持久化、复杂界面、大模型工具调用或跨平台发版，传统研发就会卡在两个极端里：

- **只写手写场景单测**：写起来累、改一次需求碎一地，而且只能测到你**提前想到的**那几条路径——真正的线上故障全藏在状态组合、网络乱序、畸形输入、数据库原地升级和模型越权里。
- **全盘形式化证明或一刀切重流程**：维护规约比写业务还贵，直接杀死编程语言的表现力和迭代速度。

**强 AI 时代改变了成本结构，但也带来了三个新坑**：AI 写业务代码和补测试的成本几乎归零，可一旦放任自由发挥，AI 极易同时制造——**① 状态写散（架构迅速腐化）**、**② 照着自己刚写的代码写永远成立的水测试（同源共谋）**、**③ 界面满屏卡片闪烁却在窄屏溢出、乱序串台**。

`graph-harness` 的答案很克制：**用极少、可机械校验的硬边界管住最致命的 15% 核心与全栈接缝，把其余 ~70% 普通代码的表现力彻底还给开发者和 AI。**

---

## 核心逻辑：四步咬合

整套方法论不是一百条零散规范的拼盘，而是沿着**“建边界 → 撞逻辑 → 守全栈 → 管 Agent 与发版”**一环扣一环推导出的闭环：

```mermaid
flowchart LR
    P1["Part I · 架构底座与图化<br/>01 切分不变/可变 · 无I/O纯核<br/>02 3-6节点正交小图 · SCC==1"] --> P2["Part II · 反水测试引擎<br/>03 开放随机撞 vs 封闭全穷尽<br/>04 双覆盖棘轮 · 自证 · 防共谋<br/>05 分级落地保速度"]
    P2 --> P3["Part III · 全栈质量防线<br/>06 Playwright五维UI改造<br/>09 50ms静态治理与反Flaky<br/>10 Nightly Fuzz / 性能 / 安全<br/>11 升级迁移 / 真机 / UX减法"]
    P3 --> P4["Part IV · Agent 与活着的项目<br/>12 Agent工具门控 / Evals / OTel<br/>08 macOS交叉编译 / Canary / Dependabot<br/>13 签名公证 · 14 超大型PR/CI/DevOps"]
    P4 -. "线上 Trace / Crash / 真 Bug<br/>持续沉淀为永久哨兵与回归 Eval" .-> P2
```

1. **先切界，只关 15%（Part I）**：能做不变量和派生计算的绝不存第二份可变副本；只把真正会出竞态的 ~15% 高危核心关进无 I/O 纯核，用 3–6 节点正交小图写清节点四要素（呈现态、默认全拒白名单、`on_exit` 退出清理、`S1..Sn` 真源权限矩阵），并用 `Tarjan SCC == 1` + 有界 BFS 归零杜绝死胡同。
2. **反水测试：能随机撞的不硬编码，要硬编码的 100% 穷尽（Part II）**：
   - **开放组合空间**（状态流转、异步乱序、多实体并发）→ 用覆盖引导随机游走 + **`Always`（步步不变量）+ `Sometimes`（全边与关键竞态命中 `> 0`）** 双断言，撞红即用严格 1-minimal `ddmin` 缩成 3–5 步永久回归哨兵；
   - **封闭预期集合**（路由清单、浮层排他矩阵、角色权限表）→ 绑定代码枚举 **100% 穷尽 + 集合外默认全拒**；
   - 用 **`planted_bug` 反证**检验审计器自身不放水，用 **4 条人审红线**防 AI 顺手改松图拓扑、`observe()`、棘轮基线或不变量。
3. **纯核抓逻辑，全栈防线守住真实渲染与线上深水区（Part III）**：
   - 前端采用 **95% 零 DOM 纯核 + 5% Playwright 五维 UI 体检（`R/H/G&S/A/F&B` + `S1–S5`）+ 反“AI 味”三数 UX 减法**，敢对整个项目做大重构；
   - 补齐 `<50ms` 编译前静态治理与反 Flaky、PR 快门 vs. Nightly 字节级 Fuzz、真实尺度性能内存基线、AuthZ/金丝雀脱敏安全、数据库空库+生产副本双轨迁移、旧后台活会话滚动升级以及真机四态诚实报告。
4. **把非确定 Agent 关进确定护栏，让项目长期活着（Part IV）**：
   - LLM Agent 工具边界（乐观锁、沙箱、四级写权限、`--dry-run`、步数/费用/死循环熔断）100% 确定性守死；CI 跑 VCR 确定性回放与间接提示词注入对抗，评测看最终世界状态与 `pass^k`，追踪走 OpenTelemetry GenAI；
   - 发版运维配齐 `macos-15-intel` 交叉编译（避开已退役的 `macos-14` 与 arm64 排队拥堵）、5 阶段上游 Canary 自动 `git bisect`、5 天冷却期分组 Dependabot、三端签名公证、GitHub Artifact Attestations（SLSA）与防劫持安全更新链，以及对标 9 个超大型开源仓库的 **Merge Queue / 增量分片 / Flake 隔离 / Fork PR 安全与发布列车** DevOps 策略。

---

## 从五个真实项目里打磨出来的经验

这套原则并非空中楼阁，每一条都对应现网扫出的真实 Bug 与工程取舍（完整 6 类 40+ 真虫账本与业界对照见 [第 07 篇](docs/07-real-bugs-and-industry-playbook.md)）：

| 项目 | 形态 | 重点淬炼了哪一块原则 |
| --- | --- | --- |
| **[pica](https://github.com/cyber-fishing/pica)** | 30 万+行 Rust 原生 GPU 文档工作台 | 五层强连通状态图（`G1–G6` + `S1–S8`）、五支柱自动化 UI 审计与 12 条 `planted_bug` 反证、`<50ms` 静态架构治理、真实尺度内存基线、`macos-15-intel` 交叉发版与上游 Canary |
| **[retty](https://github.com/cyber-fishing/retty)** | 跨平台原生终端与 SSH 守护进程 | 零 I/O 核心 12,000 步图游走、`ddmin` 1-minimal 缩减、整包 vs. 碎片差分 + Nightly `cargo-fuzz`、旧 Daemon 活会话滚动升级、真机四态诚实报告与 40 位 SHA 固定 CI |
| **mm** | Python 金融数据湖 + React/Playwright 多端终端 | 8 个零 I/O 纯核 AST 守卫、独立 `Backtrader` 双引擎对账、17 条永久回归哨兵、95% 零 DOM 纯核 `U1–U4` + 5% Playwright 全项目改造闭环与 `page.route` 乱序竞态 |
| **sakana** | macOS 原生 GPU 启动器 | 正交小图 + 全栈无头猴子、Sparkle EdDSA 签名与 `appcast.xml` 最后上传防 404、上游自动 Canary 与二分定位 |
| **pkuhub** | 全栈 Web 知识平台 | 数据库空库 + 生产副本双轨迁移与防 SQLite 级联删、AuthZ/IDOR 安全监控与 NAT 防误杀、反“AI 味”三数减法 UX 重设计 |

---

## 3 分钟接入你的项目

本仓库**刻意不塞语言框架、示例代码仓或样板脚本**，保持纯原则、语言无关、零维护债——把判据和验收红线交给 AI，由它按你项目的真实语言（Rust / TypeScript / Python / Go 等）现场生成实现。

1. **放进项目红线**：将 [templates/AGENTS.md](templates/AGENTS.md) 复制到你的项目根目录，把验证命令替换成项目实际命令。
2. **装上 AI Skill**：将 [skills/graph-harness/SKILL.md](skills/graph-harness/SKILL.md) 安装给你的 AI 编程助手（Antigravity / Claude Code / Codex）。
3. **挑 1 个痛感最强的模块开干**（更多场景提示词与上手步骤见 [逻辑总览与 3 分钟上手](docs/getting-started.md)）：
   - **改 UI 老项目**：先用 Playwright 对核心路由拍多视口基线 → 抽零 DOM 纯核跑随机游走 → 接五维 UI 体检与 UX 减法逐页改造；
   - **治后端竞态**：先切 1 个无 I/O 纯核 + 画 3–6 节点小图（`SCC==1` + 故障边）→ 挂随机游走、`ddmin` 缩减与核心覆盖率棘轮；
   - **上 Agent / 跨平台发版**：先锁工具乐观锁/权限边界 + `pass^k` 回归 Eval + OTel 追踪，再配 `macos-15-intel` 交叉 CI 与冷却期 Dependabot。

---

## 14 篇分块原则导航

完整阅读推荐访问 **[在线文档站（支持中文搜索、暗亮主题与交互式 Mermaid 图表）](https://cyber-fishing.github.io/graph-harness/)**，也可以直接在仓库 `docs/` 下阅读（文档站直接以 `docs/` 为唯一真源构建）：

- **入门必读**：[逻辑总览与 3 分钟落地指南](docs/getting-started.md)

### Part I · 架构底座与程序图化

| 篇目 | 解决什么问题 |
| --- | --- |
| [01 · 先把“不变的”和“会变的”切开](docs/01-immutability-first.md) | 零号原则：用 3 条最小边界把高危状态关进无 I/O 纯核，放飞 70% 普通代码 |
| [02 · 怎么把程序画成图](docs/02-program-as-graph.md) | 节点四要素契约、`SCC==1` + 有界 BFS 归零、正交小图防状态爆炸、Web/GUI/CLI 建图实操 |

### Part II · 核心测试引擎与反水测试闭环

| 篇目 | 解决什么问题 |
| --- | --- |
| [03 · 图上随机行走、反水测试铁律与自动最小缩减](docs/03-random-walk-and-invariants.md) | 开放空间 `Always+Sometimes` 随机撞 vs. 封闭预期集 100% 穷尽 + 5 类低成本 Oracle + `ddmin` |
| [04 · 双覆盖率、种 Bug 自证与防共谋](docs/04-coverage-and-mutation.md) | 图覆盖与代码覆盖棘轮（拦截新增 0 覆盖文件）、`planted_bug` 反证、变异抽检与 4 条防共谋红线 |
| [05 · 分级落地：保住速度与表现力](docs/05-progressive-adoption.md) | 三级风险分级 + 独立接缝层、四个真实项目取舍与老项目一天渐进引入路径 |

### Part III · 全栈质量防线（UI、治理、深水区与上线升级）

| 篇目 | 解决什么问题 |
| --- | --- |
| [06 · 用 Playwright 与五维 UI 审计闭环改造整个项目](docs/06-ui-audit-and-playwright-refactoring.md) | 95% 零 DOM 纯核 + 5% Playwright 五维体检（`R/H/G&S/A/F&B`）、`S1–S5` 滚动铁律与 6 步改造闭环 |
| [07 · 真实猎虫账本与业界顶尖测试经验](docs/07-real-bugs-and-industry-playbook.md) | 6 大类 40+ 真虫 → 强制覆盖映射；Antithesis / FDB / TigerBeetle / QuickCheck / Hypothesis / Playwright 对照 |
| [09 · 机械架构治理、契约零漂移与测试自身反 Flaky 卫生](docs/09-governance-contracts-and-hygiene.md) | `<50ms` 编译前静态防腐化门禁、公开标准合规集、契约零漂移、真实环回替身与 40 位 SHA CI 卫生 |
| [10 · 深水区质量防线：CI 分层、字节级 Fuzz、性能内存与安全权限矩阵](docs/10-deep-testing-perf-and-security.md) | PR 快门 vs. Nightly 字节 Fuzz、真实尺度尾延迟/内存归还/背压、AuthZ/IDOR、金丝雀防泄密与反滥用 |
| [11 · 跨版本升级、数据库迁移、真机接缝与反“AI 味”UX 减法改造](docs/11-upgrades-migrations-seams-and-ux.md) | DB 空库+生产副本双轨迁移与防 SQLite 级联删、旧 Daemon 滚动升级、真机四态诚实报告与三数 UX 减法 |

### Part IV · AI Agent 评测可观测与“活着的项目”发版运维

| 篇目 | 解决什么问题 |
| --- | --- |
| [08 · 让项目“活着”：macOS 交叉编译、上游高速追踪与依赖机器人](docs/08-living-project-ci-and-deps.md) | `macos-14` 退役后的 `macos-15`/`macos-15-intel` 交叉编译序列、5 阶段上游 Canary+Bisect 与冷却期 Dependabot |
| [12 · LLM Agent 工具调用、评测测试（Evals）与全链路可观测性](docs/12-llm-agent-evals-and-observability.md) | 确定性工具边界与 VCR/IPI 安全对抗、三层评分器与 `pass@k` vs. `pass^k`、OpenTelemetry GenAI 与熔断 |
| [13 · 多平台打包、代码签名、公证与防劫持发布流水线](docs/13-multiplatform-packaging-signing-and-release.md) | 单一版本真源、Draft 先传后验、SLSA Attestation、macOS/Windows/Linux 签名公证与防劫持更新 8 红线 |
| [14 · 超大规模仓库的 PR 治理、CI 架构与 DevOps 实战](docs/14-hyperscale-repo-ci-and-devops.md) | 对标 VS Code/Zed/Next.js/Chromium 与 Rust/PyTorch/K8s/ClickHouse/CockroachDB：合并队列、增量分片、Flake 治理、Fork 安全与发布列车 |

---

## 本地预览文档站

文档站使用 VitePress，以 `docs/` 为唯一真源构建，推送 `main` 后由 [`.github/workflows/docs-site.yml`](.github/workflows/docs-site.yml) 自动部署到 GitHub Pages：

```sh
cd website
npm ci
npm run docs:dev     # 本地预览（热更新 + 实时 Mermaid 渲染）
npm run docs:build   # 生产构建并校验零断链
```

---

<div align="center">
  <sub>由 <a href="https://github.com/cyber-fishing">cyber-fishing</a> 维护 · 纯原则、零框架绑架、为强 AI 时代而写。</sub>
</div>
