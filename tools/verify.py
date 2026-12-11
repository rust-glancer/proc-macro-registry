"""Compile callers against the real releases promised by selected registry bundles."""

import argparse
import json
import os
import shutil
import subprocess
import sys
from datetime import date
from pathlib import Path
from tempfile import TemporaryDirectory

from check import ROOT, check_layout

UPSTREAM = ROOT / "upstream"


def changed_bundles(base: str, bundles: set[str]) -> set[str]:
    # Disabling rename detection reports both sides of a move, including removed paths.
    result = subprocess.check_output(
        ["git", "diff", "--name-only", "-z", "--no-renames", f"{base}...HEAD"],
        cwd=ROOT,
    )
    selected = set()
    # A rule rewrite replays the existing expander tests. Native evidence changes
    # when an expected result, applicability, caller, or its locked dependencies change.
    smoke = {
        name for name in bundles if Path(name).parent.name in {"thiserror-impl", "ajika_macros"}
    }
    for relative in result.decode().split("\0"):
        if relative == "tools/verify.py":
            selected.update(smoke)
        elif relative.startswith("upstream/"):
            witness = relative.removeprefix("upstream/")
            selected.update(name for name in bundles if witness.startswith(name + "/"))
        elif relative.startswith("expanders/") and relative.endswith(
            ("/test_cases.toml", "/bundle.toml")
        ):
            name = relative.removeprefix("expanders/").rsplit("/", 1)[0]
            if name in bundles:
                selected.add(name)
    return selected


def verify(bundle: str, root: Path) -> None:
    command = ["cargo", "check", "--locked", "--tests", "--workspace"]
    print(f"Checking upstream callers for {bundle}", flush=True)
    # Each bundle owns its lockfile. Imports of unrelated crates need no rebuild or review.
    env = dict(os.environ, CARGO_TARGET_DIR=str(ROOT / "target" / "registry-upstream"))
    subprocess.run(command, cwd=root, env=env, check=True, timeout=300)

    # A failed build counts as evidence only if rustc rejects the marked expression with
    # the expected code. Dependency, toolchain and unrelated caller errors fail the job.
    marked = set()
    for source in root.rglob("*.rs"):
        if "target" in source.relative_to(root).parts:
            continue
        for number, line in enumerate(source.read_text().splitlines(), start=1):
            if "// expected-error " in line:
                marked.add(
                    (
                        source.resolve(),
                        number,
                        line.split("// expected-error ")[1].strip(),
                    )
                )
    if not marked:
        return
    metadata = json.loads(
        subprocess.check_output(
            ["cargo", "metadata", "--locked", "--no-deps", "--format-version=1"],
            cwd=root,
        )
    )
    packages = metadata["packages"]
    roots = {Path(package["manifest_path"]).resolve().parent for package in packages}
    accounted = set()
    for package in packages:
        package_root = Path(package["manifest_path"]).resolve().parent
        # A target may explicitly share a caller with other versions. Files under a
        # package belong to the closest workspace member, including its test modules.
        targets = {Path(target["src_path"]).resolve() for target in package["targets"]}
        expected = {
            mark
            for mark in marked
            if mark[0] in targets
            or next((parent for parent in mark[0].parents if parent in roots), None)
            == package_root
        }
        if not expected:
            continue
        accounted.update(expected)
        if "check-negative" not in package["features"]:
            raise RuntimeError(
                f"{package['name']} has marked errors but no check-negative feature"
            )
        result = subprocess.run(
            [
                "cargo",
                "check",
                "--locked",
                "--tests",
                "-p",
                package["name"],
                "--features",
                "check-negative",
                "--message-format=json",
            ],
            cwd=root,
            env=env,
            stdout=subprocess.PIPE,
            text=True,
            check=False,
            timeout=300,
        )
        actual = set()
        for line in result.stdout.splitlines():
            message = json.loads(line).get("message", {})
            if message.get("level") != "error":
                continue
            diagnostic = message.get("code") or {}
            for span in message["spans"]:
                if span["is_primary"]:
                    actual.add(
                        (
                            (root / span["file_name"]).resolve(),
                            span["line_start"],
                            diagnostic.get("code"),
                        )
                    )
        if result.returncode == 0 or actual != expected:
            raise RuntimeError(f"{package['name']}: expected {expected}, got {actual}")
    if missing := marked - accounted:
        raise RuntimeError(f"no upstream caller owns these expected errors: {missing}")


def check_new_releases(bundle: str) -> None:
    # Keep the historical lock and the working tree intact. The copy still uses the
    # repository toolchain and shares the dependency build cache with other checks.
    scratch = ROOT / "target" / "registry-checks"
    scratch.mkdir(parents=True, exist_ok=True)
    with TemporaryDirectory(dir=scratch) as temporary:
        root = Path(temporary) / "caller"
        shutil.copytree(
            UPSTREAM / bundle, root, ignore=shutil.ignore_patterns("target")
        )
        lock = root / "Cargo.lock"
        pinned = lock.read_bytes()
        print(f"Checking for newer upstream releases for {bundle}", flush=True)
        subprocess.run(["cargo", "update"], cwd=root, check=True, timeout=180)
        if pinned == lock.read_bytes():
            print(f"{bundle}: Cargo still selects the recorded releases")
            return
        verify(bundle, root)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    group = parser.add_mutually_exclusive_group(required=True)
    group.add_argument("--all", action="store_true")
    group.add_argument("--base", help="Git ref for a pull request merge base")
    group.add_argument("--bundles", nargs="+")
    group.add_argument(
        "--weekly",
        action="store_true",
        help="try newer releases for two rotating bundles",
    )
    parser.add_argument(
        "--latest",
        action="store_true",
        help="test fresh dependency resolutions in temporary copies",
    )
    parser.add_argument(
        "--plan", action="store_true", help="print at most four CI batches as JSON"
    )
    args = parser.parse_args()
    try:
        check_layout(ROOT)
    except (OSError, KeyError, ValueError) as error:
        raise SystemExit(str(error)) from error

    bundles = {
        str(path.parent.relative_to(UPSTREAM))
        for path in UPSTREAM.rglob("Cargo.lock")
        if "target" not in path.parts
    }
    if args.all:
        selected = bundles
    elif args.base:
        selected = changed_bundles(args.base, bundles)
    elif args.weekly:
        ordered = sorted(bundles)
        week = date.today().toordinal() // 7
        selected = {
            ordered[(week * 2 + i) % len(ordered)] for i in range(min(2, len(ordered)))
        }
    else:
        selected = set(args.bundles)
    if unknown := selected - bundles:
        parser.error(f"unknown witness bundles {sorted(unknown)}")
    if args.plan:
        names = sorted(selected)
        print(json.dumps([{"bundles": names[n::4]} for n in range(min(4, len(names)))]))
    else:
        failed = []
        for name in sorted(selected):
            try:
                if args.weekly or args.latest:
                    check_new_releases(name)
                else:
                    verify(name, UPSTREAM / name)
            except (RuntimeError, subprocess.SubprocessError) as error:
                print(f"{name}: {error}", file=sys.stderr)
                failed.append(name)
        if failed:
            raise SystemExit(f"Upstream checks failed for {', '.join(failed)}")


if __name__ == "__main__":
    main()
