# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.0.1] - 2026-12-09 — Visual iteration

> Internal visual-refresh iteration on top of the released v0.1.0. The published
> crate version stays 0.1.0 to keep tag/Release consistency; this entry documents
> the UI overhaul delivered in this development iteration.

### Changed
- Complete visual redesign of the desktop UI: Slate-based deep theme, 14px radius, indigo accent gradient
- New brand header with a canvas-rendered clipboard glyph, breathing glow and gradient accent strip
- New 4-cell statistics dashboard with real data (entries / favorites / characters / copies) and canvas mini-visualizations (progress arcs, sparklines)
- Toolbar upgraded with explicit All / Favorites segmented filter
- List rows now carry a canvas ordinal accent bar and a glowing gradient copy-pulse bar
- Design system applied: Notion-style hierarchy, Obsidian depth, developer-font context, WCAG AA contrast
- Landing page window mock synchronized to the new UI; Pages content kept at v0.1.0 to match the public release

### Added
- `src/visual.rs`: reusable canvas drawing primitives (gradient, glow, progress arc, sparkline, brand mark)
- `src/theme.rs`: centralized `Palette` tokens derived from the active `Theme`

## [0.1.0] - 2026-12-09

### Added
- Automatic clipboard monitoring with content de-duplication and recency promotion
- One-click copy-back to the system clipboard with a success toast and pulse animation
- Real-time search filtering (case-insensitive), with `@fav` to show favorites only
- Favorites pinned to the top and exempt from the capacity eviction policy
- Per-item delete and clear-all actions
- Light/dark theme switching with smooth transition
- Entry, copy-pulse, favorite-star and theme-fade animations (idle frames do not repaint)
- 200-item in-memory history limit, evicting the oldest non-favorite entry
- Offline snapshot mode (`--snapshot`) for rendering previews through the same path as the window

### Notes
- Built with Rust + CPUI 0.1.4, pure CPU rasterization, immediate-mode UI.
