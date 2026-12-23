# 08 · 让项目“活着”：macOS 交叉编译、上游高速追踪与依赖机器人

> 一个真正“活着”的项目，不是发完 `v1.0` 就停在那里——它会持续合代码、持续发多平台安装包、持续跟进高速演进的上游引擎、并且持续吸收生态里的安全补丁与小版本升级。
> 如果没有把 **跨平台构建提速**、**上游自动化追踪与二分定位**、以及 **低噪音防投毒的依赖机器人** 做成机械流水线，项目很快就会被“macOS 排队超时”“上游一升就炸”“每周 30 个依赖 PR 刷屏”拖垮。
>
> 本篇提炼自 [pica](https://github.com/cyber-fishing/pica)、[retty](https://github.com/cyber-fishing/retty) 与 [sakana](https://github.com/cyber-fishing/sakana) 的现网 GitHub Actions 实战，给出可直接让 AI 按项目语言落地的序列结构、验收标准与防坑红线。

---

## 一、macOS CI 与交叉编译配置：绕开 Apple Silicon 队列拥堵

### 1. 先避开一个致命时效坑（截至 2026 年底）

很多老教程还写着 `runs-on: macos-14` 或 `macos-13`，但 GitHub Actions 的官方托管镜像会按 Apple 生命周期定期退役：
- `macos-13` 已于 2025-12 退役；
- **`macos-14` 已于 2026-11-02 正式退役**，现在写 `runs-on: macos-14` 会直接无法启动；
- 当前可用的托管标签是 **`macos-15`**（Apple Silicon `arm64`）与 **`macos-15-intel`**（Intel `x86_64`）（注：`macos-15` 系列预计 2027-08 弃用、2027-11 退役，需在生命周期末尾随官方新标签滚动）。

**真实痛点（来自 `pica` `v1.0.9` 踩坑）**：GitHub 托管池里的原生 `macos-15`（`arm64`）在高峰期经常严重拥堵，排队满 15 分钟直接取消作业，导致 Release 漏产 `arm64.dmg`、主分支 CI 和上游 Canary 连续假红；而 **`macos-15-intel`**（Intel 托管机）池子充裕、秒级启动，且自带完整 Apple 通用 SDK，可以直接把 `aarch64-apple-darwin` 交叉编译并签名打包出来！

### 2. 两种 GitHub Actions 编排策略（按场景选其一）

```mermaid
flowchart TD
    Q["需要产出/验证 macOS arm64"] --> M{"追求极致稳定提速，<br/>还是优先原生真机运行?"}
    M -->|"策略 A: 极速无排队 (PR CI & Canary 推荐)"| A["直接用 macos-15-intel<br/>1) 原生跑 x86_64 单测与 UI 审计<br/>2) 交叉编译 aarch64-apple-darwin 产物/校验<br/>3) lipo 查切片 + inside-out codesign + 打包 DMG"]
    M -->|"策略 B: 优先 macos-15, 失败/拥堵自动降级 Intel"| B1["Job 1: macos-arm64-native<br/>runs-on: macos-15 (短超时 + continue-on-error: true)"]
    B1 -->|"抢到且通过"| MERGE["下游 verify-release 统一验收<br/>(校验两架构制品 + SHA-256)"]
    B1 -->|"排队取消/失败"| B2["Job 2: macos-arm64-cross<br/>if: needs.macos-arm64-native.result != 'success'<br/>runs-on: macos-15-intel 交叉编译 arm64 兜底"]
    B2 --> MERGE
```

- **策略 A（`pica` 现网主力方案，最稳最快）**：直接用 **`macos-15-intel`** 跑完 macOS CI 和双架构 Release 打包——`x86_64` 跑原生单测与完整冒烟，`arm64` 在同一台 Intel 机上交叉编译并产出签名 DMG。适合高频 PR CI、上游 Canary 和不想赌排队运气的发版流水线。
- **策略 B（优先原生 `macos-15`，抢不到自动切 `macos-15-intel` 交叉编译）**：当你希望发版时**尽量在真 Apple Silicon 上跑一遍 `arm64` 实机冒烟**，但又不接受因为 `macos-15` 排队拥堵把发版卡死时使用——主 Job 给 `macos-15` 配短超时（如 `timeout-minutes: 35`）和 `continue-on-error: true`；只要主 Job 没成功，降级 Job 自动拉起 `macos-15-intel` 交叉编译同名 `arm64` 制品，下游聚合校验无缝接管。

### 3. Intel 上交叉编译 `arm64` 的 6 条硬核细节（少一条就会踩雷）

1. **显式装目标工具链并隔离缓存键**：
   - `targets: aarch64-apple-darwin`；
   - `Swatinem/rust-cache@v2` 必须带独立 `key: cross-arm64`，避免与 `x86_64` 编译缓存互相覆盖失效。
2. **显式锁最低系统版本**：始终传入 `MACOSX_DEPLOYMENT_TARGET: "12.0"`（或项目支持的最低版本），防止交叉链接进宿主机高版本私有符号导致老系统启动闪退。
3. **强制校验每一个可执行文件的 Mach-O 切片**：打包脚本里必须遍历主程序、CLI 以及**所有随包附带的第三方二进制**（如 Pandoc/Typst/helper），逐个跑 `lipo -archs "$exe"`，确认包含 `arm64`（防误把宿主 Intel 工具塞进 arm64 安装包）。
4. **由内而外签名（Inside-Out Codesign）**：先对所有嵌套子二进制和 dylib 执行 `codesign --force --sign "$identity"`，再对最外层 `.app` 签一次，最后执行 `codesign --verify --deep --strict "$app"` 硬验签。
5. **条件隔离原生执行冒烟**：Intel 宿主机无法直接运行 `arm64` 可执行文件——打包后验证中，静态校验（`shasum -c`、挂载 DMG、`lipo -archs`、`plutil`、`codesign --verify`）**双架构必跑**，而实际运行 `--version` / CLI 冒烟用 `if [[ "$(uname -m)" == "$arch" ]]` 守卫（在 `x86_64` 原生任务中必跑）。
6. **避免盲用 `macos-latest` 打包发版**：发版矩阵始终显式写明版本号与架构标签（`macos-15` / `macos-15-intel`），绝不因 GitHub 某天切换 `macos-latest` 默认架构导致发布文件名和真实切片货不对板。

### 4. GitHub Actions 序列参考（优先 `macos-15`、拥堵自动降级 `macos-15-intel` 交叉编译）

如果采用更激进的**策略 A（直接单机 Intel 双架构提速）**，只需删掉下方 `build-arm64-native` 并去掉 `build-arm64-cross-fallback` 的 `needs`/`if` 条件即可：

```yaml
env:
  MACOSX_DEPLOYMENT_TARGET: "12.0"

jobs:
  # 1) 优先尝试 macos-15 原生 arm64（短超时，排队超时不卡死发版）
  build-arm64-native:
    runs-on: macos-15
    timeout-minutes: 15
    continue-on-error: true
    outputs:
      built: ${{ steps.mark.outputs.built }}
    steps:
      - uses: actions/checkout@v4
      - name: Build & verify native arm64
        run: |
          cargo build --release --locked --target aarch64-apple-darwin
          test "$(lipo -archs target/aarch64-apple-darwin/release/$APP)" = "arm64"
          ./target/aarch64-apple-darwin/release/$APP --version
      - id: mark
        run: echo "built=true" >> "$GITHUB_OUTPUT"

  # 2) 降级兜底 / 策略 A 主路径：在 macos-15-intel 上交叉编译 arm64
  build-arm64-cross-fallback:
    needs: [build-arm64-native]
    if: always() && needs.build-arm64-native.outputs.built != 'true'
    runs-on: macos-15-intel
    timeout-minutes: 35
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
        with:
          targets: aarch64-apple-darwin
      - uses: Swatinem/rust-cache@v2
        with:
          key: macos-arm64-cross-on-${{ runner.arch }}
      - name: Cross-compile & verify Mach-O slice (inside-out codesign + host guard)
        run: |
          cargo build --release --locked --target aarch64-apple-darwin
          BIN="target/aarch64-apple-darwin/release/$APP"
          test "$(lipo -archs "$BIN")" = "arm64"
          if [ "$(uname -m)" = "arm64" ]; then "$BIN" --version; fi
```

---

## 二、追踪高速更新的上游：自动 Canary + 二分定位 + 自动合入

如果你的项目重度依赖一个**每天都在高速演进的上游仓库**（例如 `pica`、`retty`、`sakana` 共同依赖的 GPU UI 引擎 `anomalyco/rune`），手工同步有两个死结：
- **隔两周才升一次**：上游攒了 150 个提交，升级炸了根本不知道是哪一行引入的回归，排障直接耗掉两天；
- **天天手动升**：人工拉代码、改版本号、跑三平台 CI 极其耗神。

### 完整 5 阶段自动追踪闭环（提炼自 `pica` / `sakana` / `retty` `rune-canary.yml` + `rune_sync.py`）

```mermaid
flowchart TD
    D["1. detect (每 6 小时 / 手动触发)<br/>git ls-remote 比对当前锁定 SHA 与上游 HEAD<br/>一致则 3 秒退出; 同 SHA 已有未关告警则跳过"] -->|发现新提交| P["2. prepare<br/>统一改写所有关联 Pin (防漂移)<br/>只更新上游包锁文件并上传共享 Artifact"]
    P --> V["3. verify (三平台并行门禁)<br/>Linux (边界+单测+UI审计+Fuzz)<br/>macOS (Intel原生 + arm64交叉)<br/>Windows x64"]
    V -->|全部通过| SYNC["4a. auto-sync<br/>自动提交推送 (或开自动合并 PR)<br/>若期间 main 前移则自动 rebase 重锁<br/>并自动关闭已恢复的历史告警 Issue"]
    V -->|任意平台失败| BISECT["4b. bisect-and-report<br/>先验旧基线防误报 -> 窄化到单条失败用例<br/>blobless clone + 最多 7 步二分定位凶手 SHA<br/>创建或更新唯一去重告警 Issue"]
```

### 设计这套流水线的 6 个关键工程细节

1. **单点统一锁版本（Unified Pin Check）**：上游常以一个 monorepo 拆出多个包（如 `rune` + `rune-kit-core` + `rune-mermaid` + `rune-psychoscript`），必须用脚本强校验所有关联包锁定在**同一个 40 位 SHA**，更新时原子改写全部 Pin，绝不允许半新半旧。
2. **共享锁文件制品（Lockfile Artifact）**：`prepare` 阶段生成的 `Cargo.lock` / `package-lock.json` / `uv.lock` 上传给 Linux / macOS / Windows 三个验证 Job 共同下载，确保三平台验证的是**完全同一份依赖解析图**。
3. **先验旧基线，绝不白跑二分**：进入 `bisect` 前，先拿**原锁定版本**跑一遍 `failed_cmd`——如果旧基线自己都已经挂了，说明是本仓库 `main` 自身坏了而非上游回归，立刻跳过二分并在 Issue 里写明“非上游问题”，省下 45 分钟 CI 算力。
4. **单测自动窄化加速**：如果整套 `cargo test` / `pytest` / `playwright` 里只挂了 1 条用例，脚本从失败日志里自动提取那条用例名，把二分命令窄化为单测精确执行（如 `cargo test ... <test_name> -- --exact`），把 7 步二分耗时压低一个数量级。
5. **无盘瘦克隆 + 有界步数**：二分用 `git clone --filter=blob:none --no-checkout` 只拉提交历史，按 `--first-parent` 做最多 7–8 步二分（足够覆盖 128–256 个上游提交）。
6. **去重告警 + 自动闭环**：
   - 在告警 Issue 正文写入不可见锚点 `<!-- upstream-canary-sha:<SHA> -->`，同一未修复提交绝不重复建 20 个 Issue；
   - 同一标签全仓只保留 1 个活跃告警 Issue（新失败直接更新正文 + 追评）；
   - 一旦上游后续修复、三平台再次全绿，`auto-sync` 合并后自动关闭该 Issue。

7. **并发防冲突**：工作流顶层设 `concurrency: { group: upstream-canary, cancel-in-progress: false }`，防止定时触发与手动触发同时改写锁文件互相打架。

---

## 三、依赖机器人设计（Dependabot）：低噪音、防投毒、可自动合并

直接开启默认 Dependabot 是灾难——每天弹 8 个零散 PR，既把 CI 分钟数烧光，又容易在供应链投毒包刚发布 2 小时时把它第一时间吸进仓库。一个健康运行的项目，依赖机器人必须按 **4 条纪律** 设计：

### 1. 清晰划分两个机器人的地盘（绝不打架）

| 依赖类型 | 交给谁管？ | 策略 |
|---|---|---|
| **高速演进的核心上游仓库**（如 Git SHA 锁定的内部/核心框架） | 自建 **Upstream Canary + Auto-Sync** | 每 6 小时自动探测、三平台深测、失败自动二分定位、在 Dependabot 里明确 `ignore` 排除 |
| **常规生态包与 CI 插件**（`cargo`、`npm`、`pip`/`uv`、`github-actions`） | **Dependabot**（`.github/dependabot.yml`） | 按周分组批量升级 + 供应链冷却期 + 安全漏洞实时通道 + 门禁全绿后分级自动合并 |

### 2. Dependabot 配置四要素与标准骨架

1. **供应链冷却期（Cooldown）**：
   - 绝大多数恶意投毒包会在发布后几小时到 2 天内被社区发现并下架。GitHub 原生默认 3 天冷却，推荐对业务仓库显式设置 **`cooldown: default-days: 5`**（高稳项目 7 天）；
   - **安全漏洞补丁（Dependabot Security Updates）** 会自动绕过冷却期立即开启 PR，安全与稳态两不误。
2. **按生态与风险分组（Grouping）**：
   - 把同生态的 `minor` 与 `patch` 折叠成**每周 1 个汇总 PR**（如 `cargo-minor-patch`、`web-prod-minor-patch`、`web-dev-tools`、`python-deps`、`github-actions`）；
   - 把 **`major` 大版本更新拆出独立审查**，防止一个破坏性升级把整周 15 个无害小补丁一起卡死；
   - 设置 `open-pull-requests-limit: 5`，避免失控刷屏。
3. **覆盖全栈生态 + Actions SHA 锁定**：
   - 只要仓库有 `.github/workflows/`，就一定要在 `dependabot.yml` 里把 `github-actions` 加上（参考 `retty` 用完整 40 位 commit SHA 锁定第三方 Action，后附 `# v7.0.1` 注释，Dependabot 会自动同步更新 SHA 和注释，防供应链劫持 tag）。
   - Python 使用 `uv` 时直接用 `package-ecosystem: "uv"` 原生维护 `uv.lock`。
4. **基于机械门禁的分级自动合并（Guarded Auto-Merge）**：
   - **前提**：仓库必须开启分支保护 + 必需状态检查（全套 `graph-harness` 门禁 + `cargo audit` / `npm audit`）+ `.github/CODEOWNERS`（守住第 04 篇的四条防共谋红线）；
   - **分级规则**（通过 `dependabot/fetch-metadata@v2` 判定）：
     - `semver-patch` 补丁 & `github-actions` / 纯开发测试依赖的 `minor` → 门禁全绿后自动 `approve` + `gh pr merge --auto --squash`；
     - 生产核心依赖的 `minor`（视团队风险偏好）与全部 `major` 大版本 → 仅自动跑完 CI 与安全审计，**留待人工拍板合并**。

```yaml
# .github/dependabot.yml 核心结构（按项目生态删减）
version: 2
updates:
  - package-ecosystem: "github-actions"
    directory: "/"
    schedule: { interval: "weekly", day: "monday", timezone: "Asia/Shanghai" }
    cooldown: { default-days: 5 }
    open-pull-requests-limit: 3
    groups:
      actions-minor-patch: { update-types: ["minor", "patch"] }

  - package-ecosystem: "cargo" # 或 npm / uv / pip
    directory: "/"
    schedule: { interval: "weekly", day: "monday", timezone: "Asia/Shanghai" }
    cooldown: { default-days: 5 }
    open-pull-requests-limit: 5
    ignore:
      - dependency-name: "fast-moving-upstream-*" # 交给 Upstream Canary 专管
    groups:
      minor-and-patch: { update-types: ["minor", "patch"] }
```

---

## 四、新项目“长青运维”一键自检清单

把一个新项目推上 GitHub 之前，对照核对这 5 项，就能让它长期自己健康运转：

- [ ] **macOS CI 不被排队卡死**：采用 `macos-15-intel` 交叉编译 `aarch64-apple-darwin`（或 `macos-15` 优先 + `macos-15-intel` 降级序列），校验 `lipo -archs` 与 `codesign --verify --deep --strict`。
- [ ] **高速上游有 Canary 守门**：用定时 `git ls-remote` + 共享锁文件 + 三平台验证 + 失败先验基线再 `git bisect` + 去重 Issue。
- [ ] **常规依赖有低噪音 Dependabot**：配置 `.github/dependabot.yml`，配齐 5 天 `cooldown`、按生态 `groups`、`github-actions` 巡检，并 `ignore` 掉 Canary 已接管的包。
- [ ] **防共谋红线入库**：配置 `.github/CODEOWNERS`，把状态图目录、`observe()` 桥接、棘轮基线和核心门禁脚本纳入人工必审。
- [ ] **自动合并严格卡门禁**：只对低风险 `patch` / dev 依赖启用自动合并，且必须等 `graph-harness` 全套机械门禁变绿。

延伸阅读（Part IV）：[12 · LLM Agent 工具调用、评测测试与可观测性](12-llm-agent-evals-and-observability.md) · [13 · 多平台打包、代码签名、公证与防劫持发布流水线](13-multiplatform-packaging-signing-and-release.md) · [14 · 超大规模仓库的 PR 治理、CI 架构与 DevOps 实战](14-hyperscale-repo-ci-and-devops.md)
