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
│   ├── offsets.toml        # FM24 内存偏移配置（主教练指针链、球队/球员数组、俱乐部名称、球员对象类别及偏移等）
│   └── index.html          # 网页 GUI 模板（HTML/CSS/JS），每 10 秒轮询接口
├── src/
│   ├── main.rs             # 程序入口：声明模块、重导上游模块、启动网页服务
│   ├── model.rs            # 数据结构：Player，以及界面统一的 CA 降序排序
│   ├── monitor.rs          # 后台监视线程：定期读取俱乐部状态、检测月份与读档并提升 CA，发布快照
│   ├── offsets.rs          # 定义 Offsets 结构，并用 Offsets::load() 解析内嵌的 assets/offsets.toml（进程内只解析一次）
│   ├── reader.rs           # 读取编排：会话复用、状态读取，协调月份与读档检查
│   ├── reader/
│   │   ├── age.rs          # 年龄计算：年内天数差 / 366，向下截断到一位小数
│   │   ├── age/
│   │   │   └── tests.rs    # 年龄计算的单元测试
│   │   ├── growth.rs       # 月份推进时提升 CA：写内存、回读校验、日志、排序
│   │   ├── manager.rs      # 主教练控制俱乐部：主教练 -> employment -> team -> club，读取名称与全部球员
│   │   ├── month.rs        # 游戏日期换算与月份推进判断
│   │   ├── month/
│   │   │   └── tests.rs    # 月份推进检测的单元测试
│   │   ├── pointer.rs      # 指针数组读取（主教练/球队/球员共用）
│   │   ├── save.rs         # 读档检测：读取读档次数
│   │   └── squad.rs        # 球队球员读取：遍历自有球队与关联球队（二队/B 队），去重合并球员
│   ├── web.rs              # 本地 HTTP 服务：/ 返回页面，GET /api/club 返回后台发布的快照（只读）
│   └── upstream.rs         # 用 #[path] 原样引入 upstream/fm-editor 所需模块
└── upstream/
    └── fm-editor/          # 上游 barak14/fm-editor 的 git submodule（只读，不修改）
```

核心流程：`main.rs` 启动 `web::serve()`，`monitor.rs` 随后启动后台监视线程，网页只读取快照、不访问游戏内存。后台线程复用同一个已附加的 `fm.exe` 会话（仅在 `fm.exe` 退出时丢弃，下次循环重新附加；主菜单或读档读取失败时保留会话），偏移配置由 `offsets.rs` 从编译期内嵌的 `assets/offsets.toml` 解析并缓存，`reader/manager.rs` 沿主教练指针链定位其控制的俱乐部并读取全名，再由 `reader/squad.rs` 遍历俱乐部自有球队及关联球队（二队/B 队）并合并球员，`reader/age.rs` 按游戏内日期计算年龄；`reader/month.rs` 判断月份推进，`reader/growth.rs` 在推进时提升球员 CA 并回读校验，`reader/save.rs` 在读档时重置月份基准。结果以 `model.rs` 中的 `Player` 结构存入共享快照，`web.rs` 的 `GET /api/club` 返回快照，`assets/index.html` 轮询渲染。

## 建议阅读顺序

1. **`README.md`**（本文档）：先了解工具做什么、整体结构。
2. **`assets/offsets.toml`**：了解需要用到哪些内存偏移，以及每项的含义。
3. **`src/offsets.rs`**：看 `Offsets` 字段定义及 `Offsets::load()` 如何解析并缓存配置。
4. **`src/model.rs`**：看 `Player` 的输出结构。
5. **`src/reader.rs`**：读取编排，理解 `Session` 如何附加一次并复用于后续请求。
6. **`src/reader/manager.rs`**：主教练控制俱乐部读取，理解主教练 → employment → team → club 的定位及名称读取。
7. **`src/reader/squad.rs`**：球员读取流程，理解自有球队与关联球队（二队/B 队）指针数组 → 按对象 vtable 判断球员类别（`ACTUAL_PLAYER` 偏移 0，`ACTUAL_PLAYER_AND_NON_PLAYER` 偏移 `0xF0`，`VIRTUAL_PLAYER` 占位对象跳过，其余未知类别报错）→ 球员地址/姓名/生日/CA/PA、去重合并；人员信息块后移的类别直接从后移后的地址读取，偏移存入 `Player` 但不输出。
8. **`src/reader/age.rs`**：年龄如何由生日与游戏内日期计算。
9. **`src/reader/month.rs`**：游戏日期换算及月份推进判断（只能逐月推进，异常变化报错）。
10. **`src/reader/growth.rs`**：月份推进时如何提升 CA、回读校验并记录日志。
11. **`src/monitor.rs`**：后台线程如何轮询、复用会话、检测月份与读档、提升 CA 并发布快照。
12. **`src/web.rs`**：只读 HTTP 接口如何把快照编码为 JSON 返回。
13. **`assets/index.html`**：前端页面如何轮询 `/api/club` 并渲染合并后的球员表格。
14. **`src/main.rs`**：最后看模块如何组装、上游模块如何重导出。
15. **`src/upstream.rs`**（可选）：需要深入上游 `fm-editor` 时，从这里查找被引入的上游文件。
16. **`AGENTS.md`**（可选）：参与维护或二次开发前阅读协作约束。

## 日志

默认输出 `info` 级别日志：网页 GUI 启动地址、月份推进及提升人数，以及读取失败、版本不符、服务启动失败等错误原因；后台读取失败只在错误内容变化时记录一次。上游 `fm-editor` 的进程检测信息会直接打印到 stderr，不受日志级别控制。

## 构建与运行

```powershell
cargo run
```

启动后会自动打开 `http://127.0.0.1:8080`；也可直接访问：

- `GET /`：网页界面
- `GET /api/club`：返回后台线程发布的最新快照（俱乐部、游戏日期与球员 JSON），不修改游戏内存

后台线程每 10 秒检查一次，网页关闭后仍会继续检测月份并提升 CA。

> 仅支持 Windows / FM24；本地请不要执行 `cargo build --release`。

## API 文档

本项目的类型与函数多为 crate 私有，生成完整文档需要加 `--document-private-items`：

```powershell
cargo doc --no-deps --document-private-items --open
```

生成的 HTML 位于 `target/doc/fm24_tool/index.html`。`src/upstream.rs` 通过 `#[path]` 引入的上游代码标记为 `#[doc(hidden)]`，只参与编译，不会出现在生成的文档中。
