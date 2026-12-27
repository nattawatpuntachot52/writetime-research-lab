//! Transport liveness is separate from market freshness. A ping, malformed frame or
//! replay must never postpone a quote deadline. Only one reader owns each socket.
use super::*;
use chrono::Utc;
use std::sync::atomic::AtomicI64;
use tokio::time::{timeout, timeout_at, Instant as Clock};
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream};

type Socket = WebSocketStream<MaybeTlsStream<tokio::net::TcpStream>>;
const CONNECT: Duration = Duration::from_secs(10);
pub(super) const WRITE: Duration = Duration::from_secs(5);
/// Tolerance for exchange event timestamp slightly ahead of synced clock (jitter / NTP step).
const FUTURE_SKEW_MS: i64 = 2_500;

pub(super) async fn connect(url: &str) -> Result<Socket, String> {
    timeout(CONNECT, connect_async(url))
        .await
        .map_err(|_| "handshake timeout".to_string())?
        .map(|(socket, _)| socket)
        .map_err(|e| format!("handshake failed: {e}"))
}

#[derive(Clone, Copy)]
enum Channel {
    Book,
    Depth,
    Kline,
}

struct Reader {
    kind: Channel,
    symbol: String,
    idle: Duration,
    seen_ms: i64,
    clock_offset_ms: Arc<AtomicI64>,
    skew_drops: u32,
}

impl Reader {
    fn exchange_now_ms(&self, local_now_ms: i64) -> i64 {
        local_now_ms.saturating_add(self.clock_offset_ms.load(Ordering::Relaxed))
    }

    fn validate(&mut self, ev: &MarketWsEvent, exchange_now: i64) -> bool {
        let ts = match (self.kind, ev) {
            (Channel::Book, MarketWsEvent::BookTicker(q))
                if q.symbol == self.symbol && q.bid > Decimal::ZERO && q.ask > q.bid =>
            {
                q.event_time_ms
            }
            (Channel::Depth, MarketWsEvent::DepthSnapshot(d)) if d.symbol == self.symbol => {
                d.event_time_ms
            }
            (Channel::Kline, MarketWsEvent::ClosedKline1m(k))
                if k.close > 0. && k.open_time_ms > 0 =>
            {
                k.close_time_ms
            }
            _ => return false,
        };
        if ts <= 0 || ts < self.seen_ms {
            return false;
        }
        if ts > exchange_now.saturating_add(FUTURE_SKEW_MS) {
            self.skew_drops = self.skew_drops.saturating_add(1);
            return false;
        }
        if exchange_now.saturating_sub(ts) > self.idle.as_millis() as i64 {
            return false;
        }
        self.seen_ms = ts;
        true
    }
}

pub(super) struct Output {
    pub(super) control: mpsc::Sender<MarketWsEvent>,
    pub(super) book: Option<watch::Sender<Option<BookTicker>>>,
    pub(super) depth: Option<watch::Sender<Option<OrderBookSnapshot>>>,
    pub(super) count: Arc<AtomicU64>,
}

impl Output {
    async fn publish(&self, ev: MarketWsEvent) -> bool {
        match ev {
            MarketWsEvent::BookTicker(q) if self.book.is_some() => {
                self.count.fetch_add(1, Ordering::Relaxed);
                self.book
                    .as_ref()
                    .is_some_and(|tx| tx.send(Some(q)).is_ok())
            }
            MarketWsEvent::DepthSnapshot(d) if self.depth.is_some() => self
                .depth
                .as_ref()
                .is_some_and(|tx| tx.send(Some(d)).is_ok()),
            MarketWsEvent::DepthSnapshot(_) | MarketWsEvent::BookTicker(_) => !matches!(
                self.control.try_send(ev),
                Err(mpsc::error::TrySendError::Closed(_))
            ),
            _ => self.control.send(ev).await.is_ok(),
        }
    }
}

