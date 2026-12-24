# fm24-tool

项目说明、文件结构与阅读顺序见 `README.md`。

- **自动提交**：每次完成代码或文档修改并验证后，自动执行 `git add` 和 `git commit`（提交信息简洁说明改动）；不要提交 `target/` 或临时文件。
- **自动构建**：完成修改后执行 `cargo build --workspace`（debug 构建），确保编译通过。
- **自动生成 rustdoc**：完成修改后执行 `cargo doc --workspace --no-deps --document-private-items`，确保文档可生成且无警告；产物位于 `target/doc/`，不提交。
- **单元测试单独成文件**：测试代码放到对应的 `tests.rs` 文件，不要写在实现文件里的内联 `mod tests` 中。
- **函数抽取与内联**：以可读性为准——同一段逻辑出现 2 次及以上时抽成函数；单次使用的私有辅助函数若只是简单表达式或单个调用，直接内联，不加薄包装层；单次使用但内联后明显更难读的较长逻辑可保留为函数。
- **函数命名**：使用动词或“动词 + 名词”（如 `refresh`、`read_save_mark`、`raise_players_ca`）；判断/查询可用 `is`、`has`、`can` 等前缀（如 `is_valid`、`can_play`）；避免纯名词短语（如 `schema_offset`、`state_json`）。`new`、trait 实现、`main` 及测试函数除外。
- **避免单函数文件**：一个代码文件不能只包含一个函数；只有一个函数时合并到相关模块文件（入口文件 `main.rs` 以及只含常量、类型或重导出的定义文件除外）。
- **不要修改上游**：`upstream/fm-editor/` 为 git submodule，只通过 `#[path]` 引用。
- **不使用 `mod.rs`**：模块入口使用同名 `.rs` 文件（如 `game.rs` 配合 `game/` 目录），不创建 `mod.rs`。
- **格式化范围**：只格式化本项目各 crate 的 `src/`（`crates/*/src/`）下的文件——逐个对 `.rs` 文件运行 rustfmt，并启用 `skip_children` 避免跟随模块进入上游；不要执行仓库级 `cargo fmt` / `cargo fmt --check`，它们会沿 `#[path]` 检查甚至改写 `upstream/` 子模块。
- **上游警告不处理**：上游代码的 rustfmt / clippy 警告属于上游风格或工具链版本差异，不要为消除警告修改上游。
- **本地不要 `cargo build --release`**；用 debug 构建 / `cargo run` 验证。
- 许可证 GPL-3.0-or-later。
