# Changelog

## [Unreleased]

## [0.2.1]

- `programs`: `icon` also takes files with icons (.exe, .dll, .icl, .cpl, .lnk, .mun, .icns, .app) and `file,number`; `config::icon_source` splits the number off.

## [0.2.0]

- `programs`: programs of this computer for the quick links (`Config::programs`, `Program { label, path, icon }`); the phone app can ignore them.

## [0.1.0]

- The shared code of Tray Remote Control 0.8.0 and its Android app in one crate: `config`, `poll`, `lang` (shared texts), `files`, `kube`, `ssh_text`, `pair`.
- `lang::extend` texts now survive `lang::load_dir`.
