# fm24-tool

获取运行中的 FM24 人类主教练所控制俱乐部的全名，以及球队球员（含二队/B 队）的姓名、年龄（保留一位小数）、CA、PA。当游戏内月份推进 1 个月时，将所控俱乐部全部球员的 CA 提升 1（不超过 PA），写回游戏内存并回读校验；检测到读档时重置月份记录，新档进入下个月才提升。
仅支持 Windows，通过本地网页（`http://127.0.0.1:8080`）展示，启动后自动打开浏览器。后台线程持续监视游戏，网页只负责展示；关闭页面不影响月份检测与 CA 提升。

## 目录结构与文件作用

```text
fm24-tool/
├── Cargo.toml              # 项目元数据、依赖与 dev 构建配置
├── Cargo.lock              # 依赖版本锁定
├── LICENSE                 # GPL-3.0-or-later 许可证
├── README.md               # 本帮助文档
├── AGENTS.md               # 项目约束与维护说明（给协作者/代理看）
├── assets/
│   └── index.html          # 网页 GUI 模板（HTML/CSS/JS），发起长轮询并渲染结果
├── src/
│   ├── main.rs             # 程序入口：声明模块、重导上游模块、启动网页服务
│   ├── model.rs            # 数据结构：Player，以及界面统一的 CA 降序、PA 降序、姓名升序排序
│   ├── monitor.rs          # 后台监视线程：定期读取俱乐部状态、检测月份与读档并提升 CA，发布最新结果
│   ├── offsets.rs          # 上游 schema 未覆盖的 FM24 内存偏移常量（主教练根指针、球队/球员数组、球员类别、读档检测等）
│   ├── game.rs             # 游戏编排：会话复用、状态读取，协调月份与读档检查
│   ├── game/
│   │   ├── date.rs         # 游戏内日期计算：日历换算、月份推进判断、年龄计算
│   │   ├── date/
│   │   │   └── tests.rs    # 日期换算、月份推进与年龄计算的单元测试
│   │   ├── growth.rs       # 月份推进时提升 CA：写内存、回读校验、日志、排序
│   │   ├── manager.rs      # 主教练控制俱乐部：主教练 -> employment -> team -> club，读取名称与全部球员
│   │   ├── memory.rs       # 游戏内存读取：基础类型、指针数组、schema 偏移与读档次数（主教练/球队/球员共用）
│   │   └── squad.rs        # 球队球员读取：遍历自有球队与关联球队（二队/B 队），重复球员报错
│   ├── web.rs              # 本地 HTTP 服务：/ 返回页面，GET /api/club 返回最新结果或长轮询等待新结果
│   └── upstream.rs         # 用 #[path] 原样引入 upstream/fm-editor 所需模块
└── upstream/
    └── fm-editor/          # 上游 barak14/fm-editor 的 git submodule（只读，不修改）
```

核心流程：`main.rs` 启动 `web::serve()`，`monitor.rs` 随后启动后台监视线程，网页只读取最新结果、不访问游戏内存。后台线程在附加成功后复用同一个 `fm.exe` 会话，任何读取失败都会丢弃会话并在下个循环重新附加（主菜单下会持续尝试附加，直到进入存档），内存偏移优先取自上游 schema（人类主教练位移、employment/team/club 子记录、俱乐部全名字段、球员 CA/PA/生日字段等），上游未覆盖或与实机不符的偏移在 `offsets.rs` 中以常量补充，`game/manager.rs` 沿主教练指针链定位其控制的俱乐部并读取全名，再由 `game/squad.rs` 遍历俱乐部自有球队及关联球队（二队/B 队）并合并球员，`game/date.rs` 按游戏内日期计算年龄并判断月份推进，`game/growth.rs` 在推进时提升球员 CA 并回读校验，`game.rs` 在读档时重置月份基准。结果以 `model.rs` 中的 `Snapshot`/`Player` 结构发布给网页，`web.rs` 的 `GET /api/club` 返回最新结果（带版本号，支持 `?after=<版本号>` 长轮询等待后台更新），读取失败时返回错误信息，`assets/index.html` 循环发起长轮询并渲染。

