#!/usr/bin/env python3
"""Fail if the workflows can leave a release without its files.

GitHub keeps one running and one waiting run for each concurrency group, and a newer run replaces the waiting one. It also gives up on a job that no runner takes. So a job that attaches files to a release must not belong to a run that a later push can replace, and must be re-runnable long after that push:

- A workflow that uploads release files is started by hand or by another workflow, with the tag as its input. Its concurrency group names that tag, and it cancels no run.
- A workflow that runs `release-plz release` starts each uploading workflow.
- Each run of `main` of that workflow has a concurrency group of its own, so that neither a push nor a job that is run again replaces another run. Its releasing job runs one at a time and none is dropped.
- release-plz creates its releases as drafts, so that none is public before its files are attached.
- An uploading workflow ends with a job that queues again those that no runner took. It waits for every other job, and runs if any failed or was cancelled. A `workflow_run` trigger cannot do this, since GitHub starts none for a run that another workflow dispatched.
- The job that publishes a release waits for every job that uploads to it.
- Each asset that `release-assets.py` expects is built by one job, whose condition names it, and which uploads it with its checksum. If the condition names more than one, each upload is a step whose own condition names its asset, so that an asset the release already has is not replaced.
- A crate depends on another crate of this repository by path alone. release-plz does not raise the version that a dependency asks for if the crate has `release = false`, so a release with a breaking change would find that no crate matches it.

Needs PyYAML. Run from anywhere: `python3 scripts/check-release-workflows.py [repository]`. Exits 1 and lists every violation, and fails with an error if there is nothing to check.
"""

import importlib.util
import re
import sys
import tomllib
from pathlib import Path
from typing import Any

import yaml

ROOT = Path(__file__).resolve().parent.parent
RETRY_SCRIPT = ".github/scripts/retry-unacquired.sh"
RETRY_CONDITION = "always() && (contains(needs.*.result, 'failure') || contains(needs.*.result, 'cancelled'))"

UPLOAD_COMMAND = re.compile(r"\bgh release (?:upload|create)\b")
PLANNED = re.compile(r"contains\(fromJSON\(needs\.plan\.outputs\.missing\), '([^']+)'\)")


def expected_assets(repository: Path) -> set[str]:
    spec = importlib.util.spec_from_file_location("release_assets", repository / "scripts" / "release-assets.py")
    if spec is None or spec.loader is None:
        sys.exit("error: cannot load scripts/release-assets.py")
    module = importlib.util.module_from_spec(spec)
    sys.dont_write_bytecode = True
    spec.loader.exec_module(module)
    return set(module.expected(True))


# A workflow is untyped YAML, and only the keys that GitHub defines are read from it.
def runs(job: dict[str, Any]) -> list[str]:
    return [step["run"] for step in job.get("steps", []) if "run" in step]


def uploads(job: dict[str, Any]) -> bool:
    actions = [step["uses"] for step in job.get("steps", []) if "uses" in step]
    return any("gh-release" in action for action in actions) or any(UPLOAD_COMMAND.search(run) for run in runs(job))


def triggers(workflow: dict[Any, Any]) -> Any:
    # YAML 1.1 reads the key `on` as true.
    return workflow[True]


def versioned_paths(manifest: dict[str, Any]) -> list[str]:
    """The dependencies in `manifest` that name both a path and a version."""
    owners = [manifest, *manifest.get("target", {}).values()]
    if "workspace" in manifest:
        owners.append(manifest["workspace"])
    tables = [owner.get(kind, {}) for owner in owners for kind in ("dependencies", "dev-dependencies", "build-dependencies")]
    return [name for table in tables for name, wanted in table.items() if isinstance(wanted, dict) and {"path", "version"} <= wanted.keys()]


