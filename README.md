# fm24-tool

当前 `rebuild` 分支从内存读取开始逐步重建。

## 当前进度

- `fm24-game`：附加运行中的 FM24，沿主教练 → employment → team → club 指针链读取所控俱乐部全名。
- `fm24-tool`：命令行运行并输出所控俱乐部名称；后续迁入球员、成长、监控和网页。

## 代码阅读顺序

建议沿着一次真实读取链路阅读，从程序入口走到内存字段：

1. **`crates/fm24-tool/src/main.rs`**：程序入口。调用 `read_controlled_club_name()` 并把结果打印到终端。
2. **`crates/fm24-game/src/lib.rs`**：游戏库入口。声明模块并公开 `read_controlled_club_name`，同时把只读上游模块重导出到 crate 根供 `#[path]` 源码使用。
3. **`crates/fm24-game/src/manager.rs`**：业务读取流程。附加 `fm.exe` 并校验 FM24 版本，通过 `MANAGER_ROOT` 和主教练指针数组定位人类主教练，再经上游 `resolve_sub_ptr` 解析所属俱乐部，最后读取 `c_full_name` 并返回俱乐部全名。
4. **`crates/fm24-game/src/memory.rs`**：内存读取基础函数。提供带溢出检查的 `checked_add`、`read_u64`、指针数组读取 `read_pointer_vector` 和 schema 字段偏移查询 `lookup_schema_offset`。
5. **`crates/fm24-game/src/offsets.rs`**：本项目补充的内存偏移常量。目前包含主教练根指针 `MANAGER_ROOT` 与主教练指针数组起止偏移；上游 schema 未覆盖或与实机不一致的偏移放在这里。
6. **`crates/fm24-game/src/upstream.rs`**：用 `#[path]` 原样引入 `upstream/fm-editor` 所需模块，不修改上游内容，并在 rustdoc 中隐藏。
7. **`upstream/fm-editor/`**：只读上游代码，仅在核对进程附加、schema 偏移、子记录解析或名称读取实现时查看。

依赖方向：`fm24-tool` → `fm24-game` → `fm24-core`。

## 各 crate 作用

- **`crates/fm24-core`**：领域模型、设置与位置表，目前只有最小入口，待实现。
- **`crates/fm24-game`**：FM24 进程附加与内存读取，负责从游戏内存解析对象地址和字段。
- **`crates/fm24-tool`**：可执行程序入口，后续加入后台监控、本地网页与设置界面。

## 单元测试

- `crates/fm24-game/src/upstream.rs` 引入的上游模块自带测试，运行 `cargo test --workspace` 可一并验证。
- 本项目自定义逻辑的测试随功能迁入后逐步补充。
