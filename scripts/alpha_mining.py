#!/usr/bin/env python3
"""Daily Alpha Mining Factory CLI — 2 rounds/day x 10 models (5 XAUUSD + 5 ETHUSDT = 20/day).

Multi-timeframe causal directional/tactical Alpha backtesting across XAUUSD & ETHUSDT,
isolated per-model storage, cumulative Top-9 OOS Sharpe->DD board with DSR multiple-testing
haircut, and self-contained offline 9-panel HTML dashboard + archive hub.
"""

from __future__ import annotations

import argparse
import json
import sys
from datetime import date, datetime, timezone
from pathlib import Path
from typing import Any

REPO_ROOT = Path(__file__).resolve().parents[1]
PYTHON_SRC = REPO_ROOT / "python"
if str(PYTHON_SRC) not in sys.path:
    sys.path.insert(0, str(PYTHON_SRC))

from alpha_mining.research.alpha_backtest import AlphaBacktestOptions, run_alpha_backtest  # noqa: E402
from alpha_mining.research.alpha_dashboard import (  # noqa: E402
    render_daily_summary_markdown,
    render_dashboard_html,
    render_portal_index_html,
)
from alpha_mining.research.alpha_data import ASSETS, load_asset_series  # noqa: E402
from alpha_mining.research.alpha_innovator import generate_novel_alpha_specs  # noqa: E402
from alpha_mining.research.alpha_signals import build_positions  # noqa: E402
from alpha_mining.research.alpha_spec import AlphaSpec, CORE_SYMBOLS, INTRADAY_TIMEFRAMES, KNOWN_SYMBOLS, make_model_id, parse_spec  # noqa: E402
from alpha_mining.research.alpha_store import (  # noqa: E402
    AlphaModelStore,
    DEFAULT_MAX_DD_GATE_PCT,
    DEFAULT_MIN_TRADES,
    DEFAULT_TOP_N,
    merge_batch_models,
    spec_key_hash,
)
from alpha_mining.research.gsr_pairs import (  # noqa: E402
    DEFAULT_GSR_HEDGE_MODE,
    DEFAULT_GSR_HEDGE_WINDOW,
    DEFAULT_GSR_INITIAL_CAPITAL,
    DEFAULT_GSR_MAX_OZ_XAG,
    DEFAULT_GSR_MAX_OZ_XAU,
    DEFAULT_GSR_MIN_SIZE,
    DEFAULT_GSR_SIZE_MODE,
    DEFAULT_GSR_SIZE_WINDOW,
    DEFAULT_GSR_SPLIT_MODE,
    DEFAULT_GSR_TARGET_VOL_ANN,
    build_gsr_ladder_context,
    build_gsr_positions,
    load_gsr_pair_series,
    run_gsr_pairs_backtest,
)

DEFAULT_STORE_DIR = REPO_ROOT / "alpha_mining"
DEFAULT_CACHE_DIR = REPO_ROOT / "data" / "cache" / "binance_vision"
DEFAULT_QUEUE_FILE = REPO_ROOT / "config" / "alpha_mining" / "daily_queue.json"


def select_next_queue_batch(
    queue_path: Path,
    store: AlphaModelStore,
    *,
    per_symbol: int | None = None,
    symbols: tuple[str, ...] = KNOWN_SYMBOLS,
    min_intraday_share: float = 0.40,
) -> tuple[list[dict[str, Any]], str]:
    """Select the next ``per_symbol`` unmined candidates for EACH symbol (default 5 XAUUSD + 5 ETHUSDT = 10/round).

    When a symbol's unmined candidates run out, gracefully refreshes that symbol's current top leaders
    so scheduled rounds stay resilient without manual intervention.
    """
    raw = json.loads(queue_path.read_text(encoding="utf-8"))
    raw_candidates = raw.get("candidates")
    if not isinstance(raw_candidates, list) or not raw_candidates:
        raise SystemExit(f"queue-file {queue_path} must contain a non-empty 'candidates' list")

    quota = int(per_symbol or raw.get("models_per_symbol_per_round", 5))
    if quota < 1:
        raise SystemExit("per-symbol quota must be >= 1")

    catalog = store.load_catalog()
    existing_models = catalog.get("models", {})
    mined_keys = {str(info.get("spec_key", "")) for info in existing_models.values()}
    rejected_hashes = store.load_rejected_key_hashes()
    next_idx = int(catalog.get("total_trials", 0))

    parsed_by_sym: dict[str, list[AlphaSpec]] = {sym: [] for sym in symbols}
    for entry in raw_candidates:
        spec = parse_spec(entry)
        sk = spec.key()
        if spec.symbol in parsed_by_sym and sk not in mined_keys and spec_key_hash(sk) not in rejected_hashes:
            parsed_by_sym[spec.symbol].append(spec)

    selected: list[dict[str, Any]] = []
    modes: set[str] = set()

    for sym in symbols:
        unmined = parsed_by_sym[sym][:quota]
        for spec in unmined:
            next_idx += 1
            selected.append({"model_id": make_model_id(next_idx, spec), "spec": spec})
            modes.add("queue_unmined")

        shortfall = quota - len(unmined)
        if shortfall > 0:
            if bool(raw.get("auto_innovate", False)):
                novel_specs = generate_novel_alpha_specs(
                    store,
                    sym,
                    shortfall,
                    exclude_keys=mined_keys | {s["spec"].key() for s in selected},
                    min_intraday_share=min_intraday_share,
                )
                for spec in novel_specs:
                    next_idx += 1
                    selected.append({"model_id": make_model_id(next_idx, spec), "spec": spec})
                    modes.add("autonomous_signal_innovation")
                shortfall = quota - len(unmined) - len(novel_specs)
        if shortfall > 0:
            board = store.compute_ranking(
                top_n=max(shortfall, DEFAULT_TOP_N),
                max_dd_pct=DEFAULT_MAX_DD_GATE_PCT,
                min_trades=DEFAULT_MIN_TRADES,
                write_file=False,
            )
            sym_leaders = (board.get("top_ranked_by_symbol") or {}).get(sym) or []
            refresh_ids = [str(r["model_id"]) for r in sym_leaders[:shortfall]]
            if len(refresh_ids) < shortfall:
                fallback = [
                    mid
                    for mid, info in existing_models.items()
                    if info.get("symbol") == sym and mid not in refresh_ids
                ]
                refresh_ids.extend(fallback[: shortfall - len(refresh_ids)])
            for mid in refresh_ids:
                spec_doc = store.load_spec(mid)
                selected.append({"model_id": mid, "spec": parse_spec(spec_doc)})
                modes.add("top_leaders_refresh")

    if not selected:
        raise SystemExit("unable to resolve alpha mining batch from queue or store")
    mode = "+".join(sorted(modes)) if len(modes) > 1 else next(iter(modes))
    return selected, mode


