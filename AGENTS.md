# trc-core: notes for agents

- Pure code only: std, serde_json, sys-locale, tar and the crypto crates of `pair`. No processes,
  no network, no UI, no uniffi, no russh. Code that runs something belongs to the apps.
- Two consumers: tray-remote-control (desktop) and tray-remote-control-android. Before a new
  `core-vX.Y.Z` tag, both build and pass their tests against the commit; the other app's session is
  told about any change that could break it. Breaking change = new minor version.
- Texts: shared keys only (`config.*`, `files.*`, `kube.*`, `ssh.*`, `poll.*`, `pair.*`, `term.*`,
  `lang.*` and the few `app.*` the phone uses). App-only texts stay in the app and are added with
  `lang::extend`. `ru.json` and `en.json` have the same keys and placeholders.
- No personal data in the repo: no real IPs, host names or emails in tests and docs (`10.0.0.x`,
  `example.com`).
- Checks: `cargo test`, `cargo clippy --all-targets -- -D warnings`,
  `cargo check --target aarch64-linux-android`.
