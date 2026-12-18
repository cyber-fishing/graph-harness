#!/usr/bin/env python3
"""Monotonic coverage ratchet with Agent-legible remediation diagnostics.

Supports both:
- Rust `cargo llvm-cov --json`
- Python `coverage json`

Usage examples:
  # Initialize baseline for core directories
  python3 templates/coverage-ratchet.py \
      --report coverage.json \
      --baseline coverage-baseline.json \
      --root . \
      --include crates/core/ \
      --init

  # Check current coverage against baseline (CI gate)
  python3 templates/coverage-ratchet.py \
      --report coverage.json \
      --baseline coverage-baseline.json \
      --root .

  # Ratchet baseline upward monotonically after improvements
  python3 templates/coverage-ratchet.py \
      --report coverage.json \
      --baseline coverage-baseline.json \
      --root . \
      --update
"""

from __future__ import annotations

import argparse
import json
import os
import sys
from dataclasses import dataclass
from pathlib import Path
from typing import Any


@dataclass(frozen=True)
class FileCoverage:
    path: str
    line_pct: float
    lines_covered: int
    lines_total: int
    branch_pct: float | None
    branches_covered: int
    branches_total: int
    uncovered_lines: tuple[int, ...]


def normalize_path(raw_path: str, root: Path | None) -> str:
    """Normalize a file path to a clean POSIX relative path when under root."""
    candidate = raw_path.replace("\\", "/")
    if root is not None:
        root_resolved = root.resolve()
        try:
            p = Path(raw_path)
            if p.is_absolute():
                rel = p.resolve().relative_to(root_resolved)
                return rel.as_posix()
            # Also try joining against root if relative with leading ./ or ../
            rel = (root_resolved / p).resolve().relative_to(root_resolved)
            return rel.as_posix()
        except ValueError:
            pass
    while candidate.startswith("./"):
        candidate = candidate[2:]
    return candidate


def format_line_ranges(lines: tuple[int, ...] | list[int], max_ranges: int = 20) -> str:
    """Format sorted line numbers like [10, 11, 12, 18] as 'L10-L12, L18'."""
    unique_sorted = sorted(set(lines))
    if not unique_sorted:
        return "(无)"
    ranges: list[str] = []
    start = prev = unique_sorted[0]
    for ln in unique_sorted[1:]:
        if ln == prev + 1:
            prev = ln
        else:
            ranges.append(f"L{start}" if start == prev else f"L{start}-L{prev}")
            start = prev = ln
    ranges.append(f"L{start}" if start == prev else f"L{start}-L{prev}")
    if len(ranges) > max_ranges:
        shown = ", ".join(ranges[:max_ranges])
        return f"{shown}, ... (共 {len(unique_sorted)} 行)"
    return ", ".join(ranges)


def _uncovered_lines_from_llvm_segments(segments: list[list[Any]]) -> tuple[int, ...]:
    """Extract uncovered executable line numbers from LLVM cov JSON segments.

    Follows LLVM's LineCoverageIterator semantics:
    Each segment is `[line, col, count, has_count, is_region_entry, (is_gap_region)]`.
    - `active_count` carries the enclosing region's count across lines.
    - On a line with segments, `active_count` applies only if the first segment starts at col > 1.
    - Only region entries (`is_region_entry=True`, `has_count=True`, not gap) credit the line;
      region exits (`is_region_entry=False`) update `active_count` for subsequent lines without
      crediting the closing line with the outer region's count.
    """
    if not segments:
        return ()

    by_line: dict[int, list[list[Any]]] = {}
    max_line = 0
    for seg in segments:
        if len(seg) < 5:
            continue
        ln = int(seg[0])
        by_line.setdefault(ln, []).append(seg)
        if ln > max_line:
            max_line = ln

    if max_line == 0:
        return ()

    uncovered: list[int] = []
    active_count: int | None = None
    min_line = min(by_line.keys())

    for ln in range(min_line, max_line + 1):
        segs = by_line.get(ln)
        if not segs:
            if active_count == 0:
                uncovered.append(ln)
            continue

        line_counts: list[int] = []
        first_col = int(segs[0][1])
        if first_col > 1 and active_count is not None:
            line_counts.append(active_count)

        for seg in segs:
            count = int(seg[2])
            has_count = bool(seg[3])
            is_region_entry = bool(seg[4])
            is_gap = bool(seg[5]) if len(seg) >= 6 else False

            if has_count and not is_gap and is_region_entry:
                line_counts.append(count)

            if not has_count:
                active_count = None
            elif not is_gap:
                active_count = count

        if line_counts and max(line_counts) == 0:
            uncovered.append(ln)

    return tuple(uncovered)