def _load_batch_specs(args: argparse.Namespace, store: AlphaModelStore) -> list[dict[str, Any]]:
    if args.batch_file is not None:
        raw = json.loads(args.batch_file.read_text(encoding="utf-8"))
        entries = raw.get("models", raw) if isinstance(raw, dict) else raw
        if not isinstance(entries, list) or not entries:
            raise SystemExit("batch-file must contain a non-empty list")
        catalog = store.load_catalog()
        existing = catalog.get("models", {})
        by_key = {str(info.get("spec_key", "")): mid for mid, info in existing.items()}
        next_idx = int(catalog.get("total_trials", 0))
        out: list[dict[str, Any]] = []
        for entry in entries:
            spec = parse_spec(entry)
            explicit_id = entry.get("model_id")
            if explicit_id:
                mid = str(explicit_id)
            elif spec.key() in by_key:
                mid = by_key[spec.key()]
            else:
                next_idx += 1
                mid = make_model_id(next_idx, spec)
            out.append({"model_id": mid, "spec": spec})
        return out

    symbols = tuple(s.strip().upper() for s in args.symbols.split(",") if s.strip())
    specs, mode = select_next_queue_batch(
        args.queue_file,
        store,
        per_symbol=args.per_symbol,
        symbols=symbols,
    )
    print(
        f"Selected {len(specs)} alpha models from {args.queue_file} (mode={mode}): "
        + ", ".join(f"{x['spec'].symbol}:{x['spec'].timeframe}:{x['spec'].family}" for x in specs)
    )
    return specs


