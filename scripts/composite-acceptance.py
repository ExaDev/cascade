#!/usr/bin/env python3
"""Fleet acceptance for the composite backend: placement, read-back and the kill-the-writer matrix on real hosts.

Every host runs a daemon mounting the same composite folder (a P2P child per machine plus any store children) over one `config_root` policy tree declaring each host as a `[[target]]` with its `device`. The script talks to each daemon's HTTP API (the `file.read`, `file.write` and `folder.holdings` capabilities) and to each host over ssh for disk use and the fault commands. It never starts, stops or provisions anything not named in the hosts file.

Hosts file (JSON; it holds bearer tokens, so keep it out of the repository). Each host's bearer needs `data:read`, `data:write` and `status:read` over the folder; a token carries one capability, so the others are on-node grants to the bearer device (`cascade grant add`):

    {
      "folder": "all",                 # the composite folder id the daemons serve
      "min_copies": 2,                 # the scope's min_copies for the files written
      "must_hold": "vault",            # optional: a slow target that must hold every file
      "placement_interval_secs": 30,   # the composite's placement_interval_secs
      "writer": "example-host",
      "durable_without_writer": false, # true when the scope's durability names a store child, so an acknowledged file survives the writer's death
      "hosts": {
        "example-host": {
          "url": "http://example-host:7420", "bearer": "<base64 token json>", "device": "<device id>",
          "target": "node-a",          # this machine's [[target]] name in the config_root tree
          "role": "store",             # store or cache; a cache is read from but never counted
          "ssh": "example-host", "data_dir": "~/.local/share/cascade",
          "kill": "...", "start": "...", "cut": "...", "heal": "..."   # shell run over ssh for the matrix
        }
      }
    }

`[web].max_body_bytes` on the writer must exceed `--size-mib`, or every PUT is refused with 413.

Subcommands, each exiting 1 on any failed check:

    write   --files N --size-mib S   PUT N files of deterministic content through the writer; acknowledged files go to the manifest
    verify                           every file: every block held by at least min_copies stores (and all of them by must_hold), every host's /replication listing no file under min_copies verified copies, read back with a matching SHA-256 from every host, disk per store near its share
    matrix  SCENARIO                 one fault scenario, then verify; SCENARIO is one of daemon-kill, writer-kill, cut-heal, holder-kill-during-read, partition-slow

The manifest (`--manifest`, default `composite-acceptance-manifest.json`) records each acknowledged path and its SHA-256: an acknowledged write is one whose PUT returned 2xx, and it must never be lost.
"""
import argparse
import hashlib
import http.client
import json
import subprocess
import sys
import threading
import time
import urllib.parse
import uuid
from pathlib import Path

CHUNK = 1 << 20


def chunks(index, size_mib):
    """The deterministic content of file `index`, one MiB at a time."""
    for block in range(size_mib):
        yield hashlib.shake_256(f"{index}:{block}".encode()).digest(CHUNK)


def expected_sha(index, size_mib):
    digest = hashlib.sha256()
    for chunk in chunks(index, size_mib):
        digest.update(chunk)
    return digest.hexdigest()


def path_of(index):
    return f"acceptance/file-{index:04d}.bin"