def parse_llvm_cov(data: dict[str, Any], root: Path | None) -> dict[str, FileCoverage]:
    """Parse `cargo llvm-cov --json` output."""
    result: dict[str, FileCoverage] = {}
    entries = data.get("data", [])
    for entry in entries:
        for file_obj in entry.get("files", []):
            raw_name = file_obj.get("filename", "")
            if not raw_name:
                continue
            path = normalize_path(raw_name, root)
            summary = file_obj.get("summary", {})
            lines_info = summary.get("lines", {})
            branches_info = summary.get("branches", {})

            lines_total = int(lines_info.get("count", 0))
            lines_covered = int(lines_info.get("covered", 0))
            if "percent" in lines_info and lines_total > 0:
                line_pct = float(lines_info["percent"])
            else:
                line_pct = 100.0 if lines_total == 0 else (lines_covered * 100.0 / lines_total)

            branches_total = int(branches_info.get("count", 0))
            branches_covered = int(branches_info.get("covered", 0))
            if branches_total > 0:
                branch_pct = (
                    float(branches_info["percent"])
                    if "percent" in branches_info
                    else (branches_covered * 100.0 / branches_total)
                )
            else:
                branch_pct = None

            uncovered = _uncovered_lines_from_llvm_segments(file_obj.get("segments", []))
            result[path] = FileCoverage(
                path=path,
                line_pct=round(line_pct, 2),
                lines_covered=lines_covered,
                lines_total=lines_total,
                branch_pct=round(branch_pct, 2) if branch_pct is not None else None,
                branches_covered=branches_covered,
                branches_total=branches_total,
                uncovered_lines=uncovered,
            )
    return result


def parse_coverage_py(data: dict[str, Any], root: Path | None) -> dict[str, FileCoverage]:
    """Parse Python `coverage json` output."""
    result: dict[str, FileCoverage] = {}
    files = data.get("files", {})
    for raw_name, file_obj in files.items():
        path = normalize_path(raw_name, root)
        summary = file_obj.get("summary", {})
        lines_total = int(summary.get("num_statements", 0))
        lines_covered = int(summary.get("covered_lines", 0))
        line_pct = 100.0 if lines_total == 0 else (lines_covered * 100.0 / lines_total)

        branches_total = int(summary.get("num_branches", 0))
        branches_covered = int(summary.get("covered_branches", 0))
        branch_pct = (
            (branches_covered * 100.0 / branches_total) if branches_total > 0 else None
        )

        missing = tuple(sorted(int(x) for x in file_obj.get("missing_lines", [])))
        result[path] = FileCoverage(
            path=path,
            line_pct=round(line_pct, 2),
            lines_covered=lines_covered,
            lines_total=lines_total,
            branch_pct=round(branch_pct, 2) if branch_pct is not None else None,
            branches_covered=branches_covered,
            branches_total=branches_total,
            uncovered_lines=missing,
        )
    return result


def detect_and_parse(
    report_data: dict[str, Any], fmt: str, root: Path | None
) -> dict[str, FileCoverage]:
    if fmt == "llvm-cov":
        return parse_llvm_cov(report_data, root)
    if fmt == "coverage-py":
        return parse_coverage_py(report_data, root)
    if fmt != "auto":
        raise ValueError(f"Unsupported format: {fmt}")

    if isinstance(report_data.get("data"), list) and (
        "type" in report_data or any("files" in d for d in report_data["data"])
    ):
        return parse_llvm_cov(report_data, root)
    if isinstance(report_data.get("files"), dict):
        return parse_coverage_py(report_data, root)
    raise ValueError(
        "Unrecognized coverage JSON format; pass --format llvm-cov or --format coverage-py"
    )


def matches_includes(path: str, includes: list[str]) -> bool:
    if not includes:
        return True
    norm_includes = [inc.replace("\\", "/").lstrip("./") for inc in includes]
    return any(path == inc or path.startswith(inc) for inc in norm_includes)


def parse_baseline_entry(raw: Any) -> tuple[float, float | None]:
    if isinstance(raw, (int, float)):
        return float(raw), None
    if isinstance(raw, dict):
        line_pct = float(raw["line_pct"])
        branch_val = raw.get("branch_pct")
        branch_pct = float(branch_val) if branch_val is not None else None
        return line_pct, branch_pct
    raise ValueError(f"Invalid baseline entry: {raw!r}")


def format_baseline_entry(line_pct: float, branch_pct: float | None) -> dict[str, float]:
    entry = {"line_pct": round(line_pct, 2)}
    if branch_pct is not None:
        entry["branch_pct"] = round(branch_pct, 2)
    return entry


