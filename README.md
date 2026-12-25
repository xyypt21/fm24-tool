# fm24-tool

## 代码阅读顺序

建议沿着一次真实读取链路阅读，从程序入口走到内存字段和网页展示：

1. **`src/main.rs`**：程序入口。启动时安装简短 panic hook（panic 信息输出到 stdout），初始化 `env_logger`（我们的日志输出到 stdout），声明 `game`、`tool` 两个模块，并把上游模块重导出到 crate 根，最后调用 `tool::run()`。上游检测日志仍按默认输出到 stderr。
2. **`src/tool.rs`**：工具模块入口。启动后台刷新线程和本地网页服务。
3. **`src/tool/monitor.rs`**：后台监控。启动线程立即通过 `Session` 读取一次，此后每 10 秒复用同一进程读取并更新共享的 `SnapshotState`；状态分为 `Loading`、`Ready { club_name, players }`、`Failed { error }`，并通过 serde 支持接口序列化。
4. **`src/tool/web.rs`**：本地 HTTP 服务。监听 `127.0.0.1:8080`，启动后自动用系统默认浏览器打开主页；提供主页、`/pico.min.css` 样式表和 `GET /api/snapshot` 接口。
5. **`assets/index.html`**：网页前端。使用 Pico CSS，每 10 秒请求 `/api/snapshot`，展示所控俱乐部名称、球员表格、连接状态或错误信息。
6. **`src/game.rs`**：游戏模块入口与领域模型。声明 growth、memory、offsets、session、squad、upstream 子模块并公开 `Session`；定义 `Club`（全名 `name`、全部球员 `players`）、`Player` 与排序函数 `sort_players`；同时重导出只读上游模块。
7. **`src/game/session.rs`**：进程会话与俱乐部读取流程。`Session::attach` 只附加一次运行中的 `fm.exe`，校验为上游已记录且指纹固定的 FM24 Steam/Epic 构建（`FM24_STEAM` / `FM24_EPIC`）并记录当前游戏日期，后续每次刷新复用同一个 `FmProcess` 读取；读取失败时由监控线程清空会话，下次刷新再重新附加。`Session::read_club` 复用会话中的进程，沿主教练根指针和指针数组定位人类主教练，再经上游 `resolve_sub_ptr` 解析所属俱乐部，读取 `c_full_name`，交给 `squad` 读取球员，通过 `growth::month_advanced` 判断月份推进并输出日志、更新日期基准，最后返回 `Club`。
8. **`src/game/growth.rs`**：球员成长模块。目前提供月份推进判断 `month_advanced`：同月返回 `false`，恰好下个月返回 `true`（含跨年），其他变化报错；后续 CA 提升逻辑也放在这里。
9. **`src/game/squad.rs`**：球员读取与日期计算。从俱乐部自有球队和关联球队的球员指针数组读取全部球员，按 vtable 识别普通球员、球员兼职员与虚拟球员（跳过虚拟球员）；一次读取 `0x0200..0x0217` 连续区间解析 CA、PA 和 15 个位置熟悉度，姓名和生日取自已读取的球员结构体；`calendar_date` 将游戏内年内第几天换算为公历日期，`decimal_age` 用出生至今天数除以 365.25 并向下截断到一位小数得到年龄；最后按 CA、PA 降序及姓名排序。
10. **`src/game/memory.rs`**：内存读取基础函数。提供 `read_bytes`、`read_u64` 和指针数组读取 `read_pointer_vector`。
11. **`src/game/offsets.rs`**：全部偏移常量。模块级常量汇总主教练、俱乐部名字段、俱乐部球队、关联球队、球队球员、球员 vtable、球员字段、位置字段与连续读取区间偏移；其中 schema 字段值与位置字段表由 `tests.rs` 校验与上游 FM24 布局一致，未覆盖或与实机不一致的偏移放在这里。
12. **`src/game/upstream.rs`**：用 `#[path]` 原样引入 `upstream/fm-editor` 所需模块，不修改上游内容，并在 rustdoc 中隐藏。
13. **`upstream/fm-editor/`**：只读上游代码，仅在核对进程附加、schema 偏移、子记录解析或名称读取实现时查看。

## 持续集成

GitHub Actions 工作流 `.github/workflows/ci.yml` 在 Windows runner 上依次执行 `src/` 的 rustfmt 检查、debug 构建、测试、rustdoc（警告视为错误）和项目代码 Clippy（排除只读上游代码），在每次 push 和 pull request 时运行。
