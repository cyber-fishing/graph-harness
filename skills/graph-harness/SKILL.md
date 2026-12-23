---
name: graph-harness
description: >-
  Guides full-stack software architecture, anti-tautology testing, Playwright
  5-pillar UI & anti-AI-slop UX refactoring, mechanical anti-rot governance,
  nightly fuzz/perf/security/migration testing, LLM agent tool-calling evals
  and OpenTelemetry observability, and multi-platform packaging/signing/living
  CI using the graph-harness methodology.
---

# graph-harness 全栈工程设计、大规模测试与发布运维技能

目标：**用极少的边界守住代码表现力，用“程序图 + 反水测试随机行走 + 全栈机械防线 + Agent 评测可观测 + 长效发版运维”把复杂竞态、界面事故、性能退化与上线风险自动拦在交付之前。**

全程使用大白话沟通，首次出现专业术语先讲它解决什么问题，再在括号内给英文标准名。

---

## Part I：架构底座与程序图化

### 1. 零号原则（先切开“不变的”和“会变的”）
- **最大化不变量（Immutable）**：能做只读快照、不可变 ID、派生计算值的，绝不存第二份可变副本；一切跨异步/定时/网络/线程回调必带不可变**版本栅栏（Version Fence）**，过期静默丢弃。
- **单写者无 I/O 纯核（Single-Writer Pure Core）**：高危逻辑与前端交互状态机抽成零文件、零网络、零 DOM、零系统挂钟的纯核（时间由外部传入 `clock_ms`）；共享持久文件只允许唯一写者经“写唯一临时文件 → `fsync` → 原子改名”更新，遇到损坏数据绝不静默覆写原字节。

### 2. 三级风险分级 + 独立接缝与 UI 审计层（绝不过度设计）
- **普通层（~70%）**：静态样式/动画/薄胶水 → 守住不把 I/O 塞进纯核，**不画状态图、不跑变异测试**。
- **算子层（~15%）**：解析器/算法/数据结构/无状态 CLI → **20 行笨参考实现（或独立双引擎）差分 + 随机输入 + 字节级 Fuzz + 测试期缩容（辅以真实尺度底线）**，**不硬画状态图**。
- **高危核心层（~15%）**：并发/异步/持久化/协议/Daemon/前端状态纯核 → 全套启满：3–6 节点正交小图 + 节点四要素契约（呈现态、默认全拒白名单、`on_exit` 退出清理、`S1..Sn` 真源权限矩阵）+ 双拓扑红线（`Tarjan SCC == 1` + 有界 BFS 归零 + Mermaid 零漂移）+ 只读 `observe()` + 故障边。
- **独立接缝与 UI 审计层（薄外壳）**：真实浏览器/GUI、OS API、IME、文件锁、DB/网络接缝 → 不在慢速 E2E 里重复跑几万步纯核组合，专测真实渲染、外部契约与硬件/OS 接缝。

---

## Part II：反水测试引擎、自证与防共谋

### 3. 反水测试覆盖铁律（严禁写“肯定会成立”的水测试）
- **开放组合空间**（状态切换、并发时序、网络乱序、大参数输入）→ **禁止写死硬编码路径**；用确定性 `Seed` + 虚拟时钟（测到点触发与未到点不误触发）+ 覆盖引导随机游走（90% 低频合法/故障边 + 10% 非法边；深前置用状态指纹防打转）+ **`Always`（步步不变量：投影一致、单飞锁、版本栅栏、失败保草稿、兄弟零串扰、非法边零副作用）+ `Sometimes`（100% 合法/故障/非法边及关键竞态命中 `> 0`）** 双断言。
- **封闭预期行为集合**（某页全部路由/导航、浮层排他矩阵、焦点归还起点、角色权限矩阵、人为拍板产品红线）→ 写确定性测试，但必须**绑定代码枚举/注册表做到 100% 穷尽不漏项 + 集合外默认全拒非法探测**。
- **5 类低成本 Oracle**：笨参考/双引擎差分、代数往返与变形关系（`Undo(Op(S0)) == S0`、整包 vs. 碎片）、影子模型与全局不变量、封闭穷尽+黄金意图用例、几何与资源底线。
- **失败即缩减 + 永久哨兵**：撞红用严格 **1-minimal `ddmin`** 缩成 3–5 步极简复现并打印 `SEED`，修完立刻固化为永久回归。

