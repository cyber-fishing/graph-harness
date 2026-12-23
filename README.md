<div align="center">
  <img src="docs/public/graph-harness.svg" alt="graph-harness logo" width="104" height="104">

  <h1>graph-harness</h1>

  <p><strong>划清极小边界，让 AI 自由写代码，用程序图与全栈机械防线把复杂 Bug 自动撞出来。</strong></p>
  <p>只提供经实战验证的思路、判据与可选参考做法，绝不替你绑死具体工具或代码写法。</p>
  <p><em>Language-agnostic architecture boundaries, anti-tautology graph testing, 5-pillar UI auditing,<br>LLM agent evals &amp; observability, and living-project CI/DevOps principles.</em></p>

  <p>
    <a href="https://cyber-fishing.github.io/graph-harness/"><img src="https://img.shields.io/badge/docs-VitePress%20Site-475896" alt="VitePress Docs Site"></a>
    <a href="docs/getting-started.md"><img src="https://img.shields.io/badge/handbook-5%20Core%20%2B%209%20Topics-2d3548" alt="5 Core + 9 Topics"></a>
    <a href="skills/graph-harness/SKILL.md"><img src="https://img.shields.io/badge/AI%20Skill-ready-2e7d5b" alt="AI Skill Ready"></a>
    <a href="AGENTS.md"><img src="https://img.shields.io/badge/principles-language%20agnostic-556270" alt="Language Agnostic Principles"></a>
  </p>

  <p>
    <a href="https://cyber-fishing.github.io/graph-harness/">在线文档站</a> ·
    <a href="docs/getting-started.md">逻辑总览与 3 分钟上手</a> ·
    <a href="#核心逻辑四步咬合">核心逻辑</a> ·
    <a href="#14-篇分块原则导航5-篇核心心法--9-篇专题参考">14 篇导航</a> ·
    <a href="skills/graph-harness/SKILL.md">AI Skill</a> ·
    <a href="templates/AGENTS.md">AGENTS 模板</a>
  </p>
</div>

---

## 为什么需要这套思路？

只要软件同时出现并发、异步回调、持久化、复杂界面、大模型工具调用或多人跨平台发版，传统研发就会卡在两个极端里：

- **只写手写场景单测**：写起来累、改一次需求碎一地，而且只能测到你**提前想到的**那几条路径——真正的线上故障全藏在状态组合、网络乱序、畸形输入、数据库原地升级和模型越权里。
- **全盘形式化证明或一刀切重流程**：维护规约比写业务还贵，直接杀死编程语言的表现力和迭代速度。

**强 AI 时代改变了成本结构，但也带来了三个新坑**：AI 写业务代码和补测试的成本几乎归零，可一旦放任自由发挥，AI 极易同时制造——**① 状态写散（架构迅速腐化）**、**② 照着自己刚写的代码写永远成立的水测试（同源共谋）**、**③ 界面满屏卡片闪烁却在窄屏溢出、乱序串台**。

`graph-harness` 的答案很克制：**用极少、可机械校验的思路与判据管住最致命的 15% 核心与关键接缝，把其余 ~70% 普通代码的表现力彻底还给开发者和 AI；不强绑具体语言或框架，按痛点与规模按需启用。**

---

## 核心逻辑：四步咬合

整套手册分为 **5 篇核心底座心法（Part I–II，几乎所有项目受益）** 与 **9 篇专题参考（Part III–IV，撞到对应痛点再按需翻阅）**，沿 **“建边界 → 撞逻辑 → 守全栈 → 管 Agent 与规模化运维”** 一环扣一环：

