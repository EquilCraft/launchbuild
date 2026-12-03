# EquilCraft launcher

This repository builds the EquilCraft launcher and its prestarter, the small
program players download from the site, which installs the launcher, keeps it
up to date and starts it. Both are built from
[equilauncher](https://github.com/EquilCraft/equilauncher), kept here as the
submodule `equilauncher/`; the repository was made from its
`templates/launcher`.

```
launcher.toml           settings and branding, compiled into both programs
branding/               logo, backlight and tray icon
src/main.rs             the launcher: Launcher::new(..).run()
prestarter/             the prestarter, a Cargo workspace of its own
build.rs                checks launcher.toml and compiles it in
Cargo.lock              the lock of the launcher (prestarter/ has its own)
rust-toolchain.toml     the Rust of the pinned equilauncher
.cargo/config.toml      links the C runtime into the Windows programs
.github/workflows/      the release build
equilauncher/           git submodule, pinned to one commit
```

## How a release happens

1. A push to `master`, or a manual run (Actions, Release, Run workflow), runs
   `.github/workflows/release.yml`. It builds the launcher and the prestarter
   for Windows x86_64, macOS arm64 and x86_64, Linux x86_64 and arm64 (plain
   binaries and AppImages) and FreeBSD x86_64. The build number `EQUIL_BUILD`
   is the run number. The run uploads `release-<os>-<arch>`,
   `release-artifacts` (`artifacts.txt`, one `KIND:OS:ARCH=ARTIFACT/FILE` per
   line) and `prestarter-downloads`.
2. The workflow publishes nothing: the variable `EQUIL_STORAGE` stays unset
   and the repository holds no secrets. When the run succeeds, a webhook of
   this repository tells the production backend. The server downloads the
   artifacts, builds `equil-publisher` at the run's equilauncher commit and
   publishes the release with the signing key, which never leaves the server.
   See equilbackend `docs/deploy.md`, "Launcher releases" and "Rolling back a
   launcher release".
3. Players get the new launcher at the next start of the prestarter; the
   site's download page offers the new prestarter.

The server relies on the workflow path `.github/workflows/release.yml`, the
branch `master`, the submodule path `equilauncher`, the artifact
`release-artifacts` and the build number being the run number: change none of
them without changing equilbackend `deploy/launcher-publish.sh`. A re-run of a
published run is not published again; push or start the workflow for a new
number. The template's description of the workflow, with the code signing
secrets (all optional, none set), is `equilauncher/templates/launcher/RELEASE.md`.

## The signing key

`public_keys` in `launcher.toml` must contain the public half of the
production signing key. The launcher and the prestarter trust only the keys
they were built with and refuse a release signed by any other key: a build
without the production key installs nothing for players, and a launcher that
does not know the signing key can never update again, only be installed anew
by hand. To rotate the key, first release a build that lists both keys, and
only then sign with the new one.

The same keys verify the manifests of the game clients. Sign the clients with
this key, or add the clients' key here and release that build before the first
client is published.

## Building locally

`rustup show` installs the toolchain; on Linux, GPUI needs the system
libraries of the `apt-get install` line in
`equilauncher/.github/workflows/ci.yml`. The first build takes several
minutes.

```sh
git submodule update --init
EQUIL_BUILD=1 cargo build --release           # target/release/equilcraft-launcher
(cd prestarter && cargo build --release)      # prestarter/target/release/EquilCraft
cargo clippy --workspace --all-targets -- -D warnings
(cd prestarter && cargo clippy --all-targets -- -D warnings)
```

A local build talks to the production backend and trusts only the production
key. To try one against the demo backend (`equil-publisher serve --memory`),
follow `equilauncher/templates/launcher/README.md` with a throwaway key and a
local `backend_url`, and do not commit those changes.

## Settings and branding

Every key of `launcher.toml` is commented in the file and explained in
`equilauncher/docs/en/guides/launcher.md`. Edit it and push: the next release
carries the change. `build.rs` checks the file and the files it names; a bad
value stops the build and names the key, and an unknown key is a warning in
the build log. Never change `project_name`: it names the players' data
directory, so a new name logs every player out and downloads every game again.

The branding comes from the site:

- `gold`: the site's accent, `--primary` in equilbackend `assets/css/tokens.css`.
- `branding/logo.svg`: the site's `priv/static/images/logo.svg`, made drawable
  by resvg, which the launcher uses (the comment in the file says how).
- `branding/backlight.png`: EquilCraft's glow `ui_logo_glow.png`, the one the
  launcher's design was made with
  (`equilauncher/docs/superpowers/specs/2026-11-24-gui-mockups/assets/`). The
  original is 300 px; it is scaled to 800 px with Lanczos in premultiplied
  alpha, so the build never enlarges it. A larger original would be sharper.
- `branding/tray.png`: the gem of the site's logo, rendered at 64 px. The
  workflow also packs this file as the icon of the Linux AppImages.

The macOS bundle identifier of the prestarter app is `BUNDLE_ID` in the
workflow.

## Program names

The prestarter is `EquilCraft` (`EquilCraft.exe` on Windows), the file players
download from the site, and the launcher it installs is `equilcraft-launcher`.
The names are the `[[bin]]` names of `prestarter/Cargo.toml` and `Cargo.toml`
and must equal `PRESTARTER_BIN` and `LAUNCHER_BIN` of the workflow, which
name every file of a release: `artifacts.txt`, the AppImages and their desktop
entries, the macOS `EquilCraft.app` and `prestarter-downloads`. A later rename
is possible (the prestarter replaces a launcher of another name), but players
keep the prestarter under the name they downloaded.

## Updating equilauncher

Pin only commits that are on GitHub: the server fetches the pinned commit to
build the publisher.

1. Move the submodule: `git -C equilauncher fetch`, then
   `git -C equilauncher checkout <tag or commit>`, then `git add equilauncher`.
2. From the new equilauncher, copy the `[patch.crates-io]` entries of its root
   `Cargo.toml` into `Cargo.toml`, its `rust-toolchain.toml` over ours, and its
   `Cargo.lock` and `prestarter/Cargo.lock` over ours. The next build trims the
   locks to this project and keeps the versions equilauncher was tested with.
3. Read its `CHANGELOG.md`, check `launcher.toml` against the guide (the build
   warns about keys it does not know), and compare the template with what was
   taken from it: `git -C equilauncher diff <old>..<new> -- templates/launcher`.
4. The launcher and the backend must speak exactly the same spec version. If
   the new equilauncher changes it, update equilbackend first.
5. Build and check locally, commit, push: that is a new release.

## Plugins

A plugin is a Rust crate compiled into the launcher. The hooks and screens are
in `equilauncher/docs/en/guides/plugins.md`, and
`equilauncher/templates/launcher/plugins/example` is a sample. To add one:

1. Make the crate in `plugins/<name>/`, with the package fields taken from the
   workspace (`version.workspace = true` and so on, as the root package does)
   and the dependency `equilauncher.workspace = true`.
2. Add `<name> = { path = "plugins/<name>" }` to `[dependencies]` of
   `Cargo.toml`; that makes it a member of the workspace.
3. Add its `.plugin(..)` to `Launcher::new(..)` in `src/main.rs`.

Texts that players see are in Russian.

## License

The code is GPL-3.0-only, like equilauncher. The EquilCraft name and the files
of `branding/` belong to EquilCraft and are not covered by it.
