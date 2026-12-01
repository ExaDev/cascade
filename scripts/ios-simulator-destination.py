#!/usr/bin/env python3
"""Boot an iOS Simulator the runner provides and print an `xcodebuild -destination` for it.

On a freshly started hosted runner CoreSimulator loads its runtimes on first use, which can take longer than xcodebuild waits for a destination: it then reports that no device matches and lists only placeholders. So wait for CoreSimulator to list a device, boot it, and hand xcodebuild that device's identifier. No device name or OS version is assumed.

The device chosen is an iPhone on the newest iOS runtime that is no newer than the selected Xcode's Simulator SDK.

Usage: `python3 scripts/ios-simulator-destination.py`. Prints the destination on stdout and progress on stderr. Exits non-zero if no suitable device is listed and booted within `DEADLINE_SECONDS`.
"""
import json
import re
import subprocess
import sys
import time

# Upper bound on loading CoreSimulator and booting one device, well inside the calling job's timeout.
DEADLINE_SECONDS = 600
# Pause between listings while CoreSimulator has no suitable device to report.
POLL_SECONDS = 10

RUNTIME = re.compile(r"\.SimRuntime\.iOS-(\d+(?:-\d+)*)$")


def parse_version(text: str) -> tuple[int, int]:
    """Return `(major, minor)` of a dotted or dashed version string."""
    parts = [int(part) for part in re.split(r"[.-]", text.strip())]
    return parts[0], parts[1] if len(parts) > 1 else 0


def choose_device(listing: object, sdk: tuple[int, int]) -> tuple[str, str] | None:
    """Pick `(udid, description)` from `simctl list devices --json` output, or `None` if no iPhone on a usable iOS runtime is listed."""
    if not isinstance(listing, dict) or not isinstance(listing.get("devices"), dict):
        raise ValueError("unexpected simctl output: no `devices` object")
    candidates: list[tuple[tuple[int, int], str, str]] = []
    for runtime, devices in listing["devices"].items():
        match = RUNTIME.search(str(runtime))
        if match is None or not isinstance(devices, list):
            continue
        version = parse_version(match.group(1))
        if version > sdk:
            continue
        for device in devices:
            if not isinstance(device, dict) or device.get("isAvailable") is not True:
                continue
            if ".SimDeviceType.iPhone-" not in str(device.get("deviceTypeIdentifier")):
                continue
            candidates.append((version, str(device["name"]), str(device["udid"])))
    if not candidates:
        return None
    # Newest runtime first, then the first name in order, so the choice is stable on a given image.
    version, name, udid = min(candidates, key=lambda c: (-c[0][0], -c[0][1], c[1], c[2]))
    return udid, f"{name}, iOS {version[0]}.{version[1]}"


def xcrun(arguments: list[str], deadline: float) -> str:
    """Run `xcrun`, returning its stdout. Raises if it fails or outlives `deadline` (a `time.monotonic` value)."""
    return subprocess.run(
        ["xcrun", *arguments],
        check=True,
        stdout=subprocess.PIPE,
        text=True,
        timeout=max(deadline - time.monotonic(), 1),
    ).stdout


def main() -> int:
    deadline = time.monotonic() + DEADLINE_SECONDS
    sdk = parse_version(xcrun(["--sdk", "iphonesimulator", "--show-sdk-version"], deadline))
    while True:
        listing: object = json.loads(xcrun(["simctl", "list", "devices", "available", "--json"], deadline))
        chosen = choose_device(listing, sdk)
        if chosen is not None:
            break
        if time.monotonic() + POLL_SECONDS >= deadline:
            print(f"error: no available iPhone Simulator for SDK {sdk[0]}.{sdk[1]} within {DEADLINE_SECONDS}s", file=sys.stderr)
            print(json.dumps(listing, indent=2), file=sys.stderr)
            return 1
        print("CoreSimulator lists no suitable device yet; waiting", file=sys.stderr)
        time.sleep(POLL_SECONDS)
    udid, description = chosen
    print(f"booting {description} ({udid})", file=sys.stderr)
    sys.stderr.write(xcrun(["simctl", "bootstatus", udid, "-b"], deadline))
    print(f"platform=iOS Simulator,id={udid},arch=arm64")
    return 0


if __name__ == "__main__":
    sys.exit(main())
