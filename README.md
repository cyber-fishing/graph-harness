# graph-harness

> **用极少的边界守住代码表现力，用“程序图 + 反水测试随机行走 + 全栈机械防线 + Agent 评测可观测 + 长效发布运维”让复杂软件既敢大改、又能长期活着。**

这是一套从多个真实中大型项目（[pica](https://github.com/cyber-fishing/pica) 30 万+行本地桌面文档工作台、[retty](https://github.com/cyber-fishing/retty) 跨平台终端与 SSH 守护进程、**mm** 金融数据湖与 React/Playwright 多端终端、**sakana** 原生桌面启动器与 **pkuhub** 全栈 Web 站点）中实战提炼，并融合 Antithesis / FoundationDB / TigerBeetle / QuickCheck / Hypothesis / Playwright / Anthropic Evals / OpenTelemetry GenAI / Sigstore SLSA 等一线工程标准而成的 **AI 时代全栈软件设计与工程质量原则**。

本仓库**刻意不塞任何框架、语言库、示例代码仓或样板脚本**，只保留可直接遵守的分块原则文档、一份给 AI 编程助手的原生 Skill，以及一页纸项目规范模板——让 AI 按你项目的真实语言和现状现场落地，绝不绑死写法。

---

## 一句话讲清为什么需要这套原则

当软件同时存在并发、异步回调、持久化、复杂 UI、大模型 Agent 调用与多平台发版时，传统开发常卡在两个极端之间：

- **只靠手写场景单测与人肉点检**：写起来累、改需求测试碎一地，而且只能测到你**提前想到的**那几条路径——真正的线上 Bug 全藏在状态组合、网络乱序、畸形字节、数据库升级、大载荷退化与模型工具越权里。
- **全盘形式化证明或一刀切重流程**：维护规约比维护代码还贵，扼杀语言表现力和迭代速度。

**到了强 AI 时代，成本结构变了**：AI 写业务实现、补图和写门禁的成本极低，但放任自由发挥极易带来架构腐化、隐蔽竞态、“永远成立的水测试”与“AI 味泛滥界面”。因此我们用 **4 大板块、13 篇模块化原则** 建立完整闭环：

1. **Part I · 架构底座与程序图化**：先切开不变量与可变量，把高危核心关进无 I/O 纯核，用 3–6 节点正交小图与四要素契约表达骨架，其余 ~70% 代码完全自由写。
2. **Part II · 核心测试引擎与反水测试闭环**：开放组合空间用覆盖引导随机行走 + `Always/Sometimes` 双断言 + 严格 1-minimal `ddmin` 缩减；封闭预期集 100% 穷尽 + 默认全拒；双覆盖率棘轮 + `planted_bug` 反证 + 4 条防 AI 同源共谋红线。
3. **Part III · 全栈质量防线**：95% 纯核 + 5% Playwright 五维 UI 审计与反“AI 味”UX 减法；`<50ms` 机械架构治理与契约防漂移；PR 快门 vs. Nightly 字节级 Fuzz；真实尺度性能内存与安全权限矩阵；跨版本升级、DB 迁移与真机诚实报告。
4. **Part IV · AI Agent 与“活着的项目”发版运维**：LLM Agent 确定性工具边界 + 分层 Evals（`pass@k` vs. `pass^k`）+ OTel GenAI 全链路可观测；macOS 交叉编译 CI、上游 Canary 自动 `git bisect`、冷却期 Dependabot，以及多平台打包签名公证、SLSA 溯源与防劫持更新链。

---

## 全貌一览

```mermaid
flowchart TD
    A["Part I · 边界与图化<br/>切分不变/可变 · 无I/O纯核 · 正交小图四要素 · SCC==1"] --> B["AI 自由写实现<br/>保留 ~70% 普通代码表达力"]
    B --> C["Part III · 50ms 静态治理与契约门禁<br/>纯度/单写者 · 文件预算棘轮 · 依赖/许可 · 双向i18n · 零漂移Schema"]
    C -->|"越界: 三段式自愈指引"| B
    C --> D["Part II · 反水测试双引擎<br/>开放空间: 随机行走+Always/Sometimes · 封闭集合: 100%穷尽+默认全拒"]
    D --> E["Part III · 全栈体验与深水区防线<br/>Playwright五维UI+UX减法 · Nightly字节Fuzz · 性能内存 · 安全AuthZ · 升级迁移"]
    E -->|"撞出 Bug"| F["ddmin 缩成 3-5 步 1-minimal 哨兵 / 沉淀 Crash 语料"]
    F --> B
    E -->|"全绿"| G["Part II · 双覆盖棘轮 + 自证 + 4条防共谋红线<br/>Sometimes==100% · planted_bug · 变异抽检"]
    G --> H["Part IV · Agent 评测可观测与长效发布<br/>Agent Evals(pass^k)+OTel · macOS交叉编译 · 上游Canary+Dependabot · 多平台签名公证+SLSA"]
```

---

## 分块原则文档导航（4 大板块 · 共 13 篇）

### Part I · 架构底座与程序图化

| 篇目 | 解决什么问题 | 什么时候看 |
| --- | --- | --- |
| [01 · 先把“不变的”和“会变的”切开](docs/01-immutability-first.md) | 为什么几十万行代码一旦有竞态就扑朔迷离？怎么用 3 条最小边界把可变量关进无 I/O 纯核，又不绑死代码写法 | **必读第一篇**（零号总原则） |
| [02 · 怎么把程序画成图](docs/02-program-as-graph.md) | 节点四要素契约（呈现态 / 默认全拒 / 退出清理 / 真源权限矩阵）、双拓扑红线（`SCC == 1` + 有界 BFS 归零）、Web/GUI/CLI 怎么画、什么根本不用画图 | 给新模块或老模块建图前看 |

### Part II · 核心测试引擎与反水测试闭环

| 篇目 | 解决什么问题 | 什么时候看 |
| --- | --- | --- |
| [03 · 图上随机行走、反水测试铁律与自动最小缩减](docs/03-random-walk-and-invariants.md) | **反水测试覆盖铁律**（开放空间 `Always+Sometimes` 随机撞 vs. 封闭预期集 100% 穷尽）+ 5 类正确性锚点 + 严格 1-minimal `ddmin` 缩减 | 设计核心测试体系时看 |
| [04 · 双覆盖率、种 Bug 自证与防共谋](docs/04-coverage-and-mutation.md) | 图覆盖与代码覆盖率棘轮（含拦截新增 0 覆盖文件）、`planted_bug_*` 审计器反证、变异抽检与 4 条防 AI 同源共谋人审红线 | 建立质量门禁与 AI 自愈闭环时看 |
| [05 · 分级落地：保住速度与表现力](docs/05-progressive-adoption.md) | 70% 普通代码、15% 核心算子、15% 高危核心 + 独立接缝/UI 审计层怎么分级启用？`pica` / `retty` / `mm` / `sakana` 实战取舍与一天引入路径 | 准备把这套原则用到实际项目时看 |

### Part III · 全栈质量防线（UI、治理、深水区与升级）

| 篇目 | 解决什么问题 | 什么时候看 |
| --- | --- | --- |
| [06 · 用 Playwright 与五维 UI 审计闭环改造整个项目](docs/06-ui-audit-and-playwright-refactoring.md) | 95% 零 DOM 纯核 + 5% Playwright/无头 UI 双速架构、五维体检（`R / H / G&S / A / F&B`）、`S1–S5` 滚动弹窗铁律、大改整个项目的 6 步闭环 | 准备改造/重写 Web 或桌面 UI 时看 |
| [07 · 真实猎虫账本与业界顶尖测试经验](docs/07-real-bugs-and-industry-playbook.md) | 实战扫出的 6 大类 40+ 真 Bug → 强制测试覆盖映射；Antithesis / FDB / TigerBeetle / QuickCheck / Hypothesis / `@xstate/test` / Zed GPUI 一线经验对照 | 补齐测试盲区或调研业界实践时看 |
| [09 · 机械架构治理、契约零漂移与测试自身反 Flaky 卫生](docs/09-governance-contracts-and-hygiene.md) | `<50ms` 编译前静态门禁（文件/测试行数棘轮、纯度、单写者、许可证、CLI 懒加载、双向 i18n、僵尸脚本）；公开标准合规集、契约零漂移、真实环回替身；反 Flaky 与 Actions 40 位 SHA 锁定 | 防止仓库随迭代腐化与测试偶发抖动时看 |
| [10 · 深水区质量防线：CI 分层、字节级 Fuzz、性能内存与安全权限矩阵](docs/10-deep-testing-perf-and-security.md) | PR 快门 vs. Nightly 深水战役、字节级覆盖引导 Fuzz（`cargo-fuzz`/libFuzzer）、尾延迟/内存归还/缓存上限/背压预算、AuthZ/IDOR 权限矩阵、金丝雀防泄密与反滥用自动处置 | 上线生产级服务或处理大文件/不可信输入时看 |
| [11 · 跨版本升级、数据库迁移、真机接缝与反“AI 味”UX 减法改造](docs/11-upgrades-migrations-seams-and-ux.md) | 数据库空库+生产副本双轨迁移与防 SQLite 级联删、旧 Daemon 活会话滚动升级、无头 vs. 真机接缝与四态诚实报告、反“AI 味”三数减法预算与 UX 任务流改造 | 准备发大版本、做 DB 迁移或整治 AI 味界面时看 |

### Part IV · AI Agent 评测可观测与“活着的项目”发版运维

| 篇目 | 解决什么问题 | 什么时候看 |
| --- | --- | --- |
| [08 · 让项目“活着”：macOS 交叉编译、上游高速追踪与依赖机器人](docs/08-living-project-ci-and-deps.md) | `macos-14` 退役后的 `macos-15` / `macos-15-intel` 交叉编译序列与 6 大防坑、高频上游 5 阶段 Canary + 自动 `git bisect` + 自动同步、低噪音冷却期 Dependabot | 搭建长期演进项目的持续集成与依赖治理时看 |
| [12 · LLM Agent 工具调用、评测测试（Evals）与全链路可观测性](docs/12-llm-agent-evals-and-observability.md) | 确定性工具门控（四级写权限/乐观锁/沙箱）与 VCR 回放/IPI 越狱对抗、三层评分器与 `pass@k` vs. `pass^k`、能力/回归评测分离、OpenTelemetry GenAI 追踪树与成本/死循环熔断 | 开发包含大模型工具调用与自主 Agent 的系统时看 |
| [13 · 多平台打包、代码签名、公证与防劫持发布流水线](docs/13-multiplatform-packaging-signing-and-release.md) | 单一版本真源、Draft 先传后验与 SLSA Attestation 溯源；macOS `notarytool`/Homebrew/零隔离脚本、Windows SignPath/Azure Trusted Signing/MSI、Linux DEB/回滚、防劫持应用内更新 8 条红线 | 准备多平台打包、代码签名、公证与正式发版时看 |

---

## 直接可用的两份资产

| 路径 | 用途 |
| --- | --- |
| [skills/graph-harness/SKILL.md](skills/graph-harness/SKILL.md) | 可直接安装给 Antigravity / Claude Code / Codex 的原生 Skill，覆盖全套 4 大板块工程与测试纪律 |
| [templates/AGENTS.md](templates/AGENTS.md) | 可直接复制到任何项目根目录的协作红线模板 |
