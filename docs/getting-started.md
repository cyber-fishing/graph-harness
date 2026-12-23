# 逻辑总览与 3 分钟落地指南

如果你第一次接触 `graph-harness`，不要一上来就从头啃完 14 篇。这一页先用最直白的因果链条，把**整套体系为什么长成今天这样、四块拼图怎么互相咬合、以及怎么在 3 分钟内接到你的真实项目里**一次性讲透。

---

## 一、整套体系的因果逻辑（为什么缺一不可？）

很多工程规范让人头大，是因为它堆了一百条互不相干的“最佳实践”。`graph-harness` 只有一条主线——**围绕“低成本发现真正致命的 Bug，同时绝不束缚日常编码”逐层推导出来**：

```mermaid
flowchart TD
    Q1["痛点 1: 竞态与状态串台太隐蔽<br/>人脑写单测根本想不到所有组合"] --> A1["Part I: 切界 + 画小图<br/>把 15% 高危状态关进无 I/O 纯核<br/>用 3-6 节点正交小图 + 四要素 + SCC==1 锁死骨架"]
    A1 --> Q2["痛点 2: 有了图怎么测?<br/>AI 很容易写永远成立的水测试, 或偷偷改松断言"]
    Q2 --> A2["Part II: 反水测试闭环<br/>开放空间: Always+Sometimes 随机游走 + ddmin 缩减<br/>封闭集合: 绑定枚举 100% 穷尽 + 默认全拒<br/>双覆盖棘轮 + planted_bug 反证 + 4 条防共谋红线"]
    A2 --> Q3["痛点 3: 纯核全绿, 真实用户还是翻车<br/>页面溢出、网络乱序、畸形输入、性能崩盘、升级丢库"]
    Q3 --> A3["Part III: 全栈质量防线<br/>Playwright 五维UI + 反AI味UX减法 · 50ms静态治理<br/>Nightly 字节Fuzz · 性能内存 · 安全AuthZ · 升级迁移与真机诚实报告"]
    A3 --> Q4["痛点 4: 接入了 LLM Agent, 还要长期发版运维<br/>模型非确定、macOS排队卡死、上游天天变、依赖 PR 刷屏"]
    Q4 --> A4["Part IV: Agent 与活着的项目<br/>Agent 工具纯核边界 + pass^k Evals + OTel 追踪<br/>macOS 交叉编译 · Canary+Bisect · Dependabot · 签名公证 · 超大型 MergeQueue/DevOps"]
```

把这四步再压缩成 **五句人话口诀**，就能覆盖全套 14 篇的精髓：

1. **只关 15%，放飞 70%**：不要给所有代码画状态图。把真正会出并发、异步、写盘和状态串台的那 ~15% 抽成无 I/O 纯核，其余 ~70% 普通代码随便写，保住开发速度。
2. **能随机撞的不硬编码，要硬编码的必须 100% 穷尽**：开放组合空间交给覆盖引导随机游走 + `Always / Sometimes` 双断言（撞红即缩成 3–5 步永久哨兵）；有限预期行为集合（路由、弹窗冲突、角色权限）绑定代码枚举 100% 测满，集合外默认全拒。
3. **测试本身也要验真、防 AI 偷懒**：审计规则必配 `planted_bug` 反证证明它真会报警；修改图拓扑、`observe()` 投影、覆盖率棘轮基线、核心不变量这四类改动必须人工审批。
4. **纯核抓逻辑，接缝抓真渲染与真系统**：前端用“95% 零 DOM 纯核 + 5% Playwright 五维体检 & UX 减法”；解析器补 Nightly 字节级 Fuzz；上线前过真实尺度性能内存、AuthZ/金丝雀脱敏安全、DB 生产副本迁移与真机四态诚实报告。
5. **非确定模型靠确定护栏，长期项目靠自动化流水线**：大模型工具调用必须过乐观锁、沙箱、四级写权限与步数/费用熔断，上线看 `pass^k` 与 OTel 追踪；发版靠 `macos-15-intel` 交叉编译、上游 Canary 自动二分、冷却期 Dependabot 与 SLSA 签名溯源。

