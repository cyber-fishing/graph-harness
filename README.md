# graph-harness

> **用极少的边界守住代码表现力，用“程序图 + 反水测试随机行走 + 五维 UI 体检 + 自动化长效 CI”把复杂 Bug 自动撞出来。**

这是一套从多个真实中大型项目（[pica](https://github.com/cyber-fishing/pica) 30 万+行本地桌面文档工作台、[retty](https://github.com/cyber-fishing/retty) 跨平台终端与 SSH 守护进程、**mm** 金融数据湖与 React/Playwright 多端终端、**sakana** 原生桌面启动器）中实战提炼，并吸收 Antithesis / FoundationDB / TigerBeetle / QuickCheck / Hypothesis / Playwright 等业界一线实践而成的 **AI 时代软件设计、全栈测试与长效运维原则**。

本仓库**刻意不塞任何框架、语言库、示例代码仓或样板脚本**，只保留可直接遵守的原则文档、一份给 AI 编程助手的原生 Skill，以及一页纸项目规范模板——让 AI 按你项目的真实语言和现状现场落地，绝不绑死写法。

---

## 一句话讲清为什么需要这套原则

当软件同时存在并发、异步回调、持久化、多窗口或复杂 Web/桌面 UI 时，传统开发常卡在两个极端之间：

- **只靠手写场景单测**：写起来累、改需求测试碎一地，而且只能测到你**提前想到的**那几条路径——真正的线上竞态 Bug 全藏在你没想到的状态组合、网络乱序与布局边界里。
- **全盘形式化证明**：把全部业务逻辑写成数学规约太重，会扼杀编程语言的表现力，维护规约比维护代码还贵。

**到了强 AI 时代，成本结构变了**：AI 写实现、维护小图和补测试的成本极低，但放任自由发挥极易带来架构腐化、隐蔽竞态和“照着自己代码写永远通过的水测试”。因此更高效的路线变成：

1. **先把“不变的”和“会变的”切开**：把真正会变的高危状态关进极小的无 I/O 纯核笼子，**其余 ~70% 普通代码完全自由写，保留语言的全部表现力**。
2. **用几张正交小图表达程序骨架**：每个节点写清四要素契约（呈现态、默认全拒白名单、退出清理、数据真源权限矩阵），并用 `Tarjan SCC == 1` + 有界 BFS 归零杜绝死胡同。
3. **坚持反水测试覆盖铁律**：开放组合空间绝不硬编码撞运气，交给**覆盖引导随机游走 + `Always / Sometimes` 双断言**（撞红即用 `ddmin` 缩成严格 1-minimal 的 3–5 步复现）；封闭预期行为集合则绑定真源枚举做到 **100% 穷尽 + 集合外默认全拒**。
4. **双速 UI 架构 + 五维 Playwright 体检**：95% 前端交互留在零 DOM 纯核毫秒级乱撞，5% 真实渲染与网络乱序交给 Playwright / 无头 UI 跑 `R / H / G&S / A / F&B` 五维审计，敢对整个项目做大重构。
5. **双覆盖率 + 种 Bug 自证 + 长效运维**：图覆盖与代码覆盖率棘轮互查盲区、用 `planted_bug_*` 和变异抽检验证测试真能咬人、用 4 条人审红线防 AI 同源共谋，再用 macOS 交叉编译 CI、上游 Canary 自动 `git bisect` 和冷却期 Dependabot 让项目长期活着。

---

## 全貌一览

```mermaid
flowchart TD
    A["1. 人定最小边界与意图<br/>切分不变量与可变量 · 正交小图四要素 · 防共谋红线"] --> B["2. AI 自由写实现<br/>不干涉内部写法与语言表现力"]
    B --> C["3. 静态边界与拓扑门禁<br/>纯核零 I/O · Tarjan SCC == 1 · 有界 BFS 归零"]
    C -->|"越界: 报错直接带修复指引"| B
    C --> D["4. 反水测试双引擎<br/>开放空间: 随机行走 + 故障边 · 封闭集合: 100% 穷尽 + 默认全拒"]
    D --> E["5. 五类锚点与五维 UI 体检<br/>差分 · 不变量 · 往返/蜕变 · 黄金意图 · Playwright R/H/G&S/A/F&B"]
    E -->|"撞出 Bug"| F["ddmin 缩成 3-5 步 1-minimal 复现 + 唯一种子<br/>AI 定点修复并固化成永久回归哨兵"]
    F --> B
    E -->|"全绿"| G["6. 双覆盖率 + 自证 + 变异抽检<br/>Sometimes == 100% · 核心目录棘轮 · planted_bug 与变异体"]
    G -->|"0 覆盖分支: 补图边或删死代码"| A
    G -->|"变异体存活: 补强不变量"| E
    G -->|"全部达标"| H["7. 真实接缝验证与长效 CI<br/>macOS 交叉编译 · 上游 Canary+Bisect · Dependabot 冷却合入"]
```

---

## 核心原则文档导航（共 8 篇）

| 篇目 | 解决什么问题 | 什么时候看 |
|---|---|---|
| [01 · 先把“不变的”和“会变的”切开](docs/01-immutability-first.md) | 为什么几十万行代码一旦有竞态就扑朔迷离？怎么用 3 条最小边界把可变量关进笼子，又不绑死代码写法 | **必读第一篇**（零号总原则） |
| [02 · 怎么把程序画成图](docs/02-program-as-graph.md) | 节点四要素契约（呈现态 / 默认全拒 / 退出清理 / 真源权限矩阵）、双拓扑红线（`SCC == 1` + 有界 BFS 归零）、Web/GUI/CLI 怎么画、什么根本不用画图 | 给新模块或老模块建图前看 |
| [03 · 图上随机行走、反水测试铁律与自动最小缩减](docs/03-random-walk-and-invariants.md) | **反水测试覆盖铁律**（开放空间 `Always+Sometimes` 随机撞 vs 封闭预期集 100% 穷尽）+ 5 类正确性锚点 + 严格 1-minimal `ddmin` 缩减 | 设计核心测试体系时看 |
| [04 · 双覆盖率、自证与防共谋](docs/04-coverage-and-mutation.md) | 图覆盖与代码覆盖率棘轮（含拦截新增 0 覆盖文件）怎么互查盲区？`planted_bug_*` 种 Bug 自证与变异抽检怎么测出“水断言”？4 条防 AI 同源共谋人审红线 | 建立质量门禁与 AI 自愈闭环时看 |
| [05 · 分级落地：保住速度与表现力](docs/05-progressive-adoption.md) | 70% 普通代码、15% 核心算子、15% 高危核心 + 独立接缝/UI 审计层怎么分级启用？`pica` / `retty` / `mm` / `sakana` 实战对照与一天落地路径 | 准备把这套原则用到实际项目时看 |
| [06 · 用 Playwright 与五维 UI 审计闭环改造整个项目](docs/06-ui-audit-and-playwright-refactoring.md) | 95% 零 DOM 纯核 + 5% Playwright/无头 UI 双速架构、五维审计（`R / H / G&S / A / F&B`）、`S1–S5` 滚动弹窗铁律、改造整个项目的 6 步闭环 | 准备改造/重写 Web 或桌面 UI 时看 |
| [07 · 真实猎虫账本与业界顶尖测试经验](docs/07-real-bugs-and-industry-playbook.md) | `pica` / `mm` / `sakana` / `retty` / `pkuhub` 扫出的 6 大类 40+ 真实 Bug → 强制测试覆盖映射；Antithesis / FDB / TigerBeetle / Hypothesis / `@xstate/test` / Zed GPUI 一线经验对照 | 补齐测试盲区或调研业界实践时看 |
| [08 · 让项目“活着”：macOS 交叉编译、上游高速追踪与依赖机器人](docs/08-living-project-ci-and-deps.md) | `macos-14` 退役后的 `macos-15` / `macos-15-intel` 交叉编译序列与 6 大防坑、高频上游 5 阶段 Canary + 自动 `git bisect` + 自动同步、低噪音冷却期 Dependabot 设计 | 搭建长期演进项目的 CI 与依赖治理时看 |

---

## 直接可用的两份资产

| 路径 | 用途 |
|---|---|
| [skills/graph-harness/SKILL.md](skills/graph-harness/SKILL.md) | 可直接安装给 Antigravity / Claude Code / Codex 的原生 Skill，约束 AI 按“划边界 → 建小图 → 反水测试撞 Bug → 五维 UI 审计 → 长效 CI”工作 |
| [templates/AGENTS.md](templates/AGENTS.md) | 可直接复制到任何项目根目录的协作红线模板 |
