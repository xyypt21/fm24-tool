# fm24-tool

读取运行中的 FM24 人类主教练所控俱乐部及全部球员（含二队/B 队），提供本地网页展示，并在游戏内月份推进时按设置提升球员 CA。

- **球员信息**：姓名、位置、年龄、CA/PA、预期 CA/PA 与 CA 阈值。
- **CA 成长**：每月按 `ca_gain`（默认 1）提升，不超过年龄阈值；低于三档阈值年龄（默认 18/20/22）时阈值为 PA 的 70%/80%/90%，低于年龄上限（默认 24）时为 PA 的 100%，达到上限后为当前 CA。只有月份真正推进时才写回内存并回读校验；检测到读档会重置月份基准。
- **位置表**：按 15 个位置各自人数（默认 11 人阵型，总人数必须为 11）独立筛选球员，入选规则为预期 CA 降序、预期 PA 降序、姓名升序，最后一名取剩余球员中预期 PA 最高者。
- **设置**：年龄上限、三档阈值年龄、每月增量与位置人数均可在网页修改，保存在 `%APPDATA%\fm24-tool\settings.json`。
- **运行方式**：仅支持 Windows / FM24，访问 `http://127.0.0.1:8080` 并自动打开浏览器；后台线程每 10 秒检查一次，关闭页面不影响监控。

## 目录结构

```text
fm24-tool/
├── Cargo.toml              # workspace、共享依赖与 dev 配置
├── assets/index.html       # 网页 GUI（轮询快照、编辑并自动保存设置）
├── crates/
│   ├── fm24-core/          # 纯领域库：无 Windows/进程/HTTP 依赖
│   │   └── src/            # model/（Player、Snapshot、Table、RuntimeSettings 与派生值）、
│   │                       # settings/（读写 %APPDATA% 设置）、positions/（15 个位置）、lineup/（位置表）
│   ├── fm24-game/          # FM24 内存读写与刷新编排
│   │   └── src/            # game.rs（Session）、offsets、upstream（#[path] 只读引入）、
│   │                       # game/{date,growth,manager,memory,squad}
│   └── fm24-tool/          # 可执行程序
│       └── src/            # main（入口）、monitor（后台线程）、web（HTTP 接口）
└── upstream/fm-editor/     # 上游 git submodule（只读，不修改）
```

依赖方向：`fm24-tool` → `fm24-game` → `fm24-core`。

## 建议阅读顺序

按 crate 逐个阅读：`fm24-core` → `fm24-game` → `fm24-tool`。

1. **`fm24-core`**：`lib.rs` 看导出接口 → `model.rs`（`Player` 与派生值、`Snapshot`）→ `settings.rs`（设置读写与校验）→ `positions.rs` 与 `lineup.rs`（位置表）。
2. **`fm24-game`**：`lib.rs` → `game.rs`（会话复用与刷新编排）→ `game/{memory,date,manager,squad,growth}.rs`；需要深入上游时看 `upstream.rs` 与 `offsets.rs`。
3. **`fm24-tool`**：`main.rs` → `monitor.rs`（后台轮询）→ `web.rs` 与 `assets/index.html`（接口与页面）。

测试文件为各模块同级的 `tests.rs`；协作约定见 `AGENTS.md`。

## 构建与运行

```powershell
cargo run                                  # 启动网页服务
cargo test --workspace                     # 运行全部单元测试
cargo doc --workspace --no-deps --document-private-items --open
```

rustdoc 生成在 `target/doc/`（`fm24_core`、`fm24_game`、`fm24_tool`）；上游代码已标记 `#[doc(hidden)]`，不参与文档生成。本地请使用 debug 构建，不要执行 `cargo build --release`。

## HTTP 接口

默认监听 `127.0.0.1:8080`，后台线程每 10 秒刷新一次，网页通过接口只读快照、读写设置：

- `GET /api/snapshot`：返回最新快照，包含俱乐部、游戏日期、`total_players`，以及 `player_table`（可提升球员）和 `position_table`（位置表）；接口不修改游戏内存，读取失败时返回错误信息。
- `GET /api/settings`：读取当前设置，返回 `max_age`、`age_young`、`age_mid`、`age_old`、`ca_gain` 与 `team_positions`（15 个位置的映射）。
- `POST /api/settings`：校验并写入设置文件，无效值或写入失败时恢复默认设置；后台下一轮轮询生效。

默认输出 `info` 级别日志；后台读取失败只在错误内容变化时记录一次。
