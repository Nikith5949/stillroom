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
