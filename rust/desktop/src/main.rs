#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use clap::Parser;
use exchange_binance::AccountType;
use tauri::{window::Color, RunEvent, Url, WebviewUrl, WebviewWindowBuilder};
use tracing::{error, info};
use z1_runtime::{
    sol_b428_launch_preset, start_runtime_server, ExecutionMode, RunningServer, RuntimeLaunchConfig,
};

#[derive(Parser, Debug)]
#[command(
    name = "z1-desktop",
    about = "Plan Z1 Orbital Command — Native Rust Tauri v2 Desktop App"
)]
struct Cli {
    /// Execution mode: shadow | paper | canary | live
    #[arg(long, value_enum, default_value_t = ExecutionMode::Shadow)]
    mode: ExecutionMode,

    /// Binance account type: PORTFOLIO_MARGIN | STANDARD | TESTNET
    #[arg(long, default_value = "PORTFOLIO_MARGIN")]
    account_type: String,

    /// Localhost bind address for the embedded Axum War Room server
    #[arg(long, default_value = "127.0.0.1")]
    host: String,

    /// Localhost bind port
    #[arg(long, default_value_t = 8789)]
    port: u16,

    /// Data directory for SQLite WAL ledger (defaults per mode to prevent live collision)
    #[arg(long)]
    data_dir: Option<PathBuf>,

    /// Trading symbol
    #[arg(long, default_value = "ETHUSDC")]
    symbol: String,

    /// Canary mode hard ceiling in ETH
    #[arg(long, default_value = "0.10")]
    canary_max_qty: String,

    /// Disable live Binance WS/REST warmup (offline UI inspection)
    #[arg(long, default_value_t = false)]
    offline: bool,

    /// Optional read-only source SQLite DB to seed/mirror history from (auto-detects data/live_z1/state.db in shadow/paper)
    #[arg(long)]
    seed_from_db: Option<PathBuf>,

    /// Periodic read-only mirror sync interval in seconds (Shadow mode only; 0 disables periodic sync)
    #[arg(long, default_value_t = 10)]
    mirror_sync_sec: u64,

    /// Register secondary SOLUSD_PERP COIN-M B-428 engine on the same PAPI account (default: true; boots paused)
    #[arg(long, default_value_t = true, num_args = 0..=1, default_missing_value = "true")]
    with_sol_b428: bool,

    /// Disable secondary engines and run primary engine only
    #[arg(long, default_value_t = false)]
    single_engine: bool,

    /// Isolated SQLite data directory for SOLUSD_PERP COIN-M B-428 engine
    #[arg(long)]
    sol_data_dir: Option<PathBuf>,
}

fn default_data_dir_for_mode(mode: ExecutionMode) -> PathBuf {
    match mode {
        ExecutionMode::Shadow => PathBuf::from("data/live_z1_rust_shadow"),
        ExecutionMode::Paper => PathBuf::from("data/live_z1_rust_paper"),
        ExecutionMode::Canary => PathBuf::from("data/live_z1_rust_canary"),
        ExecutionMode::Live => PathBuf::from("data/live_z1"),
    }
}

fn default_sol_data_dir_for_mode(mode: ExecutionMode) -> PathBuf {
    match mode {
        ExecutionMode::Shadow => PathBuf::from("data/live_z1_sol_shadow"),
        ExecutionMode::Paper => PathBuf::from("data/live_z1_sol_paper"),
        ExecutionMode::Canary => PathBuf::from("data/live_z1_sol_canary"),
        ExecutionMode::Live => PathBuf::from("data/live_z1_sol"),
    }
}

fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "z1_desktop=info,z1_runtime=info,exchange_binance=info".into()),
        )
        .init();

    let cli = Cli::parse();
    let mode = cli.mode;
    let account_type =
        AccountType::parse(&cli.account_type).unwrap_or(AccountType::PortfolioMargin);
    let data_dir = cli
        .data_dir
        .unwrap_or_else(|| default_data_dir_for_mode(mode));
    let sol_data_dir = cli
        .sol_data_dir
        .unwrap_or_else(|| default_sol_data_dir_for_mode(mode));
    let enable_sol = cli.with_sol_b428
        && !cli.single_engine
        && !cli.symbol.eq_ignore_ascii_case("SOLUSD_PERP");
    let extra_engines = if enable_sol {
        vec![sol_b428_launch_preset(
            mode,
            account_type,
            sol_data_dir,
            cli.offline,
        )]
    } else {
        Vec::new()
    };

    let launch = RuntimeLaunchConfig {
        mode,
        account_type,
        host: cli.host,
        port: cli.port,
        data_dir,
        symbol: cli.symbol,
        canary_max_qty: cli.canary_max_qty,
        offline: cli.offline,
        seed_from_db: cli.seed_from_db,
        live_mirror_sync_sec: cli.mirror_sync_sec,
        extra_engines,
        primary_config: None,
    };

    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("failed to initialize Tokio runtime");

    let running = match rt.block_on(start_runtime_server(launch)) {
        Ok(srv) => srv,
        Err(err) => {
            error!("Failed to start embedded z1-runtime server: {err}");
            std::process::exit(1);
        }
    };

    let ui_url_str = format!("http://{}/", running.addr);
    let ui_url = Url::parse(&ui_url_str).expect("valid localhost URL");
    let window_title = format!(
        "Plan Z1 · Quant Trading Desk [{} · {}]",
        mode.as_str(),
        account_type.as_str()
    );
    info!(url = %ui_url, title = %window_title, "Opening native Tauri v2 desktop cockpit");

    let server_guard: Arc<Mutex<Option<RunningServer>>> = Arc::new(Mutex::new(Some(running)));
    let server_on_exit = Arc::clone(&server_guard);

    let app = tauri::Builder::default()
        .setup(move |app| {
            WebviewWindowBuilder::new(app, "main", WebviewUrl::External(ui_url))
                .title(window_title)
                .inner_size(1500.0, 940.0)
                .min_inner_size(960.0, 680.0)
                .background_color(Color(11, 14, 20, 255))
                .center()
                .build()?;
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("error while building Plan Z1 Tauri desktop app");

    app.run(move |_app_handle, event| {
        if let RunEvent::Exit = event {
            if let Ok(mut guard) = server_on_exit.lock() {
                if let Some(mut srv) = guard.take() {
                    srv.trigger_shutdown();
                }
            }
        }
    });

    // Keep Tokio runtime alive until Tauri exits, then drop cleanly
    drop(rt);
}
