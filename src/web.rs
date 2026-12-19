//! 本地网页 GUI：提供主页、只读的 `/api/snapshot` 状态接口和 `/api/settings` 设置接口。
//!
//! 后台监视线程负责读取俱乐部与提升 CA，网页只轮询并显示结果。

use anyhow::{Result, anyhow};
use log::info;
use serde::Serialize;
use time::Date;
use tiny_http::{Header, Method, Response, Server, StatusCode};

use crate::model::{
    PLAYER_TABLE_HEADERS, PLAYER_TABLE_NAME, POSITION_TABLE_HEADERS, POSITION_TABLE_NAME, Player,
    PositionTableRow, Table,
};
use crate::monitor::{self, Shared};
use crate::settings::{self, Settings};

/// 主页模板。
const INDEX_HTML: &str = include_str!("../assets/index.html");

/// Pico CSS 样式表。
const PICO_CSS: &str = include_str!("../assets/pico.min.css");

/// 网页 GUI 固定监听端口。
const PORT: u16 = 8080;

/// 启动本地 HTTP 服务，监听 `127.0.0.1:8080`，并自动打开默认浏览器。
pub fn serve() -> Result<()> {
    let server =
        Server::http(("127.0.0.1", PORT)).map_err(|e| anyhow!("无法监听 127.0.0.1:{PORT}: {e}"))?;
    let shared = monitor::start();
    let url = format!("http://127.0.0.1:{PORT}");
    info!("网页 GUI 已启动：{url}");
    open_browser(&url);
    for request in server.incoming_requests() {
        handle_request(request, &shared);
    }
    Ok(())
}

/// 把游戏日期格式化为 `YYYY-MM-DD`。
fn format_date(date: Date) -> String {
    format!(
        "{:04}-{:02}-{:02}",
        date.year(),
        date.month() as u8,
        date.day()
    )
}

/// 将后台最新读取结果编码为接口 JSON。
fn format_state_json(shared: &Shared) -> String {
    let state = shared.lock().expect("结果锁不会中毒");
    match &*state {
        Ok(club) => serde_json::json!({
            "ok": true,
            "club": &club.name,
            "game_date": format_date(club.game_date),
            "total_players": club.total_players,
            "player_table": &club.player_table,
            "position_table": &club.position_table,
            "error": null,
        }),
        Err(error) => serde_json::json!({
            "ok": false,
            "club": "",
            "game_date": "",
            "total_players": 0,
            "player_table": Table::new(
                PLAYER_TABLE_NAME,
                &PLAYER_TABLE_HEADERS,
                Vec::<Player>::new(),
            ),
            "position_table": Table::new(
                POSITION_TABLE_NAME,
                &POSITION_TABLE_HEADERS,
                Vec::<PositionTableRow>::new(),
            ),
            "error": error,
        }),
    }
    .to_string()
}

/// 设置保存响应：`ok` 加上全部设置字段。
#[derive(Serialize)]
struct SettingsResponse<'a> {
    ok: bool,
    #[serde(flatten)]
    settings: &'a Settings,
}

/// 读取并保存网页提交的设置，返回状态码与 JSON 响应体。
fn save_settings_json(request: &mut tiny_http::Request) -> (StatusCode, String) {
    let mut body = String::new();
    if let Err(error) = request.as_reader().read_to_string(&mut body) {
        return format_error_json(StatusCode(400), format!("读取请求失败：{error}"));
    }
    let input = match serde_json::from_str::<Settings>(&body) {
        Ok(input) => input,
        Err(error) => {
            return format_error_json(StatusCode(400), format!("请求格式无效：{error}"));
        }
    };
    let saved = settings::write_settings(input);
    (
        StatusCode(200),
        serde_json::to_string(&SettingsResponse {
            ok: true,
            settings: &saved,
        })
        .expect("设置序列化不会失败"),
    )
}

/// 生成统一的错误 JSON 响应。
fn format_error_json(status: StatusCode, message: String) -> (StatusCode, String) {
    (
        status,
        serde_json::json!({ "ok": false, "error": message }).to_string(),
    )
}

/// 用系统默认浏览器打开网址。
fn open_browser(url: &str) {
    let _ = std::process::Command::new("cmd")
        .args(["/C", "start", "", url])
        .spawn();
}

fn handle_request(mut request: tiny_http::Request, shared: &Shared) {
    let path = request.url().split('?').next().unwrap_or("/");

    let (status, content_type, body) = match path {
        "/" | "/index.html" => (
            StatusCode(200),
            "text/html; charset=utf-8",
            INDEX_HTML.to_string(),
        ),
        "/pico.min.css" => (
            StatusCode(200),
            "text/css; charset=utf-8",
            PICO_CSS.to_string(),
        ),
        "/api/snapshot" if request.method() == &Method::Get => (
            StatusCode(200),
            "application/json; charset=utf-8",
            format_state_json(shared),
        ),
        "/api/snapshot" => (
            StatusCode(405),
            "text/plain; charset=utf-8",
            "Method Not Allowed".to_string(),
        ),
        "/api/settings" if request.method() == &Method::Get => {
            let saved = settings::read_settings();
            (
                StatusCode(200),
                "application/json; charset=utf-8",
                serde_json::to_string(&saved).expect("设置序列化不会失败"),
            )
        }
        "/api/settings" if request.method() == &Method::Post => {
            let (status, body) = save_settings_json(&mut request);
            (status, "application/json; charset=utf-8", body)
        }
        "/api/settings" => (
            StatusCode(405),
            "text/plain; charset=utf-8",
            "Method Not Allowed".to_string(),
        ),
        _ => (
            StatusCode(404),
            "text/plain; charset=utf-8",
            "Not Found".to_string(),
        ),
    };

    let content_type =
        Header::from_bytes("Content-Type", content_type).expect("固定的 Content-Type 头一定合法");
    let cache_control =
        Header::from_bytes("Cache-Control", "no-store").expect("固定的 Cache-Control 头一定合法");

    let response = Response::from_string(body)
        .with_status_code(status)
        .with_header(content_type)
        .with_header(cache_control);
    let _ = request.respond(response);
}