def check_ratchet(
    coverage: dict[str, FileCoverage],
    baseline: dict[str, Any],
    *,
    metric: str = "line",
    tolerance: float = 0.0,
) -> tuple[list[str], list[str]]:
    """Compare current coverage against baseline.

    Returns `(failures, improvements)` where each item is a human/agent-readable message.
    """
    failures: list[str] = []
    improvements: list[str] = []

    for rel_path in sorted(baseline.keys()):
        base_line, base_branch = parse_baseline_entry(baseline[rel_path])
        cur = coverage.get(rel_path)
        if cur is None:
            failures.append(
                "\n".join(
                    [
                        f"[COVERAGE-RATCHET FAIL] {rel_path}",
                        "- 状态: 覆盖率报告中缺少该文件 (可能被重命名、删除或未编入测试)",
                        "- 修复指引: 若文件已重命名或刻意删除，请更新基线 JSON；否则请检查测试目标是否漏跑了该模块。",
                    ]
                )
            )
            continue

        if metric in ("line", "both"):
            if cur.line_pct + tolerance < base_line:
                drop = round(base_line - cur.line_pct, 2)
                failures.append(
                    "\n".join(
                        [
                            f"[COVERAGE-RATCHET FAIL] {rel_path}",
                            f"- 当前行覆盖率: {cur.line_pct:.1f}% < 基线 {base_line:.1f}% (下降 {drop:.1f}%)",
                            f"- 未覆盖行号: {format_line_ranges(cur.uncovered_lines)}",
                            "- 修复指引: 检查上述分支是否属于新加的边界/故障路径；若是，请在 graph walker 中补充对应边或故障注入；若不可达，请删除死代码。",
                        ]
                    )
                )
            elif cur.line_pct > base_line:
                improvements.append(
                    f"[COVERAGE-RATCHET UP] {rel_path}: 行覆盖率 {base_line:.1f}% -> {cur.line_pct:.1f}%"
                )

        check_branch = (metric == "branch") or (metric == "both") or (base_branch is not None)
        if check_branch and base_branch is not None:
            if cur.branch_pct is None:
                failures.append(
                    "\n".join(
                        [
                            f"[COVERAGE-RATCHET FAIL] {rel_path}",
                            f"- 当前分支覆盖率: 缺失 < 基线 {base_branch:.1f}%",
                            "- 修复指引: 请在生成覆盖率报告时开启分支统计（如 coverage run --branch 或 cargo llvm-cov --branch）。",
                        ]
                    )
                )
            elif cur.branch_pct + tolerance < base_branch:
                drop = round(base_branch - cur.branch_pct, 2)
                failures.append(
                    "\n".join(
                        [
                            f"[COVERAGE-RATCHET FAIL] {rel_path}",
                            f"- 当前分支覆盖率: {cur.branch_pct:.1f}% < 基线 {base_branch:.1f}% (下降 {drop:.1f}%)",
                            f"- 未覆盖行号: {format_line_ranges(cur.uncovered_lines)}",
                            "- 修复指引: 检查上述分支是否属于新加的边界/故障路径；若是，请在 graph walker 中补充对应边或故障注入；若不可达，请删除死代码。",
                        ]
                    )
                )
            elif cur.branch_pct > base_branch:
                improvements.append(
                    f"[COVERAGE-RATCHET UP] {rel_path}: 分支覆盖率 {base_branch:.1f}% -> {cur.branch_pct:.1f}%"
                )

    return failures, improvements


def build_updated_baseline(
    coverage: dict[str, FileCoverage],
    existing_baseline: dict[str, Any],
    *,
    includes: list[str],
    allow_decrease: bool,
    include_branch: bool,
) -> tuple[dict[str, dict[str, float]], list[str]]:
    """Return `(new_baseline, regressions)` for monotonic baseline updates."""
    new_baseline: dict[str, dict[str, float]] = {}
    regressions: list[str] = []

    all_paths = set(existing_baseline.keys()) | {
        p for p in coverage.keys() if matches_includes(p, includes)
    }

    for path in sorted(all_paths):
        cur = coverage.get(path)
        if path in existing_baseline:
            base_line, base_branch = parse_baseline_entry(existing_baseline[path])
            if cur is None:
                if allow_decrease:
                    continue
                regressions.append(f"{path}: 报告中缺失，未传 --allow-decrease 拒绝移除")
                new_baseline[path] = format_baseline_entry(base_line, base_branch)
                continue

            next_line = cur.line_pct
            if cur.line_pct < base_line and not allow_decrease:
                regressions.append(
                    f"{path}: 行覆盖率 {cur.line_pct:.1f}% < 基线 {base_line:.1f}% (拒绝静默下调)"
                )
                next_line = base_line

            next_branch: float | None = base_branch
            if cur.branch_pct is not None and (include_branch or base_branch is not None):
                if base_branch is not None and cur.branch_pct < base_branch and not allow_decrease:
                    regressions.append(
                        f"{path}: 分支覆盖率 {cur.branch_pct:.1f}% < 基线 {base_branch:.1f}% (拒绝静默下调)"
                    )
                    next_branch = base_branch
                else:
                    next_branch = cur.branch_pct

            new_baseline[path] = format_baseline_entry(next_line, next_branch)
        elif cur is not None:
            next_branch = cur.branch_pct if include_branch else None
            new_baseline[path] = format_baseline_entry(cur.line_pct, next_branch)

    return new_baseline, regressions


