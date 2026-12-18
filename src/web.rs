//! 本地网页 GUI：提供主页和只读的 `/api/club` 状态接口。
//!
//! 后台监视线程负责读取俱乐部与提升 CA；网页发起长轮询，由后台在有新结果时返回。

use std::sync::Arc;
use std::thread;
use std::time::Duration;

use anyhow::{Result, anyhow};
use log::info;
use time::Date;
use tiny_http::{Header, Method, Response, Server, StatusCode};

use crate::model::Snapshot;
use crate::monitor::{self, Shared};

/// 主页模板。
const INDEX_HTML: &str = include_str!("../assets/index.html");

/// 网页 GUI 固定监听端口。
const PORT: u16 = 8080;

/// 长轮询最长等待时间：超时后先返回当前结果，网页会继续发起下一次请求。
const POLL_TIMEOUT: Duration = Duration::from_secs(30);

/// 启动本地 HTTP 服务，监听 `127.0.0.1:8080`，并自动打开默认浏览器。
pub fn serve() -> Result<()> {
    let server =
        Server::http(("127.0.0.1", PORT)).map_err(|e| anyhow!("无法监听 127.0.0.1:{PORT}: {e}"))?;
    let shared = monitor::start();
    let url = format!("http://127.0.0.1:{PORT}");
    info!("网页 GUI 已启动：{url}");
    open_browser(&url);
    for request in server.incoming_requests() {
        // 长轮询会等待后台发布结果，因此每个请求单独处理。
        let shared = Arc::clone(&shared);
        thread::spawn(move || handle_request(request, shared));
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

/// 解析 `?after=<版本号>`；没有该参数或格式无效时返回 `None`。
fn parse_after(url: &str) -> Option<u64> {
    url.split_once('?')
        .and_then(|(_, query)| {
            query
                .split('&')
                .find_map(|pair| pair.strip_prefix("after="))
        })
        .and_then(|value| value.parse().ok())
}

/// 将一次读取结果编码为接口 JSON。
fn state_json(version: u64, result: &Result<Snapshot, String>) -> String {
    match result {
        Ok(snapshot) => serde_json::json!({
            "version": version,
            "ok": true,
            "club": &snapshot.name,
            "game_date": format_date(snapshot.game_date),
            "players": &snapshot.players,
            "error": null,
        }),
        Err(error) => serde_json::json!({
            "version": version,
            "ok": false,
            "club": "",
            "game_date": "",
            "players": [],
            "error": error,
        }),
    }
    .to_string()
}

/// 用系统默认浏览器打开网址。
fn open_browser(url: &str) {
    let _ = std::process::Command::new("cmd")
        .args(["/C", "start", "", url])
        .spawn();
}

fn handle_request(request: tiny_http::Request, shared: Arc<Shared>) {
    let path = request.url().split('?').next().unwrap_or("/");
    let cache_control =
        Header::from_bytes("Cache-Control", "no-store").expect("固定的 Cache-Control 头一定合法");

    let (status, content_type, body) = match path {
        "/" | "/index.html" => (
            StatusCode(200),
            "text/html; charset=utf-8",
            INDEX_HTML.to_string(),
        ),
        "/api/club" if request.method() == &Method::Get => {
            let (mut version, mut result) = shared.current();
            if let Some(after) = parse_after(request.url()) {
                if let Some((new_version, new_result)) = shared.wait_after(after, POLL_TIMEOUT) {
                    version = new_version;
                    result = new_result;
                }
            }
            (
                StatusCode(200),
                "application/json; charset=utf-8",
                state_json(version, &result),
            )
        }
        "/api/club" => (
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

    let response = Response::from_string(body)
        .with_status_code(status)
        .with_header(content_type)
        .with_header(cache_control);
    let _ = request.respond(response);
}
