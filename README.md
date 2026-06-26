# ReviewTrash

A subtitle review tool for `ASS + PNG` workflows, built with `Rust + Tauri + Solid`.

## Features

- Load an `.ass` subtitle file and a PNG image directory.
- Save/open project files (`JSON`) to restore subtitle path, image path, and review progress.
- Sync subtitle navigation and screenshot preview by `Dialogue` order.
- Edit and save subtitles with automatic timestamped backup on save.
- Autosave and startup restore via `*.ass.autosave.json`.
- Replace in current entry and replace across all entries.
- Reviewed markers, plus quick jump to next unreviewed/modified row.
- Issues panel for parse errors and missing images.

## New Tauri Workspace

The migrated application is split into Rust business crates and a Solid desktop frontend:

- `crates/domain`: pure subtitle, image matching, and review rules.
- `crates/application`: use cases and DTO assembly.
- `crates/infrastructure`: ASS file IO, project JSON, autosave, and image indexing.
- `contracts`: shared command, event, error, and DTO contracts.
- `apps/desktop`: Tauri shell and Solid frontend.

## Frontend Stack

- `Solid`
- `Kobalte`
- `Tailwind CSS`
- `TypeScript`
- `Vite`
- `TanStack Virtual`
- `ESLint + Prettier`
- `Vitest + @solidjs/testing-library`

## Development

Install dependencies:

```bash
pnpm install
```

Run Rust checks:

```bash
cargo check --workspace
cargo test --workspace
```

Run frontend checks:

```bash
pnpm --filter @review-trash/desktop typecheck
pnpm --filter @review-trash/desktop lint
pnpm --filter @review-trash/desktop test
```

Run the desktop frontend during development:

```bash
pnpm --filter @review-trash/desktop dev
```

Run the Tauri desktop app:

```bash
pnpm --filter @review-trash/desktop tauri dev
```

## Image Matching Rules

For the `n`-th `Dialogue` row:

1. Match `n.png` first.
2. If not found, match `000n.png` (zero-padded to 4 digits).
3. If neither exists, report as missing in the issues panel.
