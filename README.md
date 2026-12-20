# fm24-tool

获取运行中的 FM24 人类主教练所控制俱乐部的全名，以及球队球员（含二队/B 队）的姓名、位置、年龄（保留一位小数）、CA、PA、预期 CA（按剩余年龄最多 1 年和每月增量估算）、预期 PA（按剩余年龄最多 3 年和每月增量估算，不超过 PA）。当游戏内月份推进 1 个月时，将所控俱乐部球员 CA 提升设定的每月增量（默认 1），且不超过按年龄计算的 CA 阈值：低于三档阈值年龄（默认 18/20/22 岁）时分别为 PA 的 70%/80%/90%（向下截断），低于年龄上限（默认 24 岁）时为 PA 的 100%，达到或超过年龄上限时为当前 CA（不提升）；阈值保存在 `Player` 中。网页快照每轮只返回按当前增量提升后不超过 CA 阈值的球员（CA 为游戏内实际值），并附带全部球员总数，只有月份真正推进时才提升 CA、写回游戏内存并回读校验；检测到读档时重置月份记录，新档进入下个月才提升。全部所控球员还会按球队位置设置（15 个位置各自的人数，默认 GK 1、DL 1、DC 2、DR 1、DM 2、AML 1、AMC 1、AMR 1、ST 1，其余为 0，总人数必须为 11）生成快照里的 `position_table`：只输出人数大于 0 的位置，非门将位置的空位数为 `2*人数+2`，门将为 2；每个位置独立筛选，球员可以出现在多个位置行中；对每个位置，从全部能踢该位置的球员中按预期 CA 降序、预期 PA 降序、姓名升序取 `空位数-1` 名，再从该位置剩余球员中取预期 PA 最高的一名；每个入选球员各占一行并带年龄，无入选球员的位置保留一行空占位。年龄上限、三档阈值年龄、每月 CA 增量与每个位置的人数可在网页中修改，设置保存在 `%APPDATA%\fm24-tool\settings.json`。
仅支持 Windows，通过本地网页（`http://127.0.0.1:8080`）展示，启动后自动打开浏览器。后台线程持续监视游戏，网页只负责展示；关闭页面不影响月份检测与 CA 提升。

## 目录结构与文件作用

