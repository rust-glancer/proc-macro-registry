"""Check the published models through standard LSP requests on real upstream callers."""

import argparse
import json
import shutil
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

ROOT = Path(__file__).resolve().parent


def query(
    workspace: Path, request: dict, engine: Path, binary: str, overlay: str = ""
) -> dict:
    plan = {"file": "lib.rs", "queries": [request]}
    if overlay:
        plan["text"] = (workspace / "lib.rs").read_text() + overlay
    result = subprocess.check_output(
        [
            sys.executable,
            str(engine / "tools" / "agent-debug.py"),
            "--no-build",
            "--isolated-cache",
            f"registry-smoke-{workspace.name}",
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
    return json.loads(result)["results"][0]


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
        for bundle in ("ajika_macros", "derive_more-impl", "tracing-attributes", "sqlx-macros"):
            workspace = callers / bundle
            shutil.copytree(
                ROOT / "upstream" / bundle,
                workspace,
                ignore=shutil.ignore_patterns("target"),
            )
            config = workspace / ".rust-glancer"
            config.mkdir(exist_ok=True)
            (config / "proc-macros.toml").write_text(
                f"central = {json.dumps(str(ROOT), ensure_ascii=False)}\n"
            )
        check(callers, engine, binary)


def check(callers: Path, engine: Path, binary: str) -> None:
    for bundle, marker, delta, expected in [
        ("derive_more-impl", "Packet::new", 9, "fn new(value: u16)"),
        ("tracing-attributes", "skip(request)", 6, "request: &Request"),
        ("tracing-attributes", "skip_all", 2, "Skips automatic recording"),
        ("tracing-attributes", "%document", 2, "document: &Document"),
        ("tracing-attributes", "%document.uri.as_str", 15, "fn as_str"),
        ("ajika_macros", "ajika::input", 9, "Declare keyed input fields"),
        ("ajika_macros", "durability = High", 3, "Classifies how often"),
        ("ajika_macros", "durability = High", 14, "Durability::High"),
    ]:
        result = query(
            callers / bundle,
            {"kind": "hover", "marker": marker, "delta": delta},
            engine,
            binary,
        )
        if expected not in (result.get("text") or ""):
            raise SystemExit(
                f"{bundle}: expected {expected!r}, got {result.get('text')!r}"
            )
    # Simulate the editor buffer immediately after the user types a dot. Use the
    # public SQLx macro so the request also exercises its declarative forwarding layer.
    result = query(
        callers / "sqlx-macros",
        {
            "kind": "completion",
            "marker": "probe.",
            "delta": 6,
            "context": {"triggerKind": 2, "triggerCharacter": "."},
        },
        engine,
        binary,
        '\nfn editing(probe: Row) { let _ = sqlx::query_as!(Row, "select ?", probe.); }\n',
    )
    if "value" not in {item["label"] for item in result["items"]}:
        raise SystemExit(f"SQLx bind lost the receiver's field: {result['items']}")
    print("Registry LSP smoke tests passed")


if __name__ == "__main__":
    main()