def _cmd_run_daily(args: argparse.Namespace) -> int:
    store = AlphaModelStore(args.store_dir)
    store.ensure_initialized()

    batch_date = args.date or datetime.now(timezone.utc).date().isoformat()
    req_syms = tuple(s.strip().upper() for s in str(args.symbols).split(",") if s.strip())
    req_sym_set = set(req_syms)
    existing_batch_doc = store.load_daily_batch(batch_date) or {}
    existing_day_models = store.load_daily_batch_models(batch_date)
    # Scope round tracking strictly to the requested symbols so GSR (5 rounds/day) and
    # Core (XAUUSD/ETHUSDT/NASDAQ, 5 rounds/day) never block each other on the same batch_date.
    rbs_existing = existing_batch_doc.get("rounds_by_symbol") if isinstance(existing_batch_doc.get("rounds_by_symbol"), dict) else {}
    sym_existing_rounds: set[int] = {
        int(m.get("round_no") or 1)
        for m in existing_day_models
        if str(m.get("symbol", "")).upper() in req_sym_set
    }
    for sym_k in req_sym_set:
        for r_val in (rbs_existing.get(sym_k) or []):
            sym_existing_rounds.add(int(r_val))
    existing_rounds = sorted(sym_existing_rounds)

    if args.round:
        round_no = int(args.round)
    else:
        if existing_rounds and len(existing_rounds) >= args.max_rounds:
            print(
                f"Alpha batch {batch_date} ({','.join(req_syms)}) already has {len(existing_rounds)} round(s) "
                f">= --max-rounds {args.max_rounds}; nothing to mine."
            )
            return 0
        round_no = (max(existing_rounds) + 1) if existing_rounds else 1

    require_gate_pass = bool(getattr(args, "require_gate_pass", False))
    store_passed_only = bool(getattr(args, "store_passed_only", False))
    per_sym_target = int(args.per_symbol or 5)
    min_intraday_target = min(per_sym_target, max(0, int(getattr(args, "min_intraday_per_symbol", 0))))
    general_pass_cap = per_sym_target - min_intraday_target
    max_attempts_per_sym = max(per_sym_target, int(getattr(args, "max_attempts_per_symbol", 80)))
    # Reserve at least half the attempt budget for 5m/15m/30m intraday candidates when intraday quota is active.
    intra_attempt_reserve = (max_attempts_per_sym // 2) if min_intraday_target > 0 else 0
    general_attempt_cap = max_attempts_per_sym - intra_attempt_reserve

    if require_gate_pass and args.batch_file is None:
        batch_specs, _mode = select_next_queue_batch(
            args.queue_file,
            store,
            per_symbol=max_attempts_per_sym,
            symbols=req_syms,
            min_intraday_share=0.50 if min_intraday_target > 0 else 0.40,
        )
    else:
        batch_specs = _load_batch_specs(args, store)
    end_d = date.fromisoformat(args.end_date) if args.end_date else None

    # Cache loaded (symbol, timeframe, days_override) series so each dataset is fetched at most once per round.
    series_cache: dict[tuple[str, str, int | None], tuple[Any, dict[str, Any]]] = {}
    loader_summary: dict[str, Any] = {"round_no": round_no, "datasets": {}}

    round_metrics: list[dict[str, Any]] = []
    passed_by_sym: dict[str, int] = {s: 0 for s in req_syms}
    passed_intraday_by_sym: dict[str, int] = {s: 0 for s in req_syms}
    passed_general_by_sym: dict[str, int] = {s: 0 for s in req_syms}
    attempted_by_sym: dict[str, int] = {s: 0 for s in req_syms}
    attempted_general_by_sym: dict[str, int] = {s: 0 for s in req_syms}
    rejected_total = 0
    rejected_spec_keys: list[str] = []

    for item in batch_specs:
        mid = str(item["model_id"])
        spec: AlphaSpec = item["spec"]
        is_intra_tf = spec.timeframe in INTRADAY_TIMEFRAMES
        if require_gate_pass:
            if passed_by_sym.get(spec.symbol, 0) >= per_sym_target:
                continue
            if attempted_by_sym.get(spec.symbol, 0) >= max_attempts_per_sym:
                continue
            if min_intraday_target > 0 and not is_intra_tf:
                # Hold open both passing slots and attempt budget for 5m/15m/30m intraday models.
                if passed_general_by_sym.get(spec.symbol, 0) >= general_pass_cap:
                    continue
                if attempted_general_by_sym.get(spec.symbol, 0) >= general_attempt_cap:
                    continue
                attempted_general_by_sym[spec.symbol] = attempted_general_by_sym.get(spec.symbol, 0) + 1
            attempted_by_sym[spec.symbol] = attempted_by_sym.get(spec.symbol, 0) + 1

        days_override = args.days if args.days > 0 else (spec.days if spec.days > 0 else None)
        cache_key = (spec.symbol, spec.timeframe, days_override)
        asset_cfg = ASSETS[spec.symbol]
        init_cap = (
            float(args.initial_capital)
            if args.initial_capital is not None
            else (DEFAULT_GSR_INITIAL_CAPITAL if spec.symbol == "GSR" else 10_000.0)
        )
        opt = AlphaBacktestOptions(
            cost_bps_per_side=asset_cfg.cost_bps_per_side,
            sl_pct=spec.sl_pct,
            tp_pct=spec.tp_pct,
            time_stop_bars=spec.time_stop_bars,
            eod_flat_hour_utc=spec.eod_flat_hour_utc,
            oos_fraction=args.oos_fraction,
            initial_capital=init_cap,
        )
        if spec.symbol == "GSR":
            if cache_key not in series_cache:
                pair_ser, meta = load_gsr_pair_series(
                    spec.timeframe,
                    days=days_override,
                    end_date=end_d,
                    cache_dir=args.cache_dir,
                    local_dir=args.local_dir,
                    repo_root=REPO_ROOT,
                )
                ratio_ser = pair_ser.as_ratio_series()
                series_cache[cache_key] = ((pair_ser, ratio_ser), meta)
                loader_summary["datasets"][f"{spec.symbol}_{spec.timeframe}"] = meta
            (pair_ser, ratio_ser), meta = series_cache[cache_key]
            desired = build_gsr_positions(
                pair_ser,
                spec.family,
                spec.params,
                spec.direction,
                ratio_series=ratio_ser,
            )
            hedge_mode = str(spec.params.get("hedge_mode", DEFAULT_GSR_HEDGE_MODE))
            hedge_window = int(spec.params.get("hedge_window", DEFAULT_GSR_HEDGE_WINDOW))
            size_mode = str(spec.params.get("size_mode", DEFAULT_GSR_SIZE_MODE))
            size_window = int(spec.params.get("size_window", DEFAULT_GSR_SIZE_WINDOW))
            target_vol_ann = float(spec.params.get("target_vol_ann", DEFAULT_GSR_TARGET_VOL_ANN))
            min_size = float(spec.params.get("min_size", DEFAULT_GSR_MIN_SIZE))
            split_mode = str(spec.params.get("split_mode", DEFAULT_GSR_SPLIT_MODE))
            split_step_z = float(spec.params["split_step_z"]) if "split_step_z" in spec.params else None
            grid_tp_z = float(spec.params.get("grid_tp_z", 0.6))
            corr_freeze_floor = float(spec.params.get("corr_freeze_floor", 0.0))
            ladder_ctx = (
                build_gsr_ladder_context(
                    pair_ser,
                    spec.family,
                    spec.params,
                    spec.direction,
                    ratio_series=ratio_ser,
                )
                if split_mode != "single_1x"
                else None
            )
            res = run_gsr_pairs_backtest(
                pair_ser,
                desired,
                opt,
                hedge_mode=hedge_mode,
                hedge_window=hedge_window,
                size_mode=size_mode,
                size_window=size_window,
                target_vol_ann=target_vol_ann,
                min_size=min_size,
                split_mode=split_mode,
                split_step_z=split_step_z,
                grid_tp_z=grid_tp_z,
                corr_freeze_floor=corr_freeze_floor,
                ladder_context=ladder_ctx,
                max_oz_xau=float(getattr(args, "max_oz_xau", DEFAULT_GSR_MAX_OZ_XAU)),
                max_oz_xag=float(getattr(args, "max_oz_xag", DEFAULT_GSR_MAX_OZ_XAG)),
                timeframe=spec.timeframe,
                direction=spec.direction,
            )
        else:
            if cache_key not in series_cache:
                ser, meta = load_asset_series(
                    spec.symbol,
                    spec.timeframe,
                    days=days_override,
                    end_date=end_d,
                    cache_dir=args.cache_dir,
                    local_dir=args.local_dir,
                )
                series_cache[cache_key] = (ser, meta)
                loader_summary["datasets"][f"{spec.symbol}_{spec.timeframe}"] = meta
            ser, meta = series_cache[cache_key]
            desired = build_positions(ser, spec.family, spec.params, spec.direction)
            res = run_alpha_backtest(
                ser,
                desired,
                opt,
                symbol=spec.symbol,
                timeframe=spec.timeframe,
                direction=spec.direction,
            )

        if require_gate_pass:
            gate_ok = (
                (not bool(res.metrics["liquidated"]))
                and int(res.metrics["trades"]) >= int(args.min_trades)
                and float(res.metrics["total_return_pct"]) > 0.0
                and float(res.metrics["sharpe_daily_ann"]) > 0.0
                and float(res.metrics["max_drawdown_pct"]) <= float(args.max_dd_gate)
            )
            if gate_ok:
                passed_by_sym[spec.symbol] = passed_by_sym.get(spec.symbol, 0) + 1
                if is_intra_tf:
                    passed_intraday_by_sym[spec.symbol] = passed_intraday_by_sym.get(spec.symbol, 0) + 1
                else:
                    passed_general_by_sym[spec.symbol] = passed_general_by_sym.get(spec.symbol, 0) + 1
            else:
                rejected_total += 1
                if store_passed_only:
                    # Pass-only storage: record compact spec_key hash + increment honest DSR total_trials without writing a model folder.
                    rejected_spec_keys.append(spec.key())
                    continue
            # Flush any buffered rejects before assigning the next honest trial_number for this stored model.
            if rejected_spec_keys:
                store.record_rejected_trials(rejected_spec_keys)
                rejected_spec_keys.clear()
            cur_trials = int(store.load_catalog().get("total_trials", 0)) + 1
            mid = make_model_id(cur_trials, spec)

        rec = store.record_model_run(
            model_id=mid,
            batch_date=batch_date,
            spec=spec,
            result=res,
            round_no=round_no,
            loader_meta=meta,
        )
        round_metrics.append(rec)

    if rejected_spec_keys:
        store.record_rejected_trials(rejected_spec_keys)
        rejected_spec_keys.clear()

    batch_metrics = merge_batch_models(existing_day_models, round_metrics)
    if require_gate_pass:
        intra_note = f", intraday_5m15m30m={passed_intraday_by_sym}" if min_intraday_target > 0 else ""
        storage_note = ", pass_only_storage=ON" if store_passed_only else ""
        print(
            f"Alpha Round {round_no} pass-quota mined {sum(passed_by_sym.values())} gate-passing model(s) "
            f"(by_sym={passed_by_sym}{intra_note}, recorded={len(round_metrics)}, failed_gate={rejected_total}{storage_note}); "
            f"{batch_date} batch now holds {len(batch_metrics)} model(s)."
        )
    else:
        print(
            f"Alpha Round {round_no} mined {len(round_metrics)} model(s); "
            f"{batch_date} batch now holds {len(batch_metrics)} model(s)."
        )

    board = store.compute_ranking(
        top_n=args.top_n,
        max_dd_pct=args.max_dd_gate,
        min_trades=args.min_trades,
        write_file=True,
    )
    all_metrics = store.load_all_metrics()
    stability_map = store.load_all_stability_map()
    batch_ids = [m["model_id"] for m in batch_metrics]
    top_ids = [r["model_id"] for r in board.get("top_ranked", []) if r.get("model_id")]
    for rows in (board.get("top_ranked_by_symbol") or {}).values():
        top_ids.extend(r["model_id"] for r in rows if r.get("model_id"))
    extra_ids = [
        str(m["model_id"])
        for m in sorted(
            all_metrics,
            key=lambda x: (-float(x.get("sharpe_daily_ann", -999.0)), float(x.get("max_drawdown_pct", 999.0))),
        )[:60]
        if m.get("model_id")
    ]
    batch_series = store.load_batch_series(list(dict.fromkeys([*batch_ids, *top_ids, *extra_ids])))
    existing_days = store.load_daily_batches_summary()

    summary_md = render_daily_summary_markdown(
        batch_date=batch_date,
        batch_metrics=batch_metrics,
        ranking_board=board,
    )
    skip_html = bool(getattr(args, "skip_html", False))
    dash_html = (
        None
        if skip_html
        else render_dashboard_html(
            batch_date=batch_date,
            batch_metrics=batch_metrics,
            all_models_metrics=all_metrics,
            ranking_board=board,
            batch_series=batch_series,
            available_dates=existing_days,
            stability_map=stability_map,
        )
    )
    ddir = store.save_daily_batch(
        batch_date=batch_date,
        batch_metrics=batch_metrics,
        ranking_board=board,
        summary_markdown=summary_md,
        dashboard_html=dash_html,
        loader_meta=loader_summary,
        rounds_by_symbol={sym: [round_no] for sym in req_syms},
    )
    daily_days = store.load_daily_batches_summary()
    portal_path: Path | None = None
    if not skip_html:
        portal_html = render_portal_index_html(
            daily_days=daily_days,
            ranking_board=board,
            latest_date=daily_days[0]["batch_date"] if daily_days else batch_date,
        )
        portal_path = store.write_portal_index(portal_html)

    registry_dir = getattr(args, "registry_dir", None)
    if registry_dir is not None:
        from alpha_mining.research.strategy_registry import (
            alpha_track_for_symbol,
            sync_strategy_registry,
        )

        mined_tracks = sorted({alpha_track_for_symbol(sym) for sym in req_syms})
        reg_summary = sync_strategy_registry(
            alpha_dir=args.store_dir,
            beta_dir=REPO_ROOT / "beta_mining",
            registry_dir=registry_dir,
            tracks=mined_tracks,
            write_aliases=False,
        )
        print(f"Synced sharded Strategy ID registry tracks={mined_tracks}: minted={reg_summary['newly_minted']}")

    print(summary_md)
    print(f"Saved isolated alpha models under: {store.models_dir}")
    print(f"Saved Top-{args.top_n} Alpha Ranking Board: {store.ranking_path}")
    if not skip_html:
        print(f"Saved Alpha Daily Dashboard HTML: {ddir / 'dashboard.html'}")
    print(f"Saved Alpha Daily Index JSON: {store.daily_index_path}")
    if portal_path is not None:
        print(f"Saved Alpha Archive Hub HTML: {portal_path}")
    return 0


def _cmd_next_batch(args: argparse.Namespace) -> int:
    store = AlphaModelStore(args.store_dir)
    symbols = tuple(s.strip().upper() for s in args.symbols.split(",") if s.strip())
    specs, mode = select_next_queue_batch(
        args.queue_file,
        store,
        per_symbol=args.per_symbol,
        symbols=symbols,
    )
    payload = {
        "queue_file": str(args.queue_file),
        "selection_mode": mode,
        "count": len(specs),
        "by_symbol": {
            sym: sum(1 for x in specs if x["spec"].symbol == sym) for sym in symbols
        },
        "models": [{"model_id": x["model_id"], **x["spec"].to_dict()} for x in specs],
    }
    if args.json:
        print(json.dumps(payload, indent=2, ensure_ascii=False))
        return 0
    print(f"Next alpha batch ({mode}, {len(specs)} models):")
    for idx, item in enumerate(payload["models"], start=1):
        print(
            f"  {idx:02d}. {item['model_id']} [{item['symbol']} {item['timeframe']} {item['direction']}] "
            f"— {item.get('hypothesis', '')}"
        )
    return 0


def _cmd_rank(args: argparse.Namespace) -> int:
    store = AlphaModelStore(args.store_dir)
    board = store.compute_ranking(
        top_n=args.top,
        max_dd_pct=args.max_dd,
        min_trades=args.min_trades,
        write_file=args.save,
    )
    if args.json:
        print(json.dumps(board, indent=2, ensure_ascii=False))
        return 0
    print(
        render_daily_summary_markdown(
            batch_date=datetime.now(timezone.utc).date().isoformat(),
            batch_metrics=[],
            ranking_board=board,
        )
    )
    return 0


def _cmd_show(args: argparse.Namespace) -> int:
    store = AlphaModelStore(args.store_dir)
    print(
        json.dumps(
            {
                "model_id": args.model_id,
                "spec": store.load_spec(args.model_id),
                "latest_metrics": store.load_metrics(args.model_id),
            },
            indent=2,
            ensure_ascii=False,
        )
    )
    return 0


def _cmd_list_dates(args: argparse.Namespace) -> int:
    store = AlphaModelStore(args.store_dir)
    days = store.load_daily_batches_summary()
    payload = {
        "total_days": len(days),
        "latest_date": days[0]["batch_date"] if days else "",
        "dates": [d["batch_date"] for d in days],
        "days": days,
    }
    if args.json:
        print(json.dumps(payload, indent=2, ensure_ascii=False))
        return 0
    if not days:
        print("No archived daily alpha batches found.")
        return 0
    for d in days:
        print(
            f"  - {d['batch_date']}: {d['model_count']} models (rounds {d['rounds']}, {d['by_symbol']}) | "
            f"Profit+ {d.get('profitable_count', d.get('profitable_oos_count', 0))}/{d['model_count']} | "
            f"best Sharpe {d.get('best_sharpe', d.get('best_oos_sharpe', 0.0)):.2f} ({d.get('best_sharpe_model_id', d.get('best_oos_sharpe_model_id', ''))})"
        )
    return 0


def _cmd_rebuild_dashboard(args: argparse.Namespace) -> int:
    store = AlphaModelStore(args.store_dir)
    board = store.compute_ranking(
        top_n=args.top_n,
        max_dd_pct=args.max_dd_gate,
        min_trades=args.min_trades,
        write_file=True,
    )
    all_metrics = store.load_all_metrics()
    stability_map = store.load_all_stability_map()
    available_dates = store.load_daily_batches_summary()
    if args.all_dates:
        targets = store.list_daily_dates()
    else:
        targets = [args.date or (available_dates[0]["batch_date"] if available_dates else datetime.now(timezone.utc).date().isoformat())]

    for bdate in targets:
        existing = store.load_daily_batch(bdate)
        batch_metrics = (
            [dict(m) for m in existing["models"]]
            if existing and isinstance(existing.get("models"), list) and existing["models"]
            else [m for m in all_metrics if m.get("batch_date") == bdate]
        )
        batch_ids = [m["model_id"] for m in batch_metrics]
        top_ids = [r["model_id"] for r in board.get("top_ranked", []) if r.get("model_id")]
        for rows in (board.get("top_ranked_by_symbol") or {}).values():
            top_ids.extend(r["model_id"] for r in rows if r.get("model_id"))
        by_sym_all: dict[str, list[dict[str, Any]]] = {}
        for m in all_metrics:
            by_sym_all.setdefault(str(m.get("symbol", "")), []).append(m)
        extra_ids: list[str] = []
        for sym_rows in by_sym_all.values():
            ranked_sym = sorted(
                sym_rows,
                key=lambda x: (-float(x.get("sharpe_daily_ann", -999.0)), float(x.get("max_drawdown_pct", 999.0))),
            )
            extra_ids.extend(str(m["model_id"]) for m in ranked_sym[:30] if m.get("model_id"))
        batch_series = store.load_batch_series(list(dict.fromkeys([*batch_ids, *top_ids, *extra_ids])))
        summary_md = render_daily_summary_markdown(batch_date=bdate, batch_metrics=batch_metrics, ranking_board=board)
        dash_html = render_dashboard_html(
            batch_date=bdate,
            batch_metrics=batch_metrics,
            all_models_metrics=all_metrics,
            ranking_board=board,
            batch_series=batch_series,
            available_dates=available_dates,
            stability_map=stability_map,
        )
        store.save_daily_batch(
            batch_date=bdate,
            batch_metrics=batch_metrics,
            ranking_board=board,
            summary_markdown=summary_md,
            dashboard_html=dash_html,
            loader_meta=(existing or {}).get("loader"),
        )
    daily_days = store.load_daily_batches_summary()
    portal_html = render_portal_index_html(
        daily_days=daily_days,
        ranking_board=board,
        latest_date=daily_days[0]["batch_date"] if daily_days else (targets[-1] if targets else ""),
    )
    store.write_portal_index(portal_html)
    print(f"Rebuilt {len(targets)} alpha dashboard(s) and hub {store.portal_index_path}")
    return 0


def _cmd_rebacktest_gsr(args: argparse.Namespace) -> int:
    """Re-backtest all stored GSR models in-place under 4-year Max 1 oz XAU / 100 oz XAG + Full-Backtest rules."""
    store = AlphaModelStore(args.store_dir)
    store.ensure_initialized()
    catalog = store.load_catalog()
    models_map = catalog.get("models") or {}
    gsr_ids = sorted(mid for mid, info in models_map.items() if str(info.get("symbol", "")).upper() == "GSR")
    if not gsr_ids:
        print("No stored GSR models found in catalog.")
        return 0

    series_cache: dict[tuple[str, int], tuple[Any, dict[str, Any]]] = {}
    updated_by_id: dict[str, dict[str, Any]] = {}
    affected_dates: set[str] = set()
    passed_n = 0
    liq_n = 0

    for mid in gsr_ids:
        spec_doc = store.load_spec(mid)
        old_metrics = store.load_metrics(mid) or {}
        spec = parse_spec(spec_doc)
        days_req = int(args.days) if int(args.days) > 0 else 1460
        cache_key = (spec.timeframe, days_req)
        if cache_key not in series_cache:
            pair_ser, meta = load_gsr_pair_series(
                spec.timeframe,
                days=days_req,
                cache_dir=args.cache_dir,
                local_dir=args.local_dir,
                repo_root=REPO_ROOT,
            )
            ratio_ser = pair_ser.as_ratio_series()
            series_cache[cache_key] = ((pair_ser, ratio_ser), meta)
        (pair_ser, ratio_ser), meta = series_cache[cache_key]

        opt = AlphaBacktestOptions(
            cost_bps_per_side=ASSETS["GSR"].cost_bps_per_side,
            sl_pct=spec.sl_pct,
            tp_pct=spec.tp_pct,
            time_stop_bars=spec.time_stop_bars,
            eod_flat_hour_utc=spec.eod_flat_hour_utc,
            oos_fraction=0.0,
            initial_capital=float(args.initial_capital),
        )
        desired = build_gsr_positions(pair_ser, spec.family, spec.params, spec.direction, ratio_series=ratio_ser)
        hedge_mode = str(spec.params.get("hedge_mode", DEFAULT_GSR_HEDGE_MODE))
        hedge_window = int(spec.params.get("hedge_window", DEFAULT_GSR_HEDGE_WINDOW))
        size_mode = str(spec.params.get("size_mode", DEFAULT_GSR_SIZE_MODE))
        size_window = int(spec.params.get("size_window", DEFAULT_GSR_SIZE_WINDOW))
        target_vol_ann = float(spec.params.get("target_vol_ann", DEFAULT_GSR_TARGET_VOL_ANN))
        min_size = float(spec.params.get("min_size", DEFAULT_GSR_MIN_SIZE))
        split_mode = str(spec.params.get("split_mode", DEFAULT_GSR_SPLIT_MODE))
        split_step_z = float(spec.params["split_step_z"]) if "split_step_z" in spec.params else None
        grid_tp_z = float(spec.params.get("grid_tp_z", 0.6))
        corr_freeze_floor = float(spec.params.get("corr_freeze_floor", 0.0))
        ladder_ctx = (
            build_gsr_ladder_context(pair_ser, spec.family, spec.params, spec.direction, ratio_series=ratio_ser)
            if split_mode != "single_1x"
            else None
        )
        res = run_gsr_pairs_backtest(
            pair_ser,
            desired,
            opt,
            hedge_mode=hedge_mode,
            hedge_window=hedge_window,
            size_mode=size_mode,
            size_window=size_window,
            target_vol_ann=target_vol_ann,
            min_size=min_size,
            split_mode=split_mode,
            split_step_z=split_step_z,
            grid_tp_z=grid_tp_z,
            corr_freeze_floor=corr_freeze_floor,
            ladder_context=ladder_ctx,
            full_cash_1x=True,
            max_oz_xau=float(args.max_oz_xau),
            max_oz_xag=float(args.max_oz_xag),
            timeframe=spec.timeframe,
            direction=spec.direction,
        )
        bdate = str(old_metrics.get("batch_date") or datetime.now(timezone.utc).date().isoformat())
        round_no = int(old_metrics.get("round_no") or 1)
        rec = store.record_model_run(
            model_id=mid,
            batch_date=bdate,
            spec=spec,
            result=res,
            round_no=round_no,
            loader_meta=meta,
        )
        updated_by_id[mid] = rec
        affected_dates.add(bdate)
        if bool(res.metrics["liquidated"]):
            liq_n += 1
        elif (
            int(res.metrics["trades"]) >= int(args.min_trades)
            and float(res.metrics["total_return_pct"]) > 0.0
            and float(res.metrics["sharpe_daily_ann"]) > 0.0
            and float(res.metrics["max_drawdown_pct"]) <= float(args.max_dd_gate)
        ):
            passed_n += 1

    # Sync updated GSR records inside every archived daily batch.json that references them
    for bdate in store.list_daily_dates():
        batch = store.load_daily_batch(bdate)
        if not batch or not isinstance(batch.get("models"), list):
            continue
        changed = False
        new_rows = []
        for row in batch["models"]:
            rmid = str(row.get("model_id", ""))
            if rmid in updated_by_id:
                new_rows.append(dict(updated_by_id[rmid]))
                changed = True
            else:
                new_rows.append(row)
        if changed:
            batch["models"] = new_rows
            (store._daily_date_dir(bdate) / "batch.json").write_text(
                json.dumps(batch, indent=2, ensure_ascii=False) + "\n",
                encoding="utf-8",
            )
            affected_dates.add(bdate)

    print(
        f"Re-backtested {len(gsr_ids)} GSR models (4Y={args.days}d, 1x Full-Cash Cap=${args.initial_capital:g}, "
        f"Max {args.max_oz_xau:g}oz XAU / {args.max_oz_xag:g}oz XAG, oos_fraction=0.0): gate_passed={passed_n}, liquidated={liq_n}."
    )
    if args.rebuild:
        rb_args = argparse.Namespace(
            store_dir=args.store_dir,
            date=None,
            all_dates=True,
            top_n=args.top_n,
            max_dd_gate=args.max_dd_gate,
            min_trades=args.min_trades,
        )
        return _cmd_rebuild_dashboard(rb_args)
    return 0


def _build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(
        description="Daily Alpha Mining Factory — 4 rounds/day x 10 models (5 XAUUSD + 5 ETHUSDT = 40/day)."
    )
    parser.add_argument("--store-dir", type=Path, default=DEFAULT_STORE_DIR)
    sub = parser.add_subparsers(dest="command", required=True)

    rd = sub.add_parser("run-daily", help="Run one round of Alpha mining and accumulate into today's batch.")
    rd.add_argument("--date", default=None, help="Batch date YYYY-MM-DD (default: today UTC).")
    rd.add_argument("--queue-file", type=Path, default=DEFAULT_QUEUE_FILE)
    rd.add_argument("--batch-file", type=Path, default=None, help="Optional JSON batch override file.")
    rd.add_argument("--per-symbol", type=int, default=5, help="Models per symbol per round (default: 5 -> 10/round, 40/day).")
    rd.add_argument("--symbols", default=",".join(CORE_SYMBOLS), help="Comma-separated symbols (default: XAUUSD,ETHUSDT,NASDAQ; also supports GSR).")
    rd.add_argument("--round", type=int, default=0, help="Explicit round number (0 = auto next round).")
    rd.add_argument("--max-rounds", type=int, default=4, help="Auto mode: skip when date already has this many rounds (default: 4).")
    rd.add_argument("--days", type=int, default=0, help="Override lookback days for all timeframes (0 = per-TF default).")
    rd.add_argument("--end-date", default=None, help="Optional end date YYYY-MM-DD (default: yesterday UTC).")
    rd.add_argument("--cache-dir", type=Path, default=DEFAULT_CACHE_DIR)
    rd.add_argument("--local-dir", type=Path, default=None, help="Optional local CSV dir with <SYMBOL>_<TF>.csv or <SYMBOL>_1m.csv.")
    rd.add_argument("--oos-fraction", type=float, default=0.0)
    rd.add_argument("--initial-capital", type=float, default=None, help="Initial capital USD (default: $8,000 Full-Cash 1x for GSR 1oz/100oz, $10,000 for Core Alpha).")
    rd.add_argument("--max-oz-xau", type=float, default=DEFAULT_GSR_MAX_OZ_XAU, help="GSR physical box cap max oz XAU (default: 1.0).")
    rd.add_argument("--max-oz-xag", type=float, default=DEFAULT_GSR_MAX_OZ_XAG, help="GSR physical box cap max oz XAG (default: 100.0).")
    rd.add_argument("--top-n", type=int, default=DEFAULT_TOP_N)
    rd.add_argument("--max-dd-gate", type=float, default=DEFAULT_MAX_DD_GATE_PCT)
    rd.add_argument("--min-trades", type=int, default=DEFAULT_MIN_TRADES)
    rd.add_argument(
        "--require-gate-pass",
        action="store_true",
        help="Count only Hard-Gate-passing models toward --per-symbol (incrementing honest total_trials on rejects).",
    )
    rd.add_argument(
        "--store-passed-only",
        action="store_true",
        help="When combined with --require-gate-pass, write model folders ONLY for gate-passing models; record rejected spec hashes in rejected_keys.json and still increment honest total_trials for DSR.",
    )
    rd.add_argument(
        "--max-attempts-per-symbol",
        type=int,
        default=80,
        help="Safety cap on candidate trials per symbol per round in --require-gate-pass mode.",
    )
    rd.add_argument(
        "--min-intraday-per-symbol",
        type=int,
        default=0,
        help="Minimum passing 5m/15m/30m intraday models reserved per symbol per round (0 = disabled).",
    )
    rd.add_argument(
        "--skip-html",
        action="store_true",
        help="Skip writing legacy daily/*/dashboard.html & index.html (Unified Portal v2 builds HTML at deploy time).",
    )
    rd.add_argument(
        "--registry-dir",
        type=Path,
        default=None,
        help="Optional v2 sharded registry directory to sync mined track shards (conflict-free, write_aliases=False).",
    )

    nb = sub.add_parser("next-batch", help="Preview the next round's models from daily_queue.json.")
    nb.add_argument("--queue-file", type=Path, default=DEFAULT_QUEUE_FILE)
    nb.add_argument("--per-symbol", type=int, default=5)
    nb.add_argument("--symbols", default=",".join(CORE_SYMBOLS))
    nb.add_argument("--json", action="store_true")

    rk = sub.add_parser("rank", help="Display cumulative Top-N Alpha Ranking Board.")
    rk.add_argument("--top", type=int, default=DEFAULT_TOP_N)
    rk.add_argument("--max-dd", type=float, default=DEFAULT_MAX_DD_GATE_PCT)
    rk.add_argument("--min-trades", type=int, default=DEFAULT_MIN_TRADES)
    rk.add_argument("--save", action="store_true")
    rk.add_argument("--json", action="store_true")

    sh = sub.add_parser("show", help="Inspect one isolated alpha model folder.")
    sh.add_argument("model_id")

    ld = sub.add_parser("list-dates", help="List archived daily alpha batches.")
    ld.add_argument("--json", action="store_true")

    rb = sub.add_parser("rebuild-dashboard", help="Rebuild alpha dashboard.html, daily/index.json, and index.html.")
    rb.add_argument("--date", default=None)
    rb.add_argument("--all-dates", action="store_true")
    rb.add_argument("--top-n", type=int, default=DEFAULT_TOP_N)
    rb.add_argument("--max-dd-gate", type=float, default=DEFAULT_MAX_DD_GATE_PCT)
    rb.add_argument("--min-trades", type=int, default=DEFAULT_MIN_TRADES)

    rg = sub.add_parser("rebacktest-gsr", help="Re-backtest all stored GSR models in-place under 4Y 1oz/100oz Full-Backtest rules.")
    rg.add_argument("--local-dir", type=Path, default=None)
    rg.add_argument("--cache-dir", type=Path, default=DEFAULT_CACHE_DIR)
    rg.add_argument("--days", type=int, default=1460)
    rg.add_argument("--initial-capital", type=float, default=DEFAULT_GSR_INITIAL_CAPITAL)
    rg.add_argument("--max-oz-xau", type=float, default=DEFAULT_GSR_MAX_OZ_XAU)
    rg.add_argument("--max-oz-xag", type=float, default=DEFAULT_GSR_MAX_OZ_XAG)
    rg.add_argument("--top-n", type=int, default=DEFAULT_TOP_N)
    rg.add_argument("--max-dd-gate", type=float, default=DEFAULT_MAX_DD_GATE_PCT)
    rg.add_argument("--min-trades", type=int, default=DEFAULT_MIN_TRADES)
    rg.add_argument("--rebuild", action="store_true", help="Also rebuild all archived dashboards and hub.")
    return parser


def main(argv: list[str] | None = None) -> int:
    args = _build_parser().parse_args(argv)
    if args.command == "run-daily":
        return _cmd_run_daily(args)
    if args.command == "next-batch":
        return _cmd_next_batch(args)
    if args.command == "rank":
        return _cmd_rank(args)
    if args.command == "show":
        return _cmd_show(args)
    if args.command == "list-dates":
        return _cmd_list_dates(args)
    if args.command == "rebuild-dashboard":
        return _cmd_rebuild_dashboard(args)
    if args.command == "rebacktest-gsr":
        return _cmd_rebacktest_gsr(args)
    return 2


if __name__ == "__main__":
    raise SystemExit(main())
