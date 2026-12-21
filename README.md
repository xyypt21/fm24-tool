# fm24-tool

读取运行中的 FM24 人类主教练所控俱乐部及全部球员（含二队/B 队），提供本地网页展示，并在游戏内月份推进时按设置提升球员 CA。

- **球员信息**：姓名、位置、年龄、CA/PA、预期 CA/PA 与 CA 阈值。
- **CA 成长**：每月按 `ca_gain`（默认 1）提升，不超过年龄阈值；低于三档阈值年龄（默认 18/20/22）时阈值为 PA 的 70%/80%/90%，低于年龄上限（默认 24）时为 PA 的 100%，达到上限后为当前 CA。只有月份真正推进时才写回内存并回读校验；检测到读档会重置月份基准。
- **位置表**：按 15 个位置各自人数（默认 11 人阵型，总人数必须为 11）独立筛选球员，入选规则为预期 CA 降序、预期 PA 降序、姓名升序，最后一名取剩余球员中预期 PA 最高者。
- **设置**：年龄上限、三档阈值年龄、每月增量与位置人数均可在网页修改，保存在 `%APPDATA%\fm24-tool\settings.toml`。
- **运行方式**：仅支持 Windows / FM24，访问 `http://127.0.0.1:8080` 并自动打开浏览器；后台线程每 10 秒检查一次，关闭页面不影响监控。

## 建议阅读顺序

依赖方向为 `fm24-tool` → `fm24-game` → `fm24-core`，建议按 `fm24-core` → `fm24-game` → `fm24-tool` 的顺序逐个 crate 阅读。

### 1. `fm24-core`（纯领域逻辑，不依赖 Windows、进程或 HTTP）

1. **`crates/fm24-core/src/lib.rs`**：crate 入口，声明模块并重导出模型、设置、位置字段与位置表接口，先从这里看整体公开 API。
2. **`crates/fm24-core/src/model.rs`**：核心数据结构与成长计算。
   - `Player`：姓名、位置、CA/PA、年龄、`expected_ca`、`limit_ca`、`expected_pa` 与下月提升结果 `new_ca`；`new` 按全局设置计算全部派生值，`write` 应用一次提升并复用同一套派生值计算。
   - `Settings`：用户设置的数据结构（年龄阈值、每月增量、位置人数）。
   - `CURRENT_SETTINGS` / `current_settings`：全局当前设置；启动时和每轮刷新时由 `reload_settings` 读取设置文件，保存设置后不立即更新，下一轮刷新生效。
   - `PositionTableRow`、`Table`、`Snapshot`、各表名称与表头常量，以及 `sort_players`（CA 降序、PA 降序、姓名升序）。
3. **`crates/fm24-core/src/settings.rs`**：`Settings` 的默认值（读取 `assets/settings.toml`）与范围校验（年龄、增量、球队位置人数）；`reload_settings` 读取设置文件并更新全局当前设置（启动与每轮刷新调用），`read_settings` 在文件缺失、解析失败或值无效时用默认设置重新生成并写回，`write_settings` 原子写入设置文件；用户设置以 TOML 格式保存在 `%APPDATA%\fm24-tool\settings.toml`。
4. **`crates/fm24-core/src/positions.rs`**：上游 schema 的 15 个位置字段键与显示缩写及固定顺序，供设置校验、球员读取与位置表共用。
5. **`crates/fm24-core/src/lineup.rs`**：`build_position_table`，按 `team_positions` 为每个启用位置独立筛选球员，生成带空位数、姓名、年龄与预期 CA/PA 的位置表行。
6. **单元测试**：`crates/fm24-core/src/model/tests.rs`（年龄阈值、`new_ca`/`write`、派生值与表头）、`settings/tests.rs`（设置与球队位置校验）、`lineup/tests.rs`（空位数、排序与筛选规则）。

### 2. `fm24-game`（FM24 内存访问与刷新编排）

