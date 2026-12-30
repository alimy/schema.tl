# schema.tl

> A TL-Schema Explorer desktop app, built with [NSH](https://nsh.dev) (TSX + Rust).

This is a native rewrite of the original Web version, using **NSH (0.9.0)** in mixed mode:
- **TSX** for the UI
- **Rust (`nshm`)** for schema loading, search, playground example generation, markdown parsing, and file export

It browses the embedded Telegram TL schema (layer 233) with search, keyboard navigation, detail/playground pages, type pages, and docs.

## Requirements

- [NSH](https://nsh.dev) `0.9.0`
- Rust toolchain (stable)
- [just](https://github.com/casey/just)
- Linux desktop builds also need GTK4 development packages

## Project layout

- `App.tsx` / `src/` — TSX UI
- `ext/tl-schema-explorer-native/` — Rust nshm crate (`tl-schema-explorer-native`)
- `resources/` — embedded schema and image assets
- `docs/` — embedded markdown docs tree

## Commands

Managed with `just`:

```bash
just check      # type-check TSX + Rust
just build      # build app bundle
just test       # run Rust tests + headless TSX tests
just run        # run desktop app on Linux
just package    # package desktop app for Linux
just fmt        # format Rust code
just lint       # clippy (deny warnings)
just clean      # remove build artifacts
```

Equivalent NSH commands:

- `nsh check`
- `nsh build`
- `nsh test`
- `nsh run --target linux --window-size 1100x800` (the dev host's default 390×844 viewport otherwise clips the desktop UI)
- `nsh package --target linux`

## Notes

- `nsh build` does not type-check; use `just check` too.
- `resources/schema.json` and `resources/schema.tl` are embedded at build time.
- The save dialog exports the embedded `schema.json` / `schema.tl` files.
