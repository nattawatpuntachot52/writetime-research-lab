use std::collections::{BTreeMap, BTreeSet};
use std::net::SocketAddr;
use std::path::PathBuf;
use std::str::FromStr;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use chrono::{SecondsFormat, Utc};
use exchange_binance::{
    ws::spawn_market_with_quote_timeout, AccountType, BinanceClient, BookTicker, ExchangeVenue,
    MarketKind, MarketWsEvent, OrderBookSnapshot, UserWsRouteKey,
};
use ledger_store::{LedgerStore, LotStatus};
use rust_decimal::prelude::ToPrimitive;
use rust_decimal::Decimal;
use tokio::sync::{oneshot, watch};
use tokio::task::JoinHandle;
use tracing::{info, warn};
use trading_core::{ProductType, SymbolFilters};

use crate::config::{ExecutionMode, RuntimeConfig, StrategyModel};
use crate::dispatcher::{execute_live_buy_tick, reconcile_with_venue};
use crate::engine::{Z1RuntimeEngine, PROGRESSIVE_HISTORY_BARS};
use crate::portfolio::PortfolioExposureBook;
use crate::server::{build_router, resolve_slot_account_type, AppState, EngineSlot};

/// Launch configuration for an additional in-process strategy engine sharing the War Room server.
#[derive(Debug, Clone)]
pub struct ExtraEngineLaunchConfig {
    pub engine_id: String,
    pub label: String,
    pub model_label: String,
    pub config: RuntimeConfig,
    pub account_type: AccountType,
    pub data_dir: PathBuf,
    pub offline: bool,
    pub seed_from_db: Option<PathBuf>,
    pub live_mirror_sync_sec: u64,
}

/// Build the owner-authorized `SOLUSD_PERP` COIN-M `B-428` secondary engine launch preset.
///
/// Always boots paused (`running = false`) with its own isolated SQLite DB (`data_dir/state.db`),
/// `$600` initial capital base (`10 SOL`), `$10`/contract inverse sizing, `Cap 30`, `Zone $28–$120`,
/// `L_max $240`, `client_prefix = Z1B428`, and ZERO coupling to `data/live_z1/state.db`.
#[must_use]
pub fn sol_b428_launch_preset(
    mode: ExecutionMode,
    base_account_type: AccountType,
    data_dir: PathBuf,
    offline: bool,
) -> ExtraEngineLaunchConfig {
    let mut cfg = RuntimeConfig::sol_b428_coinm_default();
    cfg.mode = mode;
    cfg.start_paused = true;
    ExtraEngineLaunchConfig {
        engine_id: "sol_b428".into(),
        label: "SOLUSD_PERP · B-428 · COIN-M".into(),
        model_label: "B-428".into(),
        config: cfg,
        account_type: resolve_slot_account_type(MarketKind::CoinM, base_account_type),
        data_dir,
        offline,
        seed_from_db: None,
        live_mirror_sync_sec: 0,
    }
}

#[derive(Debug, Clone)]
pub struct RuntimeLaunchConfig {
    pub mode: ExecutionMode,
    pub account_type: AccountType,
    pub host: String,
    pub port: u16,
    pub data_dir: PathBuf,
    pub symbol: String,
    pub canary_max_qty: String,
    pub offline: bool,
    pub seed_from_db: Option<PathBuf>,
    pub live_mirror_sync_sec: u64,
    pub extra_engines: Vec<ExtraEngineLaunchConfig>,
    /// Optional full preset for the primary engine (e.g. `RuntimeConfig::eth_b529_usdm_default()`).
    /// `None` restores the last selected ETHUSDC model, defaulting to B-206. Presets share the same portfolio slot
    /// (`eth_z1`) and ledger/seed rules as B-206.
    pub primary_config: Option<RuntimeConfig>,
}

impl Default for RuntimeLaunchConfig {
    fn default() -> Self {
        Self {
            mode: ExecutionMode::Shadow,
            account_type: AccountType::PortfolioMargin,
            host: "127.0.0.1".into(),
            port: 8789,
            data_dir: PathBuf::from("data/live_z1_rust_shadow"),
            symbol: "ETHUSDC".into(),
            canary_max_qty: "0.10".into(),
            offline: false,
            seed_from_db: None,
            live_mirror_sync_sec: 10,
            extra_engines: Vec::new(),
            primary_config: None,
        }
    }
}

/// Numbered slots use stable, equal-length order namespaces so cancellation and fills
/// can never be routed to another bot on the same ETHUSDC position.
pub const MAX_ETH_BOTS: u8 = 8;

/// Prewarm an empty ETH slot. Only the primary can seed or mirror a legacy ledger.
pub fn eth_bot_launch_preset(
    slot: u8,
    launch: &RuntimeLaunchConfig,
) -> Result<ExtraEngineLaunchConfig, String> {
    if !(2..=MAX_ETH_BOTS).contains(&slot) {
        return Err(format!("extra ETH bot number must be 2..={MAX_ETH_BOTS}"));
    }
    if !launch.symbol.trim().eq_ignore_ascii_case("ETHUSDC") || launch.account_type.is_coin_m() {
        return Err("ETH bots require an ETHUSDC USD-M primary engine".into());
    }
    let engine_id = format!("eth_{slot:02}");
    let mut config = RuntimeConfig::eth_b560_usdm_default();
    config.mode = launch.mode;
    config.client_prefix = format!("Z1E{slot:03}");
    config.start_paused = true;
    config.initial_capital_usdc = 0.0;
    config.warmup_1m_bars = PROGRESSIVE_HISTORY_BARS;
    if let Ok(cap) = Decimal::from_str(&launch.canary_max_qty) {
        if cap > Decimal::ZERO {
            config.canary_max_open_qty = cap;
        }
    }
    Ok(ExtraEngineLaunchConfig {
        data_dir: launch.data_dir.join(&engine_id),
        engine_id,
        label: format!("ETH {slot:02} · ETHUSDC · B-560 · USD-M"),
        model_label: StrategyModel::B560.label().into(),
        config,
        account_type: launch.account_type,
        offline: launch.offline,
        seed_from_db: None,
        live_mirror_sync_sec: 0,
    })
}

