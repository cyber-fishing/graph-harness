# 02 · 怎么把程序画成图（有 UI、纯 CLI 与不该画图的情况）

> 很多人一听“用图表达程序”，第一反应是：“我内存里有几百个变量、几万字文本，状态无穷多，怎么可能画成图？”
> 这其实混淆了**“数据”**和**“状态节点”**。这一篇用最直白的判据和 3 个真实例子，讲清楚什么该画成图、怎么切节点、以及怎么防止节点数量爆炸。

---

## 一、先划清界限：哪些代码根本不需要画图？

并不是整个软件都要画成状态图。**先问一个问题：如果先跑操作 A 再跑操作 B，和直接跑操作 B，系统的行为规则会不一样吗？**

| 软件 / 模块类型 | 典型例子 | 需要画状态图吗？ | 应该用什么测？ |
|---|---|---|---|
| **纯计算 / 一次性变换工具** | `jq`、`grep`、格式转换器、Markdown 解析器、文本 `Rope` | **不需要！**（画成“读入→解析→输出”只是流水线，不是状态机） | 直接用“朴素参考实现对比 + 随机输入 + 代码分支覆盖”（见第 03、04 篇） |
| **普通展示 / 样式 / 薄胶水** | 按钮颜色、滚动动画、静态帮助页 | **不需要！** | 几何底线检查 + 少量冒烟测试 |
| **有前后记忆、并发或外部副作用的核心** | 编辑器保存与冲突恢复、弹窗栈、终端会话绑定、异步上传、带锁和断点的 CLI（如 `git`、`retty-daemon`） | **必须画图！** | 画出正交小图 + 图上随机行走撞不变量 |

---

## 二、怎么清晰定义一个“节点”？节点四要素契约（与有没有 UI 无关）

切分节点只有**唯一一条黄金判据**：

> **面对同一组外部命令时，只要系统“允许干什么、拒绝干什么、或者走向完全不同的行为分支”发生了变化，它们就是不同的节点；如果合法操作和行为分支完全一样，只是具体文字/数字/文件名不同，那它们就是同一个节点。**

在 `pica`（`G1`–`G6`）与 `sakana`（`G1`–`G5`）的大规模实战中，只给节点起个名字还不够——为了根治“漏写一句判断就被写穿”和“切页后手势残留”这两类高频事故，每个节点必须把 **四要素契约（Node 4-Tuple Contract）** 写清楚：

| 要素 | 解决什么问题（大白话） | 真实正/反案例 |
|---|---|---|
| **1. 呈现态（User-Visible / System State）** | 此刻程序对外部暴露的精确模式 | `pica`：`WorkspaceDocReadOnly`（只读舞台）、`ExportDrawer`（导出抽屉）、`Saving`（后台存盘中） |
| **2. 默认全拒的白名单动作（Default-Deny Allowed Actions）** | 没写进当前节点白名单的操作**一律拒绝且零副作用**，消灭“漏写 `if !readonly && !has_modal` 就被写穿” | **反例（`pica` `#573` 真实 Bug）**：开了模态弹窗或切到只读页，但中文输入法回执路径忘了查门控，照样把字写进底层文档。<br>**正例**：只有白名单里显式允许写正文的节点才能通过门控，其余节点默认全拒。 |
| **3. 有向边与退出清理（Edges & On-Exit Cleanup）** | 离开任何节点时，强制把该节点留下的临时状态扫干净（如清输入法预编辑串、释放鼠标拖拽捕获、恢复焦点栈） | **反例（`pica` `#573` 真实 Bug）**：正按住鼠标拖选滚屏时突然弹了弹窗或切页，没做退出清理，切回来后页面自己疯狂滚动。<br>**正例**：每条离站边强制走 `on_exit` 清理，切屏/失焦立刻归回静止态 `Idle`。 |
| **4. 数据真源读写范围（Store Permissions `S1..Sn`）** | 把全项目真正会落盘或影响外部世界的“数据真源”编成屈指可数的几个编号，每个节点明确声明**允许读写谁、严禁碰谁** | `pica` 定义 `S1`（内存文本 `Rope`）到 `S8`（外网/命令/密钥）：例如只读模式节点严禁 `write:S1`，第三方插件严禁触碰宿主独占的崩溃草稿 `S3` 与设置 `S6`，测试期静态对账。 |

### 双拓扑红线 + 代码即图真源（零漂移）

画完小图，还要在单测里机械检查两条拓扑硬线，而不是画完挂在 Wiki 上落灰：

1. **强连通（Tarjan `SCC == 1`）**：全图没有进得去出不来的死胡同（比如 `pica` 随机行走在第 761 步抓出的“进入表格单元格编辑后按 `Escape` 出不去”的陷阱）。
2. **有界回源（Bounded Return-to-Idle）**：用广度优先搜索（BFS）校验任意节点都能在**至多 $K$ 步（通常 $K \le 4$）**合法操作内退回静止主状态（如 `BaseSurface` / `Idle` / `Hidden`），彻底消灭“连续按 `Esc` 却关不掉弹窗”的焦点死锁。
3. **代码即唯一图真源（Zero-Drift Mermaid）**：图结构直接用原生枚举/结构体写在代码里，文档里的 Mermaid 图由测试脚本自动生成并逐字比对——改了代码图却忘更新文档，CI 直接红灯。