class Host:
    def __init__(self, name, spec, folder):
        self.name, self.spec, self.folder = name, spec, folder
        parsed = urllib.parse.urlsplit(spec["url"])
        self.netloc, self.https = parsed.netloc, parsed.scheme == "https"

    def connection(self):
        cls = http.client.HTTPSConnection if self.https else http.client.HTTPConnection
        return cls(self.netloc, timeout=600)

    def headers(self):
        return {"Authorization": f"Bearer {self.spec['bearer']}", "X-Cascade-Bearer-Device": self.spec["device"]}

    def put(self, path, body_chunks, length, progress=None):
        conn = self.connection()
        headers = {**self.headers(), "Content-Length": str(length), "Content-Type": "application/octet-stream"}

        def counted():
            for chunk in body_chunks:
                yield chunk
                if progress is not None:
                    progress(len(chunk))

        conn.request("PUT", f"/v1/capabilities/file.write/1/content?input=" + urllib.parse.quote(json.dumps({"folder": self.folder, "path": path})), body=counted(), headers=headers)
        response = conn.getresponse()
        response.read()
        return response.status

    def sha256(self, path, on_chunk=None):
        """The SHA-256 of the file as this host serves it, or None when it is not served."""
        conn = self.connection()
        conn.request("GET", f"/v1/capabilities/file.read/1/content?input=" + urllib.parse.quote(json.dumps({"folder": self.folder, "path": path})), headers=self.headers())
        response = conn.getresponse()
        if response.status != 200:
            response.read()
            return None
        digest = hashlib.sha256()
        while chunk := response.read(CHUNK):
            digest.update(chunk)
            if on_chunk is not None:
                on_chunk(len(chunk))
        return digest.hexdigest()

    def call(self, name, payload):
        """Run capability `name` and return `(status, value)`: the HTTP status and, for a successful outcome, its value (otherwise None)."""
        conn = self.connection()
        body = json.dumps({"input": payload, "idempotency_key": uuid.uuid4().hex})
        headers = {**self.headers(), "Content-Type": "application/json"}
        conn.request("POST", f"/v1/capabilities/{name}/1/call", body=body, headers=headers)
        response = conn.getresponse()
        raw = response.read()
        if response.status != 200:
            return response.status, None
        outcome = json.loads(raw)["outcome"]
        return (200, outcome["Success"]) if "Success" in outcome else (500, None)

    def mkdir(self, path):
        """Create directory `path` in the folder (idempotent), returning the HTTP status."""
        return self.call("file.mkdir", {"folder": self.folder, "path": path})[0]

    def holdings(self, path):
        status, value = self.call("folder.holdings", {"folder": self.folder, "path": path})
        return value if status == 200 else None

    def replication(self):
        """The verified replication counts of this node's last placement pass, or None before its first."""
        status, value = self.call("folder.replication", {"folder": self.folder})
        return value if status == 200 else None

    def ssh(self, key):
        command = self.spec[key]
        return subprocess.run(["ssh", self.spec["ssh"], command], capture_output=True, text=True, check=False)

    def disk_bytes(self):
        run = subprocess.run(["ssh", self.spec["ssh"], f"du -sk {self.spec['data_dir']}"], capture_output=True, text=True, check=False)
        return int(run.stdout.split()[0]) * 1024 if run.returncode == 0 and run.stdout else None