/// Validate before opening any SQLite connection, connecting a feed or starting a task.
fn validate_slots(
    launch: &RuntimeLaunchConfig,
    primary_id: &str,
    primary: &RuntimeConfig,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let mut ids = BTreeSet::new();
    let mut dirs = BTreeSet::new();
    let mut routes: Vec<UserWsRouteKey> = Vec::new();
    if primary.is_extra_eth() {
        return Err("a numbered ETH bot cannot replace the primary ledger".into());
    }
    let slots = std::iter::once((primary_id, primary, &launch.data_dir)).chain(
        launch
            .extra_engines
            .iter()
            .map(|s| (s.engine_id.as_str(), &s.config, &s.data_dir)),
    );
    for (id, cfg, dir) in slots {
        if id.is_empty()
            || !id
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-'))
            || !ids.insert(id.to_ascii_lowercase())
        {
            return Err(format!("duplicate or invalid engine id: {id:?}").into());
        }
        let route = UserWsRouteKey::new(&cfg.symbol, &cfg.client_prefix)?;
        if route.client_prefix != cfg.client_prefix || routes.iter().any(|r| r.overlaps(&route)) {
            return Err(format!("overlapping or invalid order prefix for {id}").into());
        }
        routes.push(route);
        std::fs::create_dir_all(dir)?;
        let canonical = std::fs::canonicalize(dir)?;
        let database = canonical.join("state.db");
        if database.is_symlink()
            || (cfg.is_extra_eth() && dir.is_symlink())
            || !dirs.insert(canonical)
        {
            return Err(format!("duplicate or linked ledger for {id}").into());
        }
    }
    for extra in &launch.extra_engines {
        if !extra.config.symbol.eq_ignore_ascii_case("ETHUSDC") {
            continue;
        }
        let valid_identity = extra.config.eth_bot_number().is_some_and(|num| {
            (2..=MAX_ETH_BOTS).contains(&num) && extra.engine_id == format!("eth_{num:02}")
        });
        if !valid_identity
            || primary.eth_bot_number() != Some(1)
            || launch.account_type.is_coin_m()
            || extra.config.mode != launch.mode
            || extra.account_type != launch.account_type
            || extra.offline != launch.offline
            || extra.seed_from_db.is_some()
            || extra.live_mirror_sync_sec != 0
        {
            return Err(format!(
                "invalid ETH slot or ledger mirroring for {}",
                extra.engine_id
            )
            .into());
        }
    }
    Ok(())
}

pub struct RunningServer {
    pub addr: SocketAddr,
    pub state: Arc<AppState>,
    shutdown_tx: Option<oneshot::Sender<()>>,
    server_task: JoinHandle<()>,
    bg_tasks: Vec<JoinHandle<()>>,
}

impl RunningServer {
    pub async fn wait_for_ctrl_c(mut self) {
        let _ = tokio::signal::ctrl_c().await;
        info!("Shutdown signal received; zeroizing RAM credentials & flushing WAL...");
        self.shutdown().await;
    }

    pub async fn shutdown(&mut self) {
        for task in self.bg_tasks.drain(..) {
            task.abort();
        }
        if let Some(tx) = self.shutdown_tx.take() {
            let _ = tx.send(());
        }
        let _ = (&mut self.server_task).await;
    }

    pub fn trigger_shutdown(&mut self) {
        for task in self.bg_tasks.drain(..) {
            task.abort();
        }
        if let Some(tx) = self.shutdown_tx.take() {
            let _ = tx.send(());
        }
    }
}

impl Drop for RunningServer {
    fn drop(&mut self) {
        for task in self.bg_tasks.drain(..) {
            task.abort();
        }
    }
}

fn default_ethusdc_filters(symbol: &str) -> SymbolFilters {
    SymbolFilters {
        symbol: symbol.to_string(),
        tick_size: Decimal::new(1, 2),
        step_size: Decimal::new(1, 3),
        min_qty: Decimal::new(1, 3),
        min_notional: Decimal::from(20),
        pct_up: Decimal::new(105, 2),
        pct_down: Decimal::new(95, 2),
        quote_asset: "USDC".into(),
        product_type: ProductType::UsdM,
    }
}

fn default_coinm_filters(symbol: &str, contract_size_usd: Decimal) -> SymbolFilters {
    SymbolFilters {
        symbol: symbol.to_string(),
        tick_size: Decimal::new(1, 3), // 0.001 for SOLUSD_PERP
        step_size: Decimal::ONE,
        min_qty: Decimal::ONE,
        min_notional: contract_size_usd,
        pct_up: Decimal::new(105, 2),
        pct_down: Decimal::new(95, 2),
        quote_asset: "USD".into(),
        product_type: ProductType::CoinM { contract_size_usd },
    }
}

fn fallback_filters_for_config(cfg: &RuntimeConfig) -> SymbolFilters {
    match cfg.product_type {
        ProductType::CoinM { contract_size_usd } => {
            default_coinm_filters(&cfg.symbol, contract_size_usd)
        }
        ProductType::UsdM => default_ethusdc_filters(&cfg.symbol),
    }
}

struct BuiltSlot {
    slot: Arc<EngineSlot>,
    pub_client: BinanceClient,
    offline: bool,
    resolved_seed_db: Option<PathBuf>,
    live_mirror_sync_sec: u64,
    db_path: PathBuf,
}

const LIVE_BACKUP_PERIOD: Duration = Duration::from_secs(30 * 60);

/// One sequential worker per runtime. Collect paths at boot, not engine locks
/// during trading. The read-only source reports any newly allocated ETH slots.
fn spawn_ledger_backups(built: &[BuiltSlot]) -> JoinHandle<()> {
    let plans: Vec<_> = built
        .iter()
        .filter(|b| !b.offline)
        .map(|b| {
            let extra = b
                .slot
                .engine
                .lock()
                .expect("engine mutex")
                .config
                .is_extra_eth();
            (b.slot.engine_id.clone(), b.db_path.clone(), extra)
        })
        .collect();
    tokio::spawn(async move {
        let mut tick = tokio::time::interval(LIVE_BACKUP_PERIOD);
        tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        loop {
            tick.tick().await;
            for (engine_id, source, extra) in &plans {
                let path = source.clone();
                let extra = *extra;
                let result = tokio::task::spawn_blocking(move || {
                    ledger_store::backup::rolling(&path, extra)
                })
                .await;
                match result {
                    Ok(Ok(Some(_))) => info!(%engine_id, "Verified local ledger snapshot"),
                    Ok(Ok(None)) => (),
                    Ok(Err(err)) => warn!(%engine_id, %err, "Local ledger backup failed"),
                    Err(err) => warn!(%engine_id, %err, "Local backup task failed"),
                }
            }
        }
    })
}

