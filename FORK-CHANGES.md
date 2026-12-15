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

## AI background removal

- New crate `crates/ai`: BiRefNet lite (MIT) run by ONNX Runtime on the CPU. The model (224 MB) is
  not shipped: the person downloads it once, checked against its SHA-256, into
  `%APPDATA%\Stillroom\models` (`STILLROOM_MODELS_DIR` overrides the folder).
- New commands `layer.removeBackgroundAI`, `ai.model.status` and `ai.model.download`
  (`engine-core/src/cmd/ai_cutout_cmds.rs`), behind the engine's `ai` feature, which the app and the
  CLI turn on. The classic Remove Background and the selection tools are unchanged.
- An "AI" button beside Remove background in the contextual task bar, and Layer > Remove Background
  (AI). Both ask before downloading the model.

## Every tool says how to use it

- Tools whose options bar said nothing show one faint usage line in windows at least 1500 px wide
  (`usage_hint` in `panels/options_bar.rs`). Clone Stamp without a source shows the status-bar line
  the Healing Brush shows instead of an alert.
- New app icon (`assets/app-icon/`, see `LICENSE.txt` there).

## Image formats

- The app and the CLI read HEIC/HEIF (`heif`), and read and write JPEG XL and AVIF
  (`modern-images`) by default. Upstream's plain build leaves them out: iPhone photos did not open,
  and a saved JPEG XL file could not be opened again.

## Sharper text and icons

- Letters are hinted to whole pixels and start on whole pixels, so small text is not soft at 100% scaling (`crisp_hinting` in `crates/ui-egui/src/theme.rs`).
- Icon lines have their full weight (`stroke.icon` in `sizes.json`), and the title bar mark is drawn from the small SVG at its exact size.
- Dim labels and icons are brighter in the dark theme.
