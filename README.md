<p align="center">
  <img src="build/icon.png" alt="Bifurc" width="96">
</p>

<h1 align="center">Bifurc</h1>

<p align="center"><b>The local-first workspace for your APIs and your localhost: send requests, capture traffic, mock and rewrite it, all in files you can put in git.</b></p>

<p align="center">
  <a href="https://github.com/Bifurc/bifurc/actions/workflows/ci.yml"><img src="https://github.com/Bifurc/bifurc/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="https://github.com/Bifurc/bifurc/releases/latest"><img src="https://img.shields.io/github/v/release/Bifurc/bifurc?display_name=tag&sort=semver" alt="Latest release"></a>
  <a href="https://github.com/Bifurc/bifurc/releases"><img src="https://img.shields.io/github/downloads/Bifurc/bifurc/total" alt="Downloads"></a>
  <a href="https://chromewebstore.google.com/detail/dcifgipphabedoiemccjpocgiganpjhi"><img src="https://img.shields.io/chrome-web-store/users/dcifgipphabedoiemccjpocgiganpjhi" alt="Chrome users"></a>
  <a href="https://addons.mozilla.org/firefox/addon/bifurc-companion/"><img src="https://img.shields.io/amo/users/bifurc-companion" alt="Firefox users"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0-blue" alt="License"></a>
  <a href="https://github.com/Bifurc/bifurc/stargazers"><img src="https://img.shields.io/github/stars/Bifurc/bifurc?style=flat" alt="Stars"></a>
  <a href="https://ko-fi.com/codewrath"><img src="https://img.shields.io/badge/Ko--fi-support-FF5E5B?logo=ko-fi&logoColor=white" alt="Ko-fi"></a>
  <a href="https://github.com/sponsors/HarshalKudale"><img src="https://img.shields.io/github/sponsors/HarshalKudale" alt="Sponsors"></a>
  <a href="https://www.producthunt.com/products/bifurc"><img src="https://api.producthunt.com/widgets/embed-image/v1/featured.svg?post_id=1290225&theme=light" alt="Bifurc on Product Hunt" height="20"></a>
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/assets/capture-dark.png">
    <img src="docs/assets/capture-light.png" alt="Bifurc capturing traffic" width="900">
  </picture>
</p>

Bifurc is a native Rust desktop app, a CLI and an MCP server for developers who work on services running on their
own machine. It gives local services names (`api.localhost`), captures what they send, mocks and rewrites what
they receive, and sends requests for REST, GraphQL, SOAP, gRPC, WebSocket and more. Everything you save is a file
in a git-backed workspace on your disk. No account is needed.

