"""Unit tests for templates/coverage-ratchet.py."""

from __future__ import annotations

import importlib.util
import io
import json
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout
from pathlib import Path


def load_ratchet_module():
    script_path = Path(__file__).resolve().parent / "coverage-ratchet.py"
    spec = importlib.util.spec_from_file_location("coverage_ratchet", script_path)
    assert spec is not None and spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    import sys

    sys.modules[spec.name] = module
    spec.loader.exec_module(module)
    return module


ratchet = load_ratchet_module()


def make_llvm_cov_report(root: Path, line_pct: float, covered: int, total: int, zero_lines: list[int]):
    segments = [[1, 1, 5, True, True, False]]
    for ln in zero_lines:
        segments.append([ln, 1, 0, True, True, False])
        segments.append([ln, 40, 5, True, False, False])
    return {
        "type": "llvm.coverage.json.export",
        "version": "2.0.1",
        "data": [
            {
                "files": [
                    {
                        "filename": str(root / "crates" / "core" / "src" / "delivery.rs"),
                        "summary": {
                            "lines": {
                                "count": total,
                                "covered": covered,
                                "percent": line_pct,
                            },
                            "branches": {
                                "count": 10,
                                "covered": 8,
                                "percent": 80.0,
                            },
                        },
                        "segments": segments,
                    }
                ]
            }
        ],
    }


def make_coverage_py_report(covered: int, total: int, missing: list[int], br_cov: int = 8, br_tot: int = 10):
    return {
        "meta": {"version": "7.6.0"},
        "files": {
            "core/engine.py": {
                "executed_lines": [1, 2, 3],
                "missing_lines": missing,
                "summary": {
                    "num_statements": total,
                    "covered_lines": covered,
                    "num_branches": br_tot,
                    "covered_branches": br_cov,
                },
            }
        },
    }