#[allow(clippy::too_many_arguments)]
fn build_engine_slot(
    engine_id: String,
    label: String,
    model_label: String,
    mut cfg: RuntimeConfig,
    account_type: AccountType,
    data_dir: PathBuf,
    offline: bool,
    seed_from_db: Option<PathBuf>,
    is_primary: bool,
    restore_saved_model: bool,
    live_mirror_sync_sec: u64,
) -> Result<BuiltSlot, Box<dyn std::error::Error + Send + Sync>> {
    let db_path = data_dir.join("state.db");
    // LedgerStore::open_with_options can migrate a legacy schema. Preserve the
    // original first, before opening the writer. Never manufacture a source DB.
    if cfg.mode == ExecutionMode::Live && !offline {
        ledger_store::backup::before_upgrade(&db_path)
            .map_err(|err| format!("pre-upgrade snapshot failed for {engine_id}: {err}"))?;
    }
    let contract_size_f64 = cfg
        .product_type
        .contract_size_usd()
        .and_then(|c| c.to_f64());
    let ledger = Arc::new(LedgerStore::open_with_options(
        &db_path,
        &cfg.client_prefix,
        contract_size_f64,
        cfg.initial_capital_usdc,
    )?);

    // Safe read-only SQLite online backup sync ONLY for primary USD-M ETH Shadow/Paper when enabled.
    let resolved_seed_db: Option<PathBuf> = seed_from_db.or_else(|| {
        if is_primary
            && !cfg.product_type.is_coin_m()
            && matches!(cfg.mode, ExecutionMode::Shadow | ExecutionMode::Paper)
        {
            let candidate = PathBuf::from("data/live_z1/state.db");
            if candidate.exists() {
                return Some(candidate);
            }
        }
        None
    });

    let mut synced_source_label = String::new();
    let mut initial_sync_utc = String::new();
    if let Some(ref src_db) = resolved_seed_db {
        let should_seed = match cfg.mode {
            ExecutionMode::Shadow => true,
            ExecutionMode::Paper => ledger.lot_count().unwrap_or(0) == 0,
            ExecutionMode::Canary | ExecutionMode::Live => false,
        };
        if should_seed {
            match ledger.sync_from_readonly_source(src_db) {
                Ok(true) => {
                    synced_source_label = src_db.display().to_string();
                    initial_sync_utc = Utc::now().to_rfc3339_opts(SecondsFormat::Secs, true);
                    info!(
                        engine_id = %engine_id,
                        src = %synced_source_label,
                        lots = ledger.lot_count().unwrap_or(0),
                        mode = cfg.mode.as_str(),
                        "Synced historical ledger snapshot from legacy DB (read-only online backup)"
                    );
                }
                Ok(false) => {}
                Err(err) => warn!(
                    engine_id = %engine_id,
                    src = %src_db.display(),
                    "Legacy DB read-only sync skipped due to error: {err}"
                ),
            }
        } else if src_db.exists() {
            synced_source_label = src_db.display().to_string();
        }
    }

    // Restore after seeding, before constructing the providers. A restart can legitimately
    // have resting orders for the saved model, unlike a request to switch strategies.
    let mut bind_owner = false;
    if cfg.is_eth_bot() {
        let owner = ledger.get_meta("eth_slot_prefix", "")?;
        if !owner.is_empty() && owner != cfg.client_prefix {
            return Err(format!("ledger belongs to another ETH bot: {owner}").into());
        }
        if !is_primary {
            cfg.start_paused = true;
            // A copied or relinked ledger must never inherit another bot's active orders.
            let open = [LotStatus::OpenBuy, LotStatus::OpenTp, LotStatus::Holding];
            for lot in ledger.list_lots(Some(&open))? {
                if !exchange_binance::owns_client_order_id(&cfg.client_prefix, &lot.client_buy_id)
                    || (!lot.client_sell_id.is_empty()
                        && !exchange_binance::owns_client_order_id(
                            &cfg.client_prefix,
                            &lot.client_sell_id,
                        ))
                {
                    return Err(format!(
                        "foreign order in {engine_id} ledger (lot {})",
                        lot.lot_id
                    )
                    .into());
                }
            }
            bind_owner = owner.is_empty();
        }
        cfg.warmup_1m_bars = cfg.warmup_1m_bars.max(PROGRESSIVE_HISTORY_BARS);
        if restore_saved_model {
            let saved = ledger.get_meta("active_model", "")?;
            if !saved.is_empty() {
                let model = if let Some(m) = StrategyModel::parse(&saved) {
                    m
                } else if StrategyModel::is_retired_eth_model(&saved) {
                    if !ledger.list_lots(Some(&[LotStatus::OpenBuy]))?.is_empty() {
                        return Err(format!(
                            "cannot auto-migrate retired ETH strategy model {saved:?} while a pending BUY order exists"
                        )
                        .into());
                    }
                    let migrated = if is_primary {
                        StrategyModel::B206
                    } else {
                        StrategyModel::B560
                    };
                    ledger.set_meta("active_model", migrated.tag())?;
                    cfg.start_paused = true;
                    warn!(
                        engine_id = %engine_id,
                        retired = %saved,
                        migrated = migrated.label(),
                        "Auto-migrated retired ETH strategy model; resting TPs preserved"
                    );
                    migrated
                } else {
                    return Err(format!("unknown saved ETH strategy model {saved:?}").into());
                };
                model.apply(&mut cfg);
                // Match the explicit B-560 progressive preset even for a paper or shadow restart.
                if model == StrategyModel::B560 {
                    cfg.start_paused = true;
                }
                info!(
                    model = model.label(),
                    "Restored saved strategy model from ledger meta"
                );
            }
        }
        if let Some(selected) = cfg.active_eth_model() {
            for lot in ledger.list_lots(Some(&[LotStatus::OpenBuy]))? {
                // The entry ID survives adoption, even if a legacy ledger stored the
                // then-active strategy as the orphan's fallback model.
                let owner = StrategyModel::from_entry_id(&lot.client_buy_id, &cfg.client_prefix)
                    .or_else(|| StrategyModel::parse(&LedgerStore::model_tag(&lot.model_spec)));
                if owner != Some(selected)
                    && (!is_primary || owner.is_some() || selected.uses_model_sizing())
                {
                    return Err(format!(
                        "cannot boot {} with a pending BUY for a different or unknown model (lot {})",
                        selected.label(), lot.lot_id
                    ).into());
                }
            }
        }
    }

    let market_kind = if cfg.product_type.is_coin_m() {
        MarketKind::CoinM
    } else {
        MarketKind::UsdM
    };
    let unsupported_market = !account_type.supports_market_kind(market_kind);
    let effective_offline = offline || unsupported_market;

    let pub_client = BinanceClient::new_public(account_type, &cfg.client_prefix)?;
    // Online slots receive shared exchange filters before any dispatcher or HTTP task starts.
    let filters = fallback_filters_for_config(&cfg);

    let mut engine = Z1RuntimeEngine::new(cfg.clone(), filters, ledger)?;
    if bind_owner {
        engine
            .ledger
            .set_meta("eth_slot_prefix", &cfg.client_prefix)?;
    }
    engine.telemetry.seed_source_db = synced_source_label;
    engine.telemetry.last_db_sync_utc = initial_sync_utc;
    if unsupported_market {
        engine.telemetry.running = false;
        engine.telemetry.last_error = format!(
            "COIN-M market ({}) is unsupported on {}; kept offline/paused (fail-closed)",
            cfg.symbol,
            account_type.as_str()
        );
        warn!(
            engine_id = %engine_id,
            symbol = %cfg.symbol,
            account_type = account_type.as_str(),
            "COIN-M engine kept offline on unsupported account_type (never routed to mainnet dapi)"
        );
    }

    let slot = EngineSlot::new(engine_id, label, model_label, account_type, engine);
    Ok(BuiltSlot {
        slot,
        pub_client,
        offline: effective_offline,
        resolved_seed_db,
        live_mirror_sync_sec,
        db_path,
    })
}

