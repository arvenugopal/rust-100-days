// Day 066: HTTP client concepts
// HTTP/1.1 is plain text: a start line, headers, an empty line, a body.
// Build a request and read a response by hand to see what clients do.
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub method: String,
    pub host: String,
    pub path: String,
    pub headers: Vec<(String, String)>,
    pub body: String,
}

impl Request {
    pub fn new(method: &str, host: &str, path: &str) -> Self {
        Request {
            method: method.to_string(),
            host: host.to_string(),
            path: path.to_string(),
            headers: Vec::new(),
            body: String::new(),
        }
    }

    pub fn header(mut self, name: &str, value: &str) -> Self {
        self.headers.push((name.to_string(), value.to_string()));
        self
    }

    pub fn json(mut self, body: &str) -> Self {
        self.body = body.to_string();
        self.header("Content-Type", "application/json")
    }

    /// Exercise: a GET with an encoded query string.
    pub fn get_with_query(host: &str, path: &str, params: &[(&str, &str)]) -> Self {
        Request::new("GET", host, &format!("{path}?{}", encode_query(params)))
    }

    /// The exact bytes a client would send.
    pub fn to_wire(&self) -> String {
        let mut out = format!(
            "{} {} HTTP/1.1\r\nHost: {}\r\n",
            self.method, self.path, self.host
        );
        for (k, v) in &self.headers {
            out.push_str(&format!("{k}: {v}\r\n"));
        }
        if !self.body.is_empty() {
            out.push_str(&format!("Content-Length: {}\r\n", self.body.len()));
        }
        out.push_str("\r\n");
        out.push_str(&self.body);
        out
    }
}

#[derive(Debug, PartialEq)]
pub struct Response {
    pub status: u16,
    pub reason: String,
    pub headers: BTreeMap<String, String>, // names stored lowercase
    pub body: String,
}

impl Response {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.get(&name.to_lowercase()).map(String::as_str)
    }
}

pub fn parse_response(raw: &str) -> Result<Response, String> {
    let (head, body) = raw
        .split_once("\r\n\r\n")
        .ok_or("no blank line after headers")?;
    let mut lines = head.split("\r\n");
    let status_line = lines.next().ok_or("empty response")?;
    let mut parts = status_line.splitn(3, ' ');
    let version = parts.next().unwrap_or("");
    if !version.starts_with("HTTP/") {
        return Err(format!("not an HTTP response: {status_line:?}"));
    }
    let status: u16 = parts
        .next()
        .and_then(|s| s.parse().ok())
        .ok_or(format!("bad status line: {status_line:?}"))?;
    let reason = parts.next().unwrap_or("").to_string();

    let mut headers = BTreeMap::new();
    for line in lines {
        let (k, v) = line
            .split_once(':')
            .ok_or(format!("bad header: {line:?}"))?;
        headers.insert(k.trim().to_lowercase(), v.trim().to_string());
    }
    if let Some(len) = headers.get("content-length") {
        let len: usize = len.parse().map_err(|_| "bad Content-Length")?;
        if body.len() != len {
            return Err(format!(
                "body is {} bytes, Content-Length says {len}",
                body.len()
            ));
        }
    }
    Ok(Response {
        status,
        reason,
        headers,
        body: body.to_string(),
    })
}

pub fn status_class(status: u16) -> &'static str {
    match status {
        100..=199 => "informational",
        200..=299 => "success",
        300..=399 => "redirect",
        400..=499 => "client error",
        500..=599 => "server error",
        _ => "unknown",
    }
}

/// Retry server errors and 429; a 4xx means the request itself is wrong.
pub fn should_retry(status: u16) -> bool {
    status == 429 || (500..=599).contains(&status)
}

/// Exercise: percent-encode query parameters.
pub fn encode_query(params: &[(&str, &str)]) -> String {
    fn enc(s: &str) -> String {
        s.bytes()
            .map(|b| match b {
                b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                    (b as char).to_string()
                }
                _ => format!("%{b:02X}"),
            })
            .collect()
    }
    params
        .iter()
        .map(|(k, v)| format!("{}={}", enc(k), enc(v)))
        .collect::<Vec<_>>()
        .join("&")
}

fn main() {
    let req = Request::new("POST", "todo.example.com", "/todos")
        .header("Accept", "application/json")
        .json(r#"{"title":"buy milk"}"#);
    println!(
        "--- request ---\n{}",
        req.to_wire().replace("\r\n", "\\r\\n\n")
    );

    let raw = "HTTP/1.1 201 Created\r\nContent-Type: application/json\r\nContent-Length: 27\r\n\r\n{\"id\":7,\"title\":\"buy milk\"}";
    match parse_response(raw) {
        Ok(r) => println!(
            "status {} ({}), type {:?}, body {:?}",
            r.status,
            status_class(r.status),
            r.header("content-type"),
            r.body
        ),
        Err(e) => println!("error: {e}"),
    }
    for s in [200, 404, 429, 503] {
        println!("{s}: {} retry={}", status_class(s), should_retry(s));
    }
    let search = Request::get_with_query("todo.example.com", "/search", &[("q", "milk & bread")]);
    println!("{}", search.path);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn request_wire_format() {
        let r = Request::new("POST", "h.example", "/a").json("{}");
        assert_eq!(
            r.to_wire(),
            "POST /a HTTP/1.1\r\nHost: h.example\r\nContent-Type: application/json\r\nContent-Length: 2\r\n\r\n{}"
        );
        assert_eq!(
            Request::new("GET", "h", "/").to_wire(),
            "GET / HTTP/1.1\r\nHost: h\r\n\r\n"
        );
    }

    #[test]
    fn parse_ok_response() {
        let r = parse_response("HTTP/1.1 200 OK\r\nX-Count: 2\r\nContent-Length: 5\r\n\r\nhello")
            .unwrap();
        assert_eq!(
            (r.status, r.reason.as_str(), r.body.as_str()),
            (200, "OK", "hello")
        );
        assert_eq!(r.header("x-count"), Some("2"));
        assert_eq!(r.header("X-COUNT"), Some("2"));
    }

    #[test]
    fn parse_errors() {
        assert!(parse_response("HTTP/1.1 200 OK\r\n").is_err());
        assert!(parse_response("SMTP 200 OK\r\n\r\n").is_err());
        assert!(parse_response("HTTP/1.1 abc OK\r\n\r\n").is_err());
        assert_eq!(
            parse_response("HTTP/1.1 200 OK\r\nContent-Length: 9\r\n\r\nhi").unwrap_err(),
            "body is 2 bytes, Content-Length says 9"
        );
    }

    #[test]
    fn status_rules() {
        assert_eq!(status_class(302), "redirect");
        assert!(should_retry(500) && should_retry(429));
        assert!(!should_retry(404) && !should_retry(200));
    }

    #[test]
    fn query_encoding() {
        assert_eq!(
            encode_query(&[("q", "rust & go"), ("page", "2")]),
            "q=rust%20%26%20go&page=2"
        );
        assert_eq!(encode_query(&[("name", "é")]), "name=%C3%A9");
        assert_eq!(
            Request::get_with_query("h", "/s", &[("a", "b c")]).path,
            "/s?a=b%20c"
        );
    }
}