```text
fm24-tool/
├── Cargo.toml              # workspace 配置、共享依赖与 dev 构建配置
├── Cargo.lock              # 依赖版本锁定
├── LICENSE                 # GPL-3.0-or-later 许可证
├── README.md               # 本帮助文档
├── AGENTS.md               # 项目约束与维护说明（给协作者/代理看）
├── assets/
│   ├── index.html          # 网页 GUI 模板（HTML/CSS/JS），每 10 秒轮询接口，按模型返回的表格名称与表头渲染可提升球员表（姓名、位置、年龄、CA、预期 CA、阈值、PA、预期 PA）与位置表（位置、第几位、球员名字、年龄、预期 CA、预期 PA），提供每个球队位置独立的人数输入，修改任一设置后自动保存
│   └── pico.min.css        # Pico CSS 样式表（MIT）
├── crates/
│   ├── fm24-core/          # 纯领域库：模型、设置、位置字段与位置表（无 Windows/进程/HTTP 依赖）
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs      # 领域模块入口，重导出模型、设置、位置字段与位置表构建
│   │       ├── model.rs    # 数据结构：Player（字段公开，new 按当前设置计算 limit_ca、预期 CA、预期 PA 与下月提升后的 new_ca，write 应用提升并同步派生值）、RuntimeSettings（本轮刷新读取设置、更新当前线程设置并提供位置人数与增量）、PositionTableRow（位置、空位数、姓名、年龄、预期 CA/PA）、Table（名称、表头与数据行，表头定义也在模型中）与 Snapshot，以及界面统一的 CA 降序、PA 降序、姓名升序排序
│   │       ├── model/
│   │       │   └── tests.rs # 球员 CA 年龄阈值、new_ca/write 判定、派生值与表格表头的单元测试
│   │       ├── settings.rs # 用户设置：Settings 结构与 read_settings / write_settings，保存年龄上限、三档阈值年龄、每月 CA 增量与球队位置映射、兼容旧版球队位置字符串、读取旧文件时补全并写回完整字段、校验球队位置总人数，失败时用默认值重新生成
│   │       ├── settings/
│   │       │   └── tests.rs # 设置值有效性（年龄范围与顺序、增量范围）与球队位置映射、旧格式兼容的单元测试
│   │       ├── positions.rs # 上游 schema 的 15 个位置字段与显示缩写
│   │       ├── lineup.rs   # 按球队位置各位置独立筛选球员（同一球员可出现在多个位置），生成每个入选球员一行的位置表（位置、空位数、姓名、年龄、预期 CA/PA）
│   │       └── lineup/
│   │           └── tests.rs # 位置表空位数、排序与筛选规则的单元测试
│   ├── fm24-game/          # FM24 内存读取与写入库：进程、偏移、上游适配与刷新编排
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs      # 游戏库入口：导出 Session，并重导出上游模块供 #[path] 内部引用
│   │       ├── offsets.rs  # 上游 schema 未覆盖的 FM24 内存偏移常量（主教练根指针、球队/球员数组、球员类别、读档检测等）
│   │       ├── upstream.rs # 用 #[path] 原样引入 upstream/fm-editor 所需模块
│   │       ├── game.rs    # 游戏编排：会话复用、状态读取，协调月份、读档检查、快照预览与位置表生成
│   │       └── game/
│   │           ├── date.rs # 游戏内日期计算：日历换算、月份推进判断、年龄计算
│   │           ├── date/
│   │           │   └── tests.rs # 日期换算、月份推进与年龄计算的单元测试
│   │           ├── growth.rs # 按 Player.new_ca 筛选可提升球员，以及提升 CA、写内存、回读校验、排序（是否跨月由 game.rs 判断）
│   │           ├── manager.rs # 主教练控制俱乐部：主教练 -> employment -> team -> club，读取名称与全部球员
│   │           ├── memory.rs # 游戏内存读取：基础类型、指针数组、schema 偏移与读档次数（主教练/球队/球员共用）
│   │           └── squad.rs # 球队球员读取：遍历自有球队与关联球队（二队/B 队），读取位置熟悉度，构造原始 Player，重复球员报错
│   └── fm24-tool/          # 可执行程序：入口、后台监听与网页服务
│       ├── Cargo.toml
│       └── src/
│           ├── main.rs     # 程序入口：启动网页服务
│           ├── monitor.rs  # 后台监视线程：定期读取俱乐部状态、检测月份与读档并提升 CA，发布最新结果
│           └── web.rs      # 本地 HTTP 服务：主页、只读 GET /api/snapshot 最新快照、GET/POST /api/settings 读写设置文件
└── upstream/
    └── fm-editor/          # 上游 barak14/fm-editor 的 git submodule（只读，不修改）
```

说明：`fm24-core` 不依赖游戏内存或 Windows API；`fm24-game` 依赖 `fm24-core` 并负责内存访问；`fm24-tool` 依赖两者并组装后台监听与网页服务。

核心流程：`main.rs` 启动 `web::serve()`，网页设置接口只负责读写 `%APPDATA%\fm24-tool\settings.json`（默认年龄上限 24 岁、三档阈值年龄 18/20/22 岁、每月 CA 增量 1），后台每轮刷新时由 `fm24-core` 的 `RuntimeSettings` 从该文件读取设置（旧文件缺少字段或仍是旧格式时会补全并写回完整设置），前后端不共享运行时设置状态。`monitor.rs` 启动后台监视线程，网页只读取最新结果、不访问游戏内存。后台线程在附加成功后复用同一个 `fm.exe` 会话，任何读取失败都会丢弃会话并在下个循环重新附加（主菜单下会持续尝试附加，直到进入存档），内存偏移优先取自上游 schema（人类主教练位移、employment/team/club 子记录、俱乐部全名字段、球员 CA/PA/生日字段等），上游未覆盖或与实机不符的偏移在 `fm24-game` 的 `offsets.rs` 中以常量补充，`fm24-game` 的 `game/manager.rs` 沿主教练指针链定位其控制的俱乐部并读取全名，再由 `game/squad.rs` 遍历俱乐部自有球队及关联球队（二队/B 队）读取球员原始信息，`game/date.rs` 按游戏内日期计算年龄并提供月份推进判断，`game.rs` 先通过 `RuntimeSettings` 读取设置并更新模型当前线程设置，读取球员时 `Player::new` 直接按当前设置计算派生值与 `new_ca`，据此判断跨月与读档、决定是否提升，同时把 `RuntimeSettings` 提供的球队位置人数交给 `fm24-core` 的位置表构建；`game/growth.rs` 每轮按 `new_ca` 筛选可提升球员作为快照（保留游戏内实际 CA），在收到提升请求时调用 `Player::write` 提升这些球员的 CA 并回读校验。结果以 `fm24-core` 的 `Snapshot`/`Player`/`PositionTableRow`/`Table` 结构发布给网页，快照的 `player_table`（名称“可提升球员”）与 `position_table`（名称“位置表”）均包含 `name`、`headers`、`rows`（表头由模型定义），`web.rs` 的 `GET /api/snapshot` 返回两张表、全部球员总数与预览值，读取失败时返回空行表与错误信息，`assets/index.html` 轮询并按模型返回的名称与表头渲染可提升球员表与位置表，并在任一设置输入框的值变化时自动保存。

