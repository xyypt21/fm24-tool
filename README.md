# fm24-tool

## 代码阅读顺序

建议沿着一次真实读取链路阅读，从程序入口走到内存字段：

1. **`src/main.rs`**：程序入口。声明 `core`、`game`、`tool` 三个模块，并把上游模块重导出到 crate 根，最后调用 `tool::run()`。
2. **`src/tool/mod.rs`**：可执行程序交互入口。当前调用 `game::read_controlled_club_name()` 并把结果打印到终端。
3. **`src/game/mod.rs`**：游戏模块入口。声明 manager、memory、offsets、upstream 子模块并公开 `read_controlled_club_name`，同时重导出只读上游模块。
4. **`src/game/manager.rs`**：业务读取流程。附加 `fm.exe` 并校验 FM24 版本，取 `fm.schemas()` 调用 `Offsets::new` 汇总本轮偏移，沿主教练根指针和指针数组定位人类主教练，再经上游 `resolve_sub_ptr` 解析所属俱乐部，最后按俱乐部全名偏移读取 `c_full_name` 并返回俱乐部全名。
5. **`src/game/memory.rs`**：内存读取基础函数。提供带溢出检查的 `checked_add`、`read_u64` 和指针数组读取 `read_pointer_vector`。
6. **`src/game/offsets.rs`**：全部偏移来源。`Offsets` 结构体汇总主教练根指针、主教练指针数组、主教练身份块位移与俱乐部全名字段偏移；`Offsets::new` 只接收 `&'static ReleaseLayout`，从补充常量和上游 schema 填充字段，未覆盖或与实机不一致的偏移放在这里。
7. **`src/game/upstream.rs`**：用 `#[path]` 原样引入 `upstream/fm-editor` 所需模块，不修改上游内容，并在 rustdoc 中隐藏。
8. **`upstream/fm-editor/`**：只读上游代码，仅在核对进程附加、schema 偏移、子记录解析或名称读取实现时查看。
9. **`src/core/mod.rs`**：领域模型、设置与位置表的预留入口，目前待实现。