def violations(repository: Path) -> list[str]:
    paths = sorted((repository / ".github" / "workflows").glob("*.yml"))
    workflows = {path.name: yaml.safe_load(path.read_text(encoding="utf-8")) for path in paths}
    uploading = {name: w for name, w in workflows.items() if any(uploads(job) for job in w["jobs"].values())}
    if not uploading:
        sys.exit("error: no workflow uploads release files")
    found = []

    for name, workflow in uploading.items():
        if set(triggers(workflow)) != {"workflow_dispatch"}:
            found.append(f"{name}: uploads release files, but starts on more than a dispatch")
        concurrency = workflow.get("concurrency", {})
        if "inputs.tag" not in concurrency.get("group", ""):
            found.append(f"{name}: uploads release files, but its concurrency group does not name the tag")
        if concurrency.get("cancel-in-progress", False) is not False:
            found.append(f"{name}: uploads release files, but can cancel a run")
        retrying = [key for key, job in workflow["jobs"].items() if RETRY_SCRIPT in runs(job)]
        if len(retrying) != 1:
            found.append(f"{name}: queues unplaced jobs again in {len(retrying)} jobs instead of one")
            continue
        retry = workflow["jobs"][retrying[0]]
        if retry.get("if") != RETRY_CONDITION:
            found.append(f"{name}: {retrying[0]} does not run when another job fails")
        found.extend(f"{name}: {retrying[0]} does not wait for {key}" for key in workflow["jobs"] if key not in (retrying[0], *retry["needs"]))

    releasing = [n for n, w in workflows.items() if any("release-plz release" in run for job in w["jobs"].values() for run in runs(job))]
    if not releasing:
        sys.exit("error: no workflow runs release-plz release")
    for name in releasing:
        if "github.ref == 'refs/heads/main' && github.run_id" not in workflows[name]["concurrency"]["group"]:
            found.append(f"{name}: creates releases, but a push replaces the run of main that waits")
        for key, job in workflows[name]["jobs"].items():
            if any("release-plz release" in run for run in runs(job)):
                concurrency = job.get("concurrency", {})
                if concurrency.get("queue") != "max" or "${{" in concurrency.get("group", "${{"):
                    found.append(f"{name}: {key} creates releases, but not one at a time")
        for upload in uploading:
            if not any(f"gh workflow run {upload}" in run for job in workflows[name]["jobs"].values() for run in runs(job)):
                found.append(f"{name}: creates releases, but does not start {upload}")

    plan = tomllib.loads((repository / "release-plz.toml").read_text(encoding="utf-8"))
    for package in plan["package"]:
        settings = {**plan["workspace"], **package}
        if settings.get("git_release_enable", True) and not settings.get("git_release_draft", False):
            found.append(f"release-plz.toml: publishes a release of {package['name']} before its files are attached")

    crates = sorted(repository.glob("crates/*/Cargo.toml"))
    if not crates:
        sys.exit("error: there is no crates/*/Cargo.toml")
    for path in (repository / "Cargo.toml", *crates):
        for name in versioned_paths(tomllib.loads(path.read_text(encoding="utf-8"))):
            found.append(f"{path.relative_to(repository)}: asks for a version of {name}, which is a crate of this repository")

    built: list[str] = []
    for name, workflow in uploading.items():
        for publisher in workflow["jobs"].values():
            if any("release-assets.py publish" in run for run in runs(publisher)):
                early = [key for key, job in workflow["jobs"].items() if uploads(job) and key not in publisher["needs"]]
                found.extend(f"{name}: publishes without waiting for {key}" for key in early)
        for key, job in workflow["jobs"].items():
            if not uploads(job):
                continue
            assets = PLANNED.findall(str(job.get("if", "")))
            if not assets:
                found.append(f"{name}: {key} uploads release files, but its condition names no planned asset")
                continue
            built.extend(assets)
            attached = {asset: "" for asset in assets}
            for step in job["steps"]:
                if not UPLOAD_COMMAND.search(step.get("run", "")):
                    continue
                planned = PLANNED.findall(str(step.get("if", ""))) or assets
                if len(planned) != 1 or planned[0] not in attached:
                    found.append(f"{name}: {key} has an upload whose condition does not name one asset of the job")
                    continue
                attached[planned[0]] += f" {step['run']}"
            for asset, commands in attached.items():
                for file in (asset, f"{asset}.sha256"):
                    if not re.search(rf"(?<=/){re.escape(file)}(?=\s|$)", commands):
                        found.append(f"{name}: {key} does not upload {file}")
    found.extend(f"{asset}: built by more than one job" for asset in sorted(set(built)) if built.count(asset) > 1)
    for asset in sorted(expected_assets(repository) ^ set(built)):
        found.append(f"{asset}: {'expected, but no job builds it' if asset not in built else 'built, but release-assets.py does not expect it'}")
    return found


def main() -> None:
    found = violations(Path(sys.argv[1]).resolve() if len(sys.argv) > 1 else ROOT)
    for violation in found:
        print(violation)
    if found:
        sys.exit(1)
    print("Every release is a draft until its files are attached, no push can replace the run that attaches them, and no crate holds back the version of another.")


if __name__ == "__main__":
    main()
