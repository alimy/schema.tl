# TL-Schema Explorer

A native desktop app to search and view the Telegram API TL-schema in a beautiful way.

Built with Rust and [gpui-kit](https://github.com/longbridge/gpui-kit) (GPUI, gpui-fast backend — no WebView), it is a desktop port of the original [AngularJS web app](https://schema.horner.tj). The previous Go/mygo port lives in [`legacy-go/`](legacy-go).

## Features

- Search and view TL-schema constructors, types, and methods
- Community-driven documentation
- Easy testing of constructors and methods with the playground
- Easy access to `schema.json` and `schema.tl` (via the system save dialog)
- Always up-to-date

### Search

Search is blazing fast since everything is local: type-ahead over all methods, constructors and types with keyboard navigation, plus the home page's alphabetical columns.

### Playground

Every constructor and method page has a playground that renders a live JSON example of the request as you edit its parameters, ready to test the API with [Telegram for Devs](https://tjhorner.com/webogram).

## Development

Requirements: Rust (stable), [just](https://justfile.systems), and the X11/Wayland development libraries your distro ships for GPUI (on Fedora: `sudo dnf install libxkbcommon-x11-devel`).

```
just run       # run the app (debug)
just build     # build in release mode
just test      # run the unit tests
just vet       # clippy, warnings fatal
just check     # format, vet and test
```

The schema data (`resources/schema.json`, `resources/schema.tl`) and its documentation (`docs/`) are embedded in the binary at build time.

### Updating the Schema

1. Replace `resources/schema.json` with the current schema in JSON format.
2. Replace `resources/schema.tl` with the current schema in Type-Language format.
3. Rebuild.

### Documentation

Anyone in the community can add documentation to constructors or methods. To do so, click the "Help document this method" button, make your changes, and submit a pull request against the `docs/` tree. Simple as that!
