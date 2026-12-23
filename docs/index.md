---
layout: home

hero:
  name: graph-harness
  text: 划清极小边界，让复杂 Bug 自己撞出来
  tagline: AI 时代语言无关的全栈架构边界、反水测试体系、Playwright 五维 UI 审计、LLM Agent 评测可观测与多平台发布原则——纯原则、零框架绑架，由 AI 按项目语言现场落地。
  image:
    src: /graph-harness.svg
    alt: graph-harness
  actions:
    - theme: brand
      text: 看懂核心逻辑（3 分钟上手）
      link: /getting-started
    - theme: alt
      text: 从第 01 篇开始通读
      link: /01-immutability-first
    - theme: alt
      text: GitHub 仓库
      link: https://github.com/cyber-fishing/graph-harness

features:
  - title: 先切界，保住 70% 代码表达力
    details: 最大化不变量，只把真正会出竞态的 ~15% 高危状态关进无 I/O 纯核，用 3–6 节点正交小图表达骨架，其余普通代码彻底放飞。
  - title: 反水测试：开放随机撞，封闭全穷尽
    details: 禁止写“肯定成立”的自证单测。开放组合空间用 Always+Sometimes 随机游走 + 严格 1-minimal ddmin 缩减；封闭预期行为绑定枚举 100% 穷尽 + 默认全拒。
  - title: 95% 纯核 + 5% Playwright 全栈防线
    details: 前端交互留纯核毫秒乱撞，Playwright 专注五维 UI 体检（R/H/G&S/A/F&B）与反“AI 味”UX 减法；叠 50ms 静态治理、Nightly 字节 Fuzz、性能内存与 DB/Daemon 升级迁移。
  - title: 管住 AI Agent，让项目长期活着
    details: 大模型工具边界关进纯核，评测盯 pass^k 与最终世界状态，链路走 OpenTelemetry GenAI；配套 macOS 交叉编译、上游 Canary 自动 bisect、冷却期 Dependabot 与 SLSA 签名发布。
---

<div class="gh-quick-strip">
  <div class="gh-quick-label">3 分钟接入任何新项目或待改造的老项目（零框架依赖，适用于 Rust / TypeScript / Python / Go 等任意语言）</div>
  <pre><code>1. 复制 templates/AGENTS.md 到项目根目录    2. 安装 skills/graph-harness/SKILL.md 给你的 AI 编程助手
3. 挑 1 个痛感最强的模块：先划无 I/O 纯核 → 画 3–6 节点小图 → 跑随机行走与五维 UI 体检</code></pre>
</div>

<div class="vp-doc" style="max-width: 1152px; margin: 0 auto; padding: 0 24px 64px;">

## 整套方法论的底层逻辑：四步咬合

传统工程常困在两个极端里：**只写手写场景单测**，改需求全碎且永远撞不出并发/乱序竞态；**全盘形式化证明**，维护成本高过业务本身。而到了强 AI 时代，写实现和写测试的成本大降，却冒出了三个新病：**状态写散（架构腐化）**、**照着自己刚写的代码写水测试（同源共谋）**、以及**满屏卡片闪烁但窄屏溢出/乱序串台的界面**。

`graph-harness` 不堆砌重型框架，而是用 **4 大板块、14 篇模块化原则** 把一整条研发到上线的质量链条扣死：

```mermaid
flowchart LR
    P1["Part I · 架构底座与图化<br/>01 切分不变/可变<br/>02 3-6节点正交小图与四要素"] --> P2["Part II · 反水测试引擎<br/>03 开放随机撞 vs 封闭全穷尽<br/>04 双覆盖棘轮 / 自证 / 防共谋<br/>05 分级落地保速度"]
    P2 --> P3["Part III · 全栈质量防线<br/>06 Playwright 五维UI改造<br/>09 50ms静态治理与反Flaky<br/>10 Nightly Fuzz / 性能 / 安全<br/>11 升级迁移 / 真机 / UX减法"]
    P3 --> P4["Part IV · Agent 与长效运维<br/>12 Agent工具门控 / Evals / OTel<br/>08 macOS交叉编译 / Canary / Dependabot<br/>13 多平台签名公证 · 14 超大型PR/CI/DevOps"]
    P4 -. "线上 Trace / Crash / 真 Bug<br/>持续沉淀为永久哨兵与回归 Eval" .-> P2
```

