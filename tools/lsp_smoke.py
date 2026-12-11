"""Check registry expanders through real editor requests on locked upstream callers."""

import argparse
import json
import shutil
import subprocess
import sys
import tomllib
from pathlib import Path
from tempfile import TemporaryDirectory

ROOT = Path(__file__).resolve().parents[1]
SELECTION_LOG = "rg_proc_macro_expander::registry::selection"
CASE_FIELDS = {
    "hover": {"contains", "absent"},
    "definition": {"target_file", "target_marker", "target_delta"},
    "completion": {"label", "trigger"},
}


def query(workspace: Path, plan: dict, engine: Path, binary: Path) -> dict:
    result = subprocess.check_output(
        [
            sys.executable,
            str(engine / "tools" / "agent-debug.py"),
            "--no-build",
            "--log",
            f"error,{SELECTION_LOG}=debug",
            # Each caller starts with an empty analysis cache.
            "--env",
            f"CARGO_TARGET_DIR={workspace / 'target'}",
            "--timeout",
            "150s",
            "lsp-query",
            "--binary",
            str(binary),
            "--workspace-root",
            str(workspace),
            "--query-json",
            json.dumps(plan),
            "--json",
        ],
        cwd=engine,
        text=True,
    )
    return json.loads(result)


def check_selection(output: dict, bundle: str, exports: list[str]) -> None:
    # The same export may ship in the binary. Require proof that this checkout supplied it.
    log_file = output.get("serverLog")
    if log_file is None:
        raise ValueError("the LSP runner did not report a server log")
    selected = set()
    with Path(log_file).open(encoding="utf-8") as log:
        for line in log:
            if not line.startswith("{"):
                continue
            entry = json.loads(line)
            if (
                entry.get("target") == SELECTION_LOG
                and entry.get("message") == "selected proc macro expander"
                and entry["fields"]["bundle"] == str(ROOT / bundle)
            ):
                selected.add(entry["fields"]["export"])
    if missing := set(exports) - selected:
        raise ValueError(f"checkout did not supply {', '.join(sorted(missing))} (see {log_file})")


def source_file(workspace: Path, name: str) -> Path:
    path = (workspace / name).resolve()
    if Path(name).is_absolute() or not path.is_relative_to(workspace):
        raise ValueError(f"expected a path inside the caller, got {name!r}")
    return path


def anchor(source: str, marker: str, delta: int) -> int:
    if not isinstance(marker, str) or not marker or source.count(marker) != 1:
        raise ValueError(f"expected one occurrence of the marker {marker!r}")
    if type(delta) is not int or not 0 <= delta <= len(marker):
        raise ValueError(f"delta must point inside or just after {marker!r}")
    return source.index(marker) + delta


def prepare_case(case: dict, source: str) -> dict:
    kind = case["kind"]
    name = case["name"]
    marker = case["marker"]
    delta = case.get("delta", 0)
    if kind not in CASE_FIELDS:
        raise ValueError(f"{name}: unknown query kind {kind!r}")
    if unknown := case.keys() - ({"kind", "name", "marker", "delta"} | CASE_FIELDS[kind]):
        raise ValueError(f"{name}: unknown fields {', '.join(sorted(unknown))}")
    anchor(source, marker, delta)
    request = {"kind": kind, "label": name, "marker": marker, "delta": delta}
    if kind == "completion" and "trigger" in case:
        request["context"] = {"triggerKind": 2, "triggerCharacter": case["trigger"]}
    return request


def check_case(case: dict, result: dict, workspace: Path, file: Path, source: str) -> None:
    match case["kind"]:
        case "hover":
            hover = result.get("text", "")
            if case.get("absent") is True and "contains" not in case:
                if hover:
                    raise ValueError(f"expected no hover, got {hover!r}")
            else:
                fragment = case.get("contains")
                if not isinstance(fragment, str) or not fragment or "absent" in case:
                    raise ValueError("hover requires a nonempty contains string or absent = true")
                if fragment not in hover:
                    raise ValueError(f"expected hover to contain {fragment!r}, got {hover!r}")
        case "definition":
            target = source_file(workspace, case["target_file"]) if "target_file" in case else file
            target_source = source if target == file else target.read_text(encoding="utf-8")
            offset = anchor(target_source, case["target_marker"], case.get("target_delta", 0))
            before = target_source[:offset]
            # LSP offsets count UTF-16 code units from the start of the line.
            line = before.count("\n")
            column = len(before.rsplit("\n", 1)[-1].encode("utf-16-le")) // 2
            locations = result["locations"]
            for location in locations:
                if location["uri"] == target.as_uri():
                    start = location["range"]["start"]
                    end = location["range"]["end"]
                    if (start["line"], start["character"]) <= (line, column) < (end["line"], end["character"]):
                        return
            raise ValueError(
                f"expected definition at {case['target_marker']!r} in {target.name}, got {locations!r}"
            )
        case "completion":
            labels = [item["label"] for item in result["items"]]
            if case["label"] not in labels:
                raise ValueError(f"expected completion {case['label']!r}, got {labels!r}")


