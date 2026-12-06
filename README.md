# ARGVUS Ferret

Terminal coding agent for local language models, with GGUF files (llama.cpp) and Ollama.

[![CI](https://github.com/argvus/argvus-ferret/actions/workflows/ci.yml/badge.svg)](https://github.com/argvus/argvus-ferret/actions/workflows/ci.yml)
[![Release](https://github.com/argvus/argvus-ferret/actions/workflows/release.yml/badge.svg)](https://github.com/argvus/argvus-ferret/actions/workflows/release.yml)
[![License](https://img.shields.io/badge/License-GPL--3.0-blue.svg)](LICENSE)

ARGVUS Ferret is a chat application for the terminal. It runs GGUF models with
llama.cpp and models installed in Ollama. Chat talks to the model only. Plan
reads the project and answers with a plan. Build changes files and runs commands
under a permission level, with commands in a Bubblewrap sandbox. Inference stays
on your computer: Ferret talks to the runtimes only through the loopback
interface and rejects Ollama cloud models.

The user documentation is in [docs/en/index.md](docs/en/index.md).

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
`make build` creates the local package in `build/dist/`. See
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
