#!/usr/bin/env python3
"""Fail if a workflow or deploy file hard-codes a repository owner.

A repository transfer changes the owner, and the container namespace with it, so a literal owner in these files breaks the next release.

Workflows (`.github/workflows/`) must derive this repository's owner from the GitHub context (`GITHUB_REPOSITORY`, `github.repository`). The only literals allowed are `uses:` references and the workflow-level `env` entries named in `OWNER_DECLARATIONS`, which name the separate repositories CI publishes to.

Deploy files (`deploy/`) are read by operators' tools, which have no GitHub context, so they name the owner literally (as a default where the format allows an override). Every such reference must match the current owner, which makes a transfer fail this check until they are updated.

The current repository comes from `GITHUB_REPOSITORY`, or from the `origin` remote when that is unset.

Run from anywhere: `python3 scripts/check-repo-owner.py` Exits 1 (listing offenders) on any violation, and with an error if there is nothing to check.
"""
import os
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
WORKFLOWS = ROOT / ".github" / "workflows"
DEPLOY = ROOT / "deploy"

# Workflow-level `env` keys that may name a repository, owner included. Their two-space indent is what distinguishes a workflow-level entry from a job or step one.
OWNER_DECLARATIONS = ("HOMEBREW_TAP_REPO", "SCOOP_BUCKET_REPO")
DECLARATION = re.compile(rf"^  (?:{'|'.join(OWNER_DECLARATIONS)}): [\w.-]+/[\w.-]+$")

# An action or reusable workflow reference names another repository's owner, which has no context to derive it from.
ACTION_REFERENCE = re.compile(r"^\s*(?:- )?uses:\s")

# A literal owner or namespace. A shell, PowerShell or Actions expansion starts with `$` and so never matches.
OWNER = r"(?P<owner>[A-Za-z0-9][A-Za-z0-9-]*)"


def current_repository() -> tuple[str, str]:
    """Return `(owner, name)` of this repository, raising `SystemExit` if neither source yields one."""
    slug = os.environ.get("GITHUB_REPOSITORY")
    if slug is None:
        url = subprocess.run(
            ["git", "-C", str(ROOT), "remote", "get-url", "origin"],
            check=True,
            capture_output=True,
            text=True,
        ).stdout.strip()
        match = re.search(r"github\.com[:/]([^/]+/[^/]+?)(?:\.git)?/?$", url)
        if match is None:
            sys.exit("error: set GITHUB_REPOSITORY; origin is not a GitHub remote")
        slug = match.group(1)
    owner, _, name = slug.partition("/")
    if not owner or not name:
        sys.exit(f"error: not an owner/name repository: {slug!r}")
    return owner, name


def reference_patterns(name: str) -> list[re.Pattern[str]]:
    """Patterns matching a literal owner wherever this repository, or a package or sibling repository named after it, is referred to."""
    repo = rf"(?:homebrew-|scoop-)?{re.escape(name)}(?![A-Za-z0-9])"
    contexts = (
        r"github\.com[:/]",
        r"githubusercontent\.com/",
        r"--repo[ =]+[\"']?",
        # A `repository:` input, or any key or variable naming a repository or image.
        r"(?:repo|repository|image_name)(?::\s*|=)[\"']?",
        r"\bbrew (?:tap|install) [\"']?",
        r"\bTaps/",
    )
    patterns = [re.compile(rf"(?:{context}){OWNER}/{repo}", re.IGNORECASE) for context in contexts]
    # Any literal container namespace, whatever the image is called.
    patterns.append(re.compile(rf"ghcr\.io/{OWNER}/", re.IGNORECASE))
    return patterns


def workflow_violations(line: str, owner: str, patterns: list[re.Pattern[str]]) -> bool:
    if DECLARATION.match(line) or ACTION_REFERENCE.match(line):
        return False
    if re.search(rf"(?<![A-Za-z0-9-]){re.escape(owner)}(?![A-Za-z0-9-])", line, re.IGNORECASE):
        return True
    return any(pattern.search(line) for pattern in patterns)


def deploy_violations(line: str, owner: str, patterns: list[re.Pattern[str]]) -> bool:
    for pattern in patterns:
        for match in pattern.finditer(line):
            found = match.group("owner")
            if found.lower() != owner.lower():
                return True
            # Container registries reject upper-case repository paths.
            if match.group(0).lower().startswith("ghcr.io/") and found != found.lower():
                return True
    return False


def main() -> int:
    owner, name = current_repository()
    patterns = reference_patterns(name)
    workflows = sorted([*WORKFLOWS.glob("*.yml"), *WORKFLOWS.glob("*.yaml")])
    deploy = sorted(path for path in DEPLOY.rglob("*") if path.is_file())
    if not workflows or not deploy:
        sys.exit("error: no workflow or no deploy files found to check")

    offenders: list[str] = []
    for paths, violates in ((workflows, workflow_violations), (deploy, deploy_violations)):
        for path in paths:
            for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
                if violates(line, owner, patterns):
                    offenders.append(f"{path.relative_to(ROOT)}:{number}: {line.strip()}")

    if offenders:
        print(f"Hard-coded repository owner (current repository: {owner}/{name}):")
        print("\n".join(offenders))
        print("In workflows derive it from GITHUB_REPOSITORY; in deploy files name the current owner.")
        return 1
    print(f"No hard-coded repository owner in {len(workflows)} workflow and {len(deploy)} deploy files.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