/// Each market receives one REST snapshot regardless of the number of strategies.
/// Its immutable candles seed separate signal, sizing and TP providers in each slot.
async fn warmup_market(symbol: &str, members: &[&BuiltSlot]) {
    let client = &members[0].pub_client;
    let filters = client
        .fetch_symbol_filters(symbol)
        .await
        .map_err(|e| {
            warn!(%symbol, "Using fallback filters (exchangeInfo fetch failed: {e})");
        })
        .ok();
    let depth = client
        .fetch_order_book_depth(symbol, 20)
        .await
        .map_err(|e| {
            warn!(%symbol, "Warmup L2 orderbook fetch failed: {e}");
        })
        .ok();
    let client = &members[0].pub_client;
    match client.sync_clock_offset().await {
        Ok(offset_ms) => info!(%symbol, offset_ms, "Synchronized exchange clock offset"),
        Err(e) => warn!(%symbol, "Exchange clock offset sync failed (using 0ms): {e}"),
    }
    let clock_offset = client.clock_offset_handle();
    for member in members {
        member
            .slot
            .engine
            .lock()
            .expect("engine mutex")
            .clock_offset_ms = Arc::clone(&clock_offset);
    }
    let count = members
        .iter()
        .map(|member| {
            member
                .slot
                .engine
                .lock()
                .expect("engine mutex")
                .config
                .warmup_1m_bars
        })
        .max()
        .unwrap_or(1500);
    let cutoff_ms = Utc::now().timestamp_millis();
    let history = if count > 1500 {
        client
            .fetch_klines_1m_history(symbol, count.saturating_add(1))
            .await
    } else {
        client.fetch_klines_1m(symbol, 1500).await
    };
    let bars = match history {
        Ok(bars) => bars,
        Err(e) => {
            warn!(%symbol, "Warmup klines fetch failed: {e}");
            Vec::new()
        }
    };
    for member in members {
        let mut eng = member.slot.engine.lock().expect("engine mutex");
        if let Some(filters) = &filters {
            eng.filters = filters.clone();
        }
        if let Some(depth) = &depth {
            eng.on_order_book(depth.clone());
        }
        let fed = eng.ingest_history(&bars, cutoff_ms);
        if eng.active_model().is_some() && !eng.model_history_ready(Utc::now().timestamp_millis()) {
            warn!(engine_id = %member.slot.engine_id, bars = fed,
                "Incomplete history blocks B-280 and B-529 live entries until caught up");
        }
        info!(engine_id = %member.slot.engine_id, %symbol, bars = fed,
            last_bar_open_utc = %eng.telemetry.last_bar_open_utc,
            signal = %eng.telemetry.signal_label,
            spacing_pct = eng.telemetry.spacing_pct,
            "Warmed up signal, spacing & live OHLCV buffer from Binance 1m klines");
    }
}

/// Each bot clones the watch receivers, so a slower ledger cannot delay another's quotes.
struct SharedFeed {
    book_rx: watch::Receiver<Option<BookTicker>>,
    depth_rx: watch::Receiver<Option<OrderBookSnapshot>>,
    raw_book_frames: Arc<AtomicU64>,
}

