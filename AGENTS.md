# AGENTS.md

本仓库维护 `cyber-fishing` 的 **graph-harness** 工程设计与测试方法论文档、可安装 Skill、模板及最小可运行示例。

## 写作与维护红线

1. **说人话，禁黑话**：任何专业概念首次出现都必须先用大白话讲清“解决什么问题”，再在括号内给出英文标准术语，禁止堆砌名词。
2. **有图就画图，有原则必配真例子**：每篇核心文档必须配合法的 Mermaid 图（含括号或特殊字符的标签一律用双引号包裹）以及正/反真实案例。
3. **代码与脚本必须实跑通过**：修改 `examples/` 或 `templates/` 后必须运行验证并保持全绿：
   - `cargo test --manifest-path examples/rust-minimal-walker/Cargo.toml`
   - `python3 -m unittest discover -s templates -p 'test_*.py' -v`
4. **保持精简**：本文件只做地图与红线，不把文档全文抄进这里。

## 目录索引

- `docs/`：5 篇核心方法论文档（总原则 → 建图 → 图上行走与不变量 → 双覆盖率与变异 → 分级落地）
- `skills/graph-harness/SKILL.md`：面向 AI 编程助手的极简原生 Skill
- `templates/`：新项目可拷贝的 `AGENTS.md` 与覆盖率棘轮脚本
- `examples/rust-minimal-walker/`：零依赖可运行 Rust 最小图行走与自动缩减示例
