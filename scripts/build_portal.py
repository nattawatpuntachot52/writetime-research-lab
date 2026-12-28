#!/usr/bin/env python3
"""Build the unified central GitHub Pages portal (`index.html`) separating Alpha & Beta tracks."""

from __future__ import annotations

import argparse
import shutil
import sys
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parents[1]
PYTHON_SRC = REPO_ROOT / "python"
if str(PYTHON_SRC) not in sys.path:
    sys.path.insert(0, str(PYTHON_SRC))

from alpha_mining.research.model_library import (  # noqa: E402
    collect_model_library_payload,
    render_model_library_html,
)
from alpha_mining.research.portal_hub import (  # noqa: E402
    collect_unified_portal_payload,
    render_unified_portal_html,
)
from alpha_mining.research.unified_portal import build_unified_portal  # noqa: E402


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        description="Build Unified Research Platform v2 (--unified-dir) or legacy portal (--out / --library-out)."
    )
    parser.add_argument("--alpha-dir", type=Path, default=REPO_ROOT / "alpha_mining")
    parser.add_argument("--beta-dir", type=Path, default=REPO_ROOT / "beta_mining")
    parser.add_argument("--registry-dir", type=Path, default=REPO_ROOT / "registry")
    parser.add_argument("--alpha-prefix", default="alpha")
    parser.add_argument("--beta-prefix", default="beta")
    parser.add_argument("--unified-dir", type=Path, default=None, help="Output directory for Unified Single Dashboard v2.")
    parser.add_argument("--out", type=Path, default=None)
    parser.add_argument("--library-out", type=Path, default=None)
    args = parser.parse_args(argv)

    if args.unified_dir is not None:
        summary = build_unified_portal(
            alpha_dir=args.alpha_dir,
            beta_dir=args.beta_dir,
            out_dir=args.unified_dir,
            registry_dir=args.registry_dir,
        )
        print(
            f"Built Unified Research Lab v2 into {summary['out_dir']} "
            f"(Total: {summary['total_models']} models | Pass: {summary['passed_models']} | "
            f"Fail: {summary['failed_models']} | Lazy series: {summary['series_exported']})"
        )
        return 0

    if args.out is None:
        parser.error("Either --unified-dir or --out is required.")

    payload = collect_unified_portal_payload(
        alpha_dir=args.alpha_dir,
        beta_dir=args.beta_dir,
        alpha_prefix=args.alpha_prefix,
        beta_prefix=args.beta_prefix,
    )
    html_text = render_unified_portal_html(payload)
    args.out.parent.mkdir(parents=True, exist_ok=True)
    args.out.write_text(html_text, encoding="utf-8", newline="\n")
    logo_src = PYTHON_SRC / "alpha_mining" / "research" / "assets" / "writetime_logo.png"
    if logo_src.is_file():
        shutil.copyfile(logo_src, args.out.parent / "writetime_logo.png")
    print(
        f"Built unified portal {args.out} "
        f"(Alpha: {payload['alpha']['total_models']} models / {payload['alpha']['total_days']}d, "
        f"Beta: {payload['beta']['total_models']} models / {payload['beta']['total_days']}d)"
    )

    if args.library_out is not None:
        args.library_out.parent.mkdir(parents=True, exist_ok=True)
        lib_payload = collect_model_library_payload(
            alpha_dir=args.alpha_dir,
            beta_dir=args.beta_dir,
            alpha_prefix=args.alpha_prefix,
            beta_prefix=args.beta_prefix,
            compare_dir=args.library_out.parent / "compare",
        )
        lib_html = render_model_library_html(lib_payload)
        args.library_out.write_text(lib_html, encoding="utf-8", newline="\n")
        print(
            f"Built model library {args.library_out} "
            f"(Total: {lib_payload['total_models']} models; "
            f"Alpha: {lib_payload['alpha_count']}, Beta: {lib_payload['beta_count']})"
        )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