## 建议阅读顺序

先读本文档了解工具功能与整体结构，再按依赖方向逐个 crate 阅读：`fm24-core` → `fm24-game` → `fm24-tool`。

### 1. `fm24-core`

1. **`crates/fm24-core/src/lib.rs`**：先看领域 crate 对外导出了哪些模型、设置与位置表接口，以及模块划分。
2. **`crates/fm24-core/src/positions.rs`**：上游 schema 的 15 个位置字段与显示缩写。
3. **`crates/fm24-core/src/settings.rs`**：`Settings` 结构（以后可加字段）以及 `read_settings` / `write_settings` 如何读写 `%APPDATA%\fm24-tool\settings.json`、球队位置映射如何校验并兼容旧版字符串、失败时重置默认值（文件是前后端唯一交接点）。
4. **`crates/fm24-core/src/model.rs`**：看 `Player`（字段公开，含预期 CA/PA、`limit_ca`、`new_ca`，`new` 按当前设置计算全部派生值，`write` 应用提升）、`RuntimeSettings`（读取设置、更新当前线程设置并提供位置人数与增量）、`PositionTableRow`（单名入选球员的位置、空位数、姓名、年龄、预期 CA/PA）、`Table`（表格名称、表头与数据行）与 `Snapshot` 的输出结构。
5. **`crates/fm24-core/src/lineup.rs`**：如何按 `team_positions` 映射生成位置表（阈值与预期值计算在 `model.rs`）。
6. **测试（可选）**：`crates/fm24-core/src/model/tests.rs`、`settings/tests.rs`、`lineup/tests.rs`，分别对应年龄阈值与派生值、设置校验与旧格式兼容、位置表筛选规则。

### 2. `fm24-game`

1. **`crates/fm24-game/src/lib.rs`**：游戏 crate 入口，了解 `Session` 导出与上游模块如何重导出。
2. **`crates/fm24-game/src/upstream.rs`**（可选）：需要深入上游 `fm-editor` 时，从这里查找通过 `#[path]` 引入的上游文件。
3. **`crates/fm24-game/src/offsets.rs`**：了解上游未覆盖、由本项目补充的内存偏移及含义；上游已定义的偏移见 `upstream/fm-editor/src/fields/fm24/`。
4. **`crates/fm24-game/src/game.rs`**：编排流程（会话复用、状态读取、月份与读档检查、快照与位置表生成，不需要看懂完整内存偏移）。
5. **`crates/fm24-game/src/game/memory.rs`**：游戏内存的基础读写、指针数组、schema 字段偏移和读档次数读取。
6. **`crates/fm24-game/src/game/date.rs`**：游戏内日期换算、月份推进判断（只能逐月推进，异常变化报错）及年龄计算。
7. **`crates/fm24-game/src/game/manager.rs`**：主教练控制俱乐部读取，理解主教练 → employment → team → club 的定位及名称读取。
8. **`crates/fm24-game/src/game/squad.rs`**：球员读取流程，理解自有球队与关联球队（二队/B 队）指针数组 → 按对象 vtable 判断球员类别（`ACTUAL_PLAYER` 偏移 0，`ACTUAL_PLAYER_AND_NON_PLAYER` 偏移 `0xF0`，`VIRTUAL_PLAYER` 占位对象跳过，其余未知类别报错）→ 球员地址/姓名/生日/CA/PA 及 CA 阈值，重复球员报错；人员信息块后移的类别直接从后移后的地址读取，偏移存入 `Player` 但不输出。
9. **`crates/fm24-game/src/game/growth.rs`**：每轮如何按 `new_ca` 筛选可提升球员；`game.rs` 确认月份推进后如何调用 `raise_players_ca`，用 `Player::write` 提升 CA、回读校验并重新排序。
10. **测试（可选）**：`crates/fm24-game/src/game/date/tests.rs`，验证日期换算、月份推进与年龄计算。

