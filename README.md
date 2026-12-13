# trc-core

The shared core of [Tray Remote Control](https://github.com/sultanov-solutions/tray-remote-control)
and its [Android app](https://github.com/sultanov-solutions/tray-remote-control-android).

Pure Rust, no processes and no network: the apps run `ssh`, `kubectl` or their own SSH client and
use this crate for everything both of them need to agree on.

| Module | What |
|---|---|
| `config` | The settings file `tray-remote-control.json` → `Config`; every value is validated, problems are explained, bad entries are skipped. |
| `poll` | The shell script run on a machine per poll and the parser of its answer (system, services, interfaces, Docker). |
| `lang` | Texts: `t`, `tr!`, languages from JSON, `extend` for the app's own texts, `load_dir` for user files. `lang/` holds the shared texts. |
| `files` | File scripts (paths go on stdin), listing parser, guarded tar unpacking, progress. |
| `kube` | Kubernetes name checks, glob filters, pod parsing and status, pod console script. |
| `ssh_text` | ssh error texts: first line, dropped connection, plain explanation. |
| `pair` | Settings transfer to the phone by QR: Argon2id + AES-256-GCM. |

## Use

```toml
trc-core = { git = "https://github.com/sultanov-solutions/trc-core", tag = "core-v0.1.0" }
```

## Changes

Both apps depend on a tag. A change here must pass the tests of the core and of both apps before
a new `core-vX.Y.Z` tag; a breaking change raises the minor version. See [CHANGELOG.md](CHANGELOG.md).

## License

MIT, see [LICENSE](LICENSE).
