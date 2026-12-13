# Changes in this fork (Jarvis Stillroom)

This repository is a fork of [PhotoCraft](https://github.com/storytold/photocraft) by the ArtCraft
team, used under MIT OR Apache-2.0. As Apache-2.0 section 4(b) asks, this file records how files
were changed. Every change is in git history (`git log upstream/main..`).

## Rename to Stillroom

- The display name "PhotoCraft" / "Photocraft" became "Stillroom" in the Rust sources (`apps/`,
  `crates/`): window and dialog text, messages, the Windows product information, the toolkit name
  written into exported images' XMP metadata, internal type names, comments and tests.
- Programs: `stillroom.exe` (the editor, from `apps/photocraft`) and `stillroom-cli.exe` (the
  headless engine and MCP server, from `apps/photocraft-cli`).
- Its own settings, recovery and window ids (`%APPDATA%\Stillroom`, `%LOCALAPPDATA%\Stillroom`,
  `ai.jarvis.stillroom`) and MCP server name (`stillroom`), so it never shares settings with an
  installed PhotoCraft.

Kept on purpose, so existing documents and tools keep working: crate names (`photocraft-*`), the
`.pcraft` document format and the `PHOTOCRAFT_*` environment variables.

Still says PhotoCraft: the names of three built-in colour profiles from the shared `craft-libs`
library (for example "Dot Gain 20%-compatible (gamma 1.732, PhotoCraft)"). They change when that
library is forked too.

## Jarvis look

- `crates/ui-egui/src/jarvis_theme.json`: the Jarvis palette (near-black ink surfaces, cool blue
  accent, the same token names as the suite's Studio theme), which the shared widgets draw the
  Studio slot with (`theme::jarvis_theme`, applied in `app/framework.rs`).
- Stillroom's own Studio palette (`theme.rs`) uses the same colours and is named "Jarvis (Dark)" /
  "Jarvis (Light)" in Appearance settings. It is the default dark theme for new users
  (`DEFAULT_DARK`, `Interface::default`); Photoshop's brightness levels are still there.
- `README.md` lists the tools again (the `readme_tool_list_matches_tool_all` test reads it).

## Own links and updates

- Help, About and Home link to `github.com/Nikith5949/stillroom` (source, releases, issues) and to
  Jarvis, with one "Credits: ArtCraft" link to the upstream project.
- The Home rail's Website / Discord links are now Releases / Jarvis; Learn opens the repo's docs.
- The updater (`UPDATE_APP` in `crates/ui-egui/src/lib.rs`) checks only `Nikith5949/stillroom`
  releases, as "Stillroom" by Jarvis (`ai.jarvis.stillroom`), so it can never replace the app with
  upstream PhotoCraft.