## 建议阅读顺序

1. **`README.md`**（本文档）：先了解工具做什么、整体结构。
2. **`src/offsets.rs`**：了解上游未覆盖、由本项目补充的内存偏移及含义；上游已定义的偏移见 `upstream/fm-editor/src/fields/fm24/`。
3. **`src/game.rs`**：编排流程（会话复用、状态读取、月份与读档检查，不需要看懂完整内存偏移）。
4. **`src/model.rs`**：看 `Player` 的输出结构。
5. **`src/game/memory.rs`**：游戏内存的基础读写、指针数组、schema 字段偏移和读档次数读取。
6. **`src/game/manager.rs`**：主教练控制俱乐部读取，理解主教练 → employment → team → club 的定位及名称读取。
7. **`src/game/squad.rs`**：球员读取流程，理解自有球队与关联球队（二队/B 队）指针数组 → 按对象 vtable 判断球员类别（`ACTUAL_PLAYER` 偏移 0，`ACTUAL_PLAYER_AND_NON_PLAYER` 偏移 `0xF0`，`VIRTUAL_PLAYER` 占位对象跳过，其余未知类别报错）→ 球员地址/姓名/生日/CA/PA，重复球员报错；人员信息块后移的类别直接从后移后的地址读取，偏移存入 `Player` 但不输出。
8. **`src/game/date.rs`**：游戏内日期换算、月份推进判断（只能逐月推进，异常变化报错）及年龄计算。
9. **`src/game/growth.rs`**：月份推进时如何提升 CA、回读校验并记录日志。
10. **`src/monitor.rs`**：后台线程如何轮询、复用会话、检测月份与读档、提升 CA，并通过版本号与条件变量通知网页。
11. **`src/web.rs`**：只读 HTTP 接口如何把最新读取结果编码为 JSON，以及长轮询如何等待版本更新。
12. **`assets/index.html`**：前端页面如何循环调用 `/api/club` 长轮询并渲染合并后的球员表格。
13. **`src/main.rs`**：最后看模块如何组装、上游模块如何重导出。
14. **`src/upstream.rs`**（可选）：需要深入上游 `fm-editor` 时，从这里查找被引入的上游文件。
15. **`AGENTS.md`**（可选）：参与维护或二次开发前阅读协作约束。
16. **`src/game/date/tests.rs`**（可选）：需要验证或修改日期逻辑时，配合 `date.rs` 阅读对应测试。

## 日志

默认输出 `info` 级别日志：网页 GUI 启动地址、月份推进及提升人数，以及读取失败、版本不符、服务启动失败等错误原因；后台读取失败只在错误内容变化时记录一次。上游 `fm-editor` 的进程检测信息会直接打印到 stderr，不受日志级别控制。

## 构建与运行

```powershell
cargo run
```

启动后会自动打开 `http://127.0.0.1:8080`；也可直接访问：

- `GET /`：网页界面
- `GET /api/club`：返回后台线程发布的最新结果（含 `version`、俱乐部、游戏日期与球员 JSON），不修改游戏内存
- `GET /api/club?after=<version>`：长轮询；若版本仍未变化则等待后台发布新结果（最长 30 秒）后返回

后台线程每 10 秒检查一次，网页关闭后仍会继续检测月份并提升 CA。

> 仅支持 Windows / FM24；本地请不要执行 `cargo build --release`。

## API 文档

本项目的类型与函数多为 crate 私有，生成完整文档需要加 `--document-private-items`：

```powershell
cargo doc --no-deps --document-private-items --open
```

生成的 HTML 位于 `target/doc/fm24_tool/index.html`。`src/upstream.rs` 通过 `#[path]` 引入的上游代码标记为 `#[doc(hidden)]`，只参与编译，不会出现在生成的文档中。