Bifurc is **free and open source** under the [GNU AGPL 3.0](LICENSE). Use it at home or at work. See
[License](#contributing-security-license).

## Install

| Where | How |
| --- | --- |
| Microsoft Store | [Bifurc in the Store](https://apps.microsoft.com/detail/9NCB4FDZZQPV) |
| winget | `winget install --id 9NCB4FDZZQPV --source msstore` |
| macOS and Linux script | `curl -fsSL https://github.com/Bifurc/bifurc/releases/latest/download/install.sh \| sh` |
| Debian / Ubuntu | the `.deb` from [Releases](https://github.com/Bifurc/bifurc/releases/latest) |
| Linux, any | the AppImage or the tarball from [Releases](https://github.com/Bifurc/bifurc/releases/latest) |
| macOS | the `.dmg` from [Releases](https://github.com/Bifurc/bifurc/releases/latest) |
| Windows, portable | the `win-x64.zip` from [Releases](https://github.com/Bifurc/bifurc/releases/latest) |
| Browser extension | [Chrome / Edge](https://chromewebstore.google.com/detail/dcifgipphabedoiemccjpocgiganpjhi), [Firefox](https://addons.mozilla.org/firefox/addon/bifurc-companion/) ([source](https://github.com/Bifurc/bifurc-extension)) |

**Verify a download.** Every release has a `SHA256SUMS.txt` and build provenance:

```bash
sha256sum -c SHA256SUMS.txt --ignore-missing
gh attestation verify <file> --repo Bifurc/bifurc
```

## What it does

- **Localhost domains:** a built-in reverse proxy gives each service a name such as `api.localhost`, over HTTPS if you
  want. No hosts file.
- **Capture:** a forward proxy and a browser extension show the traffic of your browser and your apps, HTTPS included.
- **Mocks and proxy rules:** answer a request yourself, change part of the real answer, send a URL to your local
  build, or rewrite traffic with scripts. Your app keeps calling the real URL.
- **Requests:** REST, GraphQL, SOAP (from a WSDL), gRPC, WebSocket, Socket.IO, SSE and an MCP client, with
  environments, scripts, flows and load tests.
- **Git-backed workspaces:** mappings, rules, requests, mocks and environments are files with history. Publish to a
  GitHub repo you own and import it elsewhere.
- **Vaults (beta):** passphrase-encrypted secrets that stay on one device. Vaults are unstable and still under
  development.
- **CLI and MCP server:** the same verbs as the app, with exit codes, for scripts, CI and AI agents.

### CLI and MCP quick start

```bash
bifurc status                 # is the engine running?
bifurc --help                 # every command
```

`bifurc --mcp` gives an AI agent the CLI's commands as tools, over stdio. Register it with an MCP host as a stdio
server whose command is `bifurc` with the argument `--mcp`:

```json
{ "mcpServers": { "bifurc": { "command": "bifurc", "args": ["--mcp"] } } }
```

Like the CLI, the MCP server cannot delete anything, read a secret, sign in or stop the engine. See
[docs/mcp.md](docs/mcp.md).

## How it compares

Taken from the [comparison pages](https://bifurc.github.io/compare) on the website; each competitor row follows that product's own
documentation at the time of writing. See the pages for the notes and the dates.

| | Bifurc | Postman | Charles | Fiddler Classic |
| --- | --- | --- | --- | --- |
| Price | Free, also at work | Free plan limited to one user; paid team plans | Paid licence, free trial | Free |
| Open source | Yes (AGPL 3.0) | No | No | No |
| Account needed | No | Used for sync and collaboration | No | No |
| Workspaces as files in git | Yes | No (Postman's cloud) | No | No |
| Custom `*.localhost` domains | Yes | No | No | No |
| HTTPS capture | Yes | Yes (its proxy or Interceptor) | Yes (SSL Proxying) | Yes |
| Mocks | On real traffic, no URL change | Mock servers with their own URL | Map Local | AutoResponder |
| Rewrite traffic in flight | Yes, with scripts | No | Rewrite | FiddlerScript and rules |
| REST, GraphQL, gRPC, SOAP requests | Yes | Yes (SOAP as raw XML) | Repeat and Compose for HTTP | Composer for HTTP |
| CLI | Yes | Yes | No | No |
| MCP server | Yes | Yes | No | No |
| Browser extension | Chrome and Firefox | No | No | No |
| Platforms | Windows, macOS, Linux | Windows, macOS, Linux, web | macOS, Windows, Linux | Windows |

Insomnia, Bruno and HTTP Toolkit are not in the table yet: their rows need checking against their current
documentation first.

## Performance

[![Install size, idle memory and start-up compared](docs/assets/bench.svg)](docs/performance.md)

Numbers, the machine and the method are in [docs/performance.md](docs/performance.md). Run `scripts/bench/bench.ps1`
(Windows) or `scripts/bench/bench.sh` to measure your own.

## Build from source

```bash
git clone https://github.com/Bifurc/bifurc.git
cd bifurc
cargo dev:engine   # the engine, in this terminal; then, in another terminal:
cargo dev:ui
```

Per-OS dependencies, the `.env` file and the packaging targets are in [docs/building.md](docs/building.md). The
developer docs are in [docs/](docs/); the user documentation is on [bifurc.github.io/docs](https://bifurc.github.io/docs).

Bifurc has no analytics or telemetry. On its own it only asks GitHub for a newer release once a day (you can turn
that off in Settings) and talks to GitHub when you sign in to sync.

```bash
cargo test --workspace --locked
```

## Support Bifurc

Bifurc is free and maintained by one person. If it saves you time:

- [Ko-fi](https://ko-fi.com/codewrath)
- [GitHub Sponsors](https://github.com/sponsors/HarshalKudale)
- star the repo, and tell a friend

## Contributing, security, license

- **Contributing:** read [CONTRIBUTING.md](CONTRIBUTING.md). Contributions need a signed [CLA](CLA.md). Vaults are in beta, so please
  don't open feature PRs for them yet.
- **Security:** report vulnerabilities privately, see [SECURITY.md](SECURITY.md).
- **License:** [GNU Affero General Public License 3.0 or later](LICENSE), with an attribution term. In plain words:
  - Anyone, people and companies alike, may use Bifurc for free, change it and share it.
  - If you share a changed version, or run one for others over a network, you must publish its source under the
    AGPL too.
  - Keep the credit "Bifurc, created by Harshal Kudale" in the About and Licenses screens and in the README.
  - The Bifurc name and logo are covered by [TRADEMARKS.md](TRADEMARKS.md): a fork you distribute needs its own
    name.

### Using Bifurc at your company?

You don't need permission. We'd still love to hear about it: tell us through the
[contact form](https://bifurc.github.io/contact), and with your OK we'll list you under "Used by".

If the AGPL doesn't work for your organization, for example because your policy doesn't allow AGPL software or
you want to ship a changed version without publishing its source, ask through the same form for a separate
license. Paying for it is up to you.

**Contact:** open an [issue](https://github.com/Bifurc/bifurc/issues), or use the [contact form](https://bifurc.github.io/contact). There is no email address.
