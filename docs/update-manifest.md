# The update manifest

A running Bifurc reads the update manifest to learn that a newer version exists. It is `stable.json`, attached
to every release, and an engine reads it from the newest one:

```text
https://github.com/Bifurc/bifurc/releases/latest/download/stable.json
```

The **Release** workflow writes it (`scripts/update_manifest.py`), starting from the previous release's copy, and
attaches it to the draft together with `install.sh`. The **Store channel** workflow moves the `store` and `winget`
channels once the Store has certified a version.

## Schema v1

```json
{
  "schema": 1,
  "channels": { "store": "0.7.1", "winget": "0.7.1" },
  "releases": [
    { "version": "0.7.1", "date": "2026-12-20", "critical": false,
      "summary": "...", "notesUrl": "https://github.com/Bifurc/bifurc/releases/tag/v0.7.1",
      "packages": { "zip-x64": { "url": "https://github.com/Bifurc/bifurc/releases/download/v0.7.1/Bifurc-0.7.1-win-x64.zip", "sha256": "...", "size": 1 } } }
  ]
}
```

`v1` is a contract with every install already out there: a field is only ever **added**, and a field an engine
does not know is ignored. The reader is `crates/engine/src/updates/manifest.rs`.

- `channels` names the version a store or package manager has. It lags the newest release until that store has
  accepted it, and an install from one of them is offered nothing newer. `store` and `winget` follow the Store; `aur`
  is the AUR package.
- Any version is replaced by the newest in one step; the new version migrates the data it finds.
- `packages` keys name the file an install is replaced with (`zip-x64`, `appimage-x86_64`, `deb-amd64`,
  `tarball-x86_64`, `dmg-arm64`), as `Channel::package_key` in `updates/channel.rs` says.

## Where a download may come from

An engine only follows a package or notes URL under a trusted prefix (`TRUSTED_PREFIXES` in `manifest.rs`): from
0.7.1, `github.com/Bifurc/bifurc/` and `github.com/HarshalKudale/bifurc/` (the repository's name before it moved;
GitHub redirects it). The trailing slash keeps `bifurc-evil` from matching.

## Installs from before 0.7.1

Engines up to 0.7.0 read `https://bifurc.app/updates/v1/stable.json` and update macOS and Linux with
`https://bifurc.app/install.sh`. Engines 0.6.5 to 0.7.0 trust package URLs under `github.com/HarshalKudale/bifurc/`
only, and engines before 0.6.5 trust only `bifurc.app/`.

While the `bifurc.app` domain lasts, it redirects to `https://bifurc.github.io`. The website build serves the newest
release's `install.sh` at `/install.sh` and a copy of its manifest at `/updates/v1/stable.json`, with
`github.com/Bifurc/bifurc/` rewritten to `github.com/HarshalKudale/bifurc/`, so those installs are offered 0.7.1 and
take it. Both the engine and `curl -fsSL` follow redirects. Once the domain is gone, an install from before 0.7.1
has to be updated by hand once.

## Testing against another manifest

Set `BIFURC_UPDATE_URL` to point an engine at a manifest of your own.