```mermaid
flowchart LR
    P1["Part I · 底座心法 (必读)<br/>01 切分不变/可变 · 无I/O纯核<br/>02 3-6节点正交小图 · SCC==1"] --> P2["Part II · 底座心法 (必读)<br/>03 开放随机撞 vs 封闭全穷尽<br/>04 双覆盖棘轮 · 自证 · 防共谋<br/>05 分级落地保速度"]
    P2 --> P3["Part III · 专题参考 (按需)<br/>06 UI五维审计 · 07 真虫与业界<br/>08 静态治理 · 09 Fuzz/性能/安全<br/>10 升级迁移 / 真机 / UX减法"]
    P3 --> P4["Part IV · 专题参考 (按需)<br/>11 Agent评测与OTel · 12 跨平台CI/上游/依赖<br/>13 打包签名公证 · 14 超大型PR与DevOps"]
    P4 -. "线上 Trace / Crash / 真 Bug<br/>持续沉淀为永久哨兵与回归 Eval" .-> P2
```

1. **先切界，只关 15%（Part I，`01`–`02`）**：最大化不变量，只把真正会出竞态的 ~15% 高危核心关进无 I/O 纯核，用 3–6 节点正交小图写清节点四要素（呈现态、默认全拒白名单、`on_exit` 退出清理、`S1..Sn` 真源权限矩阵）与双拓扑红线（`SCC == 1` + 有界 BFS 归零）。
2. **反水测试：能随机撞的不硬编码，要硬编码的 100% 穷尽（Part II，`03`–`05`）**：
   - **开放组合空间** → 覆盖引导随机游走 + `Always`（步步不变量）+ `Sometimes`（全边与关键竞态命中 `> 0`）+ 严格 1-minimal `ddmin` 缩减留永久哨兵；
   - **封闭预期集合** → 绑定代码枚举 **100% 穷尽 + 集合外默认全拒**；
   - 用 `planted_bug` 反证检验审计器自身不放水，用 4 条人审红线防 AI 同源共谋，按三级分层保住 70% 普通代码开发速度。
3. **纯核抓逻辑，全栈防线守住真实渲染与深水区（Part III，`06`–`10`）**：按需启用 95% 纯核 + 5% 五维 UI 体检与反“AI 味”三数 UX 减法、`<50ms` 静态防腐化治理与反 Flaky、Nightly 字节级 Fuzz、真实尺度性能内存、AuthZ/脱敏安全、数据库空库+生产副本双轨迁移与真机四态诚实报告。
4. **把非确定 Agent 关进确定护栏，让项目长期活着（Part IV，`11`–`14`）**：按需启用 LLM Agent 确定性工具边界 + `pass^k` Evals + OTel 追踪、跨平台构建提速（`macos-15-intel` 交叉编译）、上游 Canary 自动 `git bisect`、冷却期 Dependabot、多平台签名公证/SLSA 溯源，以及对标 9 个超大型开源仓的 Merge Queue、增量分片、Flake 治理与发布列车策略。

---

## 从五个真实项目与九个超大型标杆提炼

这套思路不是纸上谈兵，每一条都对应现网扫出的真实 Bug 与工程取舍（6 类 40+ 真虫账本见 [第 07 篇](docs/07-real-bugs-and-industry-playbook.md)，9 个超大型仓库对照见 [第 14 篇](docs/14-hyperscale-repo-ci-and-devops.md)）：

