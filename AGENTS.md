# fm24-tool

只读获取运行中的 FM24 人类主教练所控制俱乐部的全名（如 `沙尔克04足球俱乐部`），仅支持 Windows。

- **本地不要 `cargo build --release`**；可用 debug 构建 / `cargo run` 验证（`Cargo.toml` 已设 `profile.dev.debug = 0` 加速）。
- **自动提交**：每次完成代码或文档修改并验证后，自动执行 `git add` 和 `git commit`（提交信息简洁说明改动，如 `feat: ...` / `docs: ...`）；不要提交 `target/` 或临时文件。
- 许可证 GPL-3.0-or-later。

## 目录结构

- `upstream/fm-editor/`：上游 `barak14/fm-editor` 的 git submodule，固定 commit `5743311bcd7fc55fd6281ba7bfa4494a41652b25`，**不修改其中任何文件**。克隆后需 `git submodule update --init`。
- `src/main.rs`：本项目唯一自有代码（用 `#[path]` 引入上游源码；主教练识别、读取俱乐部全名、输出）。
- 通过 `#[path]` 原样引入的上游文件：`fields/`、`game_date.rs`、`game_version.rs`、`person.rs`、`player.rs`、`staff.rs`、`bridge/`、`cache.rs`、`club.rs`、`club_policy.rs`、`process/mod.rs`（含其 `win32`、`version_resource`、`detection_log`、`layout_detect`、`layout_validate`、`rtti` 子模块）。
- 上游 GUI 模块（`app`、`ui`、`main`、`settings` 等）不编译；不引入 eframe/egui/tokio/axum。
- 依赖：`pelite`、`windows`（Foundation / ToolHelp / Debug / Threading）、`serde_json`、`dirs`。
- 注意：上游 `process/mod.rs` 附带 detection log，运行时会向 stderr 打印检测信息并写入 `%LOCALAPPDATA%\fm-editor\logs`。

## FM24 读取路径

```text
fm.exe+0x642EDE8 / +0x642EDF0  staff 指针数组
从末尾向前找人类主教练（vtable 在模块内、CA/PA 合法、+0x358 身份块有效、employment 链可解析）
human+0x358+0x1C0 -> employment; employment+0x10 -> team; team+0x30 -> club
club+0xC0 -> 俱乐部全名 (FmString)
```

Epic 版会在真实主教练后追加账号占位对象（无 employment），不能直接取数组最后一项；上游 `find_human_manager` 不校验 employment，故自行扫描校验。实测输出：`沙尔克04足球俱乐部`（schema `FM24_EPIC`，模块指纹 `0x8FA113DB9DCD8883`）。