拿这条判据分别看一个 **有 UI 桌面软件**、一个 **Web 前端应用** 和两个 **纯 CLI（无 UI）软件**：

### 例子 1（有 UI）：`retty` 草稿本发送与自动回车流程

草稿箱里写的是 `"hello"` 还是 5,000 字论文、附件叫 `a.png` 还是 `b.pdf`，都只是**数据**，不是节点。
真正决定“此刻点发送行不行、上传完成要不要粘贴、50 ms 到点要不要发回车”的，只有 **4 个节点**：

```mermaid
stateDiagram-v2
    [*] --> Unbound
    Unbound --> Idle: 注册 Agent (register)
    Idle --> AwaitingEnter: 短文本发送 / 粘贴并挂50ms定时
    Idle --> StagingRemote: 长文本远端发送 / 启动上传并挂版本门票
    StagingRemote --> AwaitingEnter: 上传成功且门票有效 / 粘贴路径并挂50ms定时
    StagingRemote --> Idle: 上传失败或门票过期 / 保留草稿不写入终端
    AwaitingEnter --> Idle: 50ms到点且门票有效 / 发送独立Enter
    AwaitingEnter --> Idle: 用户手动敲键盘(门票过期) / 取消Enter
    Idle --> Unbound: 注销 Agent
    StagingRemote --> Unbound: 注销 Agent / 取消上传
    AwaitingEnter --> Unbound: 注销 Agent / 取消Enter
```

看图一眼就能检查出三件事：
1. **合法边**：比如 `Idle` 可以走 `短文本发送` 去 `AwaitingEnter`。
2. **非法边**：比如在 `StagingRemote` 或 `AwaitingEnter` 时，图上**没有**再出发一次“发送”的边——意味着再点发送必须被干净拒绝、原地不动，绝不能往终端重复塞两份文本。
3. **没有死胡同（强连通 `SCC = 1`）**：无论当前卡在 `StagingRemote` 还是 `AwaitingEnter`，永远有边能安全退回 `Idle` 或 `Unbound`——绝不会出现“上传失败后按钮一辈子灰掉卡死”的僵局。

---

### 例子 2（纯 CLI / 无 UI）：`retty-daemon` 会话绑定守护进程

没有屏幕、没有按钮，状态在哪里？**活在内存注册表、Socket 连接和磁盘锁文件里。**
按“同一批 CLI 命令（`register`、`hook turn`、`hook stop`、`agents --delete`）谁会被允许、谁会被拒绝”一刀切开，立刻得到 **5 个清晰节点**：

```mermaid
stateDiagram-v2
    [*] --> Unregistered
    Unregistered --> PtyBound: register(仅绑定终端)
    PtyBound --> ConversationBound: hook turn(绑定会话与唯一binding_id)
    ConversationBound --> Superseded: 另一合法会话接管(旧binding_id失效)
    Superseded --> ConversationBound: 新会话正常工作
    PtyBound --> Deleted: agents --delete 或终端退出
    ConversationBound --> Deleted: agents --delete 或终端退出
    Superseded --> Deleted: 终端退出
    Deleted --> Unregistered: 会话清理完成
```

- 在 `Unregistered` 下调用 `hook stop`：必须拒绝，绝不污染其他标签页。
- 在 `Superseded` 下拿着旧 `binding_id` 发消息：必须被当场拦截，绝不能劫持新会话。
- **没有 UI 怎么知道真实程序落在哪个节点？** 写一个外部只读探针：调公开的 `retty context --json`（或者看退出码和磁盘状态文件），把公开可观测事实翻译成这 5 个节点之一——绝不偷看进程内部私有字段。

---

### 例子 3（纯 CLI / 无 UI）：像 `git` 或带断点续传的数据管道 CLI

以 `git` 为例，完全没有图形界面，它的状态全在 `.git/` 目录（`HEAD`、`index`、`MERGE_HEAD`、`index.lock`）里：
- 节点：`Uninitialized`（未初始化） / `Clean`（干净） / `Dirty`（有改动） / `MergeConflict`（合并冲突） / `Locked`（进程被强杀留下 `index.lock`）。
- 不同节点下，`git commit`、`git checkout`、`git merge --abort` 的合法性完全不同；而仓库里改的是第 10 行还是第 500 行代码，只是数据，不增加任何节点。

### 例子 4（Web 前端）：`mm` 金融终端的四张正交小图（`U1–U4`）

Web 前端往往把状态散落在几十个 React `useState` 和 `useEffect` 里，一改界面布局就到处串态。`mm` 的做法是把前端高危状态抽成 **零 React / 零 DOM 的纯 TypeScript 核心**，只画 4 张 4–6 节点正交小图：

