#!/usr/bin/env python3
"""Tests of release-assets.py, check-release-workflows.py and the scripts in .github/scripts. The tests of the check break one rule in a copy of this repository's workflows and expect the violation by name.

Run from anywhere: `python3 scripts/test_release_assets.py`
"""

import importlib.util
import json
import os
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from types import ModuleType

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parent.parent
RETRY = ROOT / ".github" / "scripts" / "retry-unacquired.sh"
NEWER = ROOT / ".github" / "scripts" / "newer-deployment.sh"


def load(name: str) -> ModuleType:
    spec = importlib.util.spec_from_file_location(name.replace("-", "_"), ROOT / "scripts" / f"{name}.py")
    assert spec is not None and spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


assets = load("release-assets")
check = load("check-release-workflows")


def release(tag: str, *names: str, draft: bool = False, state: str = "uploaded") -> dict[str, object]:
    return {"id": 1, "tag_name": tag, "draft": draft, "assets": [{"name": name, "state": state} for name in names]}


# Stands in for `gh`: serves the releases in $RELEASES and records every request.
GH_RELEASES = """#!/bin/sh
echo "$*" >> "$CALLS"
case "$*" in *PATCH*) ;; *) cat "$RELEASES" ;; esac
"""


class Release(unittest.TestCase):
    def setUp(self) -> None:
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.directory = Path(directory.name)
        (self.directory / "gh").write_text(GH_RELEASES)
        (self.directory / "gh").chmod(0o755)

    def run_script(self, command: str, tag: str, releases: list[dict[str, object]], signed: str = "false") -> tuple[int, str, str]:
        """The exit code, what the script wrote to GITHUB_OUTPUT, and the requests that changed something."""
        for name in ("calls", "output"):
            (self.directory / name).write_text("")
        (self.directory / "releases").write_text(json.dumps([releases[:1], releases[1:]]))
        environment = {
            **os.environ,
            "PATH": f"{self.directory}:{os.environ['PATH']}",
            "CALLS": str(self.directory / "calls"),
            "RELEASES": str(self.directory / "releases"),
            "GITHUB_OUTPUT": str(self.directory / "output"),
            "GITHUB_REPOSITORY": "example/cascade",
            "SIGNED_IOS": signed,
        }
        done = subprocess.run([sys.executable, str(ROOT / "scripts" / "release-assets.py"), command, tag], env=environment, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        changes = [line for line in (self.directory / "calls").read_text().splitlines() if "PATCH" in line]
        return done.returncode, (self.directory / "output").read_text().strip(), "\n".join(changes)

    @staticmethod
    def complete(tag: str, draft: bool = False) -> dict[str, object]:
        return release(tag, *(f"{name}{suffix}" for name in assets.ASSETS for suffix in ("", ".sha256")), draft=draft)

    def test_an_asset_without_its_checksum_is_missing(self) -> None:
        self.assertEqual(assets.missing(release("t", "a", "a.sha256", "b", "c.sha256"), ["a", "b", "c", "d"]), ["b", "c", "d"])

    def test_an_upload_that_broke_off_is_missing(self) -> None:
        self.assertEqual(assets.missing(release("t", "a", "a.sha256", state="starter"), ["a"]), ["a"])

    def test_plan_lists_what_is_missing(self) -> None:
        self.assertEqual(self.run_script("plan", "cascade-v1.0.0", [self.complete("cascade-v1.0.0", draft=True)]), (0, "missing=[]", ""))
        code, output, _ = self.run_script("plan", "cascade-v1.0.0", [release("cascade-v1.0.0")])
        self.assertEqual((code, output), (0, f"missing={json.dumps(list(assets.ASSETS))}"))

    def test_plan_builds_the_signed_app_only_with_its_secrets(self) -> None:
        _, output, _ = self.run_script("plan", "cascade-v1.0.0", [self.complete("cascade-v1.0.0")], signed="true")
        self.assertEqual(output, 'missing=["cascade-ios.ipa"]')

    def test_publish_refuses_an_incomplete_release(self) -> None:
        self.assertEqual(self.run_script("publish", "cascade-v1.0.0", [release("cascade-v1.0.0", draft=True)]), (1, "", ""))

    def test_publish_makes_the_newest_release_the_latest(self) -> None:
        releases = [self.complete("cascade-v1.10.0", draft=True), self.complete("cascade-v1.9.0"), self.complete("cascade-v2.0.0", draft=True), release("cascade-ffi-v3.0.0")]
        code, output, changes = self.run_script("publish", "cascade-v1.10.0", releases)
        self.assertEqual((code, output), (0, "latest=true"))
        self.assertIn("draft=false -f make_latest=true", changes)

    def test_publish_leaves_a_newer_release_the_latest(self) -> None:
        code, output, changes = self.run_script("publish", "cascade-v1.9.0", [self.complete("cascade-v1.10.0"), self.complete("cascade-v1.9.0", draft=True)])
        self.assertEqual((code, output), (0, "latest=false"))
        self.assertIn("draft=false -f make_latest=false", changes)

    def test_publish_changes_nothing_in_a_public_release(self) -> None:
        self.assertEqual(self.run_script("publish", "cascade-v1.0.0", [self.complete("cascade-v1.0.0")]), (0, "latest=true", ""))

    def test_an_unknown_tag_or_another_format_fails(self) -> None:
        self.assertEqual(self.run_script("plan", "cascade-v1.0.1", [self.complete("cascade-v1.0.0")])[0], 1)
        self.assertEqual(self.run_script("plan", "v1.0.0; id", [self.complete("cascade-v1.0.0")])[0], 1)


class Workflows(unittest.TestCase):
    def setUp(self) -> None:
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.root = Path(directory.name)
        shutil.copytree(ROOT / ".github", self.root / ".github")
        (self.root / "scripts").mkdir()
        crates = [str(path.relative_to(ROOT)) for path in ROOT.glob("crates/*/Cargo.toml")]
        for file in ("Cargo.toml", "release-plz.toml", "scripts/release-assets.py", *crates):
            (self.root / file).parent.mkdir(parents=True, exist_ok=True)
            shutil.copy(ROOT / file, self.root / file)

    def broken(self, file: str, old: str, new: str) -> list[str]:
        path = self.root / file
        text = path.read_text()
        self.assertIn(old, text)
        path.write_text(text.replace(old, new, 1))
        found: list[str] = check.violations(self.root)
        return found

    def test_this_repository_is_clean(self) -> None:
        self.assertEqual(check.violations(self.root), [])

    def test_a_release_file_uploaded_by_a_push(self) -> None:
        found = self.broken(".github/workflows/ci.yml", "\njobs:\n", '\njobs:\n  late:\n    runs-on: ubuntu-latest\n    steps:\n      - run: gh release upload "$TAG" dist/late.zip\n')
        self.assertIn("ci.yml: uploads release files, but starts on more than a dispatch", found)
        self.assertIn("ci.yml: uploads release files, but its concurrency group does not name the tag", found)
        self.assertIn("ci.yml: uploads release files, but can cancel a run", found)

    def test_a_release_file_uploaded_by_an_action(self) -> None:
        found = self.broken(".github/workflows/ci.yml", "\njobs:\n", "\njobs:\n  late:\n    runs-on: ubuntu-latest\n    steps:\n      - uses: softprops/action-gh-release@v3\n")
        self.assertIn("ci.yml: uploads release files, but starts on more than a dispatch", found)

    def test_a_group_shared_between_tags(self) -> None:
        self.assertEqual(
            self.broken(".github/workflows/release-assets.yml", "release-assets-${{ inputs.tag }}", "release-assets"),
            ["release-assets.yml: uploads release files, but its concurrency group does not name the tag"],
        )

    def test_a_run_that_a_newer_one_cancels(self) -> None:
        self.assertEqual(
            self.broken(".github/workflows/release-assets.yml", "cancel-in-progress: false", "cancel-in-progress: true"),
            ["release-assets.yml: uploads release files, but can cancel a run"],
        )

    def test_a_release_that_starts_no_build(self) -> None:
        self.assertEqual(
            self.broken(".github/workflows/ci.yml", "gh workflow run release-assets.yml", "echo"), ["ci.yml: creates releases, but does not start release-assets.yml"]
        )

    def test_runs_of_main_that_replace_each_other(self) -> None:
        self.assertEqual(
            self.broken(".github/workflows/ci.yml", "github.ref == 'refs/heads/main' && github.run_id || github.ref", "github.ref"),
            ["ci.yml: creates releases, but a push replaces the run of main that waits"],
        )

    def test_releases_at_the_same_time(self) -> None:
        for old, new in (("      group: release\n      queue: max\n", "      group: release\n"), ("      group: release\n", "      group: ${{ github.sha }}\n")):
            with self.subTest(old):
                self.assertEqual(
                    self.broken(".github/workflows/ci.yml", old, new), ["ci.yml: release creates releases, but not one at a time"]
                )
                self.setUp()

    def test_a_release_that_is_public_at_once(self) -> None:
        self.assertEqual(
            self.broken("release-plz.toml", "git_release_draft = true", ""), ["release-plz.toml: publishes a release of cascade before its files are attached"]
        )

    def test_a_crate_that_holds_back_the_version_of_another(self) -> None:
        wanted = "crates/config/Cargo.toml: asks for a version of cascade-config, which is a crate of this repository"
        table = 'cascade-config = { version = "0.1.0", path = "../cascade-config" }\n'
        for heading in ("dependencies", "dev-dependencies", "target.'cfg(unix)'.dependencies"):
            with self.subTest(heading):
                (self.root / "crates" / "config").mkdir(exist_ok=True)
                (self.root / "crates" / "config" / "Cargo.toml").write_text(f"[{heading}]\n{table}")
                self.assertEqual(check.violations(self.root), [wanted])

    def test_asset_builds_that_nothing_retries(self) -> None:
        self.assertEqual(
            self.broken(".github/workflows/release-assets.yml", "- run: .github/scripts/retry-unacquired.sh", "- run: exit"),
            ["release-assets.yml: queues unplaced jobs again in 0 jobs instead of one"],
        )

    def test_a_retry_that_a_failure_skips(self) -> None:
        self.assertEqual(self.broken(".github/workflows/release-assets.yml", f"    if: {check.RETRY_CONDITION}\n", ""), ["release-assets.yml: retry does not run when another job fails"])

    def test_a_retry_that_does_not_wait_for_a_job(self) -> None:
        self.assertEqual(
            self.broken(".github/workflows/release-assets.yml", "      - smoke-macos\n", ""), ["release-assets.yml: retry does not wait for smoke-macos"]
        )

    def test_a_publication_that_waits_for_too_little(self) -> None:
        self.assertEqual(
            self.broken(".github/workflows/release-assets.yml", "      - build-macos-arm\n", ""), ["release-assets.yml: publishes without waiting for build-macos-arm"]
        )

    def test_an_upload_that_the_plan_does_not_know(self) -> None:
        found = self.broken(".github/workflows/release-assets.yml", "missing), 'cascade-android.apk')", "missing), 'cascade-other.apk')")
        self.assertIn("cascade-android.apk: expected, but no job builds it", found)
        self.assertIn("cascade-other.apk: built, but release-assets.py does not expect it", found)

    def test_an_upload_without_its_checksum(self) -> None:
        self.assertEqual(
            self.broken(".github/workflows/release-assets.yml", " dist/cascade-android.apk.sha256 --repo", " --repo"),
            ["release-assets.yml: release-android does not upload cascade-android.apk.sha256"],
        )

    def test_an_upload_that_replaces_what_the_release_has(self) -> None:
        step = "      - name: Upload the relay to the release\n"
        condition = "        if: contains(fromJSON(needs.plan.outputs.missing), 'cascade-relay-aarch64-macos.tar.gz')\n"
        ambiguous = "release-assets.yml: build-macos-arm has an upload whose condition does not name one asset of the job"
        self.assertIn(ambiguous, self.broken(".github/workflows/release-assets.yml", step + condition, step))

    def test_an_upload_under_the_condition_of_another_asset(self) -> None:
        step = "      - name: Upload the relay to the release\n        if: contains(fromJSON(needs.plan.outputs.missing), "
        found = self.broken(".github/workflows/release-assets.yml", f"{step}'cascade-relay-aarch64-macos.tar.gz')", f"{step}'cascade-aarch64-macos.tar.gz')")
        self.assertIn("release-assets.yml: build-macos-arm does not upload cascade-relay-aarch64-macos.tar.gz", found)

    def test_an_asset_that_two_jobs_build(self) -> None:
        first = "contains(fromJSON(needs.plan.outputs.missing), 'cascade-aarch64-macos.tar.gz') ||"
        found = self.broken(".github/workflows/release-assets.yml", first, f"contains(fromJSON(needs.plan.outputs.missing), 'cascade-android.apk') || {first}")
        self.assertIn("cascade-android.apk: built by more than one job", found)


# Stands in for `gh`: jobs whose number is in $UNPLACED have the annotation, and $LATEST is the newest run.
GH_RUNS = """#!/bin/sh
case "$*" in
  *rerun-failed-jobs*|"workflow run"*) echo "$*" >> "$CALLS" ;;
  */attempts/*) for id in $FAILED; do
    case "$*" in *'| .id') printf '%s\\n' "$id"; continue ;; esac
    case "$id" in
      1) name='NFSv4 mount (macos-26)' ;;
      2) name='NFSv4 mount (macos-15)' ;;
      3) name="Start the release's asset builds" ;;
    esac
    printf '%s\\t%s\\n' "$id" "$name"
  done ;;
  */annotations*) id=${2%/annotations}; id=${id##*/}; case " $UNPLACED " in *" $id "*) echo 1 ;; *) echo 0 ;; esac ;;
  */releases/latest*) echo "$NEWEST" ;;
  */releases\\?*) printf '%s\\n' $PUBLISHED ;;
  *event=push*) printf '%s' "$NEWER_RUNS" ;;
  */runs/6/jobs*) printf '%s\\n' "$PASSED" ;;
  */compare/*) echo "$COMPARISON" ;;
  */workflows/*) echo "$LATEST" ;;
  *) printf '7\\t%s\\t%s\\told\\t2026-01-01T00:00:00Z\\n' "$BRANCH" "$EVENT" ;;
esac
"""
RERUN = "api -X POST repos/example/cascade/actions/runs/5/rerun-failed-jobs\n"


class Retry(unittest.TestCase):
    def requests(self, failed: str, unplaced: str, **settings: str) -> tuple[int, str]:
        """The exit code, and the requests that started something."""
        with tempfile.TemporaryDirectory() as directory:
            (Path(directory) / "gh").write_text(GH_RUNS)
            (Path(directory) / "gh").chmod(0o755)
            calls = Path(directory) / "calls"
            calls.write_text("")
            environment = {
                "PATH": f"{directory}:{os.environ['PATH']}",
                "CALLS": str(calls),
                "REPO": "example/cascade",
                "RUN_ID": "5",
                "ATTEMPT": "1",
                "LATEST": "5",
                "BRANCH": "topic",
                "EVENT": "push",
                "NEWER_RUNS": "",
                "PASSED": "",
                "COMPARISON": "ahead",
                "FAILED": failed,
                "UNPLACED": unplaced,
                "NEWEST": "cascade-v1.0.0",
                "PUBLISHED": "cascade-v1.0.0 cascade-v0.9.0",
                **settings,
            }
            code = subprocess.run([str(RETRY)], env=environment, stdout=subprocess.DEVNULL).returncode
            return code, calls.read_text()

    def test_unplaced_jobs_of_ci_run_again(self) -> None:
        self.assertEqual(self.requests("1 2", "1 2"), (0, RERUN))

    def test_newer_main_checks_can_supersede_unplaced_checks(self) -> None:
        macos_26 = "NFSv4 mount (macos-26)"
        macos_15 = "NFSv4 mount (macos-15)"
        settings = {"BRANCH": "main", "NEWER_RUNS": "6\tnew\n"}
        self.assertEqual(self.requests("1 2", "1 2", PASSED=f"{macos_26}\n{macos_15}", **settings), (0, ""))

    def test_main_retries_when_a_newer_run_cannot_replace_it(self) -> None:
        macos_26 = "NFSv4 mount (macos-26)"
        settings = {"BRANCH": "main", "NEWER_RUNS": "6\tnew\n", "PASSED": macos_26}
        for reason, jobs, overrides in (
            ("no newer run", "1", {"NEWER_RUNS": ""}),
            ("one matrix entry missing", "1 2", {}),
            ("a different commit history", "1", {"COMPARISON": "diverged"}),
            ("the same commit", "1", {"COMPARISON": "identical"}),
            ("an explicit dispatch", "1", {"EVENT": "workflow_dispatch"}),
            ("the release dispatch", "3", {"PASSED": "Start the release's asset builds"}),
        ):
            with self.subTest(reason):
                self.assertEqual(self.requests(jobs, jobs, **(settings | overrides)), (0, RERUN))

    def test_ci_is_left_alone(self) -> None:
        for reason, arguments, settings in (
            ("nothing failed", ("", ""), {}),
            ("every job had a runner", ("1 2", ""), {}),
            ("another job failed too", ("1 2", "1"), {}),
            ("a newer run exists", ("1", "1"), {"LATEST": "6"}),
        ):
            with self.subTest(reason):
                self.assertEqual(self.requests(*arguments, **settings), (0, ""))

    def test_unplaced_asset_builds_start_another_run(self) -> None:
        release_run = {"TAG": "cascade-v1.0.0", "TRY": "3", "REF": "main", "LATEST": "6"}
        started = "workflow run release-assets.yml --repo example/cascade --ref main -f tag=cascade-v1.0.0 -f try=4\n"
        self.assertEqual(self.requests("1 2", "1", **release_run), (0, started))
        self.assertEqual(self.requests("1 2", "", **release_run), (0, ""))

    def test_an_older_release_is_built_until_it_is_published_and_no_further(self) -> None:
        older = {"TAG": "cascade-v0.9.0", "TRY": "3", "REF": "main"}
        started = "workflow run release-assets.yml --repo example/cascade --ref main -f tag=cascade-v0.9.0 -f try=4\n"
        # Still a draft, so its files are wanted however many releases followed.
        self.assertEqual(self.requests("1", "1", PUBLISHED="cascade-v1.0.0", **older), (0, started))
        # Published: all that is left installs whatever is newest, which is no longer this release.
        self.assertEqual(self.requests("1", "1", **older), (0, ""))
        self.assertEqual(self.requests("1", "1", ATTEMPT="1", **older | {"TRY": "20"}), (0, ""))

    def test_the_last_attempt_fails(self) -> None:
        self.assertEqual(self.requests("1", "1", ATTEMPT="20"), (1, ""))
        self.assertEqual(self.requests("1", "1", TAG="cascade-v1.0.0", TRY="20", REF="main"), (1, ""))


# Stands in for `gh`: the commit "old" is behind the others, and the filter of the script runs on the statuses in $STATUSES, which are the same for every deployment.
GH_DEPLOYMENTS = """#!/bin/sh
case "$2" in
  */compare/old...old) echo identical ;;
  */compare/old...*) echo ahead ;;
  */compare/*) echo behind ;;
  */statuses) echo "$STATUSES" | jq "$4" ;;
  *) printf '7 %s\\n' $DEPLOYED ;;
esac
"""


class NewerDeployment(unittest.TestCase):
    def newer(self, commit: str, deployed: str, *statuses: tuple[str, str]) -> str:
        """The commit that the script finds when each commit in `deployed` has the `statuses`, each a state and a URL."""
        with tempfile.TemporaryDirectory() as directory:
            (Path(directory) / "gh").write_text(GH_DEPLOYMENTS)
            (Path(directory) / "gh").chmod(0o755)
            environment = {
                "PATH": f"{directory}:{os.environ['PATH']}",
                "REPO": "example/cascade",
                "COMMIT": commit,
                "DEPLOYED": deployed,
                "STATUSES": json.dumps([{"state": state, "environment_url": url} for state, url in statuses]),
            }
            return subprocess.run([str(NEWER)], env=environment, check=True, stdout=subprocess.PIPE, text=True).stdout.strip()

    def test_a_newer_commit_that_was_deployed(self) -> None:
        self.assertEqual(self.newer("old", "new", ("success", "https://example.com/")), "new")

    def test_a_newer_commit_that_was_deployed_and_replaced(self) -> None:
        self.assertEqual(self.newer("old", "new", ("inactive", ""), ("success", "https://example.com/")), "new")

    def test_a_newer_commit_whose_job_only_waits(self) -> None:
        self.assertEqual(self.newer("old", "new", ("queued", ""), ("waiting", "")), "")

    def test_a_newer_commit_whose_job_skipped_its_deployment(self) -> None:
        self.assertEqual(self.newer("old", "new", ("success", "")), "")

    def test_no_newer_commit(self) -> None:
        deployed = ("success", "https://example.com/")
        self.assertEqual(self.newer("old", "old", deployed), "")
        self.assertEqual(self.newer("new", "old", deployed), "")
        self.assertEqual(self.newer("old", "", deployed), "")


if __name__ == "__main__":
    unittest.main()