fn spawn_market_tasks(
    symbol: String,
    members: &[&BuiltSlot],
    bg_tasks: &mut Vec<JoinHandle<()>>,
) -> SharedFeed {
    let history_client = members[0].pub_client.clone();
    let clock_offset = history_client.clock_offset_handle();
    for member in members {
        member
            .slot
            .engine
            .lock()
            .expect("engine mutex")
            .clock_offset_ms = Arc::clone(&clock_offset);
    }
    // Keep unbiased Binance-vs-Windows clock offset fresh across multi-day runs.
    let clock_client = history_client.clone();
    let clock_symbol = symbol.clone();
    bg_tasks.push(tokio::spawn(async move {
        let mut tick = tokio::time::interval(Duration::from_secs(15 * 60));
        tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        tick.tick().await;
        loop {
            tick.tick().await;
            match clock_client.sync_clock_offset().await {
                Ok(offset_ms) => {
                    info!(symbol = %clock_symbol, offset_ms, "Refreshed exchange clock offset");
                }
                Err(e) => {
                    warn!(symbol = %clock_symbol, "Periodic exchange clock sync warning: {e}");
                }
            }
        }
    }));
    // Each symbol has a shared feed. Respect its tightest configured quote deadline.
    let idle_ms = members
        .iter()
        .map(|m| {
            m.slot
                .engine
                .lock()
                .expect("engine mutex")
                .config
                .max_feed_stale_ms
        })
        .min()
        .expect("market has a consumer")
        .max(1);
    let streams = spawn_market_with_quote_timeout(
        history_client.endpoints(),
        &symbol,
        Duration::from_millis(idle_ms as u64),
        clock_offset,
    );
    let mut ws_rx = streams.control_rx;
    bg_tasks.push(streams.handle);
    let slots: Vec<_> = members.iter().map(|m| Arc::clone(&m.slot)).collect();
    // Isolate slow 1m REST kline catch-up from bookTicker/depth lifecycle events so
    // `ws_connected` / `price_fresh` never stall behind a history HTTP request.
    let (kline_tx, mut kline_rx) = tokio::sync::mpsc::channel::<MarketWsEvent>(64);
    let kline_slots = slots.clone();
    let kline_symbol = symbol.clone();
    bg_tasks.push(tokio::spawn(async move {
        let mut next_full_retry = Instant::now();
        while let Some(ev) = kline_rx.recv().await {
            let cutoff = match &ev {
                MarketWsEvent::Connected { url } if url.contains("kline_1m") => {
                    Some(Utc::now().timestamp_millis())
                }
                MarketWsEvent::ClosedKline1m(bar) => {
                    Some(bar.open_time_ms.min(Utc::now().timestamp_millis()))
                }
                _ => None,
            };
            if let Some(cutoff_ms) = cutoff {
                // One catch-up request covers all consumers. Short gaps can still be
                // filled while another consumer is cooling down after a full retry.
                let missing = kline_slots
                    .iter()
                    .map(|slot| {
                        slot.engine
                            .lock()
                            .expect("engine mutex")
                            .missing_history_before(cutoff_ms)
                    })
                    .filter(|count| {
                        *count < PROGRESSIVE_HISTORY_BARS || Instant::now() >= next_full_retry
                    })
                    .max()
                    .unwrap_or(0);
                if missing > 0 {
                    if missing == PROGRESSIVE_HISTORY_BARS {
                        next_full_retry = Instant::now() + Duration::from_secs(300);
                    }
                    match history_client
                        .fetch_klines_1m_history(&kline_symbol, missing + 2)
                        .await
                    {
                        Ok(bars) => {
                            for slot in &kline_slots {
                                let mut eng = slot.engine.lock().expect("engine mutex");
                                let fed = eng.ingest_history(&bars, cutoff_ms);
                                info!(engine_id = %slot.engine_id, missing, fed, "Closed kline catch-up");
                            }
                        }
                        Err(e) => warn!(symbol = %kline_symbol, "Kline catch-up failed: {e}"),
                    }
                }
            }
            fan_out_market_event(&kline_slots, &ev);
        }
    }));
    bg_tasks.push(tokio::spawn(async move {
        while let Some(ev) = ws_rx.recv().await {
            let route_to_kline = match &ev {
                MarketWsEvent::ClosedKline1m(_) => true,
                MarketWsEvent::Connected { url } if url.contains("kline_1m") => true,
                _ => false,
            };
            if route_to_kline {
                if kline_tx.send(ev).await.is_err() {
                    break;
                }
            } else {
                fan_out_market_event(&slots, &ev);
            }
        }
    }));
    SharedFeed {
        book_rx: streams.book_rx,
        depth_rx: streams.depth_rx,
        raw_book_frames: streams.raw_book_frames,
    }
}

fn fan_out_market_event(slots: &[Arc<EngineSlot>], ev: &MarketWsEvent) {
    for slot in slots {
        apply_market_event(slot, ev);
    }
}

fn apply_market_event(slot_ws: &EngineSlot, ev: &MarketWsEvent) {
    let mut eng = slot_ws.engine.lock().expect("engine mutex");
    match ev {
        MarketWsEvent::Connected { url } => {
            if url.contains("kline_1m") {
                eng.telemetry.ws_kline_connected = true;
            } else if url.contains("depth") {
                eng.telemetry.ws_depth_connected = true;
            } else {
                eng.telemetry.ws_connected = true;
            }
            info!(engine_id = %slot_ws.engine_id, %url, "Market WS connected");
        }
        MarketWsEvent::Disconnected { reason } => {
            if reason.contains("kline_1m") {
                eng.telemetry.ws_kline_connected = false;
            } else if reason.contains("depth") {
                eng.telemetry.ws_depth_connected = false;
            } else {
                eng.telemetry.ws_connected = false;
                eng.telemetry.awaiting_quote = true;
                eng.telemetry.quote_disconnects = eng.telemetry.quote_disconnects.saturating_add(1);
                eng.reset_feed_window();
            }
            warn!(engine_id = %slot_ws.engine_id, %reason, "Market WS disconnected");
        }
        MarketWsEvent::BookTicker(bt) => {
            let now_ms = Utc::now().timestamp_millis();
            let _ = eng.on_book_ticker(bt, now_ms);
        }
        MarketWsEvent::DepthSnapshot(ob) => {
            eng.on_order_book(ob.clone());
        }
        MarketWsEvent::ClosedKline1m(bar) => {
            if bar.open_time_ms <= eng.telemetry.last_bar_open_ms {
                return;
            }
            let sig = eng.on_closed_bar(bar);
            if eng.telemetry.last_bar_open_ms != bar.open_time_ms {
                warn!(engine_id = %slot_ws.engine_id, "Ignored invalid 1m kline");
                return;
            }
            eng.telemetry.closed_bars_ws = eng.telemetry.closed_bars_ws.saturating_add(1);
            if !eng.is_configured() {
                return;
            }
            let _ = eng.ledger.log_event(
                "INFO",
                "BAR_1M_CLOSED",
                &format!(
                    "1m bar {} closed @ {:.3} | signal={} | spacing={:.4}%",
                    eng.telemetry.last_bar_open_utc,
                    bar.close,
                    eng.telemetry.signal_label,
                    eng.telemetry.spacing_pct
                ),
            );
            info!(
                engine_id = %slot_ws.engine_id,
                bar_open_utc = %eng.telemetry.last_bar_open_utc,
                close = bar.close,
                signal = sig.as_i8(),
                spacing = eng.telemetry.spacing_pct,
                closed_bars_ws = eng.telemetry.closed_bars_ws,
                "Closed 1m bar processed"
            );
        }
    }
}

