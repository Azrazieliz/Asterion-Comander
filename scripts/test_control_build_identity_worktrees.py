#!/usr/bin/env python3
"""Reproduce shared-target stale source stamps and qualify watched external pins.

Creates only disposable tiny Git worktrees and a dependency-free Rust crate.
Their commits are test identities, never claims about Control's history. No
human audio, corpus, model, protected fixture or production source is accessed.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import time

ROOT = Path(__file__).resolve().parents[1]
FIXTURES = ROOT / "tests/native_control/fixtures/build_identity"
PACKAGE = "asterion-build-stamp-probe"
KEYS = ["ASTERION_PROBE_ROOT", "ASTERION_PROBE_REVISION", "ASTERION_PROBE_INPUT_SHA256", "ASTERION_PROBE_DIRTY"]


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--work", type=Path, required=True, help="fresh disposable work directory outside source checkout")
    parser.add_argument("--report", type=Path, required=True)
    args = parser.parse_args()
    work = args.work.resolve()
    if work.exists() or args.report.exists() or work.is_relative_to(ROOT):
        parser.error("Choose fresh external work and report paths")
    work.mkdir(parents=True)
    repo = work / "seed"
    crate = repo / "native/control-intelligence"
    (crate / "src").mkdir(parents=True)
    original = (FIXTURES / "original_build.rs").read_text()
    pinned = (FIXTURES / "pinned_probe_build.rs").read_text()
    (crate / "Cargo.toml").write_text(f'[package]\nname="{PACKAGE}"\nversion="0.1.0"\nedition="2021"\n')
    (crate / "Cargo.lock").write_text(f'version = 4\n\n[[package]]\nname = "{PACKAGE}"\nversion = "0.1.0"\n')
    (crate / "build.rs").write_text(original)
    source = ('fn main(){println!("body=%s revision={} dirty={} pinned={} digest={}",'
              'env!("CONTROL_BUILD_REVISION"),env!("CONTROL_BUILD_DIRTY"),'
              'option_env!("CONTROL_PROBE_PINNED").unwrap_or("absent"),'
              'option_env!("CONTROL_PROBE_INPUT_SHA256").unwrap_or("absent"));}\n')
    (crate / "src/main.rs").write_text(source % "SEED")
    env = os.environ.copy()
    env.update(CARGO_TARGET_DIR=str(work / "shared-target"), CARGO_INCREMENTAL="0", GIT_OPTIONAL_LOCKS="0")
    for key in KEYS + ["ASTERION_CONTROL_SOURCE_REVISION"]:
        env.pop(key, None)

    def git(cwd, *options):
        return subprocess.check_output(["git", *options], cwd=cwd, env=env, text=True, stderr=subprocess.STDOUT).strip()

    def commit(cwd, message):
        git(cwd, "add", ".")
        git(cwd, "-c", "user.name=Build identity probe", "-c", "user.email=build-probe@example.invalid", "-c", "commit.gpgsign=false", "commit", "-qm", message)

    git(repo, "init", "-q")
    commit(repo, "disposable source identity probe seed")
    a, b = work / "checkout-a", work / "checkout-b"
    git(repo, "worktree", "add", "-q", "-b", "probe-a", str(a))
    git(repo, "worktree", "add", "-q", "-b", "probe-b", str(b))

    def pins(cwd, require_clean=False):
        dirty = bool(git(cwd, "status", "--porcelain", "--untracked-files=normal"))
        if require_clean and dirty:
            raise ValueError("Dirty source refused before qualification build")
        return dict(zip(KEYS, [str(cwd.resolve()), git(cwd, "rev-parse", "HEAD"), sha(cwd / "native/control-intelligence/src/main.rs"), str(dirty).lower()]))

    def run(cwd, label, selected=None, expect_failure=False):
        current = env.copy()
        if selected:
            current.update(selected)
        command = ["cargo", "run", "--offline", "--locked", "--manifest-path", "native/control-intelligence/Cargo.toml", "-vv"]
        process = subprocess.run(command, cwd=cwd, env=current, capture_output=True, text=True, timeout=60)
        (work / (label + ".stdout")).write_text(process.stdout)
        (work / (label + ".stderr")).write_text(process.stderr)
        if expect_failure:
            assert process.returncode != 0 and "E_PROBE_PIN" in process.stderr, "Wrong pin was accepted"
            return {"refused": True, "exitCode": process.returncode, "programRan": any(line.startswith("body=") for line in process.stdout.splitlines())}
        process.check_returncode()
        output = next(line for line in reversed(process.stdout.splitlines()) if line.startswith("body="))
        return {"actualGitHead": git(cwd, "rev-parse", "HEAD"), "sourceSha256": sha(cwd / "native/control-intelligence/src/main.rs"),
                "observed": dict(piece.split("=", 1) for piece in output.split()),
                "buildScriptReran": "/out/build_script_build`" in process.stderr,
                "logSha256": {suffix: sha(work / (label + suffix)) for suffix in [".stdout", ".stderr"]}}

    variants = {
        "original_runtime_env": original,
        "compile_time_manifest_only": original.replace('std::env::var("CARGO_MANIFEST_DIR").unwrap()', 'env!("CARGO_MANIFEST_DIR")'),
        "cargo_generated_env_watch_only": original.replace('fn main() {', 'fn main() {\n    println!("cargo:rerun-if-env-changed=CARGO_MANIFEST_DIR");'),
        "watched_external_pins": pinned,
    }
    results = {}
    for name, script in variants.items():
        for directory, label in [(a, "A"), (b, "B")]:
            (directory / "native/control-intelligence/build.rs").write_text(script)
            (directory / "native/control-intelligence/src/main.rs").write_text(source % (name + "-" + label))
            commit(directory, name + " " + label)
        use_pins = name == "watched_external_pins"
        warm = [run(a, name + "-a-" + str(i), pins(a) if use_pins else None) for i in range(3)]
        time.sleep(0.02)
        (b / "native/control-intelligence/src/main.rs").write_text(source % (name + "-B-new"))
        commit(b, name + " B source after stabilized A build")
        observed = run(b, name + "-b", pins(b) if use_pins else None)
        correct = observed["observed"]["revision"] == observed["actualGitHead"]
        assert observed["observed"]["body"] == name + "-B-new", "B source did not compile"
        if use_pins:
            assert correct and observed["observed"]["digest"] == observed["sourceSha256"] and observed["observed"]["pinned"] == "true"
        else:
            assert not correct and observed["observed"]["revision"] == warm[-1]["actualGitHead"], "Expected stale revision did not reproduce on this toolchain"
        results[name] = {"aBuilds": warm, "bAfterStableA": observed, "currentSourceIdentityCorrect": correct}

    time.sleep(0.02)
    (b / "native/control-intelligence/src/main.rs").write_text(source % "UNCOMMITTED-B")
    dirty = run(b, "dirty-input-pinned", pins(b))
    assert dirty["observed"]["dirty"] == "true" and dirty["observed"]["digest"] == dirty["sourceSha256"]
    try:
        pins(b, require_clean=True)
        raise AssertionError("Qualification accepted dirty source")
    except ValueError:
        clean_guard = {"refusedBeforeCargo": True}
    wrong = pins(b)
    wrong["ASTERION_PROBE_REVISION"] = "0" * 40
    wrong_revision = run(b, "wrong-revision", wrong, expect_failure=True)
    wrong = pins(b)
    wrong["ASTERION_PROBE_ROOT"] = str(a)
    wrong_root = run(b, "wrong-root", wrong, expect_failure=True)
    wrong = pins(b)
    wrong["ASTERION_PROBE_INPUT_SHA256"] = "0" * 64
    wrong_digest = run(b, "wrong-digest", wrong, expect_failure=True)
    commit(b, "retain disposable dirty-input probe source")
    raw = run(b, "raw-unqualified")
    assert raw["observed"]["pinned"] == "false", "Unpinned raw Cargo acquired qualification"
    report = {"schema": "asterion.control.build-identity-worktree-probe/1", "ok": True,
              "rustc": subprocess.check_output(["rustc", "--version"], env=env, text=True).strip(),
              "cargo": subprocess.check_output(["cargo", "--version"], env=env, text=True).strip(),
              "fixtureSha256": {f.name: sha(f) for f in FIXTURES.glob("*.rs")}, "scriptSha256": sha(Path(__file__)),
              "gitHistoryScope": "All probe revisions identify disposable tiny test commits, not Asterion Control history",
              "digestScope": "The probe hashes one synthetic Rust input; production's complete input digest is qualified separately",
              "gitOptionalLocks": "0; prevents read-only status from refreshing index and masking a reusable build-script cache",
              "variants": results, "dirtySource": dirty, "qualificationCleanGuard": clean_guard,
              "wrongRevision": wrong_revision, "wrongRoot": wrong_root, "wrongDigest": wrong_digest,
              "rawCargo": raw, "humanAudioAccessed": False, "modelChanges": False, "productionEdits": False}
    args.report.parent.mkdir(parents=True, exist_ok=True)
    with args.report.open("x") as output:
        json.dump(report, output, indent=2)
        output.write("\n")
    print(json.dumps({"ok": True, "staleVariantsReproduced": 3, "watchedExternalPinGreen": True,
                      "dirtyQualificationRefused": True, "wrongPinsRefused": 3, "rawCargoUnqualified": True,
                      "report": str(args.report)}, indent=2))


if __name__ == "__main__":
    main()
