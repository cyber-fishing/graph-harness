# 13 · 多平台打包、代码签名、公证与防劫持发布流水线

> 很多开源和商业桌面/CLI 项目在开发机上跑得很欢，一到发版就出事故：Git Tag 和二进制 `--version` 对不上、macOS 打包漏签内嵌辅助工具被 Gatekeeper 拦死、Windows 触发 SmartScreen 红色大警告、Linux DEB 卸载把用户目录误删、或者先传了 `appcast.xml` 导致用户刷到新版本却下载 404。
>
> 这一篇综合 [pica](https://github.com/cyber-fishing/pica)（`desktop-release.yml`）、[retty](https://github.com/cyber-fishing/retty)（`desktop-packages.yml`）、[sakana](https://github.com/cyber-fishing/sakana)（`release.yml`）的现网发布流水线，以及 2026 年跨平台代码签名与供应链溯源标准，给出**一套从打 Tag 到用户安全更新的端到端发布原则**。

---

## 一、端到端发布总控：四条跨平台硬铁律

```mermaid
flowchart TD
    TAG["1. 推送 vX.Y.Z Tag (或手动干跑演练)"] --> VER["2. 单一版本真源门禁<br/>Tag == Workspace版本 == Info.plist/DEB/MSI == CLI --version"]
    VER --> MAT["3. 多平台并行构建 + 签名 + 安装卸载全生命周期冒烟<br/>macOS (arm64/x86_64) · Windows (x64) · Linux (x64/arm64)"]
    MAT --> AGG["4. 汇聚全套产物与统一校验<br/>统一换行符生成 SHA256SUMS.txt + GitHub Artifact Attestation (SLSA)"]
    AGG --> DRAFT["5. 创建 Draft Release 并上传二进制<br/>回读校验每一个线上文件的字节数与 SHA-256"]
    DRAFT -->|"全部核验一致"| PUB["6. 正式公开 Release<br/>最后再上传 appcast.xml / latest.json 并同步 Homebrew / Winget"]
    DRAFT -->|"任一资产异常"| HOLD["保留 Draft 止损排查, 绝不对外公开半成品"]
```

1. **单一版本真源（Single Version Source of Truth）**：所有打包脚本、安装器元数据和 `Info.plist` 必须从同一个根配置文件（如 `Cargo.toml` / `package.json`）读取或被 CI 强校验与 Git Tag `vX.Y.Z` 完全一致，并在打包冒烟中实测 `app --version` 与 `cli --version`。
2. **先干跑再发版，先草稿回验再公开**：
   - 发版工作流必须支持 `workflow_dispatch` 干跑（只构建、验收并上传 Workflow Artifact，不公开 Release），验收通过后再打 Tag；
   - 正式发版采用 **Draft → 全量上传 → 逐文件核对字节数与 SHA-256 → 公开**；**已公开版本永不覆写替换**，修补必须递升补丁号（如 `v1.0.9` → `v1.0.10`）。
3. **跨平台校验文件归一化 + 更新索引最后上传**：
   - 汇聚多平台 `.sha256` 生成总表 `SHA256SUMS.txt` 前，先剥离 Windows 产生的 `\r`（CRLF），防止 Linux/macOS 校验失败（`retty` 现网防坑）；
   - Sparkle `appcast.xml`、`latest.json`、Homebrew Cask / Winget 清单必须在所有二进制资产上传验收完毕后**最后一步发布**（`sakana` / `pica` 现网防坑），防止客户端在二进制未就绪时拉到 404。
4. **现代供应链构建溯源（GitHub Artifact Attestations / SLSA）**：
   - 传统 `SHA256SUMS.txt` 只能防传输损坏，无法向用户证明“这个包确实是官方源码在干净 CI 里编出来的”；
   - 在汇聚发布阶段加入基于 Sigstore 的 **GitHub Artifact Attestations**（`actions/attest-build-provenance`，赋予局部 `id-token: write` 与 `attestations: write`），即可自动达成 **SLSA Build Level 2/3** 溯源证明——用户无需管理 GPG 密钥环，一条 `gh attestation verify <包名> -R <org>/<repo>` 即可完成密码学验真（如需兼容传统 Linux 用户，可额外对 `SHA256SUMS.txt` 附 GPG 分离签名）。

---

## 二、三端打包、代码签名与公证路线全景（2026 现网标准）

### 1. macOS（`.dmg` / `.app.zip` + Homebrew Cask）

macOS 的 `altool` 已彻底废弃，且 `macos-14` 已于 2026-11-02 退役（双架构构建与 `macos-15-intel` 交叉编译细则见 [第 08 篇](08-living-project-ci-and-deps.md)）。签名分发有两条成熟路线：

| 路线 | 适用团队 | 核心步骤与红线 |
| --- | --- | --- |
| **官方 Developer ID + 公证（商业/正式分发首选）** | 已加入 Apple Developer Program 的团队 | ① 用无状态 **App Store Connect API Key**（`.p8` + Issuer ID + Key ID，告别旧 Apple ID 明文密码）；<br>② **由内而外签名（Inside-Out）**：先签所有嵌套 helper、CLI、dylib、framework，最后再签最外层 `.app`，开启 **Hardened Runtime** 与最小 entitlements；<br>③ `ditto`（保留软链）或 `hdiutil` 打包后提交 `xcrun notarytool submit <pkg> --wait`；<br>④ 通过后执行 `xcrun stapler staple <pkg>` 装订离线票据；<br>⑤ 挂载 DMG 复验 `codesign --verify --deep --strict`、`plutil` 与 `lipo -archs`。 |
| **零年费开源务实路线（`pica` / `sakana` 实战）** | 暂不购买 Apple 年费证书的开源/个人项目 | ① 执行干净的 ad-hoc 签名并过 `codesign --verify --deep --strict`；<br>② **主推自托管 Homebrew Tap Cask**（`brew install --cask`）：发版后由 `HOMEBREW_TAP_TOKEN` 即时更新（若未配 Token，则由 Tap 仓库每 15 分钟定时拉取 Releases 自动同步兜底）；<br>③ **辅以零隔离属性 HTTPS 校验一键安装脚本**：自动识别芯片、下载官方 DMG、核验 `.sha256` 与 GitHub API digest + `codesign` 后原子替换 `/Applications/App.app`；<br>④ 因为不经浏览器下载，不写 `com.apple.quarantine`，免 Gatekeeper 拦截；对手动浏览器下载须**诚实告知**未公证提示，绝不伪装已公证。 |

**macOS 打包后 CI 必查清单**：挂载真实 DMG → 校验主程序、CLI 与**每一个内嵌第三方二进制**的 `lipo -archs` 切片匹配目标架构 → `plutil` 校验 `Info.plist` 版本号、UTI 文件关联（避免注册过宽的 `public.text`）与权限用途说明 → 原生架构宿主机实跑 CLI 版本与核心功能冒烟（如含中文的 PDF/HTML 导出或 `--verify-state-graph`）。

---

### 2. Windows（MSI / NSIS / 便携 ZIP / Winget）

过去 Windows 个人/开源开发者最头疼的是传统 EV 证书昂贵且绑定实体 USB 硬件狗，难以接入云端 CI。2026 年推荐按项目属性在三条代码签名路线中选型：

| 签名方案 | 适合谁？ | 关键特征与限制 |
| --- | --- | --- |
| **SignPath Foundation（纯开源免费首选）** | 符合 OSI 开源协议、无闭源/商业双许可、已公开发布且有社区真实使用记录的开源项目 | **免费**提供云端 HSM 代码签名，直接集成 GitHub Actions 构建来源校验（签发主体显示为 SignPath Foundation），需通过项目活跃度与非恶意软件审核 |
| **Azure Trusted Signing（原 Artifact Signing）** | 商业/独立开发者云原生签名（低月费，告别本地 `.pfx` 轮换） | 通过 Microsoft Entra ID 服务主体在 CI 无文件调用签名，自带 **RFC 3161 时间戳**；**注意**：个人/组织主体验证（Entra Verified ID）存在国家/地区开放范围限制，立项前需核对所在地区资格 |
| **传统 CA 证书 + `signtool.exe`** | 已有企业 OV/EV 证书或云 HSM 的团队 | 证书与私钥仅存于受保护 CI Secret / HSM，签名必须使用 **SHA-256 + 可靠 RFC 3161 时间戳**（确保证书过期后历史安装包依然有效） |

**Windows 打包与 CI 全生命周期冒烟红线**：
- **先过脚本静态语法解析**：打包前对所有 PowerShell 安装/打包脚本跑 AST 语法检查，杜绝引号/编码低级错；
- **便携 ZIP 默认不改系统**：解压即用；用户显式运行安装脚本后才在当前用户范围（`HKCU`）写开始菜单快捷方式与“打开方式”（不强抢系统默认应用），卸载脚本必须精准清理自有 ProgID 与快捷方式且**绝不动用户数据**；
- **MSI 全生命周期实测**：CI 现场跑 **安装 → 跨版本升级 → CLI/功能冒烟 → 卸载零残留**；
- **诚实底线**：未配置证书的构建如实标注未签名，绝不把 SmartScreen 警告描述成签名通过。

---

### 3. Linux（DEB / RPM / 便携 `.tar.gz` / AppImage / Flatpak）

- **双架构矩阵**：至少覆盖 `x86_64`（如 `ubuntu-22.04`）与 `arm64`（如 `ubuntu-22.04-arm`），后台守护进程与无界面 helper 优先校验静态 `musl` 链接以兼容老 glibc 发行版。
- **DEB/RPM 真装真卸冒烟（`pica` / `retty` 实战）**：
  1. `dpkg-deb` 校验版本号与架构字段；
  2. 实装 `sudo apt-get install -y ./dist/*.deb` 并核对 `dpkg-query` 状态；
  3. 跑 `/usr/bin/<app> --version` 与真实功能冒烟；
  4. **重复覆盖安装测试**（验证升级幂等性）；
  5. `sudo dpkg --remove` 后断言二进制符号链接与 `.desktop` 文件清理干净。
- **无 root 便携包安装与故障回滚**：默认安装到 `$HOME/.local`（支持显式绝对前缀），先在目标目录准备好全部新文件，任一步失败自动回滚旧版本；`.desktop` 启动器使用 `Exec=<prefix>/bin/<app> %F`，**严禁经由 Shell 拼接路径**。

---

## 三、防劫持应用内安全更新链（In-App Updater Security Contract）

自动更新器是权限最高的攻击面之一——一旦被中间人劫持、降级或诱导下载恶意包，整台用户机器直接沦陷。参考 `pica` 与 `sakana` 的安全更新设计，立下 **8 条硬红线**：

```mermaid
flowchart LR
    CHK["1. 匿名查稳定版元数据<br/>固定仓库 API · 无Cookie/Token<br/>5s超时 · 256KiB上限 · 拒草稿/预发布"] --> CMP["2. SemVer 比对 + 架构/安装方式精确匹配<br/>缺摘要或精确大小 -> 只给版本页链接"]
    CMP --> DL["3. 用户确认后下载<br/>仅允许固定仓库与官方资产单次 HTTPS 跳转<br/>体积上限 + 边下边算 SHA-256 / EdDSA"]
    DL -->|"校验失败"| ABORT["删除临时文件并报明确错误码"]
    DL -->|"校验通过"| OPEN["4. 落盘并再次复验摘要<br/>交系统打开安装包或定位目录<br/>绝不静默替换进程或盲跑脚本"]
```

1. **最小隐私查询**：更新检查只请求本仓库公开稳定版接口，不携带 Token、Cookie、文档名或路径；启动自动检查默认关闭或受 24 小时冷却与失败退避保护。
2. **严格过滤版本与来源**：按 SemVer 比对（忽略构建元数据），拒绝 draft、prerelease 与域名不匹配的资产地址；仅允许一次指向官方下载域名的 HTTPS 跳转，禁止降级 HTTP。
3. **强制校验元信息齐全**：缺少精确架构包、文件大小或官方 SHA-256 / EdDSA 签名时，降级为仅展示发布说明页，不开启应用内下载。
4. **有界流式验签**：设置单包体积上限（如 512 MiB），下载过程边写临时文件边计算摘要，校验通过后才原子移入最终路径；遇到同名不同内容文件必须提示改选目录，绝不静默覆写。
5. **打开前二次复验，拒绝静默热替换**：点击“打开安装包”前重新核对一次文件摘要；对非 Sparkle/受管更新通道，不静默替换运行中二进制、不自动执行下载下来的脚本。
6. **若使用 Sparkle 等自动更新框架**：必须使用独立 **EdDSA 私钥**签发 `appcast.xml`（验证 `sparkle:edSignature=` 存在），且 `appcast.xml` 永远在所有 DMG 上传完后最后发布。
7. **提供机器可读 CLI 更新契约**：如 `app update --json` 默认只查询不写盘，显式传入 `--download <DIR>` 才下载校验并返回 `verified_download` 路径与确定性错误码。
8. **凭据零入库与零日志红线**：Apple `.p8`、Developer ID 证书、Windows 签名凭据、Sparkle EdDSA 私钥、GPG 私钥、Homebrew Tap Token 一律只放受保护 CI Secrets 或硬件钥匙串，绝不写入 Git、测试夹具、构建产物或 CI 日志。

---

> 至此，**`graph-harness` 全套 13 篇原则（Part I 架构与图化 → Part II 反水测试引擎 → Part III 全栈质量防线 → Part IV AI Agent 与发版运维）** 形成完整闭环。回到总览入口：[首页与全景导航](index.md) · [逻辑总览与 3 分钟上手](getting-started.md)
