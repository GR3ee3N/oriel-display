# Developing Oriel display

Oriel display (`vfs.oriel.display`) is a binary Kodi VFS add-on written in Rust. It draws dma-buf frames from any process that speaks its socket protocol.

Its Kodi windows share one imported surface through a `renderaddon` control: `browse` draws frames over black & centers an optional startup mark until the client reports its first frame, `player` overlays frames on Kodi's fullscreen video, and `pip` draws frames around & over a video scaled into a rectangle the client picks. Two abstract Linux `SOCK_SEQPACKET` sockets connect the add-on to its clients: `oriel-display` receives dma-buf imports & frame submissions from the renderer, and `oriel-display-control` lets an app's Kodi side open or close windows & receive remote actions. [docs/protocol.md](docs/protocol.md) specifies both protocols.

## Layout

One Cargo workspace, plus Kodi skin files & build scripts:

- `crates/addon`: the display implementation (`libvfs_oriel_display.so`). `lib.rs` registers Kodi hooks & `orieldisplay://` debug URLs, `windows.rs` manages the `browse`, `player` & `pip` windows and remote key routing, `surface.rs` & `gl.rs` import dma-bufs as EGLImages and draw them in Kodi's GL context, `producer.rs` & `book.rs` serve the producer socket & track frame replies, `control.rs` serves JSON control packets, `sockets.rs` handles abstract `SOCK_SEQPACKET` listeners, `pacing.rs` paces `browse` frames against DRM vblank, `stats.rs` logs 10 s frame stats & `kodi.rs` wraps Kodi's C callbacks.
- `crates/loader`: the thin library Kodi loads as `vfs.oriel.display.so`. Kodi window callbacks can outlive add-on unload, so the loader opens `lib/oriel-display-<build>.so` with `RTLD_NODELETE` & forwards `ADDON_Create`, `ADDON_GetTypeVersion` and `ADDON_GetTypeMinVersion`. Each build gets a 12-character SHA-256 suffix so updates load fresh code without colliding with a previously mapped library.
- `crates/protocol`: `#![no_std]` crate (`oriel-display-protocol`) defining the 64-byte producer wire format, socket names & protocol versions.
- `crates/kodi-sys`: bindgen bindings to CoreELEC's Kodi add-on dev-kit headers (`wrapper.h`, `src/bindings.rs`).
- `addon/`: `addon.xml` template & the 1080i skin XML for `browse` & `player`; `windows.rs` writes the `pip` XML on the box.
- `build/`: the scripts that run in the build container, plus the pins in `versions.env` & the box's library limits in `box.env`.
- `tools/`: the commands you run, and the box helpers `control.py` & `enable.py`.
- `tests/`: Python unit tests for the protocol spec, packaging, staging & library checks.

## Build

Docker on Linux (`x86_64` or `arm64`) or a Mac with Apple silicon, with `flock` installed (`brew install flock` on macOS):

```sh
tools/check.sh
tools/build.sh
```

`build/container.sh` builds the Debian snapshot container (`DEBIAN_SNAPSHOT` in `build/versions.env`) & runs it as the calling user; on `x86_64` it cross-compiles for `aarch64-unknown-linux-gnu`. Rust & Cargo caches live in `.cache/`, using the toolchain `rust-toolchain.toml` pins. `build/devkit.sh` fetches Kodi's add-on dev-kit headers at `KODI_DEVKIT_REF` from `build/versions.env` into `.cache/devkit/` & writes Kodi's API minimums into `addon.xml`.

Before compiling, `build/compile.sh` regenerates bindings from the pinned dev-kit & stops if they differ from `crates/kodi-sys/src/bindings.rs`. Run `tools/bindgen.sh` whenever `KODI_DEVKIT_REF` or `crates/kodi-sys/wrapper.h` changes. After linking, `build/check-library.py` checks both `.so` files against `build/box.env`, rejecting foreign shared libraries, missing Kodi entry points, or symbol versions newer than CoreELEC 22's C/C++ runtime.

The build stages the add-on in `.cache/runtime/vfs.oriel.display/` & a standalone `oriel-display-protocol` crate in `.cache/runtime/protocol/`. Set `DISPLAY_DEV` to that staged protocol folder when building [Oriel](https://github.com/GR3ee3N/Oriel) (or another producer) against local display changes.

Run `tools/check.sh` before committing. It runs ShellCheck, the Python unit tests, `cargo fmt`, Clippy & `cargo test` in the build container. Rendering, vblank pacing & Kodi window behavior need testing on a box.

`VERSION` in `build/versions.env` sets the add-on & release version.

## Release

Bump `VERSION` in `build/versions.env` & commit. From a clean working tree, with the GitHub CLI (`gh`) authenticated for `GR3ee3N/oriel-display`, run:

```sh
tools/release.sh "Release notes"
```

The script checks & builds the committed tree, vendors Cargo dependencies, and packages `.cache/release/files/`: `vfs.oriel.display-<version>.zip`, `oriel-display-<version>-protocol.tar.xz`, `oriel-display-<version>-sources.tar.xz`, `addons.xml` for Kodi's repository add-on & SHA-256 checksums for each file. Then it tags `v<version>` & drafts a GitHub release. Kodi sees it once you publish the draft.

## Run on a box

```sh
BOX=root@YOUR_BOX_ADDRESS tools/deploy.sh
```

Deployment needs SSH, rsync & Kodi's JSON-RPC TCP service on port 9090. `tools/deploy.sh` syncs `.cache/runtime/vfs.oriel.display/` to `/storage/.kodi/addons/vfs.oriel.display/`, refreshes Kodi's add-on list & runs `tools/enable.py --reload` on the box. Reloading disables & reenables the add-on, closing any open windows so Kodi loads the new build.

On the box, `tools/control.py` drives the control socket directly for window & key testing:

```sh
python3 tools/control.py open-browse wait=5 close-browse wait=1
```

Requesting an `orieldisplay://` file through Python's `xbmcvfs.exists` or JSON-RPC's `Files.GetFileDetails` flips a debug switch. Keep the trailing `/go`, so Kodi treats it as a file:

- `orieldisplay://pattern-1/go` / `pattern-0/go`: draw a built-in test pattern or producer frames.
- `orieldisplay://dirty-1/go` / `dirty-0/go`: redraw every GUI frame or only when a frame updates.
- `orieldisplay://timing-1/go` / `timing-0/go`: enable or disable GPU draw timing (`EXT_disjoint_timer_query`).
- `orieldisplay://pacing-0/go` / `pacing-1/go`: disable or enable browse vblank pacing.

The add-on writes lifecycle & error messages to Kodi's log (`/storage/.kodi/temp/kodi.log`), & logs frame statistics every 10 s when Kodi debug logging is enabled.

## License

Oriel display is licensed under the GNU General Public License, version 3 or later (`LICENSE`). Release ZIPs carry that license as `LICENSE.txt`, a link to the matching source archive in `SOURCE.txt`, and `THIRD-PARTY-NOTICES.txt` alongside `LICENSES/`: Rust's standard library, the vendored Cargo crates & Kodi's add-on dev-kit headers (`GPL-2.0-or-later`) from CoreELEC's Kodi at `KODI_DEVKIT_REF`.