| 孵化项目 | 形态 | 重点淬炼了哪一块思路 |
| --- | --- | --- |
| **[pica](https://github.com/cyber-fishing/pica)** | 30 万+行 Rust 原生 GPU 文档工作台 | 五层强连通状态图（`G1–G6` + `S1–S8`）、五支柱自动化 UI 审计与 12 条 `planted_bug` 反证、`<50ms` 静态架构治理、真实尺度内存基线、`macos-15-intel` 交叉发版与上游 Canary |
| **[retty](https://github.com/cyber-fishing/retty)** | 跨平台原生终端与 SSH 守护进程 | 零 I/O 核心 12,000 步图游走、`ddmin` 1-minimal 缩减、整包 vs. 碎片差分 + Nightly `cargo-fuzz`、旧 Daemon 活会话滚动升级、真机四态诚实报告与 40 位 SHA 固定 CI |
| **mm** | Python 金融数据湖 + React/Playwright 多端终端 | 8 个零 I/O 纯核 AST 守卫、独立 `Backtrader` 双引擎对账、17 条永久回归哨兵、95% 零 DOM 纯核 `U1–U4` + 5% Playwright 全项目改造闭环与 `page.route` 乱序竞态 |
| **sakana** | macOS 原生 GPU 启动器 | 正交小图 + 全栈无头猴子、Sparkle EdDSA 签名与 `appcast.xml` 最后上传防 404、上游自动 Canary 与二分定位 |
| **pkuhub** | 全栈 Web 知识平台 | 数据库空库 + 生产副本双轨迁移与防 SQLite 级联删、AuthZ/IDOR 安全监控与 NAT 防误杀、反“AI 味”三数减法 UX 重设计 |

---

## 3 分钟接入你的项目

本仓库**刻意不塞语言框架、示例代码仓或业务脚本**，只交付可跨语言迁移的思路、判据与验收标准——所有文中出现的工具名（Playwright / `cargo-nextest` / GitHub Actions / OTel 等）均为参考实现，绝不绑死写法。

1. **放进裁剪版红线**：将 [templates/AGENTS.md](templates/AGENTS.md) 复制到你的项目根目录，**删掉无关专题**，把验证命令替换成项目实际命令。
2. **装上诊断式 AI Skill**：将 [skills/graph-harness/SKILL.md](skills/graph-harness/SKILL.md) 安装给你的 AI 编程助手（Antigravity / Claude Code / Codex）——它会先诊断当前项目最痛的 1–3 个风险点，提出最小可行方案等你拍板，绝不把 14 篇硬灌进小项目。
3. **选 1 个痛点切入**：详见 [逻辑总览与 3 分钟上手](docs/getting-started.md) 中的三类开场提示词。

---

## 14 篇分块原则导航（5 篇核心心法 + 9 篇专题参考）

完整阅读推荐访问 **[在线文档站（支持中文搜索、暗亮主题与交互式 Mermaid 图表）](https://cyber-fishing.github.io/graph-harness/)**，也可以直接在仓库 `docs/` 下阅读（文档站以 `docs/` 为唯一真源构建）：

- **入门必读**：[逻辑总览与 3 分钟落地指南](docs/getting-started.md)

### 核心底座心法（推荐优先通读，几乎所有项目受益）

#### Part I · 架构底座与程序图化

| 篇目 | 解决什么问题 |
| --- | --- |
| [01 · 先把“不变的”和“会变的”切开](docs/01-immutability-first.md) | 零号原则：用 3 条最小边界把高危状态关进无 I/O 纯核，放飞 70% 普通代码 |
| [02 · 怎么把程序画成图](docs/02-program-as-graph.md) | 节点四要素契约、`SCC==1` + 有界 BFS 归零、正交小图防状态爆炸、Web/GUI/CLI 建图实操 |

#### Part II · 核心测试引擎与反水测试闭环

| 篇目 | 解决什么问题 |
| --- | --- |
| [03 · 图上随机行走、反水测试铁律与自动最小缩减](docs/03-random-walk-and-invariants.md) | 开放空间 `Always+Sometimes` 随机撞 vs. 封闭预期集 100% 穷尽 + 5 类低成本 Oracle + `ddmin` |
| [04 · 双覆盖率、种 Bug 自证与防共谋](docs/04-coverage-and-mutation.md) | 图覆盖与代码覆盖棘轮（拦截新增 0 覆盖文件）、`planted_bug` 反证、变异抽检与 4 条防共谋红线 |
| [05 · 分级落地：保住速度与表现力](docs/05-progressive-adoption.md) | 三级风险分级 + 独立接缝层、四个真实项目取舍与老项目一天渐进引入路径 |

### 专题参考手册（撞到对应痛点时按需翻阅）

#### Part III · 全栈质量防线（UI、治理、深水区与上线升级）

| 篇目 | 解决什么问题 |
| --- | --- |
| [06 · 用 Playwright 与五维 UI 审计闭环改造整个项目](docs/06-ui-audit-and-playwright-refactoring.md) | 95% 零 DOM 纯核 + 5% 五维 UI 体检（`R/H/G&S/A/F&B`）、`S1–S5` 滚动铁律与 6 步改造闭环 |
| [07 · 真实猎虫账本与业界顶尖测试经验](docs/07-real-bugs-and-industry-playbook.md) | 6 大类 40+ 真虫 → 强制覆盖映射；Antithesis / FDB / TigerBeetle / QuickCheck / Hypothesis / Playwright 对照 |
| [08 · 机械架构治理、契约零漂移与测试自身反 Flaky 卫生](docs/08-governance-contracts-and-hygiene.md) | `<50ms` 编译前静态防腐化门禁、公开标准合规集、契约零漂移、真实环回替身与 40 位 SHA CI 卫生 |
| [09 · 深水区质量防线：CI 分层、字节级 Fuzz、性能内存与安全权限矩阵](docs/09-deep-testing-perf-and-security.md) | PR 快门 vs. Nightly 字节 Fuzz、真实尺度尾延迟/内存归还/背压、AuthZ/IDOR、金丝雀防泄密与反滥用 |
| [10 · 跨版本升级、数据库迁移、真机接缝与反“AI 味”UX 减法改造](docs/10-upgrades-migrations-seams-and-ux.md) | DB 空库+生产副本双轨迁移与防 SQLite 级联删、旧 Daemon 滚动升级、真机四态诚实报告与三数 UX 减法 |

#### Part IV · AI Agent、长效运维与规模化协作

| 篇目 | 解决什么问题 |
| --- | --- |
| [11 · LLM Agent 工具调用、评测测试（Evals）与全链路可观测性](docs/11-llm-agent-evals-and-observability.md) | 确定性工具边界与 VCR/IPI 安全对抗、三层评分器与 `pass@k` vs. `pass^k`、OpenTelemetry GenAI 与熔断 |
| [12 · 让项目“活着”：macOS 交叉编译、上游高速追踪与依赖机器人](docs/12-living-project-ci-and-deps.md) | `macos-14` 退役后的 `macos-15`/`macos-15-intel` 交叉编译序列、5 阶段上游 Canary+Bisect 与冷却期 Dependabot |
| [13 · 多平台打包、代码签名、公证与防劫持发布流水线](docs/13-multiplatform-packaging-signing-and-release.md) | 单一版本真源、Draft 先传后验、SLSA Attestation、macOS/Windows/Linux 签名公证与防劫持更新 8 红线 |
| [14 · 超大规模仓库的 PR 治理、CI 架构与 DevOps 实战](docs/14-hyperscale-repo-ci-and-devops.md) | 对标 VS Code/Zed/Next.js/Chromium 与 Rust/PyTorch/K8s/ClickHouse/CockroachDB：合并队列、增量分片、Flake 治理、Fork 安全与发布列车 |

---

## 本地预览与仓库自检

文档站以 `docs/` 为唯一真源构建：PR 由无密钥、Fork 安全的 [`.github/workflows/docs-check.yml`](.github/workflows/docs-check.yml) 自动校验构建、Mermaid 语法与目录零漂移；合入 `main` 后由 [`.github/workflows/docs-site.yml`](.github/workflows/docs-site.yml) 自动部署到 GitHub Pages：

```sh
cd website
npm ci
npm run docs:dev     # 本地预览（热更新 + 实时 Mermaid 渲染）
npm run docs:build   # 生产构建并校验零断链
```

---

<div align="center">
  <sub>由 <a href="https://github.com/cyber-fishing">cyber-fishing</a> 维护 · 只给思路与判据、不绑具体写法、定期删冗。</sub>
</div>