def write_json_atomic(path: Path, payload: dict[str, Any]) -> None:
    """Single-writer style atomic temp-file + rename update."""
    path.parent.mkdir(parents=True, exist_ok=True)
    tmp_path = path.with_suffix(path.suffix + ".tmp")
    content = json.dumps(payload, indent=2, sort_keys=True, ensure_ascii=False) + "\n"
    with tmp_path.open("w", encoding="utf-8") as fh:
        fh.write(content)
        fh.flush()
        os.fsync(fh.fileno())
    os.replace(tmp_path, path)


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        description="Monotonic per-file coverage ratchet (Rust llvm-cov / Python coverage.py)"
    )
    parser.add_argument("--report", required=True, type=Path, help="Coverage JSON file")
    parser.add_argument("--baseline", required=True, type=Path, help="Baseline JSON file")
    parser.add_argument("--root", type=Path, default=None, help="Repo root for path normalization")
    parser.add_argument(
        "--format",
        choices=("auto", "llvm-cov", "coverage-py"),
        default="auto",
        help="Coverage report format (default: auto)",
    )
    parser.add_argument(
        "--metric",
        choices=("line", "branch", "both"),
        default="line",
        help="Metric to enforce (branch is always checked if present in baseline)",
    )
    parser.add_argument(
        "--include",
        action="append",
        default=[],
        help="Path prefix filter used with --init or --update (repeatable)",
    )
    parser.add_argument(
        "--tolerance",
        type=float,
        default=0.0,
        help="Optional percentage tolerance (default: 0.0)",
    )
    parser.add_argument("--init", action="store_true", help="Create baseline JSON from report")
    parser.add_argument(
        "--update",
        action="store_true",
        help="Ratchet baseline JSON upward monotonically (fails on regression unless --allow-decrease)",
    )
    parser.add_argument(
        "--allow-decrease",
        action="store_true",
        help="Explicitly allow lowering baseline entries when using --update",
    )
    args = parser.parse_args(argv)

    with args.report.open("r", encoding="utf-8") as fh:
        report_data = json.load(fh)
    coverage = detect_and_parse(report_data, args.format, args.root)
    include_branch = args.metric in ("branch", "both")

    if args.init:
        if args.baseline.exists():
            print(
                f"[COVERAGE-RATCHET FAIL] 基线文件已存在: {args.baseline}；若要抬升基线请改用 --update。",
                file=sys.stderr,
            )
            return 1
        initial, _ = build_updated_baseline(
            coverage,
            {},
            includes=args.include,
            allow_decrease=False,
            include_branch=include_branch,
        )
        write_json_atomic(args.baseline, initial)
        print(f"[COVERAGE-RATCHET INIT] 已写入 {len(initial)} 个文件的覆盖率基线到 {args.baseline}")
        return 0

    if not args.baseline.exists():
        print(
            f"[COVERAGE-RATCHET FAIL] 未找到基线文件: {args.baseline}\n"
            "- 修复指引: 首次接入请先加 --init 生成基线文件。",
            file=sys.stderr,
        )
        return 1

    with args.baseline.open("r", encoding="utf-8") as fh:
        existing_baseline = json.load(fh)

    if args.update:
        updated, regressions = build_updated_baseline(
            coverage,
            existing_baseline,
            includes=args.include,
            allow_decrease=args.allow_decrease,
            include_branch=include_branch,
        )
        if regressions:
            for msg in regressions:
                print(f"[COVERAGE-RATCHET FAIL] {msg}", file=sys.stderr)
            print(
                "- 修复指引: 先补齐图边/删除死代码使覆盖率回到基线以上；仅在删除大块逻辑且人工确认后才传 --allow-decrease。",
                file=sys.stderr,
            )
            return 1
        write_json_atomic(args.baseline, updated)
        print(f"[COVERAGE-RATCHET UPDATED] 已单调更新 {len(updated)} 个文件的覆盖率基线: {args.baseline}")
        return 0

    failures, improvements = check_ratchet(
        coverage,
        existing_baseline,
        metric=args.metric,
        tolerance=args.tolerance,
    )
    if failures:
        print("\n\n".join(failures), file=sys.stderr)
        return 1

    if improvements:
        print("\n".join(improvements))
        print("提示: 可运行 --update 将覆盖率棘轮单调拧高到新基线。")
    print(f"[COVERAGE-RATCHET PASS] {len(existing_baseline)} 个受保护文件全部达到或超过基线。")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
