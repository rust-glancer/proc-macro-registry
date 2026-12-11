"""Check the central registry's layout and run its declarative tests."""

import argparse
import re
import subprocess
import tomllib
from pathlib import Path, PurePosixPath

ROOT = Path(__file__).resolve().parents[1]
IDENTIFIERS = r"[0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*"
VERSION = (
    r"(?:0|[1-9][0-9]*)\.(?:0|[1-9][0-9]*)\.(?:0|[1-9][0-9]*)"
    rf"(?:-{IDENTIFIERS})?(?:\+{IDENTIFIERS})?"
)
BOUNDS = re.compile(rf">=({VERSION})(?:, <({VERSION}))?")


def version_order(version: str) -> tuple:
    # SemVer ignores build metadata. Releases sort after their prereleases.
    release, _, prerelease = version.split("+", 1)[0].partition("-")
    parts = tuple(int(part) for part in release.split("."))
    identifiers = tuple(
        (0, int(part)) if part.isdecimal() else (1, part)
        for part in prerelease.split(".")
        if prerelease
    )
    return parts, not prerelease, identifiers


def check_layout(root: Path) -> None:
    with (root / "index.toml").open("rb") as file:
        packages = tomllib.load(file)["packages"]

    for package, directories in packages.items():
        if not directories:
            raise ValueError(f"{package} has no bundles")

        expected = None
        for position, directory in enumerate(directories):
            path = PurePosixPath(directory)
            prefix = package[:2].lower()
            parent = PurePosixPath("expanders", prefix, package)
            if directory != str(parent / path.name):
                raise ValueError(f"{directory}: expected expanders/{prefix}/{package}/<version>")

            with (root / directory / "bundle.toml").open("rb") as file:
                requirements = tomllib.load(file).get("applies", {}).get("version", "")
            bounds = BOUNDS.fullmatch(requirements) if isinstance(requirements, str) else None
            if bounds is None:
                raise ValueError(f"{directory}: expected >=VERSION or >=VERSION, <VERSION")
            start, end = bounds.groups()
            if path.name != start:
                raise ValueError(f"{directory}: directory must be named {start}")

            if position and start != expected:
                raise ValueError(f"{directory}: previous range must end at <{start}")
            if end is not None and version_order(end) <= version_order(start):
                raise ValueError(f"{directory}: end of range must be later than {start}")
            expected = end

        if expected is not None:
            raise ValueError(f"{directories[-1]}: newest range must be open-ended")


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--rust-glancer", default="rust-glancer", help="Rust Glancer executable")
    parser.add_argument("--pack", type=Path, help="write a snapshot after checking the full registry")
    parser.add_argument("bundles", nargs="*", help="bundle paths from index.toml")
    args = parser.parse_args()
    if args.pack and args.bundles:
        parser.error("--pack requires a full registry check")

    try:
        check_layout(ROOT)
    except (OSError, KeyError, ValueError) as error:
        raise SystemExit(str(error)) from error

    subprocess.run([args.rust_glancer, "registry", "check", ROOT, *args.bundles], check=True)
    if args.pack:
        subprocess.run([args.rust_glancer, "registry", "pack", ROOT, args.pack], check=True)


if __name__ == "__main__":
    main()