## 它不是纸上谈兵：从五个真实项目里长出来的

每一条红线背后都有真实踩过的坑和被它扫出来的生产级 Bug（完整 6 类 40+ 真虫账本见 [第 07 篇](/07-real-bugs-and-industry-playbook)）：

| 孵化项目 | 项目形态 | 重点验证了这套体系的哪一块？ |
| --- | --- | --- |
| **[pica](https://github.com/cyber-fishing/pica)** | 30 万+行 Rust 原生 GPU 文档工作台 | 五层强连通状态图（`G1–G6` + `S1–S8`）、五支柱自动化 UI 审计与 12 条 `planted_bug` 反证、`<50ms` 静态治理、真实尺度内存基线、`macos-15-intel` 交叉发版与上游 Canary |
| **[retty](https://github.com/cyber-fishing/retty)** | 跨平台原生终端与 SSH 守护进程 | 零 I/O 核心 12,000 步图游走、`ddmin` 1-minimal 缩减、整包 vs. 碎片差分与 `cargo-fuzz` Nightly、旧 Daemon 带活会话滚动升级、真机四态诚实报告与 40 位 SHA 固定 CI |
| **mm** | Python 金融数据湖 + React/Playwright 多端终端 | 8 个零 I/O 纯核 AST 守卫、双引擎 `Backtrader` 对账、17 条永久回归哨兵、95% 零 DOM 纯核 `U1–U4` + 5% Playwright 全项目改造闭环与 `page.route` 乱序竞态 |
| **sakana** | macOS 原生 GPU 启动器 | 正交小图 + 全栈无头猴子、Sparkle EdDSA 签名与 `appcast.xml` 最后上传防 404、上游自动 Canary 与二分定位 |
| **pkuhub** | 全栈 Web 知识平台 | 数据库空库 + 生产副本双轨迁移与防 SQLite 级联删、AuthZ/IDOR 安全监控与 NAT 防误杀、反“AI 味”三数减法 UX 重设计 |

## 按你的当下痛点直接跳读

| 你现在最头疼什么？ | 直接看这几篇 |
| --- | --- |
| 想先在 5 分钟内理清整套因果逻辑并给 AI 装上 Skill | [逻辑总览与 3 分钟落地指南](/getting-started) |
| 新起项目或老核心竞态频发，不知道怎么拆纯核、怎么画状态图 | [01 · 切分不变/可变](/01-immutability-first) → [02 · 程序画图](/02-program-as-graph) → [05 · 分级落地](/05-progressive-adoption) |
| AI 写了一堆“永远通过的水测试”，想建立真能抓 Bug 的测试体系 | [03 · 随机行走与反水测试铁律](/03-random-walk-and-invariants) → [04 · 双覆盖率、自证与防共谋](/04-coverage-and-mutation) → [07 · 真实猎虫账本与业界经验](/07-real-bugs-and-industry-playbook) |
| 要用 Playwright 大改/重构整个 Web 或桌面项目的界面与体验 | [06 · Playwright 五维 UI 审计与改造闭环](/06-ui-audit-and-playwright-refactoring) → [11 · 反“AI 味”UX 减法改造](/11-upgrades-migrations-seams-and-ux) |
| 仓库越改越乱、测试老抖动，或要补齐 Fuzz / 性能 / 安全 / DB 迁移 | [09 · 机械架构治理与反 Flaky](/09-governance-contracts-and-hygiene) → [10 · Nightly Fuzz、性能内存与安全](/10-deep-testing-perf-and-security) → [11 · 升级、迁移与真机接缝](/11-upgrades-migrations-seams-and-ux) |
| 正在做带工具调用的大模型 Agent，需要评测（Evals）与可观测性 | [12 · LLM Agent 工具调用、Evals 与 OTel 可观测性](/12-llm-agent-evals-and-observability) |
| 准备做跨平台发版、绕开 macOS 排队拥堵、追踪高速上游与配 Dependabot | [08 · macOS 交叉编译、上游追踪与 Dependabot](/08-living-project-ci-and-deps) → [13 · 多平台打包、签名公证与防劫持更新](/13-multiplatform-packaging-signing-and-release) |
| 多人/开源超大型仓库 PR 队列拥堵、Flake 频发、想参考巨头 DevOps 架构 | [14 · 超大规模仓库的 PR 治理、CI 架构与 DevOps 实战](/14-hyperscale-repo-ci-and-devops) |

</div>
