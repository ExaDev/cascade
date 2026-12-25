#!/usr/bin/env python3
"""Fail if a workspace member could hold unsafe Rust, or the tree holds source in another language that is not listed here.

Unsafe Rust. The root of every library, binary, build script and example of every workspace member carries `#![forbid(unsafe_code)]`, which no `allow` further down can lift. A member in `UNSAFE_MEMBERS` may leave it out, and only while its own code really is unsafe, so a listed member without unsafe code fails like any other. No member outside that list has unsafe code anywhere, its tests included.

Pure Rust. A workspace member holds Rust, Cargo manifests and Markdown, and otherwise only the files `CRATE_FILES` names. Outside the members, a file in another programming language is allowed only where `FOREIGN_SOURCES` says, which covers the user interfaces and apps and the tooling around the build. An entry that no longer matches a file fails, so neither list outlives what it is for.

Run from anywhere: `python3 scripts/check-crate-sources.py [repository]`. Exits 1 and lists every violation, and fails with an error if the repository cannot be read.
"""

import json
import re
import subprocess
import sys
from pathlib import Path, PurePosixPath

ROOT = Path(__file__).resolve().parent.parent

# The members that may hold unsafe code, and what needs it.
UNSAFE_MEMBERS = {
    "cascade-presenter-fuse": "system calls of the FUSE mount",
    "cascade-expr": "statfs, for the free space of a volume",
    "cascade-presenter-projfs": "the Windows Projected File System API",
    "cascade-presenter-fskit": "subclasses of Objective-C classes through objc2",
    "cascade-ffi": "the C ABI that UniFFI generates",
}

# The files of the workspace members that are neither Rust, a Cargo manifest nor Markdown.
CRATE_FILES = {
    "crates/cascade/Dockerfile": "container image",
    "crates/cascade/docker-entrypoint.sh": "container entry point",
    "crates/cascade/tests/fixtures/cascade_configs/.cascade*": "configuration files that tests read",
    "crates/cascade-backend-fsaccess/tests/js/fsaccess_stub.js": "stands in for the browser API under test",
    "crates/cascade-p2p-webrtc/tests/js/webrtc_stub.js": "stands in for the browser API under test",
    "crates/cascade-ffi/bindings/kotlin/uniffi/cascade_ffi/cascade_ffi.kt": "generated bindings for the Android app",
    "crates/cascade-ffi/bindings/swift/cascade_ffi*": "generated bindings for the Apple apps",
    "crates/expr/src/grammar.pest": "grammar compiled into the parser",
    "crates/presenter-fuse/clippy.toml": "lint settings",
    "crates/relay-server/Dockerfile": "container image",
    "crates/relay-server/*.example": "example settings",
    "crates/relay-server/*.service": "systemd units",
    "crates/relay-server/*.socket": "systemd units",
    "crates/relay-server/*.sh": "starts and updates the deployed relay",
}

# Where source in another language is allowed outside the workspace members.
FOREIGN_SOURCES = {
    "apps/web/**": "the web app",
    "android/**": "the Android app",
    "swift/**": "the Apple apps and extensions",
    "Formula/*.rb": "Homebrew formulae",
    "scripts/*.py": "repository checks and maintenance",
    "scripts/*.sh": "builds the WebAssembly package",
    ".github/scripts/*": "CI helpers",
    "test/e2e/p2p/*.sh": "drives the container tests",
    "test/relay-update/*.py": "drives the test of the deployed relay's update",
}

FOREIGN_SUFFIXES = frozenset(
    ".bat .c .cc .cjs .cpp .cs .css .cts .cxx .dart .gradle .go .h .hh .hpp .html .java .js .jsx .kt .kts .lua .m .mjs .mm .mts .php .pl .proto .ps1 .py .rb .scss .sh .swift .ts .tsx .udl .vue .zig".split()
)

FORBID = re.compile(r"^#!\[forbid\((?:[\w:]+,\s*)*unsafe_code(?:,\s*[\w:]+)*,?\)\]", re.MULTILINE)
UNSAFE_CODE = re.compile(r"\bunsafe\s*(?:\{|\(|fn\b|impl\b|trait\b|extern\b)|\buniffi::(?:setup|include)_scaffolding!")
# Comments, strings and character literals, in which code is only text. Raw strings come first, since a quote does not end one.
NOT_CODE = re.compile(
    r"""//[^\n]*|/\*.*?\*/|\bb?r(?P<hashes>\#*)".*?"(?P=hashes)|"(?:\\.|[^"\\])*"|'(?:\\.|[^'\\])'""", re.DOTALL
)
ROOT_KINDS = frozenset(["lib", "rlib", "cdylib", "staticlib", "dylib", "proc-macro", "bin", "custom-build", "example"])