### 4. 双覆盖率棘轮 + 种 Bug 自证 + 防共谋 4 条红线
- 图边（含非法边）走遍后核心源码仍有 0 命中分支，必须**补图边**或**删死代码**；核心目录维护单调覆盖率棘轮，**拦截受保护目录下新建的 0 覆盖文件**。
- 每条核心审计规则配 **`planted_bug_*` 反证测试**证明它真会报警；高危核定期跑变异抽检；自定义门禁失败必须输出**三段式指引**（位置/种子 + 事实对比 + 修复建议）。

---

## Part III：全栈质量防线（UI、治理、深水区、升级与安全）

### 5. Playwright / 无头 UI 五维体检与反“AI 味”6 步改造闭环
- 采用**双速架构（95% 零 DOM 纯核 + 5% Playwright/无头 UI）**，只挂只读 `window.__APP_OBSERVE__()` 与稳定 `data-ui-*` 锚点（禁绑脆 CSS 类）。
- **五维 UI 体检**：`R`（零 console/page/5xx 错）、`H`（观察面与 DOM 一致、单弹窗、零幽灵透明遮罩、连续 `Escape` 回源、焦点精确归还）、`G&S`（多视口零横向溢出、弹窗落框、同级零重叠、**`S1–S5` 滚动铁律含 `S2` 禁纵向滚动列主轴居中**）、`A`（可访问名 + `elementFromPoint` 中心无遮挡 `R7` + 双主题 WCAG AA 对比度）、`F&B`（`page.route` 慢 A 快 B 乱序版本栅栏 + 500 保留草稿 + 悬停 0px 跳动与 DOM 同实例）。
- **反“AI 味”UX 减法**：先盘点角色任务流（在途可见性、错误去向、小数据量降级、主次动作层级不倒挂），再按页做减法压低**边框数 / 非中性色数 / 装饰图标数**，并静态封杀禁用视觉反模式，一次一页留改前后多视口截图。

### 6. `<50ms` 机械架构治理、契约零漂移与测试反 Flaky 卫生
- 编译前静态门禁守死：纯核零 I/O、单写者所有权表、生产文件/内联测试行数棘轮、禁模块级 `allow(dead_code)`、依赖图与许可证红线、CLI 顶层零重依赖、脚本 target 有效性、双向 i18n 键棘轮、禁丢弃 `spawn` 与残缺 `on_drag`。
- 标准协议必接**公开合规语料**；外部 Schema/插件/CLI `--json` 必守**双向零漂移**；外部服务接缝优先起**真实隔离环回替身**替代脆弱 Mock。
- **反 Flaky 与 CI 安全**：禁裸 `sleep` 改条件轮询/虚拟时钟；独立 `HOME`/随机端口/私有命名剪贴板/异常必回收子进程；CI Actions 固定 **40 位 Commit SHA** + `persist-credentials: false` + 最小 `permissions`。

### 7. CI 分层、字节级 Fuzz、真实尺度性能内存、安全与升级迁移
- **CI 节奏分层**：PR 跑快门（治理 + 快种子 + 棘轮），Nightly 跑深水战役（多平台多 Seed 长程游走 + `cargo-fuzz`/libFuzzer **字节级覆盖引导 Fuzz** + 定时变异抽检 + Crash 语料回流回归集）。
- **真实尺度性能与内存**：测尾延迟（p50/p95/p99/最长帧）与空闲 0 重绘；同机同口径测大语料连续开关归还（防泄漏 + 全进程缓存总上限）；极端大载荷设安全阀与高负载帧字节预算公平轮转。
- **安全与反滥用**：角色 × 动作 AuthZ/IDOR 默认全拒矩阵；路径沙箱（防 `../`/软链/FIFO）与禁 Shell 拼接；**金丝雀密钥脱敏测试**确保日志/报告零泄漏；Web 高频限流自动人机验证处置、NAT 防误杀与告警去重。
- **升级、迁移与真机诚实报告**：DB 迁移必跑**空库新建 + 脱敏生产副本原地升级**双轨（加 `db check` 零差异，警惕 SQLite 隐式重建触发级联删）；守护进程测**旧版本带活会话滚动升级**；明确区分无头能证明与必须真机/人工验（Retina/IME/Finder/TCC），报告严格四态分离（`passed/failed/skipped/manual_not_run`），严禁以跳过或 Linux 冒充原生通过。