fn spawn_quote_consumers(
    slot: &Arc<EngineSlot>,
    feed: &SharedFeed,
    bg_tasks: &mut Vec<JoinHandle<()>>,
) -> Arc<std::sync::Mutex<Option<BookTicker>>> {
    let mut book_rx = feed.book_rx.clone();
    let mut depth_rx = feed.depth_rx.clone();
    let latest_bt = Arc::new(std::sync::Mutex::new(None::<BookTicker>));

    // Latest-only BookTicker consumer: zero TCP socket backpressure, always evaluates freshest BBO.
    let slot_bt = Arc::clone(slot);
    let latest_bt_ws = Arc::clone(&latest_bt);
    let raw_frames_bt = Arc::clone(&feed.raw_book_frames);
    bg_tasks.push(tokio::spawn(async move {
        let mut next_idle_tick = Instant::now();
        while book_rx.changed().await.is_ok() {
            let bt_opt = book_rx.borrow_and_update().clone();
            if let Some(bt) = bt_opt {
                let raw_total = raw_frames_bt.load(Ordering::Relaxed);
                let mut eng = slot_bt.engine.lock().expect("engine mutex");
                // Keep spare displays warm without querying their idle ledgers on each tick.
                if !eng.is_configured() {
                    if Instant::now() < next_idle_tick {
                        continue;
                    }
                    next_idle_tick = Instant::now() + Duration::from_secs(1);
                }
                let now_ms = Utc::now().timestamp_millis();
                let _ = eng.on_book_ticker(&bt, now_ms);
                // Publish after the watchdog has checked the gap, never before it can pause entries.
                let ex_now = eng.exchange_now_ms(now_ms);
                if eng.price_fresh(now_ms)
                    && eng.telemetry.last_tick_ms == bt.event_time_ms.min(ex_now)
                {
                    *latest_bt_ws.lock().expect("bt mutex") = Some(bt);
                }
                if raw_total > eng.telemetry.ws_events_total {
                    eng.telemetry.ws_events_total = raw_total;
                }
            }
        }
    }));

    // Latest-only L2 Depth20 consumer: zero queue lag for DOM orderbook visualization.
    let slot_depth = Arc::clone(slot);
    bg_tasks.push(tokio::spawn(async move {
        while depth_rx.changed().await.is_ok() {
            let ob_opt = depth_rx.borrow_and_update().clone();
            if let Some(ob) = ob_opt {
                let mut eng = slot_depth.engine.lock().expect("engine mutex");
                eng.on_order_book(ob);
            }
        }
    }));
    latest_bt
}

fn spawn_slot_tasks(
    built: &BuiltSlot,
    feed: Option<&SharedFeed>,
    state: &Arc<AppState>,
    is_primary: bool,
    bg_tasks: &mut Vec<JoinHandle<()>>,
) {
    let slot = Arc::clone(&built.slot);
    let mode = slot.engine.lock().expect("engine mutex").config.mode;
    if let Some(feed) = feed {
        let latest_bt = spawn_quote_consumers(&slot, feed, bg_tasks);

        // Isolated live execution + periodic reconcile loop for this engine slot.
        let slot_exec = Arc::clone(&slot);
        let state_exec = Arc::clone(state);
        let latest_bt_exec = Arc::clone(&latest_bt);
        bg_tasks.push(tokio::spawn(async move {
            let mut last_reconcile = Instant::now() - Duration::from_secs(60);
            loop {
                let (cadence_ms, refresh_sec, sends_live, is_running) = {
                    let eng = slot_exec.engine.lock().expect("engine mutex");
                    (
                        (eng.config.poll_interval_sec * 1000.0).clamp(150.0, 5000.0) as u64,
                        eng.config.account_refresh_sec.clamp(2.0, 30.0),
                        eng.config.mode.sends_live_orders() && eng.is_configured(),
                        eng.telemetry.running,
                    )
                };
                tokio::time::sleep(Duration::from_millis(cadence_ms)).await;

                if !sends_live {
                    continue;
                }
                let client_opt = slot_exec
                    .signed_client
                    .lock()
                    .expect("client mutex")
                    .clone();
                let Some(cli) = client_opt else {
                    continue;
                };

                let now_ms = Utc::now().timestamp_millis();
                if last_reconcile.elapsed() >= Duration::from_secs_f64(refresh_sec) {
                    match reconcile_with_venue(&slot_exec.engine, cli.as_ref(), now_ms).await {
                        Ok(rep) => {
                            {
                                let mut eng = slot_exec.engine.lock().expect("engine mutex");
                                let session = slot_exec.signed_client.lock().expect("client mutex");
                                if session
                                    .as_ref()
                                    .is_some_and(|current| Arc::ptr_eq(current, &cli))
                                {
                                    rep.recover_feed_pause(
                                        &mut eng,
                                        now_ms,
                                        Utc::now().timestamp_millis(),
                                    );
                                }
                            }
                            slot_exec.update_exchange_cache(
                                rep.account.clone(),
                                rep.owned_open_orders.clone(),
                            );
                            if is_primary {
                                state_exec.update_exchange_cache(rep.account, rep.owned_open_orders);
                            }
                        }
                        Err(err) => {
                            warn!(engine_id = %slot_exec.engine_id, "Periodic reconcile error: {err}")
                        }
                    }
                    last_reconcile = Instant::now();
                }

                // Re-read after asynchronous reconciliation: the selected bot might have
                // been stopped while this task was asleep or refreshing its account.
                if is_running && slot_exec.engine.lock().expect("engine mutex").telemetry.running {
                    let bt_opt = latest_bt_exec.lock().expect("bt mutex").clone();
                    if let Some(bt) = bt_opt {
                        if let Err(err) = execute_live_buy_tick(
                            &slot_exec.engine,
                            cli.as_ref(),
                            &bt,
                            Utc::now().timestamp_millis(),
                        )
                        .await
                        {
                            warn!(engine_id = %slot_exec.engine_id, "Live execution tick warning: {err}");
                        }
                    }
                }
            }
        }));

        // Isolated 1s stale-feed watchdog task per engine slot.
        let slot_wd = Arc::clone(&slot);
        bg_tasks.push(tokio::spawn(async move {
            let mut ticker = tokio::time::interval(Duration::from_secs(1));
            loop {
                ticker.tick().await;
                let now_ms = Utc::now().timestamp_millis();
                let mut eng = slot_wd.engine.lock().expect("engine mutex");
                eng.check_watchdog(now_ms);
            }
        }));
    }

    // Periodic read-only mirror sync in Shadow mode when explicitly configured (never for SOL B-428).
    if mode == ExecutionMode::Shadow && built.live_mirror_sync_sec > 0 {
        if let Some(src_db) = built.resolved_seed_db.clone() {
            let slot_sync = Arc::clone(&slot);
            let interval_sec = built.live_mirror_sync_sec.clamp(5, 120);
            bg_tasks.push(tokio::spawn(async move {
                let mut ticker = tokio::time::interval(Duration::from_secs(interval_sec));
                ticker.tick().await; // skip immediate tick (already synced at boot)
                loop {
                    ticker.tick().await;
                    let ledger_ref = {
                        let eng = slot_sync.engine.lock().expect("engine mutex");
                        Arc::clone(&eng.ledger)
                    };
                    let src_clone = src_db.clone();
                    let sync_res = tokio::task::spawn_blocking(move || {
                        ledger_ref.sync_from_readonly_source(&src_clone)
                    })
                    .await;
                    if let Ok(Ok(true)) = sync_res {
                        let mut eng = slot_sync.engine.lock().expect("engine mutex");
                        eng.telemetry.last_db_sync_utc =
                            Utc::now().to_rfc3339_opts(SecondsFormat::Secs, true);
                    }
                }
            }));
        }
    }
}

