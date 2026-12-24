# fm24-tool

项目说明、文件结构与阅读顺序见 `README.md`。

## 项目概览

- **定位**：仅支持 FM24 的本地只读工具，读取所控俱乐部与全部球员，网页展示快照。
- **划分**：`src/game/` 负责游戏模型、读取与偏移，`src/tool/` 负责刷新与网页，`assets/` 存放前端资源。

## 验证与提交

- **修改后验证**：debug 构建、测试和 rustdoc 全部通过且无警告。
- **禁止 release**：本地只用 debug 构建。
- **自动提交**：验证通过后提交并推送到当前分支，不提交 `target/` 或临时文件。

## 编码规范

- **命名**：类型 `CamelCase`、函数/变量/模块 `snake_case`、常量 `SCREAMING_SNAKE_CASE`；函数名用动词结构，判断可用 `is`/`has`/`can`。
- **错误处理**：可失败函数返回 `anyhow::Result`，用 `?` 传递并补充上下文，外部数据不用 `unwrap`/`expect`。
- **文档与格式**：模块和 `pub(crate)` 项写 `///`；遵循 Rust Style Guide、API Guidelines、Clippy 和 rustfmt 默认风格。
- **保持简单**：优先标准库和已有依赖，导入按标准库、外部 crate、本项目模块分组。

## 测试要求

- **测试独立成文件**：测试放对应 `tests.rs`，不写内联 `mod tests`。
- **测试命名**：描述行为和预期结果，修改关键逻辑时补测试。

## 项目约定

- **模块组织**：不使用 `mod.rs`，用同名 `.rs` 配同名目录；过短且相关的文件应合并。
- **偏移集中**：所有偏移放 `src/game/offsets.rs`，用 `Offsets::new()` 读取上游 FM24 布局，不用 TOML，不做溢出检测。
- **进程只附加一次**：刷新时复用会话；快照用 `ArcSwap` 共享，状态用 `SnapshotState` 枚举序列化。

## 上游与格式化

- **上游只读**：`upstream/fm-editor/` 只通过 `#[path]` 引用，不修改、不处理其格式化和警告。
- **格式化范围**：只格式化本项目 `src/` 文件，不做仓库级格式化。

许可证 GPL-3.0-or-later。
