#!/usr/bin/env python3
"""Edits the update manifest: the file a running Bifurc reads to learn that a newer version exists.

It is attached to every release as stable.json, so an install reads it at
https://github.com/Bifurc/bifurc/releases/latest/download/stable.json. The Release workflow writes it, and the
Store channel workflow moves the store and winget channels. What each field means to an install is in
crates/engine/src/updates/manifest.rs. Package URLs are the release's own files on GitHub. docs/update-manifest.md
says how installs from before the move to GitHub still find it.

  update_manifest.py release --manifest stable.json --version 0.5.0 --tag v0.5.0 \\
      --checksums SHA256SUMS.txt --sizes sizes.json [--summary "…"] [--critical] [--date 2026-10-20]

      Adds the release (or replaces the entry of the same version), with the address, SHA-256 and size of
      each file an install is replaced by. The hashes come from the release's SHA256SUMS.txt and the sizes
      from a JSON object of file name to bytes, so no installer is downloaded. Any version updates to the newest in one step (the new version
      migrates the data), so the fields older manifests had for steps and support are dropped.

  update_manifest.py channel --manifest stable.json --channel store --version 0.5.0

      Records the version a store or a package manager now has. An install from it is offered nothing newer,
      so this is run when that store has accepted the release, not when the release is made.
"""

import argparse
import datetime
import json
import os
import re
import sys

SCHEMA = 1
RELEASES = "https://github.com/Bifurc/bifurc/releases"
DOWNLOAD_BASE = f"{RELEASES}/download"
CHANNELS = ["store", "winget", "aur"]
# The key of a file in a release's `packages`, by the name `cargo xtask package` gives it. An install looks its
# own file up by this key (`Channel::package_key`).
PACKAGES = [
    (re.compile(r"^Bifurc-.+-win-(x64|arm64)\.zip$"), "zip-{0}"),
    (re.compile(r"^Bifurc-.+-(x86_64|aarch64)\.AppImage$"), "appimage-{0}"),
    (re.compile(r"^bifurc_.+_(amd64|arm64)\.deb$"), "deb-{0}"),
    (re.compile(r"^Bifurc-.+-linux-(x86_64|aarch64)\.tar\.gz$"), "tarball-{0}"),
    (re.compile(r"^Bifurc-.+-mac-(x64|arm64)\.dmg$"), "dmg-{0}"),
]
VERSION = re.compile(r"^\d+\.\d+\.\d+$")
# The exit code of `release` for a folder with none of those files: a release from before them, which the
# manifest has no use for.
NO_PACKAGES = 3


def version_key(text):
    return tuple(int(part) for part in text.split("."))


def a_version(text):
    text = text.strip().removeprefix("v")
    if not VERSION.match(text):
        raise argparse.ArgumentTypeError(f"{text!r} is not a version (major.minor.patch)")
    return text


def load(path):
    if not os.path.exists(path) or os.path.getsize(path) == 0:
        return {"schema": SCHEMA, "channels": {}, "releases": []}
    with open(path, encoding="utf-8") as file:
        manifest = json.load(file)
    manifest.setdefault("schema", SCHEMA)
    manifest.setdefault("channels", {})
    manifest.setdefault("releases", [])
    return manifest


def save(path, manifest):
    with open(path, "w", encoding="utf-8", newline="\n") as file:
        json.dump(manifest, file, indent=2, ensure_ascii=False)
        file.write("\n")


def package_key(name):
    for pattern, key in PACKAGES:
        match = pattern.match(name)
        if match:
            return key.format(*match.groups())
    return None


def checksums_in(path):
    """`sha256sum` output: a hash, whitespace, an optional `*`, then the file name."""
    sums = {}
    with open(path, encoding="utf-8") as file:
        for line in file:
            parts = line.split(None, 1)
            if len(parts) == 2:
                sums[parts[1].strip().lstrip("*")] = parts[0].lower()
    return sums


def packages_in(checksums, sizes, tag):
    packages = {}
    for name in sorted(checksums):
        key = package_key(name)
        if key is None:
            continue
        if name not in sizes:
            sys.exit(f"{name} has a checksum but no size")
        packages[key] = {
            "url": f"{DOWNLOAD_BASE}/{tag}/{name}",
            "sha256": checksums[name],
            "size": sizes[name],
        }
    return packages


def add_release(args):
    manifest = load(args.manifest)
    with open(args.sizes, encoding="utf-8") as file:
        sizes = json.load(file)
    packages = packages_in(checksums_in(args.checksums), sizes, args.tag)
    if not packages:
        print(f"{args.checksums} names no file an install is replaced by", file=sys.stderr)
        sys.exit(NO_PACKAGES)
    earlier = next((r for r in manifest["releases"] if r.get("version") == args.version), {})
    release = {
        "version": args.version,
        "date": args.date or earlier.get("date") or datetime.datetime.now(datetime.timezone.utc).date().isoformat(),
        "critical": bool(args.critical or earlier.get("critical", False)),
        "summary": args.summary or earlier.get("summary") or f"Bifurc {args.version}",
        "notesUrl": f"{RELEASES}/tag/{args.tag}",
        "packages": packages,
    }
    others = [r for r in manifest["releases"] if r.get("version") != args.version]
    for other in others:
        other.pop("minDirectFrom", None)
    manifest["releases"] = sorted(others + [release], key=lambda r: version_key(r["version"]), reverse=True)
    manifest.pop("minimumSupported", None)
    save(args.manifest, manifest)
    print(f"{args.version}: {', '.join(packages)}")


def set_channel(args):
    manifest = load(args.manifest)
    if not any(r.get("version") == args.version for r in manifest["releases"]):
        sys.exit(f"the manifest has no release {args.version}: publish it first")
    manifest["channels"][args.channel] = args.version
    save(args.manifest, manifest)
    print(f"{args.channel}: {args.version}")


def main():
    parser = argparse.ArgumentParser(description="Edit Bifurc's update manifest.")
    commands = parser.add_subparsers(dest="command", required=True)

    release = commands.add_parser("release", help="add or replace a release")
    release.add_argument("--manifest", required=True)
    release.add_argument("--version", required=True, type=a_version)
    release.add_argument("--tag", required=True)
    release.add_argument("--checksums", required=True)
    release.add_argument("--sizes", required=True)
    release.add_argument("--summary", default="")
    release.add_argument("--critical", action="store_true")
    release.add_argument("--date", default="")
    release.set_defaults(run=add_release)

    channel = commands.add_parser("channel", help="record the version a store or package manager has")
    channel.add_argument("--manifest", required=True)
    channel.add_argument("--channel", required=True, choices=CHANNELS)
    channel.add_argument("--version", required=True, type=a_version)
    channel.set_defaults(run=set_channel)

    args = parser.parse_args()
    args.run(args)


if __name__ == "__main__":
    main()