/// Start the standalone Plan Z1 Rust engine (single or multi-engine), Binance WebSocket streams,
/// serialized Live Dispatchers, Watchdogs, and Axum War Room server.
/// Shared by both `z1-engine` CLI binary and `z1-desktop` Tauri v2 desktop app.
pub async fn start_runtime_server(
    launch: RuntimeLaunchConfig,
) -> Result<RunningServer, Box<dyn std::error::Error + Send + Sync>> {
    let mut primary_cfg = match launch.primary_config.clone() {
        Some(preset) => RuntimeConfig {
            mode: launch.mode,
            ..preset
        },
        None => RuntimeConfig {
            mode: launch.mode,
            symbol: launch.symbol.trim().to_ascii_uppercase(),
            ..RuntimeConfig::default()
        },
    };
    if let Ok(cap) = Decimal::from_str(&launch.canary_max_qty) {
        if cap > Decimal::ZERO {
            primary_cfg.canary_max_open_qty = cap;
        }
    }

    let primary_tag = primary_cfg.active_eth_model().map_or_else(
        || LedgerStore::model_tag(&primary_cfg.signal_spec),
        |m| m.tag().to_string(),
    );
    // Same ETHUSDC portfolio slot id regardless of strategy logic.
    let primary_id = if primary_cfg.symbol == "ETHUSDC" {
        "eth_z1".to_string()
    } else {
        primary_cfg.symbol.to_ascii_lowercase()
    };
    let primary_model = StrategyModel::parse(&primary_tag)
        .map_or_else(|| primary_tag.clone(), |model| model.label().to_owned());
    let primary_label = format!("{} · {} · USD-M", primary_cfg.symbol, primary_model);

    validate_slots(&launch, &primary_id, &primary_cfg)?;
    // Reserve the listener before opening a ledger or launching tasks. A second process
    // on the same port must not attach to the active account during warmup.
    let bind_addr: SocketAddr = format!("{}:{}", launch.host, launch.port).parse()?;
    let listener = tokio::net::TcpListener::bind(bind_addr).await?;
    let local_addr = listener.local_addr()?;
    let primary_built = build_engine_slot(
        primary_id,
        primary_label,
        primary_model,
        primary_cfg.clone(),
        launch.account_type,
        launch.data_dir.clone(),
        launch.offline,
        launch.seed_from_db.clone(),
        true,
        launch.primary_config.is_none(),
        launch.live_mirror_sync_sec,
    )?;

    let mut built_slots = vec![primary_built];
    for extra in &launch.extra_engines {
        let b = build_engine_slot(
            extra.engine_id.clone(),
            extra.label.clone(),
            extra.model_label.clone(),
            extra.config.clone(),
            extra.account_type,
            extra.data_dir.clone(),
            extra.offline,
            extra.seed_from_db.clone(),
            false,
            true,
            extra.live_mirror_sync_sec,
        )?;
        built_slots.push(b);
    }

    // One shared exposure book for the portfolio-wide 5x gross guard across ALL engines.
    // Shared ETH O12 loss cap lives on the primary ETH ledger; propagate it to all ETH slots.
    let shared_eth_o12 = {
        let eng = built_slots[0].slot.engine.lock().expect("engine mutex");
        eng.config
            .is_eth_bot()
            .then_some(eng.config.max_portfolio_loss_usd)
    };
    let portfolio_book = Arc::new(PortfolioExposureBook::new());
    for built in &built_slots {
        let mut eng = built.slot.engine.lock().expect("engine mutex");
        eng.portfolio_book = Arc::clone(&portfolio_book);
        eng.exposure_key = built.slot.engine_id.clone();
        if eng.config.is_eth_bot() {
            if let Some(o12_cap) = shared_eth_o12 {
                eng.config.max_portfolio_loss_usd = o12_cap;
            }
            portfolio_book.register_eth_ledger(
                &eng.exposure_key,
                Arc::clone(&eng.ledger),
                eng.config.zone_low,
            );
        }
    }

    let slots: Vec<Arc<EngineSlot>> = built_slots.iter().map(|b| Arc::clone(&b.slot)).collect();
    let state = AppState::new_multi(slots, launch.account_type);

    let mut markets: BTreeMap<(&str, String), Vec<&BuiltSlot>> = BTreeMap::new();
    for built in built_slots.iter().filter(|b| !b.offline) {
        let symbol = built
            .slot
            .engine
            .lock()
            .expect("engine mutex")
            .config
            .symbol
            .clone();
        let account = built.pub_client.account_type().as_str();
        markets.entry((account, symbol)).or_default().push(built);
    }
    for ((_, symbol), members) in &markets {
        warmup_market(symbol, members).await;
    }

    let mut bg_tasks = Vec::new();
    if launch.mode == ExecutionMode::Live && !launch.offline {
        bg_tasks.push(spawn_ledger_backups(&built_slots));
    }
    for ((_, symbol), members) in markets {
        let feed = spawn_market_tasks(symbol, &members, &mut bg_tasks);
        for built in members {
            let is_primary = built.slot.engine_id == state.primary_engine_id;
            spawn_slot_tasks(built, Some(&feed), &state, is_primary, &mut bg_tasks);
        }
    }
    for built in built_slots.iter().filter(|b| b.offline) {
        let is_primary = built.slot.engine_id == state.primary_engine_id;
        spawn_slot_tasks(built, None, &state, is_primary, &mut bg_tasks);
    }

    // Poll once per signed account, including while paused. Avoid a full PAPI
    // all-symbol request for each slot or each 250ms quote. Never share a sample
    // across logouts, and time the TTL from the start of the request.
    if launch.mode.sends_live_orders() && !launch.offline {
        let risk_state = Arc::clone(&state);
        bg_tasks.push(tokio::spawn(async move {
            let mut tick = tokio::time::interval(Duration::from_secs(5));
            tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
            loop {
                tick.tick().await;
                let _entry = portfolio_book.entry_gate.lock().await;
                let Some((slot, cli)) = risk_state.engines.iter().find_map(|s| {
                    s.signed_client
                        .lock()
                        .expect("client mutex")
                        .clone()
                        .map(|cli| (s, cli))
                }) else {
                    portfolio_book.invalidate();
                    continue;
                };
                let observed = Utc::now().timestamp_millis();
                let result =
                    tokio::time::timeout(Duration::from_secs(8), cli.fetch_portfolio_risk()).await;
                let session = slot.signed_client.lock().expect("client mutex");
                if !session
                    .as_ref()
                    .is_some_and(|current| Arc::ptr_eq(current, &cli))
                {
                    continue;
                }
                match result {
                    Ok(Ok(snapshot)) => portfolio_book.record_snapshot(snapshot, observed),
                    Ok(Err(err)) => {
                        portfolio_book.record_fetch_failure(Some(&err));
                        warn!("Portfolio snapshot unavailable: {err}");
                    }
                    Err(_) => {
                        portfolio_book.record_fetch_failure(None);
                        warn!("Portfolio snapshot timeout");
                    }
                }
            }
        }));
    }

    let app = build_router(Arc::clone(&state));

    let registered_ids: Vec<&str> = state.engines.iter().map(|s| s.engine_id.as_str()).collect();
    info!(
        addr = %local_addr,
        mode = primary_cfg.mode.as_str(),
        account_type = launch.account_type.as_str(),
        primary_symbol = %primary_cfg.symbol,
        primary_db = %built_slots[0].db_path.display(),
        engines = ?registered_ids,
        "Starting Rust z1-engine standalone multi-engine server"
    );

    let (shutdown_tx, shutdown_rx) = oneshot::channel::<()>();
    let server_task = tokio::spawn(async move {
        let _ = axum::serve(listener, app)
            .with_graceful_shutdown(async move {
                let _ = shutdown_rx.await;
            })
            .await;
    });

    Ok(RunningServer {
        addr: local_addr,
        state,
        shutdown_tx: Some(shutdown_tx),
        server_task,
        bg_tasks,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use exchange_binance::OrderBookLevel;
    use trading_core::Bar;

    #[tokio::test]
    async fn one_eth_feed_fans_out_to_all_slots_without_changing_sol_or_placing_orders() {
        let dir = tempfile::tempdir().unwrap();
        let mut launch = RuntimeLaunchConfig {
            offline: true,
            mode: ExecutionMode::Live,
            port: 0,
            data_dir: dir.path().join("eth"),
            ..RuntimeLaunchConfig::default()
        };
        for num in [2, 3] {
            let extra = eth_bot_launch_preset(num, &launch).unwrap();
            launch.extra_engines.push(extra);
        }
        launch.extra_engines.push(sol_b428_launch_preset(
            launch.mode,
            launch.account_type,
            dir.path().join("sol"),
            true,
        ));
        let mut server = start_runtime_server(launch).await.unwrap();
        let slots = ["eth_z1", "eth_02", "eth_03"].map(|id| server.state.slot(id).unwrap());
        let (book_tx, book_rx) = watch::channel(None);
        let (depth_tx, depth_rx) = watch::channel(None);
        let feed = SharedFeed {
            book_rx,
            depth_rx,
            raw_book_frames: Arc::new(AtomicU64::new(45)),
        };
        for slot in &slots {
            spawn_quote_consumers(slot, &feed, &mut server.bg_tasks);
        }
        let now = Utc::now().timestamp_millis();
        let start = now.div_euclid(60_000) * 60_000 - 60_000;
        let closed = MarketWsEvent::ClosedKline1m(Bar {
            open_time_ms: start,
            close_time_ms: start + 59_999,
            open: 1499.0,
            high: 1500.0,
            low: 1499.0,
            close: 1500.0,
            volume: 10.0,
        });
        // A duplicate after reconnect must be ignored by every consumer.
        fan_out_market_event(&slots, &closed);
        fan_out_market_event(&slots, &closed);
        book_tx
            .send(Some(BookTicker {
                symbol: "ETHUSDC".into(),
                bid: Decimal::from(1500),
                ask: Decimal::from(1501),
                event_time_ms: now,
            }))
            .unwrap();
        depth_tx
            .send(Some(OrderBookSnapshot {
                symbol: "ETHUSDC".into(),
                bids: vec![OrderBookLevel {
                    price: 1500.0,
                    qty: 1.0,
                }],
                event_time_ms: now,
                ..Default::default()
            }))
            .unwrap();
        tokio::time::timeout(Duration::from_secs(3), async {
            while !slots.iter().all(|slot| {
                let eng = slot.engine.lock().unwrap();
                eng.telemetry.best_bid == 1500.0 && eng.order_book.symbol == "ETHUSDC"
            }) {
                tokio::task::yield_now().await;
            }
        })
        .await
        .unwrap();
        for slot in &slots {
            let eng = slot.engine.lock().unwrap();
            assert_eq!(eng.telemetry.closed_bars_ws, 1);
            assert_eq!(eng.telemetry.ws_events_total, 45);
            assert!(!eng.telemetry.running);
            assert_eq!(eng.ledger.lot_count().unwrap(), 0);
        }
        {
            let sol = server.state.slot("sol_b428").unwrap();
            let eng = sol.engine.lock().unwrap();
            assert_eq!(eng.telemetry.closed_bars_ws, 0);
            assert_eq!(eng.telemetry.ws_events_total, 0);
            assert!(eng.order_book.bids.is_empty());
        }
        server.shutdown().await;
    }

    #[tokio::test]
    async fn aliased_path_and_copied_foreign_lots_cannot_be_used_as_an_eth_slot() {
        let dir = tempfile::tempdir().unwrap();
        let mut launch = RuntimeLaunchConfig {
            offline: true,
            mode: ExecutionMode::Live,
            port: 0,
            data_dir: dir.path().join("eth"),
            ..RuntimeLaunchConfig::default()
        };
        let mut extra = eth_bot_launch_preset(2, &launch).unwrap();
        let slot_dir = extra.data_dir.clone();
        std::fs::create_dir_all(&slot_dir).unwrap();
        extra.data_dir = slot_dir.join("..");
        launch.extra_engines.push(extra);
        assert!(start_runtime_server(launch.clone()).await.is_err());
        assert!(!launch.data_dir.join("state.db").exists());
        launch.extra_engines[0].data_dir = slot_dir.clone();
        let ledger = LedgerStore::open(slot_dir.join("state.db"), "Z1B218").unwrap();
        let lot = ledger
            .create_open_buy(
                "Z1B218_B560_E1_BUY",
                "123",
                1500.0,
                0.02,
                StrategyModel::B560.ledger_model_spec(),
            )
            .unwrap();
        ledger.mark_buy_filled(lot, 0.02, 1500.0, 0.0).unwrap();
        let err = start_runtime_server(launch)
            .await
            .err()
            .expect("foreign lot");
        assert!(err.to_string().contains("foreign order"));
        assert_eq!(ledger.get_meta("eth_slot_prefix", "").unwrap(), "");
        assert_eq!(ledger.get_lot(lot).unwrap().unwrap().status, "HOLDING");
    }
}