async fn receive<S: tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin>(
    socket: &mut WebSocketStream<S>,
    reader: &mut Reader,
    out: &Output,
    retry: &mut u64,
) -> String {
    let mut deadline = Clock::now() + reader.idle;
    let previous_connection_ms = reader.seen_ms;
    reader.skew_drops = 0;
    let timeout_reason = |r: &Reader| {
        if r.skew_drops > 0 {
            format!(
                "no fresh data in {}ms ({} frames rejected for clock skew; offset={}ms)",
                r.idle.as_millis(),
                r.skew_drops,
                r.clock_offset_ms.load(Ordering::Relaxed)
            )
        } else {
            format!("no fresh data in {}ms", r.idle.as_millis())
        }
    };
    loop {
        if Clock::now() >= deadline {
            return timeout_reason(reader);
        }
        let msg = tokio::select! {
            biased;
            _ = out.control.closed() => return "receiver stopped".into(),
            _ = tokio::time::sleep_until(deadline) => return timeout_reason(reader),
            item = socket.next() => item,
        };
        match msg {
            Some(Ok(Message::Text(text))) => {
                let Some(ev) = parse_market_ws_frame(&text) else {
                    continue;
                };
                let now = reader.exchange_now_ms(Utc::now().timestamp_millis());
                let last = reader.seen_ms;
                if !reader.validate(&ev, now) || reader.seen_ms <= previous_connection_ms {
                    continue;
                }
                // Equal millisecond updates can change the spread but cannot keep a frozen clock alive.
                if reader.seen_ms > last {
                    let lag =
                        Duration::from_millis(now.saturating_sub(reader.seen_ms).max(0) as u64);
                    deadline = Clock::now() + reader.idle.saturating_sub(lag);
                    *retry = 500;
                    reader.skew_drops = 0;
                }
                if !out.publish(ev).await {
                    return "receiver stopped".into();
                }
            }
            Some(Ok(Message::Ping(p))) => {
                if !matches!(
                    timeout_at(
                        deadline.min(Clock::now() + WRITE),
                        socket.send(Message::Pong(p))
                    )
                    .await,
                    Ok(Ok(()))
                ) {
                    return "pong failed".into();
                }
            }
            Some(Ok(Message::Close(_))) | None => return "stream closed".into(),
            Some(Err(e)) => return format!("stream read: {e}"),
            _ => {}
        }
    }
}

async fn supervise(url: String, reader: Reader, out: Output) {
    supervise_with(&url, reader, out, || connect(&url)).await
}

async fn supervise_with<F, Fut, S>(url: &str, mut reader: Reader, out: Output, mut dial: F)
where
    F: FnMut() -> Fut,
    Fut: std::future::Future<Output = Result<WebSocketStream<S>, String>>,
    S: tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin,
{
    let mut retry = 500u64;
    while !out.control.is_closed() {
        let why = match dial().await {
            Ok(mut socket) => {
                if !out
                    .publish(MarketWsEvent::Connected {
                        url: url.to_owned(),
                    })
                    .await
                {
                    return;
                }
                receive(&mut socket, &mut reader, &out, &mut retry).await
            }
            Err(e) => e,
        };
        // Drop the stalled socket before notifying consumers or dialing again.
        let reason = format!("{url}: {why}");
        warn!(%reason, retry_ms=retry,"Reconnecting market feed");
        if !out.publish(MarketWsEvent::Disconnected { reason }).await {
            return;
        }
        tokio::select! {
            _ = out.control.closed() => return,
            _ = tokio::time::sleep(Duration::from_millis(retry)) => {}
        }
        retry = (2 * retry).min(15_000);
    }
}

pub(super) fn default_idle(kind: MarketKind) -> Duration {
    Duration::from_secs(if kind == MarketKind::CoinM { 20 } else { 5 })
}

