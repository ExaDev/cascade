#!/usr/bin/env python3
"""Fail if a tracked file names a person's machine: this repository is public.

Checked in every text file, and in the paths of all files:

- A home directory of anyone but the made-up users in `PLACEHOLDER_USERS`.
- An address of a private, shared or link-local network, except those in `EXAMPLE_ADDRESSES`. Documentation has its own ranges, such as 192.0.2.0/24.
- A host name under a suffix that only a private network resolves.
- An entry of `FLEET_IDENTIFIERS`, an environment variable with one name a line, as a whole word in any case. The names themselves must not be in the repository, so CI has them as a secret, and a report gives the number of the entry instead of the name. GitHub withholds secrets from the pull requests of forks, for which this part is skipped with a notice.

Run from anywhere: `python3 scripts/check-identifiers.py [repository]`. Exits 1 and lists every violation, and fails with an error if there is nothing to check. An example address that no file has any more is a violation too.
"""

import ipaddress
import os
import re
import subprocess
import sys
from collections.abc import Iterator
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
# This file, whose list of the example addresses is no use of them.
SELF = "scripts/check-identifiers.py"

PLACEHOLDER_USERS = frozenset(["example", "me", "u", "user"])
# Accounts that belong to a tool rather than a person.
TOOL_USERS = frozenset(["linuxbrew"])

# Examples that must lie in such a network: tests of how addresses are classified, simulated networks and what a user would type.
EXAMPLE_ADDRESSES = frozenset(
    "10.0.0.1 10.0.0.2 10.0.0.5 10.0.1.1 10.0.1.2 10.0.2.1 10.0.2.2 10.10.1.2 10.10.2.2 169.254.1.1 169.254.10.10 172.16.0.1 172.16.3.4 192.168.0.1 192.168.0.5 192.168.1.20 192.168.1.100".split()
)

NETWORKS = tuple(
    ipaddress.IPv4Network(network) for network in ("10.0.0.0/8", "100.64.0.0/10", "169.254.0.0/16", "172.16.0.0/12", "192.168.0.0/16")
)

HOME = re.compile(r"(?:/home/|[/\\]Users[/\\]+)([A-Za-z0-9][\w.-]*)")
ADDRESS = re.compile(r"(?<![\w.])\d{1,3}(?:\.\d{1,3}){3}(?![\w]|\.\d)")
# `.local` and `.lan` also end field accesses in code, so they count only in a URL or after a user name.
HOST = re.compile(r"(?:[A-Za-z0-9]\.(?:home\.arpa|ts\.net)|(?:://|@)[\w.-]+\.(?:local|lan))(?![\w-]|\.[A-Za-z])")


def private_addresses(text: str) -> Iterator[str]:
    for match in ADDRESS.finditer(text):
        try:
            address = ipaddress.IPv4Address(match.group())
        except ValueError:
            continue
        if any(address in network and address != network.network_address for network in NETWORKS):
            yield match.group()


def fleet_patterns(names: str) -> list[re.Pattern[str]]:
    entries = [line.strip() for line in names.splitlines() if line.strip()]
    return [re.compile(rf"(?<![A-Za-z0-9]){re.escape(entry)}(?![A-Za-z0-9])", re.IGNORECASE) for entry in entries]


def tracked_files(repository: Path) -> list[str]:
    listing = subprocess.run(["git", "ls-files", "-z"], cwd=repository, check=True, stdout=subprocess.PIPE, text=True).stdout
    return [path for path in listing.split("\0") if path]


def lines_of(path: Path) -> list[str]:
    # A symbolic link has its target as its content, and a submodule has none here.
    if path.is_symlink():
        return [os.readlink(path)]
    if path.is_dir():
        return []
    data = path.read_bytes()
    return [] if b"\0" in data else data.decode("utf-8", errors="replace").splitlines()


def violations(repository: Path, fleet: list[re.Pattern[str]]) -> list[str]:
    files = tracked_files(repository)
    if not files:
        sys.exit("error: no tracked files")
    found = []
    examples = set()
    for file in files:
        for number, text in enumerate([file, *lines_of(repository / file)]):
            where = f"{file}:{number}" if number else f"{file} (its path)"
            if any(user.lower() not in PLACEHOLDER_USERS | TOOL_USERS for user in HOME.findall(text)):
                found.append(f"{where}: a home directory; use /home/user")
            for address in private_addresses(text):
                if address in EXAMPLE_ADDRESSES:
                    if file != SELF:
                        examples.add(address)
                else:
                    found.append(f"{where}: the private address {address}; use one of 192.0.2.0/24")
            if HOST.search(text):
                found.append(f"{where}: a host name of a private network; use example-host")
            found.extend(f"{where}: entry {n} of FLEET_IDENTIFIERS" for n, name in enumerate(fleet, 1) if name.search(text))
    found.extend(f"EXAMPLE_ADDRESSES: no file has {address}" for address in sorted(EXAMPLE_ADDRESSES - examples))
    return found


def main() -> None:
    fleet = fleet_patterns(os.environ.get("FLEET_IDENTIFIERS", ""))
    found = violations(Path(sys.argv[1]).resolve() if len(sys.argv) > 1 else ROOT, fleet)
    for violation in found:
        print(violation)
    if not fleet:
        print("::notice::FLEET_IDENTIFIERS is empty, so no file was compared with the names of machines.")
    if found:
        sys.exit(1)
    print(f"No file names a person's machine, by its form or by {len(fleet)} known names.")


if __name__ == "__main__":
    main()
