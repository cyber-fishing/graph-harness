# 07 · 真实猎虫账本与业界顶尖测试经验

> 一套测试方法论值不值得花精力上，**不看口号多响，只看它到底抓出了哪些传统测试抓不到的真实 Bug，以及它站在哪些行业巨人的肩膀上**。
> 这一篇分成两部分：
> 1. **内部真实战绩**：汇总我们在 `pica`、`mm`、`sakana`、`retty` 和 `pkuhub` 中靠 `graph-harness` 与 Playwright/无头 UI 审计真实扫出的 **6 大类 40+ 个高隐蔽 Bug**，以及它们反向推导出的强制覆盖清单；
> 2. **外部顶尖经验**：横向拆解分布式系统、属性测试、前端模型驱动测试与现代 GUI 领域最具代表性的技术博客与开源仓库，讲清我们吸收了什么、又裁剪掉了什么。

---

## 一、我们真实扫出了什么 Bug？这意味着测试体系必须覆盖什么？

```mermaid
flowchart LR
    B1["1. 异步/IME乱序写穿"] --> C1["单调版本栅栏 + page.route慢包乱序边"]
    B2["2. 跨模态越权/死胡同"] --> C2["默认全拒白名单 + 10%非法边 + on_exit + SCC=1"]
    B3["3. 滚动裁切/溢出/偷点击/抖动"] --> C3["多视口零溢出 + S1-S5 + elementFromPoint + 0px抖动"]
    B4["4. 对比度失格/重复Key/焦点丢失"] --> C4["严格唯一Key + 双主题WCAG AA + 多起点焦点归还"]
    B5["5. 时间窗边界/空包覆盘/dry_run泄漏"] --> C5["虚拟时钟多窗边界 + 坏/空盘Blocked + 双引擎差分"]
    B6["6. 多端同步冲突/安全与OS接缝"] --> C6["缩容多节点收敛 + 对抗性Fuzz(FIFO/软链/非UTF-8)"]
```

下面这张账本里的每一个案例，都是我们在真实代码库里被随机行走、五维 UI 审计或对抗 Fuzzer 直接撞出来的生产级缺陷（全部已固化为永久回归哨兵）：

