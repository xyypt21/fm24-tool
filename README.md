# fm24-tool

当前 `rebuild` 分支从内存读取开始逐步重建。

## 当前进度

- `fm24-game`：附加运行中的 FM24，沿主教练 → employment → team → club 指针链读取所控俱乐部全名。
- `fm24-tool`：命令行运行并输出所控俱乐部名称。

## 结构

- `crates/fm24-core`：领域模型、设置与位置表（待实现）
- `crates/fm24-game`：FM24 内存读取与俱乐部读取
- `crates/fm24-tool`：程序入口（后续加入监控与本地网页）
- `upstream/fm-editor`：只读上游 submodule，通过 `#[path]` 引用

依赖方向：`fm24-tool` → `fm24-game` → `fm24-core`。
