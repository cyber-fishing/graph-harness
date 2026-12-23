# AGENTS.md

本仓库维护 `cyber-fishing` 的 **graph-harness** 全栈工程设计、大规模测试、AI Agent 评测可观测与多平台发布运维原则文档、原生 AI Skill、精简协作模板，以及直接以 `docs/` 为唯一真源的 VitePress 文档站。

## 写作与维护红线

1. **纯原则，不塞业务示例与工具脚本**：本仓库保持语言无关、零维护债，**不引入示例代码仓库、语言框架或业务测试脚本**；把判据、红线和验收标准写透，由各业务项目的 AI 按自身语言现场生成实现（`website/` 仅作 VitePress 文档站构建壳，不复制正文）。
2. **说人话，禁黑话**：任何专业概念首次出现都必须先用大白话讲清“解决什么问题”，再在括号内给出英文标准术语，禁止堆砌名词。
3. **有图就画图，有原则必配真例子**：核心文档配合法的 Mermaid 图（含括号、冒号、斜杠或特殊字符的标签一律用双引号包裹）以及正/反真实案例。
4. **保持克制与构建零断链**：改动 `docs/` 或 `website/` 后必须确认所有相对 Markdown 链接有效，且 `cd website && npm run docs:build` 零断链通过；本文件只做地图与红线，不把文档全文抄进这里。

## 目录索引（4 大板块 · 14 篇原则文档）

- `docs/`（唯一文档真源）：
  - 入口：`index.md`（文档站首页）· `getting-started.md`（逻辑总览与 3 分钟落地指南）· `public/graph-harness.svg`
  - **Part I · 架构底座与程序图化**：`01`（切分不变/可变）→ `02`（程序画图与节点四要素）
  - **Part II · 核心测试引擎与反水测试闭环**：`03`（随机行走与反水测试铁律）→ `04`（双覆盖率、种 Bug 自证与防共谋）→ `05`（分级落地与接缝）
  - **Part III · 全栈质量防线**：`06`（Playwright 与五维 UI 审计改造闭环）→ `07`（真实猎虫账本与业界经验）→ `09`（机械架构治理、契约零漂移与反 Flaky）→ `10`（CI 分层、字节级 Fuzz、性能内存与安全权限）→ `11`（跨版本升级、DB 迁移、真机接缝与反“AI 味”UX 减法）
  - **Part IV · AI Agent 与“活着的项目”发版运维**：`08`（macOS 交叉编译、上游 Canary 与 Dependabot）→ `12`（LLM Agent 工具调用、Evals 与 OTel 可观测性）→ `13`（多平台打包、签名公证、SLSA 溯源与防劫持更新）→ `14`（超大规模仓库的 PR 治理、CI 架构与 DevOps 实战）
- `website/`：VitePress 文档站极简配置与主题壳（直接读取 `../docs`）
- `.github/workflows/docs-site.yml`：GitHub Pages 自动构建发布工作流
- `skills/graph-harness/SKILL.md`：面向 AI 编程助手的原生 Skill
- `templates/AGENTS.md`：新项目可拷贝的一页纸协作红线模板