### 3. `fm24-tool`

1. **`crates/fm24-tool/src/main.rs`**：程序入口如何启动网页服务。
2. **`crates/fm24-tool/src/monitor.rs`**：后台线程如何轮询、复用会话、刷新状态（由模型读取设置）、检测月份与读档并发布结果。
3. **`crates/fm24-tool/src/web.rs`**：只读快照接口如何编码 JSON 返回（两张表均输出名称、表头与数据行），以及设置接口如何读写全部设置项。
4. **`assets/index.html`**：前端页面如何轮询 `/api/snapshot`、按模型返回的表格名称和表头渲染可提升球员表与位置表，以及编辑年龄阈值、增量和每个位置人数后自动保存。

### 4. 其他

- **`AGENTS.md`**（可选）：参与维护或二次开发前阅读协作约束。

## 日志

默认输出 `info` 级别日志：网页 GUI 启动地址、月份推进及提升人数，以及读取失败、版本不符、服务启动失败、设置文件无效或写入失败时恢复默认值等错误原因；后台读取失败只在错误内容变化时记录一次。上游 `fm-editor` 的进程检测信息会直接打印到 stderr，不受日志级别控制。

## 构建与运行

```powershell
cargo run
cargo test --workspace
```

运行测试需带 `--workspace`，以覆盖 `fm24-core` 与 `fm24-game` 中的单元测试。

启动后会自动打开 `http://127.0.0.1:8080`；也可直接访问：

- `GET /`：网页界面
- `GET /api/snapshot`：返回后台线程发布的最新快照（俱乐部、游戏日期、全部球员总数，以及 `player_table`（名称“可提升球员”）和 `position_table`（名称“位置表”）两个表格对象；每个表格对象包含 `name`、`headers` 和 `rows`，`player_table.rows` 为可提升球员，`position_table.rows` 每个入选球员一行并包含 `position`、`slots`、`name`、`age`、`expected_ca`、`expected_pa`，无入选球员的位置输出一行空姓名占位），不修改游戏内存
- `GET /api/settings`：从设置文件读取当前设置，返回 `{"max_age": 24, "age_young": 18, "age_mid": 20, "age_old": 22, "ca_gain": 1, "team_positions": {"GK": 1, "SW": 0, "DL": 1, "DC": 2, "DR": 1, "DM": 2, "ML": 0, "MC": 0, "MR": 0, "AML": 1, "AMC": 1, "AMR": 1, "ST": 1, "WBL": 0, "WBR": 0}}`
- `POST /api/settings`：请求体同上，只写入 `%APPDATA%\fm24-tool\settings.json`；年龄不在 10-60 岁、`age_young`/`age_mid`/`age_old`/`max_age` 未按 `≤` 顺序排列、增量不在 1-200、球队位置包含未知位置或总人数不是 11 或写入失败时用默认值（`24/18/20/22/1` 及默认球队位置）重新生成文件并返回默认值；后台线程下一轮轮询时从文件读取新值

后台线程每 10 秒检查一次，网页关闭后仍会继续检测月份并提升 CA。

> 仅支持 Windows / FM24；本地请不要执行 `cargo build --release`。

## API 文档

本项目的部分类型与函数为 crate 私有，生成完整文档需要加 `--document-private-items`：

```powershell
cargo doc --workspace --no-deps --document-private-items --open
```

生成的 HTML 位于 `target/doc/`，三个 crate 分别为 `fm24_core`、`fm24_game` 与 `fm24_tool`。`crates/fm24-game/src/upstream.rs` 通过 `#[path]` 引入的上游代码标记为 `#[doc(hidden)]`，只参与编译，不会出现在生成的文档中。
