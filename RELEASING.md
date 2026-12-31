# Releasing LowKey

The version in the root Cargo.toml drives the app and its Windows resource. Keep gpu/Cargo.toml in sync. The build rejects mismatched executable versions. Run either binary with `--version` or select **?** above the score to see the installed app version.

## Local rehearsal

Use Windows x64, PowerShell 7.2+, Rust 1.99.0 with MSVC, VS C++ Build Tools, Windows SDK, Node 24, Chrome, curl and tar. Start from a clean checkout. Run these from the repository root.

```powershell
./scripts/build.ps1
./scripts/package.ps1 -Tag v0.1.0
```

Packaging runs the build checks again. It downloads missing dependencies into `target/distribution/cache`, verifies their SHA-256 values, and prepares the two ZIPs and SHA256SUMS.txt under `target/distribution/v0.1.0/`. The package test uses a disposable library and Chrome to import, play and reopen the sample. To recheck those ZIPs after running the build script, use `./scripts/test-release.ps1 -Directory target/distribution/v0.1.0 -Tag v0.1.0`. ZIP metadata can differ across builds. Compare checksums with the manifest from the same run.

## Prepare a draft

1. Update both Cargo version fields, regenerate each lockfile with Cargo, and add release notes to CHANGELOG.md. Review the dependency licenses and update dependencies.json only after verifying upstream content and hashes.
2. Merge to main. Wait for **Windows checks** on the exact commit. That workflow also runs on pull requests. The two optional local Rocksmith fixture tests are skipped in CI.
3. From a clean, up-to-date main branch, use a new version tag. Replace the example version for later releases.

```powershell
git tag -a v0.1.0 -m "LowKey 0.1.0"
git push origin v0.1.0
```

4. Watch **Draft Windows release**. Only the tag triggers packaging automatically. The package job builds and verifies the archives with read-only access. The separate draft job checks the tag still points at that commit, verifies checksums and attaches the two ZIPs and checksum file with the built-in GitHub token. No personal token is needed in Actions.
5. Review the [drafts](https://github.com/viperx77/LowKey/releases), edit generated notes and mark previews as pre-releases if appropriate. Publish manually after the checks below. Pushing a tag makes the source tag public even while binaries are in draft.

For a transient error, re-run the failed job in Actions or run `gh workflow run release.yml --ref v0.1.0` for an existing tag. The workflow refuses to overwrite an existing release. Inspect partial drafts before retrying. If code or dependencies change, make a new version and tag. Never move a published tag.

## Before publishing

- Verify the downloads using `Get-FileHash` and the attached SHA256SUMS.txt. Check the standard ZIP in a writable folder on a clean Windows x64 machine, including its launch, sample import, saved library and upgrade behavior.
- Test the add-on on a compatible NVIDIA system. Confirm the player reports CUDA rather than CPU fallback. The hosted check verifies the CUDA worker version and files, not GPU inference.
- Test the optional decoder with a local chart. No personal music, private settings, GPU drivers or Rocksmith files belong in a release.
- Review [third-party notices](THIRD-PARTY.md). Builds are unsigned. If introducing signing, sign before archiving and hashing, and keep signing credentials out of untrusted build jobs.
