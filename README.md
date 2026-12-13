# Jarvis Stillroom

Jarvis Stillroom is the photo editor of **[Jarvis](https://github.com/Nikith5949/jarvis-desktop-app)**: a
standalone desktop app that Jarvis, Jarvis Code and Claude Code can drive through MCP and skills.

- **What it does:** Photoshop-class image editing: layers, adjustment layers (curves, levels, hue/saturation, LUTs), filters, masks, smart objects, text, vectors and PSD round-trip.
- **Project files:** `.still` (it also opens PhotoCraft projects).
- **Theme:** matches the Jarvis interface.

## Status

This repository is a fork of **[PhotoCraft](https://github.com/storytold/photocraft)**, renamed and being
adapted for Jarvis. Until the rename lands in the code, the programs it builds are still called
`photocraft` and `photocraft-cli`. Work in progress:

1. Branding module: one place for the name, icons, file extension, data folders and
   environment variables, then the rename of everything users see.
2. Jarvis theme for the editor interface.
3. Jarvis features (presets, looks, edit styles, agent tools) in new crates, so updates from
   upstream keep merging cleanly.

The plan lives in Jarvis's [docs/media-suite-plan.md](https://github.com/Nikith5949/jarvis-desktop-app/blob/main/docs/media-suite-plan.md).

## What's in it

<h4>🧰 71 tools</h4>
Move · Artboard · Rectangular and Elliptical Marquee · Single Row Marquee · Single Column Marquee · Selection Brush · Lasso · Polygonal Lasso · Magnetic Lasso · Object Selection · Quick Selection · Magic Wand · Crop · Perspective Crop · Slice · Slice Select · Frame · Eyedropper · Color Sampler · Ruler · Note · Count · Remove · Spot Healing Brush · Healing Brush · Patch · Content-Aware Move · Red Eye · Brush · Pencil · Mixer Brush · Color Replacement · Clone Stamp · Pattern Stamp · History Brush · Art History Brush · Eraser · Background Eraser · Magic Eraser · Gradient · Paint Bucket · Blur · Sharpen · Smudge · Adjustment Brush · Dodge · Burn · Sponge · Pen · Freeform Pen · Curvature Pen · Add Anchor Point · Delete Anchor Point · Convert Point · Horizontal and Vertical Type · Horizontal and Vertical Type Mask · Path Selection · Direct Selection · Rectangle · Ellipse · Triangle · Polygon · Star · Line · Custom Shape · Hand · Rotate View · Zoom

## Credits and licence

Based on **PhotoCraft** by the ArtCraft team and contributors, used under the MIT or Apache-2.0
licence (at your option); see [LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE) and
[NOTICE](NOTICE). Files changed in this fork say so. Jarvis Stillroom is not affiliated with or endorsed by
ArtCraft; the ArtCraft and PhotoCraft names and logos belong to their owners and are not used for this
app. The original README is kept in [docs/UPSTREAM-README.md](docs/UPSTREAM-README.md).
