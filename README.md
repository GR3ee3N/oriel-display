# Oriel display

**Draws dma-buf frames from external renderers inside Kodi's GUI on CoreELEC 22.**

Oriel display (`vfs.oriel.display`) imports GPU buffers from another process over a Unix socket and draws them in Kodi while browsing & over fullscreen video. Any renderer that exports dma-buf frames over its protocol works, including Flutter's Impeller, WPE WebKit & custom renderers. [Oriel, Dormer & Cupola](https://github.com/GR3ee3N/Oriel) use it to draw their UI in Kodi.

## Status

> [!WARNING]
> **Experimental software.** CoreELEC or Kodi updates can break it.

No support is provided.

## Hardware

Requires an Amlogic device with a Mali GPU running CoreELEC 22
(Kodi 22, 64-bit). Tested on:

- Ugoos AM9 Pro (S905X5M, Mali-G310)
- Ugoos AM6B+ (S922X, Mali-G52)

Other devices and CoreELEC versions have not been tested.

## Installation

Kodi installs Oriel display automatically when you install Oriel, Dormer or Cupola from the [Oriel repository](https://github.com/GR3ee3N/oriel-repository).

For manual installation, download `vfs.oriel.display-<version>.zip` from the [releases page](https://github.com/GR3ee3N/oriel-display/releases), then:

1. In Kodi, enable **Settings → System → Add-ons → Unknown sources**.
2. Go to **Add-ons → Install from zip file** and select the downloaded ZIP.

## Building from source

On macOS (Apple silicon) or Linux with Docker running and `flock` installed, run these commands from the repository root.

```sh
tools/check.sh
tools/build.sh
```

The add-on stages to `.cache/runtime/vfs.oriel.display/` and the standalone protocol crate to `.cache/runtime/protocol/`.

Replace `YOUR_BOX_ADDRESS` with your device's hostname or IP address to deploy and reload the add-on:

```sh
BOX=root@YOUR_BOX_ADDRESS tools/deploy.sh
```

See [DEVELOPMENT.md](DEVELOPMENT.md) for the code's layout, build checks, releases & box testing, and [docs/protocol.md](docs/protocol.md) for the producer and control socket protocols.
