# fm24-tool

## 代码阅读顺序

建议沿着一次真实读取链路阅读，从程序入口走到内存字段和网页展示：

1. **`src/main.rs`**：程序入口。声明 `core`、`game`、`tool` 三个模块，并把上游模块重导出到 crate 根，最后调用 `tool::run()`。
2. **`src/tool/mod.rs`**：工具模块入口。启动后台刷新线程和本地网页服务。
3. **`src/tool/monitor.rs`**：后台监控。启动线程立即读取一次，此后每 10 秒调用 `Manager::read()` 并更新共享的 `SnapshotState`；状态分为 `Loading`、`Ready { club_name, players }`、`Failed { error }`，并通过 serde 支持接口序列化。
4. **`src/tool/web.rs`**：本地 HTTP 服务。监听 `127.0.0.1:8080`，启动后自动用系统默认浏览器打开主页；提供主页、`/pico.min.css` 样式表和 `GET /api/snapshot` 接口。
5. **`assets/index.html`**：网页前端。使用 Pico CSS，每 10 秒请求 `/api/snapshot`，展示所控俱乐部名称、球员表格、连接状态或错误信息。
6. **`src/game/mod.rs`**：游戏模块入口。声明 manager、memory、offsets、session、squad、upstream 子模块并公开 `Manager` 与 `Session`，同时重导出只读上游模块。
7. **`src/game/session.rs`**：进程会话。`Session::attach` 只附加一次运行中的 `fm.exe` 并校验 FM24 版本，后续每次刷新复用同一个 `FmProcess` 读取；读取失败时由监控线程清空会话，下次刷新再重新附加。
8. **`src/game/manager.rs`**：业务读取流程。`Manager` 结构体包含人类主教练对象地址 `addr` 与所控俱乐部 `club: Club`；`read_controlled_manager` 调用 `Offsets::new()` 汇总本轮偏移，沿主教练根指针和指针数组定位人类主教练，再经上游 `resolve_sub_ptr` 解析所属俱乐部，读取 `c_full_name` 并交给 `squad` 读取球员，最后组装为 `Club`。
9. **`src/game/squad.rs`**：球员读取流程。从俱乐部自有球队和关联球队的球员指针数组读取全部球员，按 vtable 识别普通球员、球员兼职员与虚拟球员（跳过虚拟球员），读取姓名、位置、CA、PA 与年龄，最后按 CA、PA 降序及姓名排序。
10. **`src/game/memory.rs`**：内存读取基础函数。提供 `read_bytes`、`read_u8`、`read_u16`、`read_u64` 和指针数组读取 `read_pointer_vector`。
11. **`src/game/offsets.rs`**：全部偏移来源。`Offsets` 结构体汇总主教练、俱乐部球队、球队球员、球员 vtable、球员字段与位置字段偏移；`Offsets::new()` 使用上游 FM24 静态布局 `fm24::FM24` 和补充常量填充字段，未覆盖或与实机不一致的偏移放在这里。
12. **`src/game/upstream.rs`**：用 `#[path]` 原样引入 `upstream/fm-editor` 所需模块，不修改上游内容，并在 rustdoc 中隐藏。
13. **`upstream/fm-editor/`**：只读上游代码，仅在核对进程附加、schema 偏移、子记录解析或名称读取实现时查看。
14. **`src/core/mod.rs`**：领域模型入口，导出 `Club`、`Player`、位置字段 `POSITION_FIELDS` 与排序函数 `sort_players`。
15. **`src/core/club.rs`**：俱乐部模型。`Club` 包含俱乐部对象地址 `addr`、全名 `name` 与全部球员 `players`。
16. **`src/core/player.rs`**：球员模型。定义 `Player` 及位置字段表 `POSITION_FIELDS`，并提供按 CA、PA、姓名排序的 `sort_players`。
