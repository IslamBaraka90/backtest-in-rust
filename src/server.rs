//! A local, read-only workbench. No arbitrary file paths or outbound requests.
use crate::{Result, book::book, fill::receipt, report::report, universe::coverage};
use serde_json::json;
use std::collections::HashMap;
use tiny_http::{Header, Method, Response, Server};
const ADDRESS: &str = "127.0.0.1:4325";
type Payload = (u16, &'static str, Vec<u8>);
fn route(url: &str) -> Result<Payload> {
    let (path, query) = url.split_once('?').unwrap_or((url, ""));
    let mime = match path {
        "/" => "text/html; charset=utf-8",
        "/style.css" => "text/css",
        "/app.js" | "/draw.js" => "text/javascript",
        "/fonts/jetbrains-mono-normal-latin-variable.woff2"
        | "/fonts/space-grotesk-normal-latin-variable.woff2" => "font/woff2",
        _ => "",
    };
    if !mime.is_empty() {
        let name = if path == "/" { "/index.html" } else { path };
        return Ok((200, mime, std::fs::read(format!("web{name}"))?));
    }
    let mut fields = HashMap::new();
    for pair in query.split('&').filter(|s| !s.is_empty()) {
        let (k, v) = pair.split_once('=').ok_or("Bad query")?;
        if fields.insert(k, v).is_some() || fields.len() > 3 {
            return Err("Repeated or extra argument".into());
        }
    }
    let number = |key: &str, default: u32, limit: u32| -> Result<u32> {
        let Some(value) = fields.get(key) else {
            return Ok(default);
        };
        let n = value.parse()?;
        if n > limit {
            return Err("Value too large".into());
        }
        Ok(n)
    };
    let data = match path {
        "/order" => json!(receipt(
            number("available", 40, 100)?,
            number("ahead", 0, 100)?
        )),
        "/book" => json!(book(
            number("limit", 1000, 99999999)?,
            number("cash", 100000, 99999999)?
        )),
        "/coverage" => coverage(fields.get("day").unwrap_or(&"2024-01-02"))?,
        "/report" => report(
            fields.get("symbol").unwrap_or(&"DEMO"),
            fields.get("open").copied(),
        )?,
        _ => return Ok(error(404, "Unknown route")),
    };
    Ok((200, "application/json", serde_json::to_vec(&data)?))
}
fn error(code: u16, message: &str) -> Payload {
    (
        code,
        "application/json",
        json!({"error":message}).to_string().into_bytes(),
    )
}
pub fn serve() -> Result<()> {
    let server = Server::http(ADDRESS).map_err(|e| e.to_string())?;
    println!("Open http://{ADDRESS}\nStop with Ctrl+C");
    for request in server.incoming_requests() {
        let host = request
            .headers()
            .iter()
            .find(|h| h.field.equiv("Host"))
            .map(|h| h.value.as_str());
        let (code, mime, data) = if !matches!(host, Some(ADDRESS | "localhost:4325"))
            || request.method() != &Method::Get
        {
            error(403, "Local GET requests only")
        } else {
            route(request.url()).unwrap_or_else(|_| {
                error(
                    400,
                    "Check the inputs and local data. For MSFT run cargo run -- fetch MSFT first.",
                )
            })
        };
        let mut response = Response::from_data(data).with_status_code(code);
        for (name, val) in [
            ("Content-Type", mime),
            ("Cache-Control", "no-store"),
            ("X-Content-Type-Options", "nosniff"),
            (
                "Content-Security-Policy",
                "default-src 'self'; style-src 'self' 'unsafe-inline'; frame-ancestors 'none'",
            ),
        ] {
            response.add_header(Header::from_bytes(name, val).unwrap());
        }
        let _ = request.respond(response);
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn allow_list() {
        assert_eq!(route("/cache/MSFT.json").unwrap().0, 404);
        assert!(route("/book?cash=1&cash=2").is_err());
        assert!(route("/order?available=200").is_err());
        assert_eq!(route("/").unwrap().0, 200);
    }
}
