# fm24-tool

项目说明、文件结构与阅读顺序见 `README.md`。

- **自动提交**：每次完成代码或文档修改并验证后，自动执行 `git add` 和 `git commit`（提交信息简洁说明改动）；不要提交 `target/` 或临时文件。
- **自动构建**：完成修改后执行 `cargo build`（debug 构建），确保编译通过。
- **自动生成 rustdoc**：完成修改后执行 `cargo doc --no-deps --document-private-items`，确保文档可生成且无警告；产物位于 `target/doc/`，不提交。
- **单元测试单独成文件**：测试代码放到对应的 `tests.rs` 文件，不要写在实现文件里的内联 `mod tests` 中。
- **不要修改上游**：`upstream/fm-editor/` 为 git submodule，只通过 `#[path]` 引用。
- **本地不要 `cargo build --release`**；用 debug 构建 / `cargo run` 验证。
- 许可证 GPL-3.0-or-later。