class Run:
    def __init__(self, args):
        self.config = json.loads(Path(args.hosts).read_text())
        self.manifest_path = Path(args.manifest)
        self.manifest = json.loads(self.manifest_path.read_text()) if self.manifest_path.exists() else {"size_mib": None, "files": {}}
        folder = self.config["folder"]
        self.hosts = {name: Host(name, spec, folder) for name, spec in self.config["hosts"].items()}
        self.writer = self.hosts[self.config["writer"]]
        self.failures = []

    def stores(self, exclude=()):
        return [h for h in self.hosts.values() if h.spec.get("role", "store") == "store" and h.name not in exclude]

    def check(self, ok, message):
        print(("ok    " if ok else "FAIL  ") + message, flush=True)
        if not ok:
            self.failures.append(message)

    def save(self):
        self.manifest_path.write_text(json.dumps(self.manifest, indent=1, sort_keys=True))

    def write_file(self, index, size_mib, progress=None):
        path = path_of(index)
        status = self.writer.put(path, chunks(index, size_mib), size_mib * CHUNK, progress)
        if 200 <= status < 300:
            self.manifest["files"][path] = expected_sha(index, size_mib)
            self.save()
        return status

    def write(self, files, size_mib, start=0):
        self.manifest["size_mib"] = size_mib
        # A PUT into a missing directory is refused, so create the one every file goes in.
        directory = path_of(start).rsplit("/", 1)[0]
        status = self.writer.mkdir(directory)
        self.check(200 <= status < 300, f"create {directory}/ through {self.writer.name}: {status}")
        for index in range(start, start + files):
            status = self.write_file(index, size_mib)
            self.check(200 <= status < 300, f"PUT {path_of(index)} through {self.writer.name}: {status}")

    def wait_for_copies(self, readers, passes):
        """Poll until every block of every manifest file has min_copies store copies by the word of `readers` and every reader's replication status lists no file under min_copies, for up to `passes` placement intervals.

        The status is the reader's last placement pass, so it can trail the holdings by up to one pass: waiting on the holdings alone would read a status taken before the last copy landed.
        """
        deadline = time.monotonic() + passes * self.config["placement_interval_secs"]
        while True:
            short = [p for p in self.manifest["files"] if self.copies(readers, p) < self.config["min_copies"]]
            statuses = [host.replication() for host in readers]
            settled = all(status is not None and not status["under_replicated"] for status in statuses)
            if (not short and settled) or time.monotonic() > deadline:
                return short
            time.sleep(self.config["placement_interval_secs"])

    def copies(self, readers, path):
        """The fewest store copies any block of `path` has, by the reader that has verified the most: a file no store has room for is spread over them, so no store need hold all of it."""
        stores = len(self.complete_stores(readers, path))
        return max([stores] + [(host.holdings(path) or {}).get("fewest_copies", 0) for host in readers])

    def complete_stores(self, readers, path):
        """The store targets holding every block of `path`, as the union of what each reader reports.

        A node reports its own blocks, its store children and the copies other machines have verified to it over the holdings exchange, so any one host can show every verified copy; the union also covers a host that has not yet asked.
        """
        caches = {h.spec.get("target") for h in self.hosts.values() if h.spec.get("role") == "cache"}
        names = set()
        for host in readers:
            holdings = host.holdings(path) or {"holders": []}
            names |= {h["holder"] for h in holdings["holders"] if h["state"] == "complete" and not h.get("cache")}
        return names - caches

    def verify(self, readers=None, passes=4):
        readers = readers or list(self.hosts.values())
        stores = [h for h in readers if h.spec.get("role", "store") == "store"]
        short = self.wait_for_copies(readers, passes)
        self.check(not short, f"every block of every file has >= {self.config['min_copies']} store copies across the hosts ({len(short)} short: {short[:5]})")
        for host in readers:
            status = host.replication()
            self.check(status is not None, f"{host.name} serves its replication status")
            if status is None:
                continue
            under = status["under_replicated"]
            print(f"      {host.name}: pass {status['pass']}, {status['met_min_copies']}/{status['files']} files at min_copies, {len(under)} under, {status['promoted_files']} promoted, stalled {[(s['target'], s['cause']) for s in status['stalled_targets']]}")
            self.check(not under, f"{host.name} verifies min_copies for every file ({len(under)} under: {[(u['path'], u['verified'], [(p['holder'], p['held_blocks'], p['total_blocks'], p.get('error')) for p in u['pending']]) for u in under[:5]]})")
        must_hold = self.config.get("must_hold")
        for path, sha in sorted(self.manifest["files"].items()):
            if must_hold:
                self.check(must_hold in self.complete_stores(readers, path), f"{path} complete on must_hold target {must_hold}")
            for host in readers:
                self.check(host.sha256(path) == sha, f"{path} reads back with its SHA-256 from {host.name}")
        total = len(self.manifest["files"]) * (self.manifest["size_mib"] or 0) * CHUNK
        share = total * self.config["min_copies"] / max(len(stores), 1)
        for host in stores:
            used = host.disk_bytes()
            ok = used is not None and 0.75 * share <= used <= 1.25 * total
            self.check(ok, f"{host.name} disk {used} bytes against its share {int(share)} (at most every file, {total})")

    def mid_write(self, index, size_mib, fault):
        """Write file `index`, running `fault` once half its bytes are sent."""
        sent, fired = [0], threading.Event()

        def progress(n):
            sent[0] += n
            if sent[0] >= size_mib * CHUNK // 2 and not fired.is_set():
                fired.set()
                fault()

        try:
            status = self.write_file(index, size_mib, progress)
        except OSError as error:
            status = f"connection lost ({error})"
        print(f"      mid-fault PUT {path_of(index)}: {status}")

    def no_partial_visible(self, index):
        """An unacknowledged file is either absent or whole on every host: never complete with wrong bytes."""
        path, sha = path_of(index), expected_sha(index, self.manifest["size_mib"])
        for host in self.hosts.values():
            got = host.sha256(path)
            self.check(got in (None, sha), f"unacknowledged {path} on {host.name} is absent or whole")

    def matrix(self, scenario, passes):
        size = self.manifest["size_mib"]
        self.check(size is not None and self.manifest["files"], "the manifest holds acknowledged files (run write first)")
        if self.failures:
            return
        next_index = max(int(p.split("-")[1].split(".")[0]) for p in self.manifest["files"]) + 1
        others = [h for h in self.stores(exclude=(self.writer.name,))]
        if scenario == "daemon-kill":
            self.mid_write(next_index, size, lambda: self.writer.ssh("kill"))
            self.check(self.writer.ssh("start").returncode == 0, f"restart {self.writer.name}")
            self.no_partial_visible(next_index)
            self.verify(passes=passes)
        elif scenario == "writer-kill":
            # An acknowledgement means the copies `durability` names exist: with only machine
            # targets that is the writer alone, so the survivors cannot have the file until the
            # writer is back. With a store child in `durability` (set "durable_without_writer"),
            # the survivors must serve it while the writer is down.
            self.write(1, size, start=next_index)
            self.check(self.writer.ssh("kill").returncode == 0, f"kill {self.writer.name} straight after the acknowledgement")
            if self.config.get("durable_without_writer"):
                survivors = [h for h in self.hosts.values() if h is not self.writer]
                path = path_of(next_index)
                for host in survivors:
                    self.check(host.sha256(path) == self.manifest["files"][path], f"{path} reads back on {host.name} with the writer down")
            self.check(self.writer.ssh("start").returncode == 0, f"restart {self.writer.name}")
            self.verify(passes=passes)
        elif scenario == "cut-heal":
            reader, source = others[0], self.writer
            path = sorted(self.manifest["files"])[-1]
            done = threading.Event()

            def fault(n, state={"seen": 0}):
                state["seen"] += n
                if state["seen"] >= size * CHUNK // 2 and not done.is_set():
                    done.set()
                    source.ssh("cut")
                    time.sleep(self.config["placement_interval_secs"])
                    source.ssh("heal")

            got = reader.sha256(path, fault)
            self.check(got in (None, self.manifest["files"][path]), f"a read across a cut and heal of {source.name} is whole or refused, never wrong bytes")
            self.verify(passes=passes)
        elif scenario == "holder-kill-during-read":
            reader = next((h for h in self.hosts.values() if h.spec.get("role") == "cache"), others[0])
            victim = next(h for h in self.stores() if h is not reader)
            path = sorted(self.manifest["files"])[0]
            fired = threading.Event()

            def fault(n, state={"seen": 0}):
                state["seen"] += n
                if state["seen"] >= size * CHUNK // 2 and not fired.is_set():
                    fired.set()
                    victim.ssh("kill")

            got = reader.sha256(path, fault)
            self.check(got in (None, self.manifest["files"][path]), f"a read on {reader.name} while {victim.name} dies is whole or refused")
            self.check(reader.sha256(path) == self.manifest["files"][path], f"{path} reads back whole on {reader.name} with {victim.name} down")
            self.check(victim.ssh("start").returncode == 0, f"restart {victim.name}")
            self.verify(passes=passes)
        elif scenario == "partition-slow":
            self.check(bool(self.config.get("must_hold")), "must_hold names the slow target")
            self.writer.ssh("cut")
            self.write(2, size, start=next_index)
            self.writer.ssh("heal")
            self.verify(passes=passes)
        else:
            self.check(False, f"unknown scenario {scenario}")


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--hosts", required=True, help="the hosts file described above")
    parser.add_argument("--manifest", default="composite-acceptance-manifest.json")
    parser.add_argument("--passes", type=int, default=4, help="placement intervals to wait for copies to converge")
    sub = parser.add_subparsers(dest="command", required=True)
    write = sub.add_parser("write")
    write.add_argument("--files", type=int, default=100)
    write.add_argument("--size-mib", type=int, default=1024)
    sub.add_parser("verify")
    matrix = sub.add_parser("matrix")
    matrix.add_argument("scenario", choices=["daemon-kill", "writer-kill", "cut-heal", "holder-kill-during-read", "partition-slow"])
    args = parser.parse_args()
    run = Run(args)
    if args.command == "write":
        run.write(args.files, args.size_mib)
    elif args.command == "verify":
        run.verify(passes=args.passes)
    else:
        run.matrix(args.scenario, args.passes)
    print(f"--- {len(run.failures)} failed check(s)")
    sys.exit(1 if run.failures else 0)


if __name__ == "__main__":
    main()