class CoverageRatchetTests(unittest.TestCase):
    def test_format_line_ranges(self) -> None:
        self.assertEqual(ratchet.format_line_ranges([142, 143, 144, 145, 204]), "L142-L145, L204")
        self.assertEqual(ratchet.format_line_ranges([]), "(无)")

    def test_llvm_multiline_uncovered_block_extraction(self) -> None:
        segments = [
            [10, 1, 5, True, True, False],
            [14, 18, 0, True, True, False],   # if cond {  (line 14 executed via prefix)
            [17, 6, 5, True, False, False],   # }          (lines 15-17 uncovered)
            [20, 1, 0, False, False, False],  # end of function
        ]
        self.assertEqual(
            ratchet._uncovered_lines_from_llvm_segments(segments),
            (15, 16, 17),
        )

    def test_llvm_cov_pass_and_regression_diagnostics(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            baseline_path = root / "baseline.json"
            report_path = root / "llvm.json"

            # 1. Init baseline at 86.0%
            report_path.write_text(
                json.dumps(make_llvm_cov_report(root, 86.0, 86, 100, [142, 143])),
                encoding="utf-8",
            )
            out = io.StringIO()
            with redirect_stdout(out):
                rc = ratchet.main(
                    [
                        "--report",
                        str(report_path),
                        "--baseline",
                        str(baseline_path),
                        "--root",
                        str(root),
                        "--include",
                        "crates/core/",
                        "--init",
                    ]
                )
            self.assertEqual(rc, 0)
            baseline = json.loads(baseline_path.read_text(encoding="utf-8"))
            self.assertEqual(baseline, {"crates/core/src/delivery.rs": {"line_pct": 86.0}})

            # 2. Drop to 81.2% -> fails with exact 3-part remediation output
            report_path.write_text(
                json.dumps(
                    make_llvm_cov_report(
                        root, 81.2, 81, 100, [142, 143, 144, 145, 204]
                    )
                ),
                encoding="utf-8",
            )
            err = io.StringIO()
            with redirect_stderr(err):
                rc = ratchet.main(
                    [
                        "--report",
                        str(report_path),
                        "--baseline",
                        str(baseline_path),
                        "--root",
                        str(root),
                    ]
                )
            self.assertEqual(rc, 1)
            msg = err.getvalue()
            self.assertIn("[COVERAGE-RATCHET FAIL] crates/core/src/delivery.rs", msg)
            self.assertIn("81.2% < 基线 86.0%", msg)
            self.assertIn("L142-L145, L204", msg)
            self.assertIn("修复指引:", msg)

            # 3. Refuse --update on regression without --allow-decrease
            err = io.StringIO()
            with redirect_stderr(err):
                rc = ratchet.main(
                    [
                        "--report",
                        str(report_path),
                        "--baseline",
                        str(baseline_path),
                        "--root",
                        str(root),
                        "--update",
                    ]
                )
            self.assertEqual(rc, 1)
            self.assertIn("拒绝静默下调", err.getvalue())

            # 4. Improve to 92.0% -> pass + monotonic --update raises baseline
            report_path.write_text(
                json.dumps(make_llvm_cov_report(root, 92.0, 92, 100, [204])),
                encoding="utf-8",
            )
            out = io.StringIO()
            with redirect_stdout(out):
                rc = ratchet.main(
                    [
                        "--report",
                        str(report_path),
                        "--baseline",
                        str(baseline_path),
                        "--root",
                        str(root),
                    ]
                )
            self.assertEqual(rc, 0)
            self.assertIn("86.0% -> 92.0%", out.getvalue())

            out = io.StringIO()
            with redirect_stdout(out):
                rc = ratchet.main(
                    [
                        "--report",
                        str(report_path),
                        "--baseline",
                        str(baseline_path),
                        "--root",
                        str(root),
                        "--update",
                    ]
                )
            self.assertEqual(rc, 0)
            updated = json.loads(baseline_path.read_text(encoding="utf-8"))
            self.assertEqual(updated["crates/core/src/delivery.rs"]["line_pct"], 92.0)

    def test_coverage_py_line_and_branch_ratchet(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            baseline_path = root / "baseline.json"
            report_path = root / "pycov.json"

            report_path.write_text(
                json.dumps(make_coverage_py_report(90, 100, [41, 42], br_cov=8, br_tot=10)),
                encoding="utf-8",
            )
            out = io.StringIO()
            with redirect_stdout(out):
                rc = ratchet.main(
                    [
                        "--report",
                        str(report_path),
                        "--baseline",
                        str(baseline_path),
                        "--metric",
                        "both",
                        "--init",
                    ]
                )
            self.assertEqual(rc, 0)
            baseline = json.loads(baseline_path.read_text(encoding="utf-8"))
            self.assertEqual(
                baseline,
                {"core/engine.py": {"line_pct": 90.0, "branch_pct": 80.0}},
            )

            # Line stays 90% but branch drops to 70% -> must fail
            report_path.write_text(
                json.dumps(make_coverage_py_report(90, 100, [41, 42], br_cov=7, br_tot=10)),
                encoding="utf-8",
            )
            err = io.StringIO()
            with redirect_stderr(err):
                rc = ratchet.main(
                    [
                        "--report",
                        str(report_path),
                        "--baseline",
                        str(baseline_path),
                    ]
                )
            self.assertEqual(rc, 1)
            self.assertIn("当前分支覆盖率: 70.0% < 基线 80.0%", err.getvalue())

            # Explicit --allow-decrease succeeds when human approves
            out = io.StringIO()
            with redirect_stdout(out):
                rc = ratchet.main(
                    [
                        "--report",
                        str(report_path),
                        "--baseline",
                        str(baseline_path),
                        "--update",
                        "--allow-decrease",
                    ]
                )
            self.assertEqual(rc, 0)
            updated = json.loads(baseline_path.read_text(encoding="utf-8"))
            self.assertEqual(updated["core/engine.py"]["branch_pct"], 70.0)

    def test_missing_file_from_report_fails_clearly(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            baseline_path = root / "baseline.json"
            report_path = root / "pycov.json"
            baseline_path.write_text(
                json.dumps({"core/deleted.py": 85.0}), encoding="utf-8"
            )
            report_path.write_text(
                json.dumps(make_coverage_py_report(90, 100, [])), encoding="utf-8"
            )
            err = io.StringIO()
            with redirect_stderr(err):
                rc = ratchet.main(
                    [
                        "--report",
                        str(report_path),
                        "--baseline",
                        str(baseline_path),
                    ]
                )
            self.assertEqual(rc, 1)
            self.assertIn("缺少该文件", err.getvalue())


if __name__ == "__main__":
    unittest.main()