```mermaid
flowchart LR
    subgraph U1["U1: 工作区与浮层 (6节点)"]
        W["主页面 (terminal / radar / intel / desklab)"] -->|"OPEN_CMDK / OPEN_OPS"| OV["全局浮层 (cmdk_open / ops_open)"]
        OV -->|"CLOSE_OVERLAY (Esc)"| W
    end
    subgraph U2["U2: 异步图表版本栅栏 (5节点)"]
        C0["idle"] -->|"SELECT_SYMBOL (gen+1)"| C1["loading"]
        C1 -->|"CHART_LOADED (gen匹配)"| C2["ready"]
        C1 -->|"CHART_FAILED (500故障边)"| C3["error"]
        C1 -->|"STALE_RESPONSE (旧gen丢弃)"| C1
        C3 -->|"RETRY_CHART"| C1
        C2 -->|"CLEAR_SYMBOL"| C0
    end
    subgraph U4["U4: 写操作单飞锁 (4节点)"]
        O0["desk_idle"] -->|"START_ORDER"| O1["drafting"]
        O1 -->|"SUBMIT_ORDER"| O2["submitting"]
        O2 -->|"SUBMIT_OK"| O0
        O2 -->|"SUBMIT_FAILED (保留草稿)"| O3["submit_error"]
        O3 -->|"RETRY_SUBMIT"| O2
        O3 -->|"CANCEL_DRAFT"| O0
    end
```

- **Vitest 与 Playwright 共用同一份图真源**：纯 TS 核心在 Vitest 里 100 毫秒跑完 6,000 步全覆盖随机行走；同一个图定义和种子生成器直接复用到 Playwright 真实浏览器里做真实点击、慢网络乱序注入与界面审计（详见 [第 06 篇](06-ui-audit-and-playwright-refactoring.md)）。

---

## 三、一个大程序同时有好几件事在变，节点会爆炸吗？

假设一个桌面编辑器同时有 4 件独立的事：
- 文档保存状态（4 个节点：干净 / 已改 / 保存中 / 磁盘冲突）
- 弹窗层级（4 个节点：无弹窗 / 搜索栏 / 确认框 / 设置页）
- AI 审查锁（3 个节点：空闲 / 审查锁定 / 待用户审批）
- 插件状态（3 个节点：未启动 / 运行中 / 3 次超时熔断）

如果硬把它们乘成一张大图，就会得到 `4 × 4 × 3 × 3 = 144` 个节点，人根本画不动也看不懂。

**正确做法：拆成几张独立的“正交小图（Orthogonal Subgraphs）”**（这也是 `pica` `G1`–`G6` 的真实做法）：

```mermaid
flowchart LR
    subgraph G1["小图 1: 文档持久 (4节点)"]
        D1["Clean"] --> D2["Dirty"] --> D3["Saving"] --> D4["Conflict"]
        D4 --> D1
    end
    subgraph G2["小图 2: 弹窗栈 (4节点)"]
        O1["None"] --> O2["Search"] --> O3["Confirm"] --> O4["Settings"]
        O4 --> O1
    end
    subgraph G3["小图 3: 插件沙箱 (3节点)"]
        P1["Stopped"] --> P2["Running"] --> P3["CircuitBroken"]
        P3 --> P1
    end
    G2 -. "跨图门禁: 有模态弹窗时<br/>禁止文档写入" .-> G1
```

- **人只画小图**：每张小图只有 3–6 个节点，30 秒就能画清楚，改需求也只动对应的那一张小图。
- **系统宏观位置 = 各小图当前节点的短元组**：比如 `(Saving, Confirm, Running)`。
- **跨图耦合只写几条显式门禁**：例如“只要弹窗图处于 `Confirm` 或 `Settings`，文档图的写入边一律禁止”。
- **组合爆炸交给机器**：随机行走器每一步随机选一张小图走一条边，几秒就能把 `4 × 4 × 3 × 3` 的交叉组合（比如“正在保存 + 弹出确认框 + 磁盘冲突 + 插件熔断”）全部撞一遍。

---

## 四、图怎么接上真实代码？（绝不绑死内部写法）

把图挂到真实程序上，**不需要把业务代码改写成某种僵硬的状态机框架**，只需要两根很细的接线：

1. **往下驱动（边 → 调真实功能）**：图上抽中一条边（比如 `send_inline` 或故障边 `disk_conflict`），测试壳层就去调用对应的真实入口（按钮/命令/故障开关）。
2. **往上观察（真实程序 → `observe(app) -> 节点`）**：写一个十几行的只读观察函数，根据公开可观测状态判断程序现在停在哪个站台。
3. **顺手划清数据访问范围与文档同步**：每个节点声明「允许/禁止读写哪些数据真源（Store）」，越界写盘在静态检查或运行期直接拦住；文档里的 Mermaid 图直接从代码里的声明式图导出并校验零漂移，避免手画图随迭代过期。

只要这两根线接上，**站台里面的代码想怎么写、怎么重构、怎么优化性能，都完全不受限制**。

下一篇：[03 · 图上随机行走、反水测试铁律与自动最小缩减](03-random-walk-and-invariants.md)
