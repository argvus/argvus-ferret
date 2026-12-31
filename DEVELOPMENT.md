# Development

Guide for developers who want to build, test, package and publish ARGVUS Ferret
(part of the [ARGVUS](https://gitlab.com/argvus/) organization). It also describes
how the program is organized.

## Project layout

```text
.cargo/
  config.toml    cargo env: source i18n catalogs
crates/
  core/          package argvus-ferret-core (library argvus_ferret_core): engine
  main/          package argvus-ferret (binary argvus-ferret): terminal interface
packaging/
  archlinux/
    pkgbuilds/
      local/     PKGBUILD used for local builds (from the working tree)
      remote/    PKGBUILD used by GitHub Actions (release built from a tag)
    src/         Arch Linux filesystem tree for package-owned files
      usr/share/argvus/i18n/<locale>/ferret.json   translations
      usr/share/applications/argvus-ferret.desktop
      usr/share/icons/hicolor/scalable/apps/argvus-ferret*.svg
tools/
  sh/
    pkgbuild_local.sh   source archive and makepkg driver (make package)
    sync-skeleton.sh    checks the packaging files against the skeleton (make validate)
build/         build outputs (git-ignored)
  artifacts/   source .tar.gz + src/ + pkg/ (kept for inspection)
  dist/        final .pkg.tar.zst (ready to install / publish)
.github/workflows/
  ci.yml       Rust checks, PKGBUILD validation, local package, cspell (push/PR)
  release.yml  build and publish request to orbitbits/packaging (tags v*)
.gitlab-ci.yml  GitLab pipeline, includes orbitbits/packaging
```

## Desktop package model

The package depends on `argvus` (the master package) in `depends=()`. Installing
Ferret then brings in the desktop, and no install order is required. The `argvus`
package does not contain Ferret: it provides only the `argvus ferret` route (see
[Architecture](#architecture)). The runtimes Ferret needs are dependencies of this
package: `llama-cpp`, `ollama` (0.40 or newer) and `bubblewrap`. The package
`argvus-ai` depends on `argvus-ferret`, so installing `argvus-ai` installs Ferret.

## Prerequisites (development machine)

Arch-based system with `make`, `git`, `cargo`, `gnupg` and the `base-devel`
group.

```sh
sudo pacman -S --needed base-devel cargo git gnupg make pacman-contrib shellcheck
```

- `pacman-contrib` provides `updpkgsums` (regenerates PKGBUILD checksums).
- `shellcheck` is used to validate `pkgbuild_local.sh` and the shell scripts.
- The Rust toolchain is pinned in `rust-toolchain.toml` (1.100.1 with clippy and
  rustfmt). With `rustup` installed, the toolchain is fetched on first use.
- **The `argvus` checkout must sit beside this repository.** The crates use the
  shared ARGVUS crates by path (`argvus-config`, `argvus-i18n-core`,
  `argvus-theme`, `argvus-tui`) from `../argvus/crates`. Both the local build and
  `cargo` fail when `../argvus/Cargo.toml` is missing:

  ```text
  ../argvus/
  argvus-ferret/
  ```

- Optional: `namcap` (package linting) and `git-cliff` (changelog generation,
  `make changelog`). Spellchecking runs in CI with cspell (`cspell.json`).

## Local build

```sh
make check
make package
```

`make check` runs the shell lint, the format check, clippy with warnings denied and
the tests.

`make package` (also `make build`) first asks `tools/sh/pkgbuild_local.sh --up-to-date` whether the package is current. It compares a fingerprint of the project sources, the `../argvus` checkout the crates use (its `docs/`, `tools/`, `build/`, `target/` and `.git`, among others, are left out), the build script, the makepkg configuration, the Rust toolchain and the `CARGO_*`/`RUST*` environment with the last build recorded in `build/artifacts/<pkgname>-<pkgver>.inputs`. When nothing changed and the package is still in `build/dist/`, neither `make check` nor makepkg runs. Otherwise `make check` runs first. `make build FORCE=1`, `MAKEPKG_FLAGS` or extra makepkg arguments always run the checks and build again.

When the package is built, `make package` does:

1. The script creates `build/artifacts/<pkgname>-<pkgver>.tar.gz` from the
   working tree, excluding VCS data and generated build outputs.
2. The archive checksum is injected into a temporary `PKGBUILD.local`, which
   is removed automatically when the build finishes.
3. `makepkg` builds and tests the checkout with Cargo, reusing artifacts in
   `build/cargo-target/`. The package is assembled from the binary and the
   extracted source archive and written to `build/dist/`. `make clean` removes
   the cache.

The local package helper passes `--nodeps` to `makepkg`, so runtime `depends`
are resolved by pacman when installing the package rather than during build.
Before creating build outputs, it checks declared `makedepends` and
`checkdepends` with `pacman -T`; those tools must already be installed. It never
installs dependencies.

Result:

```text
build/dist/argvus-ferret-<pkgver>-1-x86_64.pkg.tar.zst   # ready-to-use package
build/artifacts/...                                      # source tar.gz + src/ + pkg/
```

Install the locally built package and clean the outputs:

```sh
make install
make clean
```

Other targets: `make rust-build` (debug build of the workspace), `make release`
(`check` plus a release build).

## Validation

```sh
make validate   # sync-skeleton check, shellcheck, cargo metadata, makepkg --printsrcinfo
make lint-shell # shellcheck and bash -n on the shell scripts, git diff --check
make check      # lint-shell, fmt-check, clippy (-D warnings) and the tests
```

`ci.yml` runs the Rust checks, the metadata validation, a complete local package
build, `namcap` on both PKGBUILDs and the resulting package, and a cspell
spellcheck (config in `cspell.json`, dictionary in `.cspell/`).

## Checksums, signing and validation

- There is no `SKIP`: `sha256sums` is always a real digest, computed at build
  time (local) or via `updpkgsums` (release CI).
- Keep `sha256sums=()` **empty** in the repository (no `SKIP` in the PKGBUILD
  line): the real value is generated by the build.
- Releases are not signed in this repository. `release.yml` writes `SHA256SUMS` next to the package and uploads both as a workflow artifact kept for one day, which `orbitbits/packaging` downloads.
  Packages in the OrbitBits pacman repository are signed by
  `orbitbits/packaging`, which holds the only signing key.

## Configure the GitHub secrets

`release.yml` sends the publish request with the secret
`ORBITBITS_PACKAGING_TOKEN`. In **Settings → Secrets and variables → Actions**
of the repository (or as an organization secret shared with the publishing
repositories):

| Secret | Value |
| --- | --- |
| `ORBITBITS_PACKAGING_TOKEN` | fine-grained token limited to `orbitbits/packaging`, with **Contents: read and write** |

Only the `publish` job uses this secret. If it is missing, that job fails with
"The ORBITBITS_PACKAGING_TOKEN secret is not set". No GPG key is needed.

## Publish a release

1. Check the metadata in both PKGBUILDs:
   - GitHub: `url="https://github.com/argvus/argvus-ferret"` (the source uses
     `${url}/archive/refs/tags/v${pkgver}.tar.gz`).
   - GitLab: adjust `source=` to the format
     `https://gitlab.com/argvus/<pkg>/-/archive/v${pkgver}/<pkg>-v${pkgver}.tar.gz`.
2. Check versions and metadata in `packaging/archlinux/pkgbuilds/local/PKGBUILD` and
   `packaging/archlinux/pkgbuilds/remote/PKGBUILD`, and the versions in `Cargo.toml`. Version `0.0.0` is a development version
   and is refused; the first real release is `0.1.0`.
3. Generate and commit the changelog (see
   [Changelog](#changelog-changelogmd)).
4. Create and push the tag:

   ```sh
   git tag v0.1.0
   git push origin v0.1.0
   ```

   Published files are immutable. A rebuild with different content needs a
   higher `pkgrel`.

5. `release.yml` runs two jobs:
   - `package`: validates the tag and `url`, runs `make validate`, installs the
     non-ARGVUS `makedepends`/`checkdepends`, builds with `updpkgsums` and
     `makepkg --nodeps`, lints with `namcap`, writes `SHA256SUMS`, and uploads the package and `SHA256SUMS` as a workflow artifact kept for one day, which `orbitbits/packaging` downloads. The package job also creates a GitHub Release for the tag with generated release notes; GitHub attaches only the source archives, and no package file and no `SHA256SUMS` is attached to it.
   - `publish`: sends a `publish-package` request to `orbitbits/packaging`
     (package type `arch`, source repository, run ID and artifact name). That
     repository validates the package, signs it and publishes it to
     `https://packages.orbitbits.com/arch/$arch`. A version is listed in the
     pacman database only when its `argvus*` dependencies are published there.
     The last 3 versions are kept.

   Pull requests never publish.

6. The workflow can also be started manually with an existing `v*` tag as its
   `tag` input, on branch `main`. This is useful for a controlled rebuild. To
   retry a failed publication, re-run only the failed `publish` job.

The OrbitBits pacman repository is not live yet, so until it is, the package is not available anywhere else: no GitHub Release or other location carries it.

## Changelog (`CHANGELOG.md`)

`CHANGELOG.md` is generated from the git history
([Conventional Commits](CONTRIBUTING.md#development-flow)) with
[git-cliff](https://git-cliff.org):

```sh
make changelog    # = git-cliff -o CHANGELOG.md
```

Run it **before tagging a release**. Generating before tagging keeps the flow
clean: `[Unreleased]` → commit → tag → on the next cycle the section becomes
`[0.1.0] - <date>` automatically. Useful tools:

```sh
git-cliff --unreleased --strip header   # preview only the pending changes
git-cliff --bump                        # suggest the next version (semver)
```

The changelog is generated from the git history, so a freshly initialized
repository needs at least one commit before the first `make changelog`.

## Local checks before committing

```sh
make validate
make check
make build
```

## Architecture

### Crates and entry points

- `argvus-ferret-core` (`crates/core`) is the engine. It has no dependency on the
  ARGVUS desktop crates. It holds the agent loop, the tools, the runtime adapters,
  the history store, the settings model and the stdio MCP client.
- `argvus-ferret` (`crates/main`) is the terminal front end built with ratatui
  and the shared `argvus-tui`, `argvus-theme`, `argvus-config` and `argvus-i18n-core`
  crates. `main.rs` parses the options and calls `app.rs`. Under `app/` are
  `tui_frontend.rs` (transcript, status line and completion list),
  `threads_view.rs` (thread command center), `settings_view.rs` (settings screen),
  `effort_picker.rs` (reasoning level), `config.rs` (loads and saves the settings),
  `tasks.rs` (`/compact` and `/bench`, which run outside a turn), `headless.rs`
  (`-p`) and `native_tools.rs` (ARGVUS tools). `actions.rs` lists the models of the
  picker (GGUF files and split shards), and `exec.rs` holds the process helpers.
- The `argvus` dispatcher gives the public route. In
  `de/argvus/crates/argvus-cli/src/dispatch.rs` (fn `ferret`), `argvus ferret`,
  `argvus mind` and `argvus prompt` resolve `ferret` in the private commands
  directory (`/usr/lib/argvus/commands`, or `ARGVUS_COMMANDS_DIR`) and replace the
  process with it. When the executable is missing, the command stops with the
  localized message "ARGVUS Ferret requires the optional argvus-ai package.
  Install it with: sudo pacman -S argvus-ai" and exit status 1.
- Started without a terminal (from the launcher), `app.rs` (`open_terminal_window`)
  starts itself again through `argvus tui-terminal --class argvus-ferret-tui
  --title Ferret --profile tui-app -- <ferret> <args>`. The desktop entry sets
  `Terminal=false`, `Exec=argvus ferret` and `StartupWMClass=argvus-ferret-tui`.

### Inference and runtimes

- `inference.rs` runs a long-lived inference worker. It keeps the runtime of the
  selected model across turns and replaces it when the model changes or, for GGUF
  models, when a launch option changes. Sampling changes apply to the next request
  without a restart. `SwitchingBackend` restarts the runtime when a request names
  another model, so an agent profile with its own `model` works.
- llama.cpp: Ferret starts a private `llama-server` on `127.0.0.1` with a free
  port, a random API key, `--offline`, `--no-webui`, `--jinja` and `--parallel 1`.
  Options that open the server to the network or load another model are refused
  by `check_extra_args`.
- Ollama: Ferret uses the loopback API and an explicit local model reference. When
  the default endpoint is unavailable, it starts `ollama serve` itself with cloud
  models disabled, and stops it on exit. Owned processes end with the application.
- `Runtime` keeps one tokio executor and one reqwest client for all streams and
  pulls. It caches `/api/version` and the `/api/show` metadata per Ollama model.
- The `inference.lock` file beside `history.sqlite3` serializes active inference
  across terminal sessions.

### Local state

- `history.sqlite3` in `$XDG_DATA_HOME/argvus/ferret/` stores the conversation
  revisions, the `prompts` table (newest 1000 prompts without consecutive repeats,
  for ↑ recall) and the `benchmarks` table. The `prompts` and `benchmarks` tables
  are created with `IF NOT EXISTS`, so the schema version did not change. A guarded
  revision stops a stale window from replacing a newer conversation. The picker
  checks the selected revision before deleting a conversation.
- Startup takes `ferret-migration.lock` in the parent directory before it moves
  legacy data. When both the old and the new directories exist, initialization
  reports both paths and keeps them.
- The model directory (`$XDG_DATA_HOME/argvus/ferret/models/` by default) can be
  chosen separately. GGUF files in external caches are referenced by path. The
  picker reads the local Hugging Face cache and queries a running local Ollama. A
  split GGUF model appears once, through its first shard, when all parts exist.
- Settings live in the `ferret` section of `~/.config/argvus/config/extensions.json`
  (the `ConfigStore` paths such as `/extensions/ferret/inference`). The global layer
  is at `/extensions/ferret/inference` (`"version": 2`), per-model overrides at
  `/extensions/ferret/models`, and the shell settings at `/extensions/ferret/shell`.
  Version 1 is converted on load and written back as version 2.
- Checkpoints are commits under `refs/ferret/` (in a Git repository, through a
  private index) or copies under `$XDG_STATE_HOME/argvus/ferret/checkpoints/`.

### Settings

- `settings/table.rs` holds the parameter table. Each parameter has a group
  (launch, sampling, Ollama, agent or shell), its llama.cpp flags, its request
  field, its Ollama field and an i18n label (`param_<name>`). An unset value is
  absent from the command line and from the request, so the model and runtime
  defaults apply. The only Ferret defaults are the context (4096 in Chat, 8192 in
  Plan and Build) and `max_steps` (16). `Options::for_agent` raises an unset
  context to 8192 for agent turns.
- `settings/mod.rs` holds the layered `Options`, `Layers::effective` and
  `Layers::source`. `settings/command.rs` parses `/set` (flags, long names,
  `reset`, `reset all`; lists continue until the next known key) and
  `settings/assign.rs` applies the values.
- The shell group (`shell_allow`, `ro_binds`) and the agent group (`max_steps`)
  never reach a runtime. The shell group is global only; the settings screen refuses
  to edit it in model scope.
- `reasoning.rs` holds `Effort` (the user's choice) and `Control` (`None`, `Toggle`
  for off/on, `Levels` for low/medium/high). `wire` returns the request field for
  each runtime: `think` for Ollama, `chat_template_kwargs` for llama-server.

### Agent

- `agent/mod.rs` provides `run_turn(backend, config, messages, events, approver,
  canceled)`. It runs one Plan or Build turn and returns a `TurnOutcome` with the
  typed messages to store and a `Stop` (answered, canceled, declined, step limit,
  context full or failed). The frontend only builds the `TurnConfig`, runs the turn
  on the inference worker, forwards each `AgentEvent` to the TUI and stores the
  outcome. It implements `Approver` over its event channel.
- `ChatBackend` is the runtime seen by the agent: `supports_tools`,
  `count_tokens` and `stream`. `Runtime` implements it; the tests use a scripted
  backend.
- `agent/strategy.rs` decides how tools travel. `Native` sends function
  declarations; `JsonSchema` constrains the reply to one tool call and is used for
  a step that must act; `TextProtocol` relies on `FERRET_TOOL {json}` lines that
  the system prompt describes. A `StrategyCache` chooses Native or TextProtocol per
  model: Ollama reports the `tools` capability through `/api/show`, and llama-server
  is assumed to support tools until it answers 400 or 422.
- `agent/profile.rs` loads agent profiles. The six built-in Markdown profiles
  (`planner`, `coder`, `explorer`, `reviewer`, `packager`, `committer`) are compiled
  in with `include_str!`. In a project with `AGENTS.md`, `.agents/agents/NAME.md`
  adds or replaces one, read through `workspace::agents_file` (inside the canonical
  project root, without following links, up to 32 KiB). The parser validates
  `max_steps` (1 to 1024) and `temperature` (0 to 5), rejects unknown tools and keeps
  the stricter of the session and profile permissions.
- `Toolset` is the tool list of one turn: the mode's tools filtered by the profile,
  plus `delegate` when the turn allows it. `Turn::new` replays the successful
  `write`, `edit` and `delete` calls of the transcript, so the model may change
  files it wrote earlier without reading them again.
- `agent/tools/delegate.rs` runs a nested `run_turn` with only the task as the user
  message, the delegated profile and `delegation: None`, so the depth is one. Only
  the `planner` profile stores its completed answer as a plan.
- The loop takes at most `max_steps` inference steps (16 by default). An identical
  call (same tool and canonical JSON arguments) is answered with an error the third
  time and stops the turn with `Stop::Repeated`.
- `context.rs` builds the request. Every request starts with one system message:
  the agent instructions, then `AGENTS.md`, the `/system` text and the attached
  references. When the request does not fit, `context::fit` first elides the oldest
  tool results, and only then drops whole turns. `count_tokens` calibrates the
  estimate against llama.cpp's reported prompt size and asks for an exact count only
  near the budget.

### Tools, policy and sandbox

- `agent/tools/files.rs` provides `read`, `edit`, `write` and `delete`;
  `agent/tools/search.rs` provides `grep`, `glob` and `list` (walking with the
  `ignore` crate); `agent/tools/command.rs` provides `shell`. Each tool validates its
  arguments and declares an `Access`. `prepare` runs before the approval and returns
  the unified diff that the approval shows (first 40 lines).
- `read` records what the model has seen. `edit` replaces an exact match only in a
  file whose content equals the recorded read. A refused edit or write of an unread
  file returns the content when the file is up to 2 KiB, and forgets a longer file
  so the model must read it. `write` and `edit` write through a temporary file;
  creating directories uses `mkdirat` on descriptors opened with `O_NOFOLLOW`.
  Neither writes inside `.git`.
- `agent/policy.rs` (`policy::decide`) is a pure function from the permission,
  the mode, the access and the path state to `Allow`, `Ask` or `Deny`. Plan denies
  writes and system access. External paths always ask. Automatic runs `shell_allow`
  commands with network; Read only mounts the workspace read-only.
- `agent/shell.rs` runs `!command` input and the `shell` tool inside Bubblewrap,
  unless the permission is Full. The sandbox mounts `/usr`, `/etc/ld.so.cache` and
  `/etc/ssl` read-only, a tmpfs at `/tmp` with `CARGO_HOME=/tmp/cargo`, and a tmpfs
  home that holds only the `ro_binds` entries at their own paths.
- `call_tool` cuts every result to 16 KiB and appends `[truncated: N bytes]`.
- `agent/hooks.rs` reads `.agents/hooks.json` (only in a project with `AGENTS.md`).
  `post_edit` runs after a successful change; `pre_shell` runs before a `shell` call
  and a failure blocks it. Values are quoted with `expand`.

### Extensions and MCP

- `mcp.rs` in the core crate is a stdio MCP client with no ARGVUS dependency. Each
  server is a child process speaking newline-delimited JSON-RPC (`initialize`,
  `notifications/initialized`, paged `tools/list`, `tools/call`). Tool names become
  `mcp__<server>__<tool>`. A tool with `readOnlyHint` runs in Plan; any other MCP tool
  is build-only and asks for approval unless the permission is Full.
- Servers are loaded only from the user's `ferret.mcp` setting. Project files cannot
  add them. The worker restarts servers when the configuration changes and reports a
  failing server as a warning.
- `app/native_tools.rs` wraps `argvus theme list|check|apply` and `argvus update
  verify` as extension tools. It runs `/usr/bin/argvus` as a process, so the crate
  does not depend on the desktop crates. The tools are offered only when the binary
  is executable.
- A profile `tools` entry ending in `__` (for example `argvus__`) allows a whole
  family of tools.

### Session features

- `context.rs`, `compact.rs`, `benchmark.rs`, `checkpoint.rs`, `model_size.rs`,
  `gguf.rs`, `catalog.rs`, `markdown.rs`, `history.rs` and `workspace.rs` provide the
  context budget, the summaries of `/compact`, `/bench`, undo, the small-model
  warning, GGUF metadata, the model catalogs, Markdown rendering, storage and the
  project file access.
- `headless.rs` (`app/headless.rs`) implements `argvus ferret -p`. It sets
  `persist = false`, declines every approval with a fixed reason and writes the
  warnings and tool titles to stderr. The answer goes to stdout. The exit status is
  0 when the turn is answered, 1 when it stops or fails, and 2 for usage errors.

### Translations

- The Ferret strings are in `packaging/archlinux/src/usr/share/argvus/i18n/<locale>/ferret.json`,
  one directory for each locale the package ships. They are installed with the
  package. The errors that the dispatcher shows (for example `ferret_requires_ai`) are
  in the `argvus` catalogs, not in this repository.
  Processes started by cargo (`cargo test`, `cargo run`, `make test`) get
  `ARGVUS_I18N_DIR` set to `packaging/archlinux/src/usr/share/argvus/i18n` from
  `.cargo/config.toml`, so they read the catalogs of this tree instead of the installed
  ones in `/usr/share/argvus/i18n`. The tests and new keys therefore work before the
  package is installed, and an `ARGVUS_I18N_DIR` already set in the environment wins.

## Tests

```sh
make check
```

The tests cover SQLite revision conflicts, endpoint validation, SSE fragmentation
and cancellation, Markdown and catalog parsing, settings parsing and migration, the
exact Chat request body against a local fake server, agent turns against a scripted
backend (each strategy, invalid arguments, declined approvals, cancellation, the step
limit, repeated calls, the allowlist and the diff of an edit approval), profile
parsing, delegation, the MCP client against a shell-written stdio server, hooks,
checkpoints (Git and copy modes), headless flags, tool behavior and the policy table.

Some tests exercise installed runtimes and public catalogs. They are ignored by
default and run with:

```bash
ARGVUS_TEST_GGUF=/absolute/model.gguf cargo test --locked -p argvus-ferret-core local_llama_stream -- --ignored
ARGVUS_TEST_GGUF=/absolute/model.gguf ARGVUS_TEST_GPU=Vulkan0 cargo test --locked -p argvus-ferret-core local_llama_stream -- --ignored
ARGVUS_TEST_OLLAMA_MODEL=qwen2.5:0.5b cargo test --locked -p argvus-ferret-core local_ollama_stream -- --ignored
ARGVUS_TEST_MODEL_DIRECTORY=/tmp/argvus/prompt-model-test cargo test --locked -p argvus-ferret-core live_catalogs_and_gguf_resume -- --ignored
XDG_DATA_HOME=/tmp/argvus/ferret-agent ARGVUS_TEST_AGENT_MODEL=qwen2.5:0.5b cargo test --locked -p argvus-ferret local_model_implements_plan -- --ignored
```

The Hugging Face credential is optional and comes from `HF_TOKEN`. Child inference
runtimes do not inherit it.

## GitLab CI

`.gitlab-ci.yml` includes `ci/gitlab/arch-package.yml` from the GitLab project `orbitbits/packaging` (branch `main`). It sets only the inputs that differ from the defaults, such as `pkgbuild_dir` and `validate_command`.

- Merge request: `validate` runs `validate_command` as an unprivileged user, and `spellcheck` runs cspell on the changed files.
- Push to the default branch: the same two jobs are manual, to save GitLab compute minutes.
- Tag `v*`: `package` runs `make validate`, builds the Arch package, writes `SHA256SUMS` and keeps the artifact for one day. `release` creates the GitLab release. `publish` asks `orbitbits/packaging` to publish the package.

If the PKGBUILD names ARGVUS sources as GitHub archives, `package` creates them from the GitLab clones with `git archive`, so the PKGBUILD does not change. No secret is needed: `publish` uses `CI_JOB_TOKEN`.

GitLab and GitHub are independent. Push a tag to each platform to release there. Each platform builds its own copy, so the files of one version can differ. Configure only one of the two repositories as a package source.

## Troubleshooting

- **`argvus checkout not found beside`**: clone or check out `argvus` in the
  directory beside this repository (see [Prerequisites](#prerequisites-development-machine)).
- **`sudo` inside `make install` during the build**: the `package()` of the
  PKGBUILDs installs files directly (`install -Dm755 ...`), without depending
  on the Makefile `install` target. If an old build shows this error again,
  make sure `package()` does not call `make install`.
- **`libfakeroot.so ... LD_PRELOAD`**: usually follows the `sudo` error
  above; it goes away after the previous step.
- **Release fails at "Retrieving sources"**: check that the repository URL,
  tag name, and archive URL format match the host (GitHub vs GitLab) — see the
  release section.

See also [CONTRIBUTING.md](CONTRIBUTING.md) for the contribution workflow.
