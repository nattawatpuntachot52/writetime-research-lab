use std::error::Error as StdError;
use thiserror::Error;

/// Format a `reqwest::Error` with host+path and root transport cause ONLY —
/// strictly stripping query strings (`signature=`, `timestamp=`, `recvWindow=`, etc.)
/// so signed Binance URLs can never leak into logs or War Room red banners.
#[must_use]
pub fn sanitize_reqwest_error(err: &reqwest::Error) -> String {
    let kind = if err.is_timeout() {
        "timeout"
    } else if err.is_connect() {
        "connect error"
    } else if err.is_body() {
        "body error"
    } else if err.is_decode() {
        "decode error"
    } else if err.is_request() {
        "request error"
    } else {
        "transport error"
    };

    let endpoint = err.url().map(|u| {
        let host = u.host_str().unwrap_or("unknown");
        match u.port() {
            Some(port) => format!("{}://{host}:{port}{}", u.scheme(), u.path()),
            None => format!("{}://{host}{}", u.scheme(), u.path()),
        }
    });

    let mut leaf: Option<String> = None;
    let mut cur: Option<&(dyn StdError + 'static)> = err.source();
    for _ in 0..6 {
        let Some(src) = cur else { break };
        let text = strip_query_secrets(&src.to_string());
        if !text.is_empty() {
            leaf = Some(text);
        }
        cur = src.source();
    }

    match (endpoint, leaf) {
        (Some(ep), Some(cause)) => format!("{kind} on {ep} ({cause})"),
        (Some(ep), None) => format!("{kind} on {ep}"),
        (None, Some(cause)) => format!("{kind} ({cause})"),
        (None, None) => kind.to_string(),
    }
}

fn strip_query_secrets(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut rest = raw;
    while let Some(pos) = rest.find("http://").or_else(|| rest.find("https://")) {
        out.push_str(&rest[..pos]);
        let after = &rest[pos..];
        let end = after
            .find(|c: char| c.is_whitespace() || matches!(c, ')' | ']' | '"' | '\''))
            .unwrap_or(after.len());
        let url_slice = &after[..end];
        if let Some(q) = url_slice.find('?') {
            out.push_str(&url_slice[..q]);
        } else {
            out.push_str(url_slice);
        }
        rest = &after[end..];
    }
    out.push_str(rest);
    if let Some(sig_idx) = out.find("signature=") {
        out.truncate(sig_idx);
        out.push_str("signature=[REDACTED]");
    }
    out.trim().to_string()
}

#[derive(Debug, Error)]
pub enum ExchangeError {
    #[error("invalid configuration: {0}")]
    InvalidConfig(String),

    #[error("MANAGED_ONLY prefix violation: cannot cancel {cid:?} without prefix {prefix:?}")]
    PrefixOwnershipViolation { cid: String, prefix: String },

    #[error("binance API error (HTTP {status}, code={code:?}) on {path}: {msg}")]
    Api {
        status: u16,
        code: Option<i64>,
        msg: String,
        path: String,
    },

    #[error("http transport error: {0}")]
    Http(String),

    #[error("json parse error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("websocket error: {0}")]
    WebSocket(String),

    #[error("decimal parse error: {0}")]
    Decimal(String),
}

impl From<reqwest::Error> for ExchangeError {
    fn from(err: reqwest::Error) -> Self {
        Self::Http(sanitize_reqwest_error(&err))
    }
}

pub type ExchangeResult<T> = Result<T, ExchangeError>;
