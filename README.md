# fm24-tool

## 代码阅读顺序

建议沿着一次真实读取链路阅读，从程序入口走到内存字段：

1. **`crates/fm24-tool/src/main.rs`**：程序入口。调用 `read_controlled_club_name()` 并把结果打印到终端。
2. **`crates/fm24-game/src/lib.rs`**：游戏库入口。声明模块并公开 `read_controlled_club_name`，同时把只读上游模块重导出到 crate 根供 `#[path]` 源码使用。
3. **`crates/fm24-game/src/manager.rs`**：业务读取流程。附加 `fm.exe` 并校验 FM24 版本，取 `fm.schemas()` 调用 `Offsets::new` 汇总本轮偏移，沿主教练根指针和指针数组定位人类主教练，再经上游 `resolve_sub_ptr` 解析所属俱乐部，最后按俱乐部全名偏移读取 `c_full_name` 并返回俱乐部全名。
4. **`crates/fm24-game/src/memory.rs`**：内存读取基础函数。提供带溢出检查的 `checked_add`、`read_u64` 和指针数组读取 `read_pointer_vector`。
5. **`crates/fm24-game/src/offsets.rs`**：全部偏移来源。`Offsets` 结构体汇总主教练根指针、主教练指针数组、主教练身份块位移与俱乐部全名字段偏移；`Offsets::new` 只接收 `&'static ReleaseLayout`，从补充常量和上游 schema 填充字段，未覆盖或与实机不一致的偏移放在这里。
6. **`crates/fm24-game/src/upstream.rs`**：用 `#[path]` 原样引入 `upstream/fm-editor` 所需模块，不修改上游内容，并在 rustdoc 中隐藏。
7. **`upstream/fm-editor/`**：只读上游代码，仅在核对进程附加、schema 偏移、子记录解析或名称读取实现时查看。