pub(super) fn spawn(
    urls: MarketStreamUrls,
    symbol: &str,
    idle: Duration,
    clock_offset_ms: Arc<AtomicI64>,
    out: Output,
) -> tokio::task::JoinHandle<()> {
    let symbol = symbol.to_ascii_uppercase();
    tokio::spawn(async move {
        let Output {
            control,
            book,
            depth,
            count,
        } = out;
        let run = |url, kind, idle, book, depth| {
            supervise(
                url,
                Reader {
                    symbol: symbol.clone(),
                    kind,
                    idle,
                    seen_ms: 0,
                    clock_offset_ms: Arc::clone(&clock_offset_ms),
                    skew_drops: 0,
                },
                Output {
                    control: control.clone(),
                    book,
                    depth,
                    count: Arc::clone(&count),
                },
            )
        };
        // All three futures are owned by this task. Aborting it leaves no detached reconnect loops.
        tokio::join!(
            run(
                urls.book_url,
                Channel::Book,
                idle.max(Duration::from_millis(1)),
                book,
                None
            ),
            run(
                urls.depth_url,
                Channel::Depth,
                Duration::from_secs(20),
                None,
                depth
            ),
            run(
                urls.kline_url,
                Channel::Kline,
                Duration::from_secs(90),
                None,
                None
            ),
        );
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio_tungstenite::tungstenite::protocol::Role;

    #[test]
    fn quote_clock_checks_timestamp_symbol_and_spread() {
        let offset = Arc::new(AtomicI64::new(0));
        let mut r = Reader {
            kind: Channel::Book,
            symbol: "ETHUSDC".into(),
            idle: default_idle(MarketKind::UsdM),
            seen_ms: 0,
            clock_offset_ms: Arc::clone(&offset),
            skew_drops: 0,
        };
        assert_eq!(default_idle(MarketKind::CoinM), Duration::from_secs(20));
        let quote = |sym: &str, time, ask: i32| {
            MarketWsEvent::BookTicker(BookTicker {
                symbol: sym.into(),
                bid: Decimal::ONE,
                ask: Decimal::from(ask),
                event_time_ms: time,
            })
        };
        for q in [
            quote("ETHUSDC", 0, 2),
            quote("ETHUSDC", 4999, 2),
            quote("ETHUSDC", 13_000, 2),
            quote("ETHUSDC", 9900, 1),
            quote("OTHER", 9900, 2),
        ] {
            assert!(!r.validate(&q, 10_000));
        }
        assert_eq!(r.skew_drops, 1);
        assert!(r.validate(&quote("ETHUSDC", 5000, 2), 10_000));
        assert!(!r.validate(&quote("ETHUSDC", 4999, 2), 9000));

        // Windows local clock 5s behind Binance (+5000ms offset) must stay valid once synced.
        offset.store(5_000, Ordering::Relaxed);
        let ex_now = r.exchange_now_ms(10_000);
        assert_eq!(ex_now, 15_000);
        assert!(r.validate(&quote("ETHUSDC", 14_950, 2), ex_now));
        // Windows local clock 5s ahead of Binance (-5000ms offset) must stay valid once synced.
        offset.store(-5_000, Ordering::Relaxed);
        let ex_now_fast = r.exchange_now_ms(20_000);
        assert_eq!(ex_now_fast, 15_000);
        assert!(r.validate(&quote("ETHUSDC", 14_990, 2), ex_now_fast));
    }

    #[tokio::test]
    async fn silent_open_socket_and_ping_replay_reconnect_without_duplicate_consumers() {
        timeout(Duration::from_secs(7),async {
            let (dial, mut sockets) = mpsc::channel(1);
            let connect_mock = move || {
                let dial = dial.clone();
                async move {
                    let (client, server) = tokio::io::duplex(4096);
                    dial.send(server).await.unwrap();
                    Ok(WebSocketStream::from_raw_socket(client,Role::Client,None).await)
                }
            };
            let (tx,mut rx)=mpsc::channel(16);
            let (book,mut quotes)=watch::channel(None);
            let reader=Reader{kind:Channel::Book,symbol:"ETHUSDC".into(),idle:Duration::from_millis(350),seen_ms:0,clock_offset_ms:Arc::new(AtomicI64::new(0)),skew_drops:0};
            let task=tokio::spawn(supervise_with("mock@bookTicker",reader,Output{control:tx,book:Some(book),depth:None,count:Arc::new(AtomicU64::new(0))},connect_mock));
            let mut previous = 0;
            for attempt in 0..3 {
                let mut sock=WebSocketStream::from_raw_socket(sockets.recv().await.unwrap(),Role::Server,None).await;
                assert!(matches!(rx.recv().await,Some(MarketWsEvent::Connected{..})));
                // The watch channel retains the last value, including same-ms frames.
                quotes.mark_unchanged();
                let ts=Utc::now().timestamp_millis();
                let quote=Message::Text(format!(r#"{{"e":"bookTicker","s":"ETHUSDC","b":"1","a":"2","E":{ts}}}"#));
                sock.send(quote.clone()).await.unwrap();
                quotes.changed().await.unwrap();
                let seen=quotes.borrow_and_update().as_ref().unwrap().event_time_ms;
                assert!(seen>previous);
                previous=seen;
                if attempt==2 {break;}
                if attempt==1 {
                    // Keep the transport busy without advancing the exchange clock.
                    tokio::spawn(async move {
                        for _ in 0..48 {
                            if sock.send(Message::Ping(vec![1])).await.is_err() || sock.send(quote.clone()).await.is_err(){break;}
                            tokio::time::sleep(Duration::from_millis(40)).await;
                        }
                    });
                }
                let ev=timeout(Duration::from_millis(1300),rx.recv()).await.unwrap();
                assert!(matches!(ev,Some(MarketWsEvent::Disconnected{reason}) if reason.contains("no fresh data")));
            }
            drop(rx);
            task.await.unwrap();
        }).await.unwrap();
    }
}
