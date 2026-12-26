# Animo — Documentation Index

> **Read this first.** This index maps every finalized design spec, architecture reference, API contract, and agent skill so you can jump straight to the exact file you need without scanning the whole repo.

## Status
- **Design & Interactive Mockup:** `FINALIZED & LOCKED` (2026-12-26)
- **Visual Reference Prototype:** [design/animo-mockup.html](../design/animo-mockup.html) (HTML/CSS/JS synthetic-data reference only — not shipped)
- **Status:** 4-crate native Rust workspace (`animo-core`, `animo-tls`, `animo-ui-neobrutalism`, `animo-app`) on `anomalyco/rune` + `neo_brutalism_rune v1.1.1` — see [BUILD_ROADMAP.md](BUILD_ROADMAP.md)

## Quick Lookup Table

| If you are… | Open this file |
|---|---|
| Following project rules & the Golden Rule | [AGENTS.md](../AGENTS.md) |
| Understanding Core vs swappable UI skin boundaries | [UI_ARCHITECTURE.md](UI_ARCHITECTURE.md) |
| Picking a framework crate or API (check BEFORE adding any crate!) | [RUNE_NATIVE_APIS.md](RUNE_NATIVE_APIS.md) |
| Understanding product scope, users, & constraints | [PRODUCT.md](../PRODUCT.md) |
| Implementing or verifying any screen layout | [DESIGN_BLUEPRINT.md](../DESIGN_BLUEPRINT.md) |
| Checking tokens, breakpoints, card rules, or typography | [DESIGN_TOKENS_QUICKREF.md](DESIGN_TOKENS_QUICKREF.md) |
| Planning Rust crate structure, state, router, & helpers | [ARCHITECTURE.md](ARCHITECTURE.md) |
| Writing AniList GraphQL v2 queries, mutations, or auth | [ANILIST_GRAPHQL_REF.md](ANILIST_GRAPHQL_REF.md) |
| Promoting reusable widgets into `neo_brutalism_rune` | [UPSTREAM_LIBRARY_PROMOTIONS.md](UPSTREAM_LIBRARY_PROMOTIONS.md) |
| Picking the next build milestone / checking verification matrix | [BUILD_ROADMAP.md](BUILD_ROADMAP.md) |

## Workspace Agent Skills (`.agents/skills/`)

Loaded on demand (progressive disclosure) to keep context lean:

| Skill | Use when… |
|---|---|
| [animo-design-system](../.agents/skills/animo-design-system/SKILL.md) | Creating or editing any UI screen, card, header, overlay, or widget |
| [animo-new-screen](../.agents/skills/animo-new-screen/SKILL.md) | Adding, modifying, or removing a route, dossier view, or overlay |
| [animo-anilist-api](../.agents/skills/animo-anilist-api/SKILL.md) | Adding/changing AniList queries, mutations, caching, OAuth2, or optimistic updates |

## External Library Reference
- Local `neo_brutalism_rune` checkout (if available on machine): `/home/sabisho/Projects/UI-Styles/NeoBrutalism/Rust-Library(RuneKit)/`
- Catalog lookup: `COMPONENT_CATALOG.md` inside that repo
- Upstream GitHub: `https://github.com/sabisho/neobrutalist-rune` (`v1.1.1`)
- GUI Engine: `https://github.com/anomalyco/rune` (pinned `rev = "fe9b5cfd5409a32d66958d3ecad4645197ae2c75"`)