1. **`crates/fm24-game/src/lib.rs`**：游戏库入口，导出 `Session`，并把只读上游模块重导出到 crate 根以供 `#[path]` 引入的源码使用。
2. **`crates/fm24-game/src/upstream.rs`**：用 `#[path]` 原样引入 `upstream/fm-editor` 所需模块，不修改上游内容，并标记为 `#[doc(hidden)]`。
3. **`crates/fm24-game/src/offsets.rs`**：本项目补充的内存偏移常量（主教练根指针、球队/球员数组、球员类别与读档检测等），上游 schema 未覆盖或与实机不符的偏移放在这里。
4. **`crates/fm24-game/src/game.rs`**：`Session` 编排。`attach` 附加 `fm.exe`、校验版本并记录当前游戏月份与读档次数；`refresh` 读取日期与俱乐部球员、每轮重新加载全局设置、生成可提升球员预览、检测读档与月份推进、调用提交流程并同步提升后的球员、构建位置表并返回 `Snapshot`。
5. **`crates/fm24-game/src/game/memory.rs`**：内存读写基础函数、指针数组读取、schema 字段偏移查询与读档次数读取，供主教练、球员与日期模块共用。
6. **`crates/fm24-game/src/game/date.rs`**：游戏内日期转换为日历日期、判断月份是否恰好推进 1 个月（异常变化报错）以及按游戏内日期计算保留一位小数的年龄。
7. **`crates/fm24-game/src/game/manager.rs`**：沿主教练根指针定位人类主教练，按主教练 → employment → team → club 读取所控俱乐部全名，再委托 `squad` 读取全部球员。
8. **`crates/fm24-game/src/game/squad.rs`**：遍历俱乐部自有球队与关联球队（二队/B 队），按对象 vtable 区分普通球员、球员兼职员与虚拟球员并跳过占位对象；读取姓名、生日、CA/PA、15 个位置熟悉度（仅保留熟练度 ≥ 15 的位置并按熟悉度降序排列），构造 `Player` 并对重复球员报错。
9. **`crates/fm24-game/src/game/growth.rs`**：`preview_players` 按 `new_ca` 筛选可提升球员并排序生成快照；`raise_players_ca` 调用 `Player::write` 提升 CA，写回游戏内存、回读校验并重新排序。
10. **单元测试**：`crates/fm24-game/src/game/date/tests.rs`，覆盖日期换算、月份推进与年龄计算。

### 3. `fm24-tool`（可执行程序与界面）

1. **`crates/fm24-tool/src/main.rs`**：初始化日志并启动 `web::serve()`，服务启动失败时记录错误并退出。
2. **`crates/fm24-tool/src/monitor.rs`**：启动后台监视线程，每 10 秒刷新一次共享快照；复用 `Session`，任何读取失败都会丢弃会话并在下轮重试；只在错误内容变化时记录日志。
3. **`crates/fm24-tool/src/web.rs`**：启动 `127.0.0.1:8080` 上的本地 HTTP 服务并自动打开浏览器；提供主页、静态样式、`/api/snapshot` 快照接口与 `/api/settings` 设置读写接口，处理 JSON 编码与错误响应。
4. **`assets/index.html`**：网页界面，每 10 秒轮询 `/api/snapshot`，按接口返回的表格名称与表头渲染可提升球员表与位置表，并在年龄阈值、增量或位置人数变化时自动保存设置；`assets/pico.min.css` 为其样式表。

### 4. 其他

- **`AGENTS.md`**：参与维护或二次开发前阅读的协作约定。
- **`upstream/fm-editor/`**：上游只读 submodule，仅在需要核对字段偏移或进程检测逻辑时查看，不要修改。

## 构建与运行

```powershell
cargo run                                  # 启动网页服务
cargo test --workspace                     # 运行全部单元测试
cargo doc --workspace --no-deps --document-private-items --open
```

rustdoc 生成在 `target/doc/`（`fm24_core`、`fm24_game`、`fm24_tool`）；上游代码不参与文档生成。本地请使用 debug 构建，不要执行 `cargo build --release`。

## HTTP 接口

默认监听 `127.0.0.1:8080`，后台线程每 10 秒刷新一次，网页通过接口只读快照、读写设置：

- `GET /api/snapshot`：返回最新快照，包含俱乐部、游戏日期、`total_players`，以及 `player_table`（可提升球员）和 `position_table`（位置表）；接口不修改游戏内存，读取失败时返回错误信息。
- `GET /api/settings`：读取当前全局设置，返回 `max_age`、`age_young`、`age_mid`、`age_old`、`ca_gain` 与 `team_positions`（15 个位置的映射）。
- `POST /api/settings`：校验并写入设置文件，无效值或写入失败时恢复默认设置；不立即修改运行中的全局设置，后台下一轮刷新（10 秒内）重新加载后生效。

默认输出 `info` 级别日志；后台读取失败只在错误内容变化时记录一次。
