# Releasing

1. Bump the version on a branch (`[workspace.package].version` in `Cargo.toml`, then `cargo update -w`), add the
   release to the website's changelog (`src/lib/changelog.ts` in `Bifurc/bifurc.github.io`), and merge both.
2. Run **Release** (Actions) from `master` with the version and a title. It builds Windows, Linux and macOS and
   attaches everything to a **draft** release: the files, `SHA256SUMS.txt`, build provenance, the update manifest
   `stable.json` and `install.sh`. The job needs the `release` environment's approval.
3. Download `Bifurc-<v>-UNSIGNED-for-store-upload.msix` from the draft and submit it in Partner Center.
4. Delete that asset from the draft: `gh release delete-asset v<v> Bifurc-<v>-UNSIGNED-for-store-upload.msix -y`.
5. Publish the draft. macOS, Linux and portable installs are offered it right away (they read the newest release's
   `stable.json`); **don't wait for the Store.**
6. Run the website's **Deploy** workflow, so the site shows the new version and older installs get the new manifest
   (see [update-manifest.md](update-manifest.md)). It also runs once a day on its own.
7. Once Store certification is done and the update is live:
   1. Download the signed package by hand from store.rg-adguard.net (product id `9NCB4FDZZQPV`, ring Retail).
   2. Run `scripts/attach-signed-msix.ps1 -Tag v<v> -Path <file>`. It checks the signature, name and version
      first.
   3. Run **Store channel** with the version, so Store and winget installs are offered it.

`winget download --source msstore` was tried: it needs a Microsoft Entra ID sign-in with an administrator role,
so the package is downloaded by hand instead.

Verify a download:

```
sha256sum -c SHA256SUMS.txt --ignore-missing
gh attestation verify <file> --repo Bifurc/bifurc
```

Releases up to 0.7.0 were built before the repository moved from `HarshalKudale/bifurc`; verify those with
`--repo HarshalKudale/bifurc`.