| Bug 大类 | 真实扫出的代表性 Bug（项目与现场） | 为什么传统手写单测几乎 100% 漏掉？ | 反向推导出的强制覆盖要求 |
|---|---|---|---|
| **1. 异步/定时/IME 乱序与过期回执写穿** | • `pica` (`#573` Bug #1)：取消中文输入法后，平台滞后发来的僵尸 `Ime::Commit` 穿透写进文档 `S1`。<br>• `retty`：远端上传耗时 1.5s 期间用户切标签并打字，上传回调把旧路径粘贴进新标签并顺手发了回车。<br>• `mm`：快速连续切换 ETF 标的时，前一只标的慢响应晚到，直接把新标的的 K 线图表盖回旧数据。<br>• `sakana` (`#32`)：异步刷新回调把用户正在编辑的设置表单冲刷回旧值。 | 手写测试里的 mock 回调永远“按发出顺序瞬间返回”，根本不会制造“先发后到”和“中途被用户打断”的交叉时序。 | 1. 一切异步/定时/IME 边界必须配不可变版本栅栏（`gen` / `TargetGuard` / `ImeCancelledDrain`）；<br>2. 图上必须把 `STALE_RESPONSE` / `ManualType` 注册为正式故障边；<br>3. Web 端必须用 Playwright `page.route` 实测慢包 A 晚于快包 B 到达时零覆写。 |
| **2. 跨模态越权穿透、手势粘连与状态死锁** | • `pica` (`#573` Bug #2/#3/#6/#7/#8)：打开阻塞模态弹窗或切到只读页后，IME 仍能改写底层文档；拖选正文自动滚屏时切页/开弹窗未清拖拽状态，回来后持续粘连滚屏。<br>• `pica` (`67a2b1dc`)：随机漫步走到第 **761 / 2000 步** 时，抓出进入表格单元格编辑（`G3::TableCellEditing`）后按 `Escape` 卡死出不去的陷阱。 | 人工只会测“打开弹窗→点确定”，不会在“边缘拖选滚屏 + 中文输入预编辑”正进行到一半时突然触发另一个全局弹窗。 | 1. 节点必须执行**默认全拒白名单**，随机行走固定掺入 **10% 非法边试探**（断言原地不动且零外部副作用）；<br>2. 强制校验 `on_exit` 退出清理；<br>3. 静态 `SCC == 1` + 运行期周期性连续 `Escape` 剥离回源（`H5`）。 |
| **3. 滚动裁切渗漏、窄屏溢出、透明遮挡偷点击与悬停抖动** | • `pica` (`v1.0.9`)：浮窗公式纵向滚动列误用 `.center()`，长公式溢出后顶部被推到 `scroll_y = 0` 之上**永久滚不到顶**，且未裁剪导致公式向下渗漏压住源码区；插件审批卡冲破弹窗底栏；窄窗下顶栏 `open-command-palette` **压住并抢走** `tab-overflow-btn` 的点击；Syntax Studio 侧栏溢出 `64.6pt`。<br>• `mm` (`89d4321` / `9afce97`)：Playwright 首次在 `390×844` 移动端抓出顶部金丝雀指标条因 `shrink-0` 撑出 `440 > 390` 横向溢出；鼠标悬停 K 线顶部导致画布垂直跳动闪烁与技术读数重叠。<br>• `retty` / `sakana`：窄视口下侧栏、主题卡片与搜索栏文本溢出。 | 开发者永远在自己的宽屏显示器上测，肉眼极难发现差几像素的遮挡、透明层抢点击和长内容才触发的居中滚不到顶。 | 1. 全项目 UI 必跑多视口（桌面 + 窄屏 + `390×844` 移动）零横向溢出与同栏零重叠；<br>2. 必上通用 `S1–S5` 滚动/弹窗扫描器（直接拦截纵向滚动主轴居中）；<br>3. 用 `elementFromPoint` / `element_at_with` 做真实命中探测；<br>4. 悬停/交互期断言 `|Δy| <= 0.5px` 与 `<canvas>` 实例不重建。 |
| **4. 主题对比度失格、重复 Key 与焦点归还错乱** | • `pica` (`v1.0.9`)：浅色主题下把次级文字写成 `muted.alpha(0.76/0.85)`，叠在灰底上实测对比度跌至 **`3.30:1 < 4.5:1`**；分屏 + 语法工作室预览共享裸 `EDITOR_CARET` 重复 key 抢走主编辑器光标；从分屏右栏/搜索框/批注框打开弹窗再关闭，焦点一律被硬编码踢回左主编辑器。 | 颜色对比度靠人眼估算极不靠谱；单栏场景下焦点回主编辑器看似正常，只有分屏右栏才暴露硬编码错误。 | 1. 开启严格唯一 Key 与无名兄弟移位告警；<br>2. 深浅双主题全量跑自动 WCAG AA 对比度与无障碍扫描（`@axe-core/playwright` / `a11y_audit`）；<br>3. 把所有焦点起点（左栏/右栏/搜索/批注）列成封闭矩阵，100% 校验关闭弹窗后精确归还。 |
| **5. 时间窗边界、空/坏数据覆盘与 `dry_run` 副作用泄漏** | • `mm`（17 条永久哨兵）：Daemon `09:46` 迟到启动（错过 `09:44` 窗）导致昨日排队止损单整天不成交；涨跌停顺延卖单后 `14:58` 尾盘重复挂第二张卖单；`dry_run=True` 照样偷偷写了 SQLite 和 `last_event.json`；宏观接口超时返回空列表直接把之前缓存的有效数据覆写成空；午后分时不足 `15` 根时 `randrange` 崩溃；`count_trading_days` 漏读 `holidays.txt`；设置页“测试未保存草稿连接”误测了已保存的旧配置；分钟切片回测偷偷泄露全天 15:00 成交量。 | 手写单测几乎只测“准点启动 + 正常有数据 + 非涨跌停”，不会测试迟到 2 分钟、超时返回空数组、或者 `dry_run` 前后比对整张数据库表。 | 1. 虚拟时钟必须测**窗前 / 窗内 / 迟到窗**三类边界；<br>2. `dry_run` 与非法边必须断言数据库与文件系统快照**零变更**；<br>3. 空/损坏外部载荷必须触发 `Blocked` 保护，原有效缓存/原文件字节一字不改；<br>4. 策略与指标核心必须挂笨参考实现 + 独立双引擎（如 `Backtrader`）差分对账。 |
| **6. 多设备同步冲突与对抗性安全/系统接缝** | • `pica`（Wave 1–6 对抗 Fuzzer）：同秒内多端 `KeepBoth` 冲突副本路径撞车互相覆盖；远端节点 GC 删除旧块后污染本地 `known_remote_blobs` 缓存；工作区内放一个 Unix FIFO 命名管道直接把 PDF 加载线程永久挂死；目录软链自环导致应用扫描死循环；非 UTF-8 Git 配置节名绕过危险命令键扫描；URL 密码含 `'` 或 `)` 导致凭据脱敏漏网；超大 `expires_in` 导致 `SystemTime + Duration` 溢出 panic。 | 正常业务用户几乎不会造 FIFO、非 UTF-8 字节、软链环或 `u64::MAX` 过期时间，但真实线上文件系统与恶意仓库一定会出现。 | 1. 多端同步核心用测试期缩容参数跑多节点随机收敛行走；<br>2. 涉及文件系统、URL、子进程、解析器的边界模块，单配对抗性畸形输入 Fuzz（非 UTF-8、控制字符、软链环、FIFO、极值整数、错误日志脱敏金丝雀）；<br>3. 所有系统调用配显式超时与饱和/检查算术。 |

---

## 二、网上顶尖技术博客与开源仓库怎么写这类测试？

在设计并迭代 `graph-harness` 的过程中，我们系统调研了分布式数据库、编译器/形式化方法、属性测试与前端自动化测试领域最受推崇的一批工程实践。下面整理出真正经得起生产检验的顶尖经验，以及它们和 `graph-harness` 的对应关系：

| 来源（博客 / 论文 / 仓库） | 一句话讲清核心思想 | 我们直接吸收进 `graph-harness` 的精华 | 我们刻意裁剪掉的重量 |
|---|---|---|---|
| **Antithesis Engineering Blog**<br>（*Always vs. Sometimes Assertions* / 自主确定性仿真） | 测试不仅要写“**永远不能破的底线（Always）**”，还必须写“**至少要真实撞到一次的深水区事件（Sometimes）**”，否则随机测试可能在浅水区空跑几万步却误以为全覆盖了。 | 直接升级为第 03 篇的 **双断言闭环**：每步校验 `Always` 不变量；每轮行走结束强制校验 `Sometimes` 断言——图上 **100% 合法边、100% 故障边、100% 非法探针**均被真实命中。 | 不需要部署专用确定性虚拟机（Hypervisor），在零 I/O 纯核 + 确定性 `SeededRng` + Playwright `page.route` 里零成本落地。 |
| **FoundationDB**（Will Wilson 演讲 *Testing Distributed Systems w/ Deterministic Simulation*）& **TigerBeetle**（`TIGER_STYLE.md` + `VOPR` 模拟器） | 把时间、网络和磁盘抽成确定性接口，单线程虚拟时钟跑几十年等价故障，用 **`Buggify`** 把故障当作正常分支主动注入，并用**正反双向断言**与显式资源上限守死边界。 | 零 I/O 纯核 + 虚拟时钟 + 把断网/500/外部改盘/崩溃重启注册成图上的正式**故障边（Fault Edge）** + `SEED` 100% 复现。 | 不强迫业务应用禁止堆分配或追求 SQLite 级 600:1 测试代码比，只把重火力集中在 15% 高危核心。 |
| **John Hughes**（QuickCheck 创始人，*Experiences with QuickCheck: Testing the Hard Stuff and Staying Sane* & *How to Specify It!*） | 对有状态系统不要写死步骤，写一个**比真实系统简单 10 倍的顺序模型预言机（Model Oracle）**与真实系统锁步执行随机命令流；撞红后自动 **Shrink（缩减）** 成 3 步最小反例。 | `pica` / `sakana` 的 `ShadowModel` 锁步预言机 + 内置 40 行零依赖 `ddmin` 1-minimal 自动缩减器 + 代数往返对称律（`Undo(Op(S0)) == S0`）。 | 不强求全员写 Haskell/Erlang 规范，用项目原生 Rust / Python / TypeScript 直接表达。 |
| **David R. MacIver**（Python **`Hypothesis`** `RuleBasedStateMachine` 博客）& **Hillel Wayne**（*Metamorphic Testing* 博客） | `RuleBasedStateMachine` 把状态机规则推广到主流语言（含浏览器 UI）；**变形测试（Metamorphic Testing）**解决“算不出绝对标准答案时怎么测”——检验输入做等价变换后输出是否满足确定关系。 | 在 `retty` 整包 vs 随机 0–7 字节切片、`pkuhub` 整页 vs HTMX 局部请求、`mm` 模拟盘 vs `Backtrader` 对账中全面使用变形与差分预言机。 | 对封闭有限状态仍保留显式小图与 `SCC == 1` 代数检查，避免纯隐式规则隐藏死胡同。 |
| **前端模型驱动双雄**：**`fast-check`**（Nicolas Dubien，`fc.commands` / `fc.asyncModelRun` + Playwright）& **Stately / XState**（`@xstate/graph` / `@xstate/test`） | `@xstate/test` 擅长用显式有限状态图系统生成“覆盖所有状态和边”的路径；`fast-check` 擅长用带随机参数的命令流 + 异步模型 + 自动 Shrink 撞并发竞态。 | **融合两者之长**：用显式 3–6 节点正交小图保住拓扑可视、死胡同检查与 100% 边覆盖（吸收 XState 优点）；用覆盖引导随机游走 + 故障注入 + `ddmin` 缩减撞深层组合与乱序竞态（吸收 `fast-check` 优点）。 | **零框架绑架**：不要求生产代码改写成 XState 状态机或引入重型运行库，纯原生 TypeScript 联合类型 + 薄 `observe()` 即可接入。 |
| **现代 GUI 无头确定性与 Web 全面审计**：**Zed `GPUI`**（`TestAppContext` / `#[gpui::test]`）、**Rune Headless `Runtime`**、**Playwright + `@axe-core/playwright`** 工程实践 | 原生 GUI 用无头确定性调度器直接在 `cargo test` 里跑毫秒级布局与事件测试；Web 端放弃极易误报的全页像素 diff，改用 **Playwright 编程式几何不变量 + `console/pageerror/5xx` 零容忍 + `@axe-core/playwright` 无障碍审计 + `page.route` 混沌注入**。 | 直接构成 [第 06 篇](06-ui-audit-and-playwright-refactoring.md) 的五维 UI 审计支柱，并补上行业少见但极实用的 `S1–S5` 滚动/弹窗铁律、`elementFromPoint` 真实命中探测与 `planted_bug` 审计器自证。 | 不把盲目乱点的 `gremlins.js` 放在主门禁里制造高噪音，改用带图引导和精准故障注入的确定性种子游走。 |

---

## 三、延伸阅读清单（建议收藏）

- **Antithesis Blog**: *Always and Sometimes Assertions* / *Autonomous Testing*（理解 `Always` 安全不变量与 `Sometimes` 可达性传感器如何协同）
- **Will Wilson (FoundationDB)**: *Testing Distributed Systems w/ Deterministic Simulation*（Strange Loop 经典演讲，确定性仿真测试圣经）
- **TigerBeetle**: `docs/TIGER_STYLE.md` & VOPR Simulator（显式上限、双向断言与确定性仿真工程美学）
- **John Hughes**: *Experiences with QuickCheck: Testing the Hard Stuff and Staying Sane* & *How to Specify It!*（状态机模型预言机与五类低成本属性设计指南）
- **David R. MacIver (Hypothesis)**: *Rule-Based Stateful Testing*（规则驱动状态机测试的设计与实现笔记）
- **Hillel Wayne**: *Metamorphic Testing*（没有标准答案时怎么构造硬断言）
- **Nicolas Dubien (`fast-check`)**: *Model-based testing / UI testing with `fc.commands` & Playwright*
- **Playwright Docs & `@axe-core/playwright`**: Network routing (`page.route`), Trace Viewer, Accessibility Testing

下一篇（Part III 继续）：[09 · 机械架构治理、契约零漂移与测试自身反 Flaky 卫生](09-governance-contracts-and-hygiene.md)（若直接看持续运维与 CI，可跳转 [08 · 让项目“活着”：macOS 交叉编译、上游追踪与依赖机器人](08-living-project-ci-and-deps.md)）
