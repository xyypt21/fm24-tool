# fm24-tool

当前 `rebuild` 分支为从零重写的最小骨架，功能后续逐步迁入。

## 结构

- `crates/fm24-core`：领域模型、设置与位置表（待实现）
- `crates/fm24-game`：FM24 内存读取与俱乐部读取（待实现）
- `crates/fm24-tool`：程序入口、后台监控与本地网页（待实现）
- `upstream/fm-editor`：只读上游 submodule，后续按需通过 `#[path]` 引用

依赖方向：`fm24-tool` → `fm24-game` → `fm24-core`。
