# fm24-tool

项目说明、文件结构与阅读顺序见 `README.md`。

- **修改后验证**：debug 构建、测试和 rustdoc 全部通过且无警告。
- **禁止 release**：本地只用 debug 构建。
- **自动提交**：验证通过后提交到当前分支，不自动推送；不提交 `target/` 或临时文件。
- **自动更新 README**：代码、行为或流程变更后同步更新 `README.md`。
- **遵循官方**：遵循 Rust Style Guide（https://doc.rust-lang.org/style-guide/）与 rustfmt 默认风格。
- **命名规则**：类型和枚举变体用 `UpperCamelCase`，字段、函数、变量、模块和宏用 `snake_case`，常量用 `SCREAMING_SNAKE_CASE`；详见 Rust Style Guide Names（https://doc.rust-lang.org/style-guide/advice.html#names）与 Rust API Guidelines（https://rust-lang.github.io/api-guidelines/naming.html）。
- **Clippy**：遵循默认 lint（https://rust-lang.github.io/rust-clippy/master/），警告应修复而非忽略。
- **测试独立成文件**：测试放对应 `tests.rs`，不写内联 `mod tests`。
- **模块组织**：不使用 `mod.rs`。
- **上游只读**：`upstream/fm-editor/` 只通过 `#[path]` 引用，不修改、不处理其格式化和警告。
- **格式化范围**：只格式化本项目 `src/` 文件，不做仓库级格式化。

许可证 GPL-3.0-or-later。
