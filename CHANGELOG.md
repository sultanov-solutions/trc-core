# Changelog

## [Unreleased]

## [0.10.0]

- `args` on a quick-links program (`Program::args`): launch parameters as one command-line string, cleaned to one line, up to 500 characters. A struct literal of `Program` needs `args`. A path in quotes followed by parameters gets the problem `config.programs_v1_args_apart` instead of the generic one. Programs are not sent to the phone.

## [0.9.0]

- `groups` on a machine (`Machine::groups`): the order of the groups inside it; groups not named there follow in order of first appearance. A struct literal of `Machine` needs `groups`. The phone app can ignore it.

## [0.8.0]

- `group` on a service, tunnel and command (`Service::group`, `Tunnel::group`, `Cmd::group`): a submenu inside the machine, shared by all three kinds. New public fields: struct literals of these types need `group`. The phone app can ignore it.
- `icon` on a service (`Service::icon`, `Service::image`) and a picture as `icon` of a command (`Cmd::image`): a sign name from `ICONS` or the full path to a picture (.ico, .png, .svg) or a file with icons, like `icon` of a program. The phone app can ignore `image`.

## [0.7.0]

- `terminal_tabs` (`Config::terminal_tabs`: `machine`, `one`, `off`); `terminal_args` without `{command}` add to the known arguments of the terminal, and `{command_line}` puts the command as one string. The phone app can ignore them.

## [0.6.0]

- `prod` on a machine (`Machine::prod`): a production machine; the tray asks before risky actions on it and marks it in the menu. The phone app can use or ignore it.

## [0.5.0]

- `terminal` and `terminal_args` settings (`Config::terminal`, `Config::terminal_args`): the terminal program of the tray; args must contain exactly one `{command}`, no `"` or `%`. The phone app can ignore them.
- `poll::Status::conn_ip`: the machine's address the ssh connection came to (`$SSH_CONNECTION`).

## [0.4.0]

- Quick links have groups: `Config::quick: Vec<QuickLink>` (`QuickLink { group, what: Quick }`); a site may be written as `{"site": "machine/site", "group": "..."}`, a program takes `"group"`.

## [0.3.0]

- `quick` is one list of sites and programs in any order: `Config::quick: Vec<Quick>` (`Quick::Site(machine, site)`, `Quick::Program(Program)`); `Config::programs` is gone. A top-level `"programs": [...]` is still read and appended.

## [0.2.1]

- `programs`: `icon` also takes files with icons (.exe, .dll, .icl, .cpl, .lnk, .mun, .icns, .app) and `file,number`; `config::icon_source` splits the number off.

## [0.2.0]

- `programs`: programs of this computer for the quick links (`Config::programs`, `Program { label, path, icon }`); the phone app can ignore them.

## [0.1.0]

- The shared code of Tray Remote Control 0.8.0 and its Android app in one crate: `config`, `poll`, `lang` (shared texts), `files`, `kube`, `ssh_text`, `pair`.
- `lang::extend` texts now survive `lang::load_dir`.
