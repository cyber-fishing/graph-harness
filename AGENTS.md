# AGENTS.md

本仓库维护 `cyber-fishing` 的 **graph-harness** 工程思路与测试判据手册、原生 AI Skill、可裁剪的协作模板，以及直接以 `docs/` 为唯一真源的 VitePress 文档站。

## 写作与维护红线

1. **给思路和判据，不绑死具体实现**：本仓库保持语言无关、零维护债，**不引入示例代码仓库、语言框架或业务测试脚本**；文中出现的工具名一律作为可选参考实现，由各业务项目的 AI 按自身语言现场落地（`website/` 仅作 VitePress 文档站构建壳，不复制正文）。
2. **说人话，禁黑话**：任何专业概念首次出现都必须先用大白话讲清“解决什么问题”，再在括号内给出英文标准术语，禁止堆砌名词。
3. **重实战、写清代价、定期做减法**：每条建议须来自真实项目或一线公开标杆，明确适用规模与不适用边界；定期清理过时工具细节与重复表述，防止文档膨胀。
4. **构建零断链与目录零漂移**：改动 `docs/` 或 `website/` 后必须确认 `cd website && npm run docs:build` 与 Mermaid/导航一致性校验全绿（PR 由 `.github/workflows/docs-check.yml` 机械守护）。

## 目录索引（5 篇底座心法 + 9 篇专题参考，严格 `01` → `14` 顺排）

- `docs/`（唯一文档真源）：
  - 入口：`index.md`（文档站首页）· `getting-started.md`（逻辑总览与 3 分钟落地指南）· `public/graph-harness.svg`
  - **Part I · 底座心法（必读）**：`01`（切分不变/可变）→ `02`（程序画图与节点四要素）
  - **Part II · 底座心法（必读）**：`03`（随机行走与反水测试铁律）→ `04`（双覆盖率、种 Bug 自证与防共谋）→ `05`（分级落地保速度）
  - **Part III · 专题参考（按需）**：`06`（UI 五维审计与 Playwright 改造）→ `07`（真实猎虫账本与业界经验）→ `08`（机械架构治理、契约零漂移与反 Flaky）→ `09`（CI 分层、字节级 Fuzz、性能内存与安全权限）→ `10`（跨版本升级、DB 迁移、真机接缝与反“AI 味”UX 减法）
  - **Part IV · 专题参考（按需）**：`11`（LLM Agent 工具调用、Evals 与 OTel 可观测性）→ `12`（macOS 交叉编译、上游 Canary 与 Dependabot）→ `13`（多平台打包、签名公证、SLSA 溯源与防劫持更新）→ `14`（超大规模仓库的 PR 治理、CI 架构与 DevOps 实战）
- `website/`：VitePress 文档站极简配置与主题壳（直接读取 `../docs`）
- `.github/workflows/`：`docs-check.yml`（PR 无密钥自检）· `docs-site.yml`（`main` 自动发布 Pages）
- `skills/graph-harness/SKILL.md`：面向 AI 编程助手的诊断式原生 Skill
- `templates/AGENTS.md`：新项目可按需裁剪的协作红线模板
