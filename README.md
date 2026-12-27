# fm24-tool

## 代码阅读顺序

建议沿着一次真实读取链路阅读，从程序入口走到内存字段和网页展示：

1. **`src/main.rs`**：程序入口。初始化 `env_logger`（我们的日志输出到 stdout），声明 `game`、`tool` 两个模块，并把上游模块重导出到 crate 根，最后调用 `tool::run()`。上游检测日志和 panic 信息按默认输出到 stderr。
2. **`src/tool.rs`**：工具模块入口。启动后台刷新线程和本地网页服务。
3. **`src/tool/monitor.rs`**：后台监控。启动线程立即通过 `Session` 读取一次，此后每 10 秒复用同一进程读取并更新共享的 `SnapshotState`；状态分为 `Loading`、`Ready { club_name, player_count, lineup, position_differences, sell_players, players }`、`Failed { error }`，其中 `player_count` 为全部受控球员人数，`lineup` 为会话生成的候选阵容，`position_differences` 为各位置平均预期 PA 及其减去去重后阵容整体平均预期 PA 的差值（升序），`sell_players` 为待卖球员，`players` 为从会话得到的可提升 CA 球员，并通过 serde 支持接口序列化。
4. **`src/tool/web.rs`**：本地 HTTP 服务。监听 `127.0.0.1:8080`，启动后自动用系统默认浏览器打开主页；提供主页、`/pico.min.css` 样式表和 `GET /api/snapshot` 接口。
5. **`assets/index.html`**：网页前端。使用 Pico CSS，每 10 秒请求 `/api/snapshot`，展示所控俱乐部名称及全部受控球员人数；从上到下依次显示“买人位置”表格（显示位置平均预期 PA 及其与阵容整体平均预期 PA 的差值，按差值升序）、“待卖球员”（按年龄降序）、“候选阵容”与“可提升球员”，四张表分别放在带标题的卡片中（待卖球员、候选阵容与可提升球员的列均与球员表格相同，“候选阵容”位置显示为 `DC1` 这类场上位置加序号并按位置排序，“可提升球员”包含 CA 上限、预期 CA 和预期 PA 列），页面边距紧凑，表格区域限制高度并可滚动，并显示连接状态或错误信息。
6. **`src/game.rs`**：游戏模块入口与领域模型。声明 growth、lineup、memory、offsets、session、squad、upstream 子模块并公开 `Session`、`LineupPlayer`、`PositionDifference`，定义 `ClubData` 读取结果结构体；定义 `Player`，`loaned_out` 字段记录是否被租借到所控俱乐部之外（不参与序列化），`ca_limit` 字段在 `Player::new` 中按年龄计算（低于 `AGE_70` 为 PA 的 70%，低于 `AGE_80` 为 80%，低于 `AGE_90` 为 90%，低于 `AGE_100` 为 PA，达到 `AGE_100` 为当前 CA，百分比向下截断），`pa_expected` 字段保存预期 PA（按 `CA + min(年龄差 * 12 * CA_MONTHLY_GROWTH, 30)` 向下截断且不超过 PA），`ca_expected` 字段保存预期 CA（按 `CA + min(年龄差 * 12 * CA_MONTHLY_GROWTH, 10)` 向下截断且不超过 PA），年龄差使用 `AGE_100 - 年龄` 且不小于 0，四个年龄阈值使用文件顶部常量（`AGE_100`、`AGE_90`、`AGE_80`、`AGE_70`），每月 CA 增长量为 2（`CA_MONTHLY_GROWTH`），`can_grow_ca` 判断下月 CA 加 2 后是否同时严格小于年龄上限与全队最高 CA；`sort_players` 按预期 CA 降序、预期 PA 降序、姓名升序排序；并重导出只读上游模块。
7. **`src/game/session.rs`**：进程会话与俱乐部读取流程。`Session::attach` 只附加一次运行中的 `fm.exe`，当前仅支持上游已记录且指纹固定的 FM24 Epic 构建（`FM24_EPIC`），并记录当前游戏日期与读档次数，后续每次刷新复用同一个 `FmProcess` 读取；读取失败时由监控线程清空会话，下次刷新再重新附加。`Session::read_club` 复用会话中的进程，沿主教练根指针和指针数组定位人类主教练，再经上游 `resolve_sub_ptr` 解析所属俱乐部，读取 `c_full_name` 并返回俱乐部全名、候选阵容与可提升 CA 的球员；读取全部球员后记录其人数作为全部受控球员人数，先调用 `lineup::build_lineup` 根据排除租借在外后的球员生成候选阵容，调用 `lineup::position_differences` 计算各位置平均预期 PA 与去重后阵容整体平均预期 PA 的差值（升序），并调用 `lineup::find_sell_players` 根据年龄与候选阵容筛选待卖球员（同样排除租借在外的球员），再按 `Player::can_grow_ca`（传入全队最高 CA）筛选出 `growable_players` 作为可提升球员集合，随后调用 `growth::check_progress` 判断读档次数与月份变化：读档时重置月份基准、本次不提升 CA；月份推进 1 个月时调用 `growth::raise_players_ca` 将可提升球员 CA +2 并输出日志，本次直接返回提升后的 `growable_players`（CA 已 +2，预期值不重算），下次刷新再按 `Player::can_grow_ca` 筛选，其他次数或月份变化报错；最后更新日期基准并返回包含俱乐部全名、全部球员人数、候选阵容、位置平均预期 PA 差值、待卖球员、可提升球员的 `ClubData`。
8. **`src/game/lineup.rs`**：候选阵容、位置差值统计与待卖球员筛选。`build_lineup` 根据排除租借在外后的球员按 1GK、1DL、2DC、1DR、2DM、1AML、1AMC、1AMR、1ST 挑选，GK 固定 2 个空位，其他位置空位数为人数 * 2 + 2；每个位置先选预期 CA 最高的球员（门将 1 人、其他位置 2 * 首发人数 人），再从剩余候选里选满预期 PA 最高的球员（门将 1 人、其他位置 2 人）；同一球员可出现在多个位置；返回带位置序号（如 `DC1`）与完整球员数据的行，按位置顺序排列。`position_differences` 先对未租借在外的阵容球员按地址去重并计算整体平均预期 PA，再对每个位置计算未租借在外阵容球员的平均预期 PA 及其减去整体平均值的差值，按差值升序返回，没有球员的位置省略。`find_sell_players` 排除租借在外的球员，将达到 `AGE_90` 且预期 PA 低于候选阵容最低预期 PA 的球员标记为待卖；结果按年龄降序排列，候选阵容为空时没有待卖球员。
9. **`src/game/growth.rs`**：球员成长与读档检测模块。`read_save_mark` 读取当前读档次数（读取失败时报错，次数为 0 是有效初始值）；`check_progress` 比较读档次数和游戏年月，读档次数只能增加 1，月份只能同月或推进 1 个月（含跨年），否则报错，返回 `Unchanged`、`Reloaded` 或 `MonthAdvanced`；`raise_players_ca` 只接收可提升球员，将 CA 提升 2 并写回游戏内存、回读校验，仅更新内存中的 CA，不重算预期 CA 与预期 PA。
10. **`src/game/squad.rs`**：球员读取与日期计算。从俱乐部自有球队和关联球队的球员指针数组读取全部球员，按 vtable 识别类别并跳过虚拟球员；统一按类别计算的人员信息块位移读取 `size + shift` 字节，切出对象开头的球员部分和后移的人员信息块，解析 CA、PA、位置熟悉度、姓名与生日并计算 CA 上限、预期 CA 与预期 PA；读取球员当前球队指针（`PLAYER_TEAM_OFFSET`）及其所属俱乐部指针（`TEAM_CLUB_OFFSET`），若当前俱乐部不属于所控俱乐部及关联球队的俱乐部集合则标记 `loaned_out`；`calendar_date` 将游戏内年内第几天换算为公历日期，`decimal_age` 用出生至今天数除以 365.25 并向下截断到一位小数得到年龄；最后按预期 CA、预期 PA 降序及姓名升序排序。
11. **`src/game/memory.rs`**：内存读写基础函数。提供 `read_bytes`、`write_bytes`、`read_u16`、`read_u64` 和指针数组读取 `read_pointer_vector`。
12. **`src/game/offsets.rs`**：全部偏移常量。模块级常量汇总主教练、俱乐部名字段、俱乐部球队、关联球队、球队球员、球员 vtable、球员结构体读取长度、球员字段、球员当前球队及球队所属俱乐部偏移、位置字段、属性窗口偏移及读档次数偏移；其中 schema 字段值、结构体长度、位置字段表及球员当前球队/球队所属俱乐部偏移由 `tests.rs` 校验与上游 FM24 布局一致，未覆盖或与实机不一致的偏移放在这里。
13. **`src/game/upstream.rs`**：用 `#[path]` 原样引入 `upstream/fm-editor` 所需模块，不修改上游内容，并在 rustdoc 中隐藏。
14. **`upstream/fm-editor/`**：只读上游代码，仅在核对进程附加、schema 偏移、子记录解析或名称读取实现时查看。

## 持续集成

GitHub Actions 工作流 `.github/workflows/ci.yml` 在 Windows runner 上依次执行 `src/` 的 rustfmt 检查、debug 构建、测试、rustdoc（警告视为错误）和项目代码 Clippy（排除只读上游代码），在每次 push 和 pull request 时运行。