def run(command: list[str], repository: Path) -> str:
    return subprocess.run(command, cwd=repository, check=True, stdout=subprocess.PIPE, text=True).stdout


def code_of(path: Path) -> str:
    return NOT_CODE.sub(" ", path.read_text(encoding="utf-8"))


def matches(path: str, patterns: dict[str, str]) -> list[str]:
    """The `patterns` that match `path`. `*` stands for any part of one name, and a final `**` for everything below a directory."""
    return [pattern for pattern in patterns if re.fullmatch(re.escape(pattern).replace(r"\*\*", ".+").replace(r"\*", "[^/]*"), path)]


def check_unsafe(members: dict[str, Path], roots: dict[str, list[Path]], sources: dict[str, list[Path]], repository: Path) -> list[str]:
    """Every violation of the unsafe rule. `sources` has every Rust file of each member."""
    found = [f"{name} is in UNSAFE_MEMBERS but is no workspace member" for name in UNSAFE_MEMBERS if name not in members]
    for name in sorted(members):
        with_unsafe = [path for path in sources[name] if UNSAFE_CODE.search(code_of(path))]
        if name not in UNSAFE_MEMBERS:
            found += [f"{path.relative_to(repository)}: unsafe code in {name}, which is not in UNSAFE_MEMBERS" for path in with_unsafe]
        elif with_unsafe:
            continue
        lacking = [root for root in roots[name] if not FORBID.search(code_of(root))]
        why = " (it is in UNSAFE_MEMBERS, but has no unsafe code)" if name in UNSAFE_MEMBERS else ""
        found += [f"{root.relative_to(repository)}: {name} lacks #![forbid(unsafe_code)]{why}" for root in lacking]
    return found


def check_languages(files: list[str], directories: list[str]) -> list[str]:
    """Every violation of the pure-Rust rule among `files`, given the workspace members' `directories`."""
    found = []
    used = set()
    for path in files:
        pure = PurePosixPath(path)
        in_member = any(pure.is_relative_to(directory) for directory in directories)
        if in_member and (pure.suffix in (".rs", ".md") or pure.name == "Cargo.toml"):
            continue
        if not in_member and pure.suffix.lower() not in FOREIGN_SUFFIXES:
            continue
        allowed = matches(path, CRATE_FILES if in_member else FOREIGN_SOURCES)
        used.update(allowed)
        if not allowed:
            found.append(f"{path}: not Rust, and not in {'CRATE_FILES' if in_member else 'FOREIGN_SOURCES'}")
    unused = [pattern for pattern in [*CRATE_FILES, *FOREIGN_SOURCES] if pattern not in used]
    return found + [f"{pattern}: allowed here, but matches no file" for pattern in unused]


def violations(repository: Path) -> list[str]:
    metadata = json.loads(run(["cargo", "metadata", "--no-deps", "--format-version", "1"], repository))
    files = run(["git", "ls-files", "-z"], repository).split("\0")[:-1]
    members = {package["name"]: Path(package["manifest_path"]).parent for package in metadata["packages"]}
    if not members or not files:
        raise SystemExit(f"{repository} has no workspace members or no tracked files")
    roots = {
        package["name"]: [Path(target["src_path"]) for target in package["targets"] if ROOT_KINDS.intersection(target["kind"])]
        for package in metadata["packages"]
    }
    rust = [repository / path for path in files if path.endswith(".rs")]
    sources = {name: [path for path in rust if path.is_relative_to(directory)] for name, directory in members.items()}
    directories = [directory.relative_to(repository).as_posix() for directory in members.values()]
    return check_unsafe(members, roots, sources, repository) + check_languages(files, directories)


def main() -> int:
    repository = Path(sys.argv[1]).resolve() if len(sys.argv) > 1 else ROOT
    found = violations(repository)
    for violation in found:
        print(violation)
    if found:
        return 1
    print("OK: every member forbids unsafe code or is listed as needing it, and every file in another language is where one is allowed.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