---

## Part IV：LLM Agent 评测可观测与“活着的项目”发版运维

### 8. LLM Agent 工具调用、分层 Evals 与 OpenTelemetry 可观测性
- **确定性边界关进纯核**：工具 Schema + 结构化错误码、乐观锁 `expected_revision`、四级写权限（`read-only`/`review-required`/`inline-review`/`auto-apply`）与 `--dry-run` 零副作用；CI 用 **确定性录制回放（VCR）+ 模拟工具故障边 + 间接提示词注入（IPI）安全对抗** 零成本高频验证。
- **分层评测与双指标**：优先用**代码评分器查最终世界状态（Outcome）**，其次用经人工校准的 LLM-as-a-Judge 细项 Rubric，并定期**亲自读 `Transcript`**；区分 **`pass@k`（能力潜力）** 与 **`pass^k`（生产一致性）**，分离**能力评测集**与锁死近 100% 的**回归评测集**。
- **全链路可观测与熔断**：按 **OpenTelemetry GenAI 语义规范**输出 `invoke_agent → chat → execute_tool` Span 树；硬编码最大步数、Token/费用预算、连续相同报错死循环熔断与单次工具超时/截断；生产默认不采明文内容（脱敏后按需采样），把线上失败 Trace 持续沉淀进回归 Eval 集。

### 9. 活着的项目：跨平台 CI、上游追踪、Dependabot 与签名发布流水线
- **macOS 交叉编译 CI**：禁用已退役的 `macos-14` 与浮动 `macos-latest`；采用 `macos-15-intel` 交叉编译 `aarch64-apple-darwin`（或 `macos-15` 短超时降级 `macos-15-intel`），守住 `MACOSX_DEPLOYMENT_TARGET`、独立缓存 key、`lipo -archs`、inside-out `codesign` 与 `uname -m` 守卫。
- **依赖双轨分工**：高频核心上游用 5 阶段 Canary（`ls-remote` → 共享锁文件 → 三端验证 → 自动同步 / 先验旧基线再无盘 `git bisect` + 去重 Issue）；常规生态与 Actions 交给 Dependabot（5 天 `cooldown` + 生态 `minor/patch` 分组 + `ignore` Canary 包 + 全门禁绿灯受控自动合入）。
- **多平台打包签名与防劫持发布**：单一版本真源 + Draft 先上传再回验字节数与 SHA-256 + `appcast`/包管理器最后发布 + **GitHub Artifact Attestations（SLSA）**；macOS 走 `notarytool`+`stapler`（无证书时诚实用 Homebrew Cask + 零隔离校验脚本）、Windows 走 SignPath / Azure Trusted Signing / RFC 3161 签名与 MSI 升降级卸载实测、Linux 走 DEB/无 root 回滚安装；应用内更新守住 8 条防劫持红线与凭据零入库。
- **多人/超大规模仓库的 PR 与 DevOps 治理**：开启合并队列（Merge Queue，工作流显式监听 `merge_group`）与批量 Rollup 防止语义合并冲突；按团队规模引入增量选测（Target Determination）、`cargo-nextest`/Playwright `fullyParallel` 耗时均衡分片（每 Worker 隔离 DB）与 `sccache`/Turborepo 远程缓存；CI 严格切分 `blocking` 与 `informing` 看板，对高抖动 Flake 自动隔离检疫、对主干红灯执行先回滚后修（Revert-First）；严守 Fork PR 安全红线（不可信代码只跑无密钥 `pull_request`，禁在 `pull_request_target` 检出执行 Fork 代码，首次外部贡献者须审批，跨特权评论走两段式工作流）；采用固定节拍时间驱动发布列车（Canary/Preview 浸泡 → 冻结 → Stable）。

---

## 交付前硬检查（含防同源共谋红线）

- 声称任务完成前，必须真实运行测试、静态检查与相关门禁并如实报告结果（如实标注 `passed/failed/skipped/manual_not_run`），绝不编造绿灯。
- **防同源共谋 4 条人审红线**：实现代码可自由重构，但**修改程序图拓扑或真源权限矩阵、放宽 `observe()` 投影、下调任何覆盖率/文件/反模式棘轮基线、删除或弱化不变量/`planted_bug`/回归 Eval** 这四类改动必须明确告知人类并获批准，禁止静默修改凑绿灯。
