<!-- markdownlint-disable MD033 -->
<!-- markdownlint-disable MD041 -->

<div align="center">
  <img src="packaging/archlinux/src/usr/share/icons/hicolor/scalable/apps/argvus-ferret.svg" width="160" alt="ARGVUS Ferret logo">
  <h1>ARGVUS Ferret</h1>
</div>

<div align="center">

[![CI](https://github.com/argvus/argvus-ferret/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/argvus/argvus-ferret/actions/workflows/ci.yml)
[![Release](https://github.com/argvus/argvus-ferret/actions/workflows/release.yml/badge.svg)](https://github.com/argvus/argvus-ferret/actions/workflows/release.yml)
[![License: GPL-3.0-only](https://img.shields.io/github/license/argvus/argvus-ferret)](./LICENSE)
[![Rust 1.100+](https://img.shields.io/badge/Rust-1.100%2B-orange?logo=rust)](https://www.rust-lang.org/)
[![Platform: Arch Linux](https://img.shields.io/badge/platform-Arch%20Linux-1793D1?logo=archlinux&logoColor=white)](https://archlinux.org/)
[![Pull requests](https://img.shields.io/github/issues-pr/argvus/argvus-ferret)](https://github.com/argvus/argvus-ferret/pulls)
[![Issues](https://img.shields.io/github/issues/argvus/argvus-ferret)](https://github.com/argvus/argvus-ferret/issues)
[![Last commit](https://img.shields.io/github/last-commit/argvus/argvus-ferret)](https://github.com/argvus/argvus-ferret/commits/main)
[![Docs](https://img.shields.io/badge/docs-user%20guide-blue)](docs/en/index.md)

</div>

<div align="center">

**Terminal coding agent for local language models, with GGUF files (llama.cpp) and Ollama.**

ARGVUS Ferret is a chat application for the terminal. It runs GGUF models with
llama.cpp and models installed in Ollama. Chat talks to the model only. Plan
reads the project and answers with a plan. Build changes files and runs commands
under a permission level, with commands in a Bubblewrap sandbox. Inference stays
on your computer: Ferret talks to the runtimes only through the loopback
interface and rejects Ollama cloud models.

The user documentation is in [docs/en/index.md](docs/en/index.md).

</div>

---

## Install

Ferret is installed with the optional AI agents package, which depends on it:

```sh
sudo pacman -S argvus-ai
```

The `argvus-ferret` package provides the program, its desktop entry and its
translations. It depends on `argvus`, `llama-cpp`, `ollama` 0.40 or newer and
`bubblewrap`. The Vulkan backends `ggml-vulkan` and `ollama-vulkan` are optional.

## Usage

```sh
argvus ferret
argvus ferret --workspace /path/to/project
argvus ferret -p "Review the uncommitted changes" --agent reviewer --permission read-only
```

`argvus ferret` (also `argvus mind` and `argvus prompt`) starts
`/usr/lib/argvus/commands/ferret`. When that file is missing, the command stops
and shows how to install `argvus-ai`. Started outside a terminal, Ferret opens
itself in a terminal window.

## Build from source

Ferret uses the shared ARGVUS crates from the `argvus` checkout beside this
repository, so `../argvus` must exist. The toolchain is pinned in
`rust-toolchain.toml`.

```sh
make check
make build
make install
```

`make check` runs the shell lint, the format check, clippy and the tests.
`make build` creates the local package in `build/dist/`, or keeps the current one when nothing changed since the last build. See
[DEVELOPMENT.md](DEVELOPMENT.md) for the architecture and the release workflow.

## Workspace

```text
crates/
  core/       package argvus-ferret-core: engine (agent, tools, inference, history, settings)
  main/       package argvus-ferret: binary and terminal interface
packaging/
  archlinux/
    pkgbuilds/
      local/   package built from the current working tree
      remote/  package built from a version tag
    src/       Arch Linux filesystem tree for package-owned files
tools/sh/     local source archive and makepkg driver
```

## Installed files

- `/usr/lib/argvus/commands/ferret`: the program, started by `argvus ferret`.
- `/usr/share/applications/argvus-ferret.desktop`: the desktop entry.
- `/usr/share/icons/hicolor/scalable/apps/argvus-ferret*.svg`: the icons.
- `/usr/share/argvus/i18n/<locale>/ferret.json`: the translations.
- `/usr/share/doc/argvus-ferret/README.md` and `/usr/share/licenses/argvus-ferret/LICENSE`.

## Desktop package model

`argvus` is the master package of the ARGVUS desktop. `argvus-ferret` depends on
`argvus`, so installing it pulls in the desktop and no install order is required.
The `argvus` package does not contain Ferret and does not depend on its runtimes.

## Documentation

- [docs/en/index.md](docs/en/index.md): user guide
- [DEVELOPMENT.md](DEVELOPMENT.md): build, architecture, validation, releases
- [CONTRIBUTING.md](CONTRIBUTING.md): how to contribute
- [SECURITY.md](SECURITY.md): reporting vulnerabilities

## License

SPDX: `GPL-3.0-only`. See [LICENSE](LICENSE).
