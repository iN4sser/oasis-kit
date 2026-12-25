# Building from source

[العربية](../ar/development.md)

You need a current stable Rust. On Linux, run `.github/linux-packages.sh` for the system libraries. On Windows, install the Microsoft C++ Build Tools. On a Mac, run `xcode-select --install`.

```sh
rustup target add wasm32-unknown-unknown
cargo install trunk tauri-cli --locked
```

```sh
git clone https://github.com/iN4sser/oasis-kit
cd oasis-kit/app
cargo tauri dev
```

The window reloads when you change the interface.

## How it is arranged

| Folder | What it holds |
| --- | --- |
| `crates/catalog` | Every tool with its options, steps and texts in both languages, plus the text and color tools. No system code, so the app and the interface share it |
| `crates/engine` | The work: FFmpeg, images, PDF, downloads, files, the phone page, the screen |
| `app` | The Tauri window, updates and the command line |
| `ui` | The interface, written with Leptos and compiled to WebAssembly |

## Adding a tool

1. Describe it in `crates/catalog/src/tools.rs`, with English and Arabic for each text. The page for it appears by itself.
2. Do its work in the matching file in `crates/engine/src`.
3. Add its icon in `ui/src/icons.rs`.
4. Run `cargo run -p oasis-catalog --example tools_doc` to renew the tool reference.

The tests go through every tool and every option, so a new one is covered as soon as it is in the list.

## Tests

```sh
cargo test --workspace --exclude oasis-ui
xvfb-run cargo test --workspace --exclude oasis-ui --test system -- --ignored
```

Tests that need FFmpeg, Tesseract or LibreOffice are skipped if it is not installed. Set `OASIS_KIT_TEST_ALL=1` to fail instead.

## Installers

```sh
cargo tauri build --config tauri.trial.json
```

Run it in the `app` folder. The files appear in `target/release/bundle`. Real releases are signed and made by GitHub, see [updates](updates.md).

## Useful variables

| Name | Purpose |
| --- | --- |
| `OASIS_KIT_HOME` | Keeps settings and components in one folder |
| `OASIS_KIT_ADDRESS` | The address the phone page uses, when the computer has several networks |
