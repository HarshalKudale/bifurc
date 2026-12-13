# Releasing

1. Bump the version on the release branch (`[workspace.package].version` in `Cargo.toml`, then `cargo update -w`), and merge to `master`.
2. Run **Release** (Actions) from `master` with the version and a title. It builds Windows, Linux and macOS and
   attaches everything to a **draft** release, with `SHA256SUMS.txt` and build provenance. The job needs the
   `release` environment's approval.
3. Run **Microsoft Store** (Actions) from `master` with the tag (`v<v>`). It takes
   `Bifurc-<v>-UNSIGNED-for-store-upload.msix` from the draft, checks its name and version, and submits it to the
   Store. The job needs the `msstore` environment's approval. Tick **draft_only** to stop at a draft submission that you
   finish in Partner Center. Without the workflow set up, download the file and submit it in Partner Center by hand.
4. Delete that asset from the draft: `gh release delete-asset v<v> Bifurc-<v>-UNSIGNED-for-store-upload.msix -y`.
5. Publish the draft. macOS and Linux users get it right away; **don't wait for the Store.**
6. In `bifurc-studio` (the private website repo), run **Publish release** with the tag and a summary. It writes
   `stable.json` and the site's version file and opens a PR.
7. Once Store certification is done and the update is live:
   1. Download the signed package by hand from store.rg-adguard.net (product id `9NCB4FDZZQPV`, ring Retail).
   2. Run `scripts/attach-signed-msix.ps1 -Tag v<v> -Path <file>`. It checks the signature, name and version
      first.
   3. Run **Publish release** again with `store_version=<v>`.

`winget download --source msstore` was tried: it needs a Microsoft Entra ID sign-in with an administrator role,
so the package is downloaded by hand instead.

Verify a download:

```
sha256sum -c SHA256SUMS.txt --ignore-missing
gh attestation verify <file> --repo HarshalKudale/bifurc
```

## Microsoft Store workflow: one-time setup

The **Microsoft Store** workflow never runs by itself. It signs in to Partner Center with a Microsoft Entra app.

1. In Partner Center, open **Account settings → User management → Microsoft Entra applications**, and add (or create)
   an app with the **Manager** role. Open the app: it shows the **Tenant ID** and **Client ID**. Click **Add new key**
   and copy the key right away (it is shown once); that is the client secret. Note when the key expires.
2. Your **Seller ID** is under **Account settings → Legal info → Developer**.
3. In GitHub, **Settings → Environments → New environment** named `msstore`:
   - **Required reviewers:** you.
   - **Deployment branches and tags:** selected branches, `master` only.
   - **Environment secrets:**

     | Secret | Value |
     | --- | --- |
     | `PARTNER_CENTER_TENANT_ID` | Tenant ID |
     | `PARTNER_CENTER_CLIENT_ID` | Client ID |
     | `PARTNER_CENTER_CLIENT_SECRET` | The key from step 1 |
     | `PARTNER_CENTER_SELLER_ID` | Seller ID |

   Keep them environment secrets, not repository secrets: a repository secret is readable by any workflow run from a
   branch in this repository, while an environment secret only reaches a job that `master` runs and you approve.
4. When the key expires, create a new one in Partner Center and replace `PARTNER_CENTER_CLIENT_SECRET`.

The Store product id (`9NCB4FDZZQPV`) and the Store CLI version are set at the top of
`.github/workflows/msstore.yml`.

## Secrets and pull requests

- CI runs on `pull_request`, never `pull_request_target`, and nothing chains off it with `workflow_run`. A pull request
  from a fork gets no secrets and a read-only `GITHUB_TOKEN`, even if it edits a workflow.
- A pull request from a branch in this repository does get repository secrets, so only people with write access can
  reach them. Keep release secrets (`BIFURC_*`, `PARTNER_CENTER_*`) as environment secrets on `release` and
  `msstore`, with `master` as the only deployment branch and you as required reviewer.
- CI's `workflow-guard` job runs from the pull request's own copy of `ci.yml`, so a fork can edit it away. Treat it as
  a reminder for reviewers; the protection is that forks get no secrets, plus code-owner review.
- Caches written by a pull request stay scoped to that pull request and can't reach `master` or release builds.
- **Settings → Actions → General → Fork pull request workflows:** require approval for all external contributors, so
  nothing from a fork runs until you look at it.
