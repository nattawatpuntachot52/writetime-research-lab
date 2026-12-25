"""Publish selected chart series as content-addressed files alongside the library."""

from __future__ import annotations

import hashlib
import json
import stat
from pathlib import Path
from typing import Any

_FIELDS = {
    "alpha": ("start_date", "strategy_bp", "underlying_bp", "oos_start_index"),
    "beta": (
        "dates", "eth_return", "equity", "cf", "dd", "inventory", "capital",
        "weeks", "weekly", "daily_returns", "eth_daily_returns",
    ),
}


def _linked(path: Path) -> bool:
    info = path.lstat()
    # Python 3.11's is_symlink() does not cover Windows directory junctions.
    attrs = getattr(info, "st_file_attributes", 0)
    return stat.S_ISLNK(info.st_mode) or bool(attrs and attrs & stat.FILE_ATTRIBUTE_REPARSE_POINT)


def publish_compare_series(
    compare_dir: Path | None,
    model_dir: Path,
    model_id: str,
    track: str,
    series: dict[str, Any],
) -> dict[str, str]:
    """Export the already-read full series for lazy loading, never the entire model folder."""
    if compare_dir is None or not series or model_dir.name != model_id:
        return {}
    if track == "alpha":
        if not series.get("start_date") or not series.get("strategy_bp"):
            return {}
    elif track != "beta" or not series.get("dates") or not series.get("equity"):
        return {}
    if any(_linked(p) for p in (model_dir.parent, model_dir, model_dir / "latest_series.json")):
        raise ValueError(f"Linked compare source for {model_id}")

    payload: dict[str, Any] = {"model_id": model_id, "track": track}
    payload.update((key, series[key]) for key in _FIELDS[track] if key in series)
    content = json.dumps(payload, separators=(",", ":"), allow_nan=False).encode("utf-8")
    # The digest changes when a new epoch replaces the data for an existing model.
    filename = hashlib.sha256(content).hexdigest() + ".json"
    if not compare_dir.exists():
        compare_dir.mkdir(parents=True, exist_ok=True)
    if _linked(compare_dir):
        raise ValueError("Linked compare output directory")
    path = compare_dir / filename
    try:
        with path.open("xb") as dest:
            dest.write(content)
    except FileExistsError:
        # A repeated local build can safely reuse identical immutable assets.
        if _linked(path) or not path.is_file() or path.read_bytes() != content:
            raise ValueError(f"Unexpected compare asset at {path}") from None
    return {"compare_src": f"compare/{filename}"}
