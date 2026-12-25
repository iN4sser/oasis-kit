# Updates

[العربية](../ar/updates.md)

## For everyone

Oasis Kit looks for a new version when it opens. When there is one, a window shows the new version and what changed. Press the update button, and the app downloads it, checks it, installs it and opens again. Your settings and files stay as they are.

- To check yourself, open *Settings, Updates* and press **Check now**.
- To stop the automatic check, clear the box in the same place.
- The Debian package is updated by you. The app shows the news and opens the download page.

Each update carries a signature that only the project owner can make. If a file was changed on the way, Oasis Kit refuses it.

## Publishing a new version

This part is for whoever maintains the repository.

1. Change `version` near the top of `Cargo.toml`, for example to `0.2.0`, and run `cargo check` so that `Cargo.lock` follows.
2. Add a section named `## 0.2.0` to `CHANGELOG.md`. People read this text inside the app before they update.
3. Commit and push to `main`.
4. On GitHub open *Actions, Release, Run workflow*, tick **Publish this version for everyone** and press the button. Pushing a tag named `v0.2.0` does the same.

5. GitHub builds the installers for the three systems, signs them, and publishes the release when all three are ready. Installed copies find it the next time they open.

### The signing key

The release workflow reads the key from a repository secret named `TAURI_SIGNING_PRIVATE_KEY`, in *Settings, Secrets and variables, Actions*. Keep a second copy somewhere safe, such as a password manager. If the key is lost, installed copies cannot accept any later update, and people would have to download the app again by hand. Never put the key in the repository.

Updates need a public repository, because the app reads the release page without signing in.
