#!/usr/bin/env python3
"""Tests of check-crate-sources.py. Each builds a small repository, breaks one rule in it and expects the violation by name.

Run from anywhere: `python3 scripts/test_check_crate_sources.py`
"""

import importlib.util
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

sys.dont_write_bytecode = True
SPEC = importlib.util.spec_from_file_location("check_crate_sources", Path(__file__).with_name("check-crate-sources.py"))
assert SPEC is not None and SPEC.loader is not None
check = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(check)

FORBID = "#![forbid(unsafe_code)]\n"
UNSAFE = "pub fn f() { unsafe { g() } }\n"


class Repository(unittest.TestCase):
    """A repository with the member `plain`, which forbids unsafe code, and the member `raw`, which is listed as needing it."""

    def setUp(self) -> None:
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.root = Path(directory.name).resolve()
        for name, value in {
            "UNSAFE_MEMBERS": {"raw": "test"},
            "CRATE_FILES": {"crates/plain/data.pest": "test"},
            "FOREIGN_SOURCES": {"app/**": "test"},
        }.items():
            patch = mock.patch.object(check, name, value)
            patch.start()
            self.addCleanup(patch.stop)
        self.write("Cargo.toml", '[workspace]\nresolver = "3"\nmembers = ["crates/*"]\n')
        for name in ("plain", "raw"):
            self.member(name)
        self.write("crates/plain/src/lib.rs", FORBID)
        self.write("crates/raw/src/lib.rs", UNSAFE)
        self.write("crates/plain/data.pest", "")
        self.write("app/src/main.ts", "")
        subprocess.run(["git", "init", "-q", str(self.root)], check=True)

    def member(self, name: str) -> None:
        self.write(f"crates/{name}/Cargo.toml", f'[package]\nname = "{name}"\nversion = "0.0.0"\nedition = "2024"\n')

    def write(self, path: str, text: str) -> None:
        file = self.root / path
        file.parent.mkdir(parents=True, exist_ok=True)
        file.write_text(text, encoding="utf-8")

    def expect(self, *violations: str) -> None:
        subprocess.run(["git", "-C", str(self.root), "add", "--all"], check=True)
        self.assertEqual(check.violations(self.root), list(violations))

    def test_a_correct_repository_passes(self) -> None:
        self.expect()

    def test_a_member_without_the_attribute_fails(self) -> None:
        self.member("new")
        self.write("crates/new/src/lib.rs", "pub fn f() {}\n")
        self.expect("crates/new/src/lib.rs: new lacks #![forbid(unsafe_code)]")

    def test_every_root_of_a_member_needs_the_attribute(self) -> None:
        roots = ["build.rs", "examples/e.rs", "src/bin/b.rs", "src/main.rs"]
        for root in roots:
            self.write(f"crates/plain/{root}", "fn main() {}\n")
        subprocess.run(["git", "-C", str(self.root), "add", "--all"], check=True)
        self.assertEqual(
            sorted(check.violations(self.root)),
            [f"crates/plain/{root}: plain lacks #![forbid(unsafe_code)]" for root in roots],
        )

    def test_an_attribute_that_is_only_text_does_not_count(self) -> None:
        for text in (f"// {FORBID}", f"/*\n{FORBID}*/\n", f'const A: &str = "\n{FORBID}";\n', f'const A: &str = r#"\n{FORBID}"#;\n', "#![deny(unsafe_code)]\n"):
            with self.subTest(text):
                self.write("crates/plain/src/lib.rs", text)
                self.expect("crates/plain/src/lib.rs: plain lacks #![forbid(unsafe_code)]")

    def test_a_member_listed_without_unsafe_code_fails(self) -> None:
        check.UNSAFE_MEMBERS["plain"] = "wrongly added"
        self.write("crates/plain/src/lib.rs", "// unsafe { }\npub fn f() {}\n")
        self.expect("crates/plain/src/lib.rs: plain lacks #![forbid(unsafe_code)] (it is in UNSAFE_MEMBERS, but has no unsafe code)")

    def test_a_listed_name_that_is_no_member_fails(self) -> None:
        check.UNSAFE_MEMBERS["gone"] = "wrongly added"
        self.expect("gone is in UNSAFE_MEMBERS but is no workspace member")

    def test_unsafe_code_in_an_unlisted_member_fails_wherever_it_is(self) -> None:
        for text in (UNSAFE, "unsafe impl Send for A {}\n", "#[unsafe(no_mangle)]\npub fn f() {}\n", "uniffi::setup_scaffolding!();\n"):
            with self.subTest(text):
                self.write("crates/plain/tests/t.rs", text)
                self.expect("crates/plain/tests/t.rs: unsafe code in plain, which is not in UNSAFE_MEMBERS")

    def test_another_language_in_a_member_fails(self) -> None:
        self.write("crates/plain/src/shim.c", "")
        self.write("crates/raw/notes.txt", "")
        self.expect(
            "crates/plain/src/shim.c: not Rust, and not in CRATE_FILES",
            "crates/raw/notes.txt: not Rust, and not in CRATE_FILES",
        )

    def test_another_language_outside_the_members_fails_unless_allowed_there(self) -> None:
        self.write("tools/Shim.SWIFT", "")
        self.write("app/deep/er/view.ts", "")
        self.write("docs/notes.txt", "")
        self.expect("tools/Shim.SWIFT: not Rust, and not in FOREIGN_SOURCES")

    def test_an_entry_that_matches_nothing_fails(self) -> None:
        (self.root / "crates/plain/data.pest").unlink()
        self.expect("crates/plain/data.pest: allowed here, but matches no file")


class Settings(unittest.TestCase):
    def test_only_these_members_may_hold_unsafe_code(self) -> None:
        self.assertEqual(
            set(check.UNSAFE_MEMBERS),
            {"cascade-presenter-fuse", "cascade-expr", "cascade-presenter-projfs", "cascade-presenter-fskit", "cascade-ffi"},
        )


if __name__ == "__main__":
    unittest.main()
