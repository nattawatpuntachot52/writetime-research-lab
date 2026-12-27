use std::path::PathBuf;

use clap::Parser;
use exchange_binance::AccountType;
use z1_runtime::{
    eth_bot_launch_preset, sol_b428_launch_preset, start_runtime_server, ExecutionMode,
    RuntimeConfig, RuntimeLaunchConfig, StrategyModel, MAX_ETH_BOTS,
};

#[derive(Debug, Parser)]
#[command(
    name = "z1-engine",
    about = "Plan Z1 multi-bot execution engine and portfolio dashboard"
)]
struct Cli {
    #[arg(long, value_enum, default_value_t = ExecutionMode::Shadow)]
    mode: ExecutionMode,

    #[arg(long, default_value = "PORTFOLIO_MARGIN")]
    account_type: String,

    #[arg(long, default_value = "127.0.0.1")]
    host: String,

    #[arg(long, default_value_t = 8789)]
    port: u16,

    #[arg(long, default_value = "data/live_z1")]
    data_dir: PathBuf,

    #[arg(long, default_value = "ETHUSDC")]
    symbol: String,

    #[arg(long, default_value = "0.10")]
    canary_max_qty: String,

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

    /// Total ETHUSDC slots including the primary (default 3, retaining existing higher slots).
    /// New slots start paused and require setup.
    #[arg(long, value_parser = clap::value_parser!(u8).range(1..=MAX_ETH_BOTS as i64))]
    eth_bots: Option<u8>,

    /// Isolated SQLite data directory for SOLUSD_PERP COIN-M B-428 engine
    #[arg(long, default_value = "data/live_z1_sol")]
    sol_data_dir: PathBuf,

    /// Pin the primary ETHUSDC strategy model at boot (b206 | b280 | b529 | b129 | b179 | b927). When omitted, the model last
    /// selected in the War Room UI (ledger meta) is restored, else B-206. Same portfolio either way.
    #[arg(long, value_enum)]
    primary_model: Option<StrategyModel>,
}

fn eth_bot_count(explicit: Option<u8>, data_dir: &std::path::Path) -> std::io::Result<u8> {
    if let Some(count) = explicit {
        return Ok(count);
    }
    for slot in (4..=MAX_ETH_BOTS).rev() {
        if data_dir
            .join(format!("eth_{slot:02}"))
            .join("state.db")
            .try_exists()?
        {
            tracing::info!(slots = slot, "Retaining previously provisioned ETH slots");
            return Ok(slot);
        }
    }
    Ok(3)
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    let cli = Cli::parse();
    let account_type = AccountType::parse(&cli.account_type)?;
    let enable_sol =
        cli.with_sol_b428 && !cli.single_engine && !cli.symbol.eq_ignore_ascii_case("SOLUSD_PERP");
    let mut launch = RuntimeLaunchConfig {
        mode: cli.mode,
        account_type,
        host: cli.host,
        port: cli.port,
        data_dir: cli.data_dir,
        symbol: cli.symbol,
        canary_max_qty: cli.canary_max_qty,
        offline: cli.offline,
        seed_from_db: cli.seed_from_db,
        live_mirror_sync_sec: cli.mirror_sync_sec,
        extra_engines: Vec::new(),
        primary_config: match cli.primary_model {
            None => None,
            Some(StrategyModel::B206) => Some(RuntimeConfig::default()),
            Some(StrategyModel::B280) => Some(RuntimeConfig::eth_b280_usdm_default()),
            Some(StrategyModel::B529) => Some(RuntimeConfig::eth_b529_usdm_default()),
            Some(StrategyModel::B129) => Some(RuntimeConfig::eth_b129_usdm_default()),
            Some(StrategyModel::B179) => Some(RuntimeConfig::eth_b179_usdm_default()),
            Some(StrategyModel::B927) => Some(RuntimeConfig::eth_b927_usdm_default()),
        },
    };
    if !cli.single_engine && launch.symbol.trim().eq_ignore_ascii_case("ETHUSDC") {
        for slot in 2..=eth_bot_count(cli.eth_bots, &launch.data_dir)? {
            let extra = eth_bot_launch_preset(slot, &launch)?;
            launch.extra_engines.push(extra);
        }
    }
    if enable_sol {
        launch.extra_engines.push(sol_b428_launch_preset(
            cli.mode,
            account_type,
            cli.sol_data_dir,
            cli.offline,
        ));
    }
    let running = start_runtime_server(launch).await?;

    running.wait_for_ctrl_c().await;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cli_defaults_to_three_and_retains_existing_higher_ledgers() {
        let dir = tempfile::tempdir().unwrap();
        let defaults = Cli::try_parse_from(["z1-engine"]).unwrap();
        assert_eq!(eth_bot_count(defaults.eth_bots, dir.path()).unwrap(), 3);
        let previous = dir.path().join("eth_06");
        std::fs::create_dir(&previous).unwrap();
        std::fs::File::create(previous.join("state.db")).unwrap();
        assert_eq!(eth_bot_count(defaults.eth_bots, dir.path()).unwrap(), 6);
        let one = Cli::try_parse_from(["z1-engine", "--eth-bots", "1"]).unwrap();
        assert_eq!(eth_bot_count(one.eth_bots, dir.path()).unwrap(), 1);
        for invalid in ["0", "9"] {
            assert!(Cli::try_parse_from(["z1-engine", "--eth-bots", invalid]).is_err());
        }
    }
}