def check_bundle(bundle: str, scratch: Path, engine: Path, binary: Path) -> list[str]:
    with (ROOT / bundle / "editor_cases.toml").open("rb") as file:
        suite = tomllib.load(file)
    if unknown := suite.keys() - {"file", "append", "exports", "case"}:
        raise ValueError(f"unknown fields {', '.join(sorted(unknown))}")
    exports, cases = suite["exports"], suite["case"]
    if not (
        isinstance(exports, list)
        and exports
        and all(isinstance(export, str) and export for export in exports)
    ):
        raise ValueError("exports must name at least one macro from this bundle")
    if not cases:
        raise ValueError("expected at least one [[case]]")

    workspace = scratch / Path(bundle).relative_to("expanders")
    upstream = ROOT / "upstream" / Path(bundle).relative_to("expanders")
    shutil.copytree(upstream, workspace, ignore=shutil.ignore_patterns("target"))
    lockfile = workspace / "Cargo.lock"
    locked = lockfile.read_bytes()
    config = workspace / ".rust-glancer"
    config.mkdir(exist_ok=True)
    (config / "config.toml").write_text(
        f"[proc-macros]\nregistries = {json.dumps([str(ROOT)], ensure_ascii=False)}\n",
        encoding="utf-8",
    )

    file = source_file(workspace, suite.get("file", "lib.rs"))
    source = file.read_text(encoding="utf-8")
    if "append" in suite:
        source += suite["append"]
    plan = {
        "file": str(file.relative_to(workspace)),
        "queries": [prepare_case(case, source) for case in cases],
    }
    if "append" in suite:
        plan["text"] = source
    output = query(workspace, plan, engine, binary)
    if lockfile.read_bytes() != locked:
        raise ValueError("Cargo changed the caller lockfile during indexing")
    check_selection(output, bundle, exports)

    results = output["results"]
    if len(cases) != len(results):
        raise ValueError(f"expected {len(cases)} results, got {len(results)}")
    failures = []
    for case, result in zip(cases, results, strict=True):
        try:
            check_case(case, result, workspace, file, source)
        except (ValueError, KeyError) as error:
            failures.append(f"{bundle}, {case['name']}: {error}")
    indexing_seconds = output["barriers"]["elapsedMs"] / 1000
    passed = len(cases) - len(failures)
    print(f"{bundle}: {passed}/{len(cases)} passed, ready in {indexing_seconds:.1f}s", flush=True)
    return failures


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path, help="path to the built rust-glancer server")
    parser.add_argument("--engine", required=True, type=Path, help="Rust Glancer source checkout")
    selection = parser.add_mutually_exclusive_group()
    selection.add_argument("--package", help="run the editor suites for one defining Cargo package")
    selection.add_argument("--bundles", nargs="+", help="run specific bundle paths from index.toml")
    args = parser.parse_args()
    engine = args.engine.resolve(strict=True)
    binary = args.binary.resolve(strict=True)
    with (ROOT / "index.toml").open("rb") as file:
        packages = tomllib.load(file)["packages"]
    if args.package is not None:
        if args.package not in packages:
            parser.error(f"no package named {args.package!r} in index.toml")
        paths = packages[args.package]
    else:
        paths = [path for directories in packages.values() for path in directories]
    suites = [path for path in paths if (ROOT / path / "editor_cases.toml").is_file()]
    bundles = args.bundles or suites
    if not bundles:
        if args.package is not None:
            parser.error(f"no editor case suites for {args.package!r}")
        parser.error("no editor case suites found")
    if missing := set(bundles) - set(suites):
        parser.error(f"no indexed editor suite for {', '.join(sorted(missing))}")

    failures = []
    with TemporaryDirectory() as scratch:
        for bundle in dict.fromkeys(bundles):
            try:
                failures.extend(check_bundle(bundle, Path(scratch).resolve(), engine, binary))
            except (OSError, ValueError, KeyError, subprocess.CalledProcessError) as error:
                failures.append(f"{bundle}: {error}")
    if failures:
        raise SystemExit("\n".join(failures))


if __name__ == "__main__":
    main()
