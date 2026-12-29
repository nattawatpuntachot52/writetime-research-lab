#!/usr/bin/env python3
"""Sync canonical `<TRACK>-<FAM>-<SEQ>` sharded strategy registries & lookup aliases."""

from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parents[1]
PYTHON_SRC = REPO_ROOT / "python"
if str(PYTHON_SRC) not in sys.path:
    sys.path.insert(0, str(PYTHON_SRC))

from alpha_mining.research.strategy_registry import (  # noqa: E402
    TRACK_ORDER,
    resolve_strategy_alias,
    sync_strategy_registry,
)


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        description="Sync per-track canonical Strategy ID shards (`registry/tracks/<track>/`) and `registry/aliases.json`."
    )
    parser.add_argument("--alpha-dir", type=Path, default=REPO_ROOT / "alpha_mining")
    parser.add_argument("--beta-dir", type=Path, default=REPO_ROOT / "beta_mining")
    parser.add_argument("--registry-dir", type=Path, default=REPO_ROOT / "registry")
    parser.add_argument(
        "--tracks",
        default=",".join(TRACK_ORDER),
        help="Comma-separated tracks to sync (default: gsr,grid,xau,eth,nas).",
    )
    parser.add_argument(
        "--write-aliases",
        action="store_true",
        help="Optionally emit a derived registry/aliases.json snapshot (default: disabled to keep tracks conflict-free).",
    )
    parser.add_argument(
        "--no-aliases",
        action="store_true",
        help="Deprecated no-op (sharded tracks are conflict-free by default without static aliases.json).",
    )
    parser.add_argument(
        "--resolve",
        default=None,
        help="Resolve a canonical Strategy ID, short alias (e.g. A-11502, B-529), or legacy_id and print JSON.",
    )
    args = parser.parse_args(argv)

    if args.resolve:
        found = resolve_strategy_alias(args.resolve, args.registry_dir)
        if not found:
            print(f"Not found: {args.resolve}", file=sys.stderr)
            return 1
        print(json.dumps(found, indent=2, ensure_ascii=False))
        return 0

    tracks = [t.strip().lower() for t in str(args.tracks).split(",") if t.strip()]
    summary = sync_strategy_registry(
        alpha_dir=args.alpha_dir,
        beta_dir=args.beta_dir,
        registry_dir=args.registry_dir,
        tracks=tracks,
        write_aliases=bool(args.write_aliases and not args.no_aliases),
    )
    print(json.dumps(summary, indent=2, ensure_ascii=False))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
