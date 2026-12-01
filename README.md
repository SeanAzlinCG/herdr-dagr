# herdr-dagr

Shows a multi-agent run as a live DAG in a [herdr](https://herdr.dev) pane.

Fork of aemrebarut/herdr-dagr at 52991f9a95a2b8c11518ed66f9530d938c1ba254, vetted 2026-12-01; auto-update, remote fetches and telemetry removed.

![the compact dagr cockpit at 72 columns: trace above a docked active-work inspector](assets/pane-cockpit.png)

## What it does

Your orchestrator (or any agent with the producer skill) keeps a `run.json` current against
[`CONTRACT.md`](CONTRACT.md). `dagr` watches the file and draws it. It never writes run state.

- Every task, attempt, gate and loop, one line per attempt, drawn like `git log --graph`.
- Recursive projects fold into aggregate-state rows; cross-project dependencies stay visible.
- Queued rows show what can move next: `waits ID`, `ready`, `unassigned`, `needs answer`.
- A retry is a new row with a recorded cause; history never repaints.
- Every completion carries an evidence tier: `◆ verified · ◇ reported · ≈ heuristic · ! asserted`.
- Work a loop policy will emit is drawn dotted, as declared by the producer.
- Gates render as milestones with a state-bearing join (`●◎●→⋈ G2`).
- You can send one editable message to the orchestrator through herdr (Use judgment, Get guidance,
  Snooze, with explicit authority). Messages are journaled to `messages.jsonl` next to the run.

Single Rust binary, 256-color ANSI, no network access. The only outside contact is herdr's local Unix
socket (`$HERDR_SOCKET_PATH`), or the `herdr` CLI on Windows.

## Requirements

- Rust and Cargo (every install builds from source with `cargo build --release --locked`)
- herdr 0.8.0 or later for the pane; the CLI also works standalone
- macOS, Linux, or Windows (herdr preview)

## Install

```sh
herdr plugin install SeanAzlinCG/herdr-dagr                     # builds from source
herdr plugin action invoke open-dagr --plugin herdr-dagr
```

Or from a clone: `git clone https://github.com/SeanAzlinCG/herdr-dagr`, then `scripts/build.sh` (Windows: `scripts/build.ps1`) and
`herdr plugin link .` at the repo root. `plugin link` skips build commands, so build first.

Install the producer skill so your agent writes the run file (from a clone):

```sh
cp -R skills/dagr-producer ~/.claude/skills/
```

For an agent without a skill system, paste the skill into its instructions: `dagr --skill` prints the
copy bundled in the binary.

Bind the pane to a key in `~/.config/herdr/config.toml`:

```toml
[[keys.command]]
key = "prefix+d"
type = "plugin_action"
command = "herdr-dagr.open-dagr"
description = "open dagr run DAG in split"
```

`open-dagr` opens to the right. Bind `open-dagr-down`, `-up`, `-left` or `-right` for a fixed side.
On Windows use the same ids with a `-windows` suffix (for example `open-dagr-windows`).

Standalone, without herdr:

```sh
cargo build --release --locked
export PATH="$PWD/target/release:$PATH"
export DAGR_RUN=samples/run.json
dagr view                             # interactive; --snapshot for capture
dagr check samples/run.json --strict  # lint a run file (--json for machine output)
dagr stats samples/run.json           # age, WIP, rework, critical path, naive ETA
dagr --skill                          # the producer skill, as shipped
```

## Usage

Describe the workflow you want to your agent (review loops, parallel lanes, gates). It maintains the run
file and the pane picks it up live. [`demos/selfrun/`](demos/selfrun/) is a run file produced this way.

Run-file discovery: `dagr view <file>`, else `$DAGR_RUN`, else the herdr workspace directory from
`HERDR_PLUGIN_CONTEXT_JSON` (see `dagr view --help`).

### Grammar

```
├─● L3 contract freeze        done ◆ verified   12m
├─✗ L4·a1 impl: gate schema   sent back        10m  builder-2  ✗ operator "err paths untested"
├↩● L4·a2 impl: gate schema   done ◇ reported   7m  builder-2
├─◎ L5 impl: renderer core    working          14m  builder-1
│ ╰┄○ L5r review              (future: on done)
├─●◎●→⋈ G2 integration gate   waits L5r
```

### Layout

Below about 146 columns: a full-width trace. At about 146 columns and up: trace on the left, attention
queue on the right. A fixed four-line inspector under the graph shows the selected row.

![the wide dagr sidecar: trace and attention queue above the compact active-work inspector](assets/pane-sidecar.png)

### Keys

- `j/k` move, `g/G` ends, `ctrl-d/u` half-page, `tab` cycles the attention queue
- `enter` focuses the selected attempt's herdr pane; `d` opens its inputs, outputs and full detail
- `m` opens the message composer (`tab` cycles starters, `ctrl-t` changes authority, Enter sends)
- `←` folds a branch (alarm counts stay visible), `→` unfolds, then zooms; `z` folds everything settled
- `f` file picker (recent runs first), `/` filter, `n/N` next/previous match, `y` copy row id
- `r` reload, `?` help, `esc` backs out, `q` quits
- Mouse: click to select, double-click to zoom, scroll, drag to copy text

## Configuration

- `DAGR_RUN`: run file to open.
- `DAGR_WORKING_GLYPH=*`: ASCII working mark for fonts that render `◎` unevenly.
- `actions.json` next to the run file: replace or add message starters.
- Recent runs are stored in `$XDG_STATE_HOME/dagr/recent` (default `~/.local/state/dagr/recent`).

## Known limits

- No prebuilt binaries: installs need Cargo.
- Windows: herdr's pane-liveness overlay and Enter-to-focus use Unix sockets, so both are unavailable.
- Legacy v1/v2 action data is readable but cannot be executed.

## Repo layout

- [`CONTRACT.md`](CONTRACT.md): run-state contract v3 (v1/v2 readable).
- [`src/`](src/): the `dagr` binary (serde, crossterm, unicode-width).
- [`herdr-plugin.toml`](herdr-plugin.toml): plugin manifest; [`scripts/`](scripts/): build, install and pane launchers.
- [`samples/`](samples/): `run.json` sample and `states.json`, the renderer regression fixture.
- [`skills/dagr-producer/`](skills/dagr-producer/SKILL.md): the producer skill; its `examples/` are kept
  strict-clean by the tests.
- Tests: `cargo test --release --locked`.

## License

MIT OR Apache-2.0 ([LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE)).
