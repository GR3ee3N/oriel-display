# Oriel display

**Draws another program's frames inside Kodi on CoreELEC 22.**

Oriel display (`vfs.oriel.display`) takes dma-buf frames from another process over a Unix socket & draws them in Kodi's GUI or over fullscreen video. Any renderer that speaks [its protocol](docs/protocol.md) works, such as Flutter's Impeller or WPE WebKit. The [Oriel apps](https://github.com/GR3ee3N/Oriel) draw their interface through it.

> [!WARNING]
> The add-on is experimental & comes without support. CoreELEC or Kodi
> updates can break it.

## Hardware

An Amlogic device with a Mali GPU running CoreELEC 22 (Kodi 22, 64-bit).
Tested on:

- Ugoos AM9 Pro (S905X5M, Mali-G310)
- Ugoos AM6B+ (S922X, Mali-G52)

## Installation

Kodi installs it with any app from the [Oriel repository](https://github.com/GR3ee3N/oriel-repository).

To install it by hand, download `vfs.oriel.display-<version>.zip` from the [releases page](https://github.com/GR3ee3N/oriel-display/releases), then:

1. In Kodi, enable **Settings → System → Add-ons → Unknown sources**.
2. Go to **Add-ons → Install from zip file** and select the downloaded ZIP.

## Building from source

On macOS (Apple silicon) or Linux with Docker running & `flock` installed:

```sh
tools/check.sh
tools/build.sh
```

The add-on lands in `.cache/runtime/vfs.oriel.display/`. To install & reload it, replace `YOUR_BOX_ADDRESS` with your device's hostname or IP address:

```sh
BOX=root@YOUR_BOX_ADDRESS tools/deploy.sh
```

[DEVELOPMENT.md](DEVELOPMENT.md) covers the code's layout, checks, releases & box testing.