---

## 二、为什么本仓库刻意“纯原则、不塞代码”？

你在本仓库里看不到某个特定语言的测试框架、npm 包或几千行脚手架代码。这是刻意设计：

- **零语言绑架**：不管你的项目是 Rust、TypeScript、Python、Go 还是多语言混合，原则、判据与验收红线完全通用；
- **零维护债**：样板脚本过半年就会落后于工具链，而现代 AI 编程助手在读懂精确的判据、四要素契约与三段式报错规范后，**30 秒就能按你项目的真实技术栈现场生成最贴合的实现**。

本仓库只维护三类高密度真源：
- **14 篇分块原则文档**（本站点全部页面均直接由仓库 `docs/` 构建，零重复拷贝）；
- **[AI 原生 Skill（`skills/graph-harness/SKILL.md`）](https://github.com/cyber-fishing/graph-harness/blob/main/skills/graph-harness/SKILL.md)**：给 Antigravity / Claude Code / Codex 直接装载的行动规范；
- **[项目协作红线模板（`templates/AGENTS.md`）](https://github.com/cyber-fishing/graph-harness/blob/main/templates/AGENTS.md)**：拷进任意项目根目录即可生效的一页纸地图。

---

## 三、3 分钟接入你的项目

### 第 1 步：把协作红线放进目标项目
将仓库里的 [`templates/AGENTS.md`](https://github.com/cyber-fishing/graph-harness/blob/main/templates/AGENTS.md) 复制为目标项目的 `AGENTS.md`（或 `CLAUDE.md`），并把文末的验证命令替换成你项目实际的构建、测试与检查命令。

### 第 2 步：给你的 AI 编程助手装上 Skill
将 [`skills/graph-harness/SKILL.md`](https://github.com/cyber-fishing/graph-harness/blob/main/skills/graph-harness/SKILL.md) 安装到你使用的 AI 工具技能目录（如 Antigravity / Claude Code / Codex 的 `skills/graph-harness/SKILL.md`）。

### 第 3 步：按你的项目场景，给 AI 下第一条指令

不要让 AI 一口气推倒重写全仓库。选一个你当下最痛的场景切入：

::: tip 场景 A：改造或重构一个带前端 UI 的老项目
> “先按 `graph-harness` 第 06 篇和第 11 篇为当前项目立基线：对核心路由跑一次多视口（1440/1024/390）零报错与零溢出巡检并留改造前截图；再把导航、浮层和异步加载状态抽进零 DOM 纯核，画 3–6 节点正交小图跑满 `Always+Sometimes` 随机游走；然后接入 Playwright 五维 UI 体检，逐页推进改造并做 UX 减法。”
:::

::: tip 场景 B：给高危后端/守护进程/CLI 补齐硬核测试
> “按 `graph-harness` 第 01–04 篇梳理本仓库的高危状态模块：先切分无 I/O 纯核与单写者写盘清单，加上编译前静态纯度守卫；给最容易出竞态的 1 个模块画 3–6 节点正交小图（`SCC==1` + 故障边）并写覆盖引导随机游走 + `ddmin` 自动缩减，再为高危目录锁上覆盖率单调棘轮。”
:::

::: tip 场景 C：给 LLM Agent 或跨平台项目配齐评测与长效 CI
> “按 `graph-harness` 第 08、12、13 篇审计当前项目：为 Agent 工具调用补齐乐观锁/权限边界、VCR 确定性回放、间接提示词注入对抗、`pass^k` 回归 Eval 与 OpenTelemetry GenAI 追踪；同时配置 `macos-15-intel` 交叉编译 CI、冷却期 Dependabot 与 Draft 先传后验发版流水线。”
:::

---

## 四、接下来怎么读最顺手？

- **系统通读**：直接从 [01 · 先把“不变的”和“会变的”切开](01-immutability-first.md) 开始，沿着页面底部的「下一页」按 4 大板块顺序读完。
- **按需查手册**：直接点击左侧边栏或顶部搜索框（支持中文关键词全文检索）直达目标章节。
