"""Check the registry’s expanders through standard LSP requests on real upstream callers."""

import argparse
import json
import shutil
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

ROOT = Path(__file__).resolve().parents[1]


def query(
    workspace: Path, requests: list[dict], engine: Path, binary: str, overlay: str = ""
) -> list[dict]:
    plan = {"file": "lib.rs", "queries": requests}
    if overlay:
        plan["text"] = (workspace / "lib.rs").read_text() + overlay
    result = subprocess.check_output(
        [
            sys.executable,
            str(engine / "tools" / "agent-debug.py"),
            "--no-build",
            # Give each temporary caller its own analysis cache, including on developer machines.
            "--env",
            f"CARGO_TARGET_DIR={workspace / 'target'}",
            "--timeout",
            "150s",
            "lsp-query",
            "--binary",
            binary,
            "--workspace-root",
            str(workspace),
            "--query-json",
            json.dumps(plan),
            "--json",
        ],
        cwd=engine,
        text=True,
    )
    return json.loads(result)["results"]


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", help="path to the built rust-glancer server")
    parser.add_argument(
        "--engine",
        required=True,
        type=Path,
        help="Rust Glancer source checkout with the LSP runner",
    )
    args = parser.parse_args()
    engine = args.engine.resolve(strict=True)
    binary = str(Path(args.binary).resolve(strict=True))
    with TemporaryDirectory() as scratch:
        callers = Path(scratch)
        # These checks exercise the rules in this checkout, including unpublished edits.
        for bundle in (
            "aj/ajika_macros/0.2.1",
            "de/derive_more-impl/2.1.1",
            "tr/tracing-attributes/0.1.31",
            "sq/sqlx-macros/0.8.6",
        ):
            workspace = callers / Path(bundle).parent.name
            shutil.copytree(
                ROOT / "upstream" / bundle,
                workspace,
                ignore=shutil.ignore_patterns("target"),
            )
            config = workspace / ".rust-glancer"
            config.mkdir(exist_ok=True)
            (config / "config.toml").write_text(
                f"[proc-macros]\nregistries = {json.dumps([str(ROOT)], ensure_ascii=False)}\n"
            )
        check(callers, engine, binary)


def check(callers: Path, engine: Path, binary: str) -> None:
    hovers = {
        "derive_more-impl": [("Packet::new", 9, "fn new(value: u16)")],
        "tracing-attributes": [
            ("skip(request)", 6, "request: &Request"),
            ("skip_all", 2, "Skips automatic recording"),
            ("%document", 2, "document: &Document"),
            ("%document.uri.as_str", 15, "fn as_str"),
            ("empty.label", 7, None),
            ("%label.value", 3, None),
            ("= supplied", 4, "supplied: u8"),
        ],
        "ajika_macros": [
            ("ajika::input", 9, "Declare keyed input fields"),
            ("durability = High", 3, "Classifies how often"),
            ("durability = High", 14, "Durability::High"),
            ("input(durability = Medium", 21, "Durability::Medium"),
            ("Policies::choose", 12, "fn choose"),
            ("initialize = Settings::load_names", 3, "no value is available for the key"),
            ("Settings::load_names", 12, "fn load_names"),
        ],
    }
    for bundle, cases in hovers.items():
        requests = [
            {"kind": "hover", "marker": marker, "delta": delta}
            for marker, delta, _ in cases
        ]
        results = query(callers / bundle, requests, engine, binary)
        if len(results) != len(cases):
            raise SystemExit(f"{bundle}: expected {len(cases)} hover results, got {len(results)}")
        for (marker, _, expected), result in zip(cases, results):
            actual = result.get("text") or ""
            matches = not actual if expected is None else expected in actual
            if not matches:
                raise SystemExit(f"{bundle} at {marker!r}: expected {expected!r}, got {actual!r}")
    # Simulate the editor buffer immediately after the user types a dot. Use the
    # public SQLx macro so the request also exercises its declarative forwarding layer.
    [result] = query(
        callers / "sqlx-macros",
        [{
            "kind": "completion",
            "marker": "probe.",
            "delta": 6,
            "context": {"triggerKind": 2, "triggerCharacter": "."},
        }],
        engine,
        binary,
        '\nfn editing(probe: Row) { let _ = sqlx::query_as!(Row, "select ?", probe.); }\n',
    )
    if "value" not in {item["label"] for item in result["items"]}:
        raise SystemExit(f"SQLx bind lost the receiver's field: {result['items']}")
    print("Registry LSP smoke tests passed")


if __name__ == "__main__":
    main()
