//! 本地网页服务与前端页面。

use std::process::Command;
use std::sync::Arc;

use anyhow::{Result, anyhow};
use arc_swap::ArcSwap;
use log::{info, warn};
use tiny_http::{Header, Method, Request, Response, Server, StatusCode};

use super::monitor::SnapshotState;

/// 顶层页面内容。
const INDEX_HTML: &str = include_str!("../../assets/index.html");
/// Pico CSS 样式表。
const PICO_CSS: &str = include_str!("../../assets/pico.min.css");

/// 在 `127.0.0.1:8080` 启动 HTTP 服务：提供主页与 `/api/snapshot` 快照接口。
pub(crate) fn serve(state: Arc<ArcSwap<SnapshotState>>) -> Result<()> {
    let server =
        Server::http("127.0.0.1:8080").map_err(|error| anyhow!("无法启动本地网页服务：{error}"))?;
    info!("网页界面：http://127.0.0.1:8080");
    open_browser("http://127.0.0.1:8080");
    for request in server.incoming_requests() {
        handle(request, &state);
    }
    Ok(())
}

/// 用 Windows 默认浏览器打开指定地址；失败时只提示，不影响服务运行。
fn open_browser(url: &str) {
    if let Err(error) = Command::new("cmd").args(["/C", "start", "", url]).spawn() {
        warn!("无法自动打开浏览器：{error}");
    }
}

/// 处理单个 HTTP 请求。
fn handle(request: Request, state: &Arc<ArcSwap<SnapshotState>>) {
    let path = request.url().split('?').next().unwrap_or("").to_string();
    let result = if request.method() != &Method::Get {
        respond(
            request,
            405,
            "Method Not Allowed",
            "text/plain; charset=utf-8",
        )
    } else if path == "/" || path == "/index.html" {
        respond(request, 200, INDEX_HTML, "text/html; charset=utf-8")
    } else if path == "/pico.min.css" {
        respond(request, 200, PICO_CSS, "text/css; charset=utf-8")
    } else if path == "/api/snapshot" {
        let body = serde_json::to_string(&**state.load()).expect("快照 JSON 序列化失败");
        respond(request, 200, &body, "application/json; charset=utf-8")
    } else {
        respond(request, 404, "Not Found", "text/plain; charset=utf-8")
    };
    if let Err(error) = result {
        warn!("请求处理失败：{error:#}");
    }
}

/// 返回指定状态码、内容类型和正文的响应。
fn respond(request: Request, status: u16, body: &str, content_type: &str) -> Result<()> {
    let header =
        Header::from_bytes("Content-Type", content_type).map_err(|_| anyhow!("响应头无效"))?;
    request.respond(
        Response::from_string(body)
            .with_status_code(StatusCode(status))
            .with_header(header),
    )?;
    Ok(())
}
