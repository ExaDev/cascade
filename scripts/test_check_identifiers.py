#!/usr/bin/env python3
"""Tests of check-identifiers.py. Each writes one line to a small repository and expects what the check says of it. The names it must find are put together here, since this file is checked too.

Run from anywhere: `python3 scripts/test_check_identifiers.py`
"""

import importlib.util
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

sys.dont_write_bytecode = True
SCRIPT = Path(__file__).with_name("check-identifiers.py")
SPEC = importlib.util.spec_from_file_location("check_identifiers", SCRIPT)
assert SPEC is not None and SPEC.loader is not None
check = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(check)


class Identifiers(unittest.TestCase):
    def setUp(self) -> None:
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.root = Path(directory.name).resolve()
        patch = mock.patch.object(check, "EXAMPLE_ADDRESSES", frozenset(["10.0.0.1"]))
        patch.start()
        self.addCleanup(patch.stop)
        subprocess.run(["git", "init", "-q", str(self.root)], check=True)
        self.track("example.txt", "10.0.0.1\n")

    def track(self, name: str, text: str) -> None:
        (self.root / name).write_text(text)
        subprocess.run(["git", "add", name], cwd=self.root, check=True)

    def found(self, text: str, fleet: str = "") -> list[str]:
        self.track("file.txt", f"first\n{text}\n")
        return check.violations(self.root, check.fleet_patterns(fleet))

    def test_home_directories(self) -> None:
        for root in ("/Users/", "/home/", "C:\\Users\\", "C:\\\\Users\\\\"):
            with self.subTest(root):
                self.assertEqual(self.found(f"point = {root}{'alice'}/Cloud"), ["file.txt:2: a home directory; use /home/user"])

    def test_made_up_and_tool_users(self) -> None:
        for path in ("/home/user/Cloud", "/Users/me", "/Users/ME/x", "/Users/$USER/x", "/home/linuxbrew/.linuxbrew", "~/Cloud"):
            with self.subTest(path):
                self.assertEqual(self.found(path), [])

    def test_private_addresses(self) -> None:
        for octets in ((10, 20, 30, 40), (100, 64, 1, 2), (169, 254, 3, 4), (172, 31, 0, 9), (192, 168, 7, 8)):
            address = ".".join(map(str, octets))
            with self.subTest(address):
                self.assertEqual(self.found(f"http://{address}:80/"), [f"file.txt:2: the private address {address}; use one of 192.0.2.0/24"])

    def test_public_addresses_and_versions(self) -> None:
        for text in ("192.0.2.7", "10.0.0.0/8", "172.32.0.1", "100.128.0.1", "10.0.0.1", "10.0.26100.1", "v10.2.3.4.5", "1.10.0.0.9"):
            with self.subTest(text):
                self.assertEqual(self.found(text), [])

    def test_an_example_address_that_nothing_has(self) -> None:
        self.track("example.txt", "")
        (self.root / "scripts").mkdir()
        self.track("scripts/check-identifiers.py", "10.0.0.1")
        self.assertEqual(self.found(""), ["EXAMPLE_ADDRESSES: no file has 10.0.0.1"])

    def test_private_host_names(self) -> None:
        for text in ("ssh box.tail1234" + ".ts.net", "nas" + ".home.arpa", "http://nas" + ".local:80", "root@nas" + ".lan"):
            with self.subTest(text):
                self.assertEqual(self.found(text), ["file.txt:2: a host name of a private network; use example-host"])
        self.assertEqual(self.found("self.local + ~/.local/bin"), [])

    def test_known_names_are_whole_words_in_any_case(self) -> None:
        fleet = "\nzz-host\n  qq7 \n"
        self.assertEqual(self.found("ssh ZZ-Host && ping qq7", fleet), ["file.txt:2: entry 1 of FLEET_IDENTIFIERS", "file.txt:2: entry 2 of FLEET_IDENTIFIERS"])
        self.assertEqual(self.found("zz-hostel aqq7", fleet), [])

    def test_the_path_of_a_file(self) -> None:
        (self.root / "qq7.bin").write_bytes(b"\0qq7")
        subprocess.run(["git", "add", "qq7.bin"], cwd=self.root, check=True)
        self.assertEqual(self.found("", "qq7"), ["qq7.bin (its path): entry 1 of FLEET_IDENTIFIERS"])

    def test_the_script_fails_without_showing_the_name(self) -> None:
        self.track("file.txt", "ssh zz-host\n")
        with mock.patch.dict(os.environ, FLEET_IDENTIFIERS="zz-host"):
            done = subprocess.run([sys.executable, str(SCRIPT), str(self.root)], stdout=subprocess.PIPE, text=True)
        self.assertEqual(done.returncode, 1)
        self.assertIn("file.txt:1: entry 1 of FLEET_IDENTIFIERS", done.stdout)
        self.assertNotIn("zz-host", done.stdout)


if __name__ == "__main__":
    unittest.main()
