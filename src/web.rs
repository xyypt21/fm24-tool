//! 本地网页 GUI：提供主页、只读的 `/api/state` 接口和 `POST /api/advance` 接口。
//!
//! 页面每 10 秒轮询一次接口，显示当前 FM24 人类主教练所控制的俱乐部及球员。

use anyhow::{Result, anyhow};
use log::{info, warn};
use time::Date;
use tiny_http::{Header, Response, Server, StatusCode};

use crate::Session;
use crate::model::Player;

/// 主页模板。
const INDEX_HTML: &str = include_str!("../assets/index.html");

/// 网页 GUI 固定监听端口。
const PORT: u16 = 8080;

/// 启动本地 HTTP 服务，监听 `127.0.0.1:8080`，并自动打开默认浏览器。
pub fn serve() -> Result<()> {
    let server =
        Server::http(("127.0.0.1", PORT)).map_err(|e| anyhow!("无法监听 127.0.0.1:{PORT}: {e}"))?;
    let url = format!("http://127.0.0.1:{PORT}");
    info!("网页 GUI 已启动：{url}");
    open_browser(&url);
    let mut session = None;
    for request in server.incoming_requests() {
        handle_request(request, &mut session);
    }
    Ok(())
}

/// 出错时只丢弃已退出的会话；游戏仍在运行（如主菜单）时保留会话。
fn discard_if_exited(session: &mut Option<Session>) {
    if session.as_ref().is_some_and(|session| !session.is_alive()) {
        *session = None;
    }
}

/// 复用会话读取当前状态；只有游戏退出时才丢弃会话，下次请求重新附加。
fn read_state(session: &mut Option<Session>) -> Result<(String, Vec<Player>, Date)> {
    if session.is_none() {
        *session = Some(Session::attach()?);
    }
    let result = session.as_ref().expect("会话已在上面初始化").read_state();
    if result.is_err() {
        discard_if_exited(session);
    }
    result
}

/// 复用会话检查月份并提升 CA；只有游戏退出时才丢弃会话，下次请求重新附加。
fn advance_month(session: &mut Option<Session>) -> Result<()> {
    if session.is_none() {
        *session = Some(Session::attach()?);
    }
    let result = session
        .as_mut()
        .expect("会话已在上面初始化")
        .advance_month();
    if result.is_err() {
        discard_if_exited(session);
    }
    result
}

/// 用系统默认浏览器打开网址。
fn open_browser(url: &str) {
    let _ = std::process::Command::new("cmd")
        .args(["/C", "start", "", url])
        .spawn();
}

fn handle_request(request: tiny_http::Request, session: &mut Option<Session>) {
    let path = request.url().split('?').next().unwrap_or("/");

    let (status, content_type, body) = match path {
        "/" | "/index.html" => (
            StatusCode(200),
            "text/html; charset=utf-8",
            INDEX_HTML.to_string(),
        ),
        "/api/state" => {
            let body = match read_state(session) {
                Ok((club, players, game_date)) => {
                    let game_date = format!(
                        "{:04}-{:02}-{:02}",
                        game_date.year(),
                        game_date.month() as u8,
                        game_date.day()
                    );
                    serde_json::json!({
                        "ok": true,
                        "club": club,
                        "game_date": game_date,
                        "players": players,
                    })
                    .to_string()
                }
                Err(error) => {
                    warn!("读取俱乐部失败：{error:#}");
                    serde_json::json!({ "ok": false, "error": error.to_string() }).to_string()
                }
            };
            (StatusCode(200), "application/json; charset=utf-8", body)
        }
        "/api/advance" if request.method() == &tiny_http::Method::Post => {
            let body = match advance_month(session) {
                Ok(()) => serde_json::json!({ "ok": true }).to_string(),
                Err(error) => {
                    warn!("月份推进失败：{error:#}");
                    serde_json::json!({ "ok": false, "error": error.to_string() }).to_string()
                }
            };
            (StatusCode(200), "application/json; charset=utf-8", body)
        }
        "/api/advance" => (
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
