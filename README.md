# port-plugins

Store plugins for PORT, the terminal emulator written in Blood. Each plugin is
a self-contained Blood package in its own folder: `port plugin add` clones this
repo, builds the package folder on its own, installs the binary and enables it;
PORT's config watcher then reconciles externals live (start/stop/reconfigure and
appearance recomposition without restarting the terminal).

## Plugins

| Folder | What it does |
| :--- | :--- |
| `plugins/transparency/` | Window background opacity (`opacity` config, default 0.85) so Wayland compositors show the desktop behind the terminal. |
| `plugins/font/` | Terminal font family and size from config. |
| `plugins/font-zoom/` | Font size owned by the plugin: `Ctrl+=` / `Ctrl+-` / `Ctrl+0` (configurable), with min/max clamping. |

Every package folder carries everything it needs: `package.blood`,
`workspace.blood` (toolchain pin, currently 0.0.30), `src/*.blood`, the
installer manifest `Cargo.toml` (read by `port plugin add`; not a Rust crate),
and the `port_plugin_sdk` SDK vendored under `vendor/` — vendored inside each
package because the installer copies the package on its own.

## Install

From any machine with `port` and `blood` on PATH:

```sh
port plugin add https://github.com/loonbac/port-plugins#plugins/transparency
port plugin add https://github.com/loonbac/port-plugins#plugins/font
port plugin add https://github.com/loonbac/port-plugins#plugins/font-zoom
```

(The URL-path form `https://github.com/loonbac/port-plugins/plugins/<id>` works
too. The `owner/repo#...` shorthand without scheme does not: the installer
passes the base straight to `git clone`.)

## Development

Inside each package folder, with the pinned toolchain (`blood` switches to it
automatically from `workspace.blood`):

```sh
blood test     # plugin tests + vendored SDK tests
blood check    # typecheck
blood lint     # lint (advice only in the verbatim vendor copy)
blood build --release -o target/release/<id>
```

History: the pre-Blood Rust plugins (in-process GPUI plugins and the
`port-herdr` CLI) were removed once PORT became a Blood terminal; they remain
in git history (see `odd/tasks/` for the migration record).
