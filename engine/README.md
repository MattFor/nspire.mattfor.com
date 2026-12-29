# Calculator of the website

`site/app/engine.js` is the interface for the pages. `site/app/worker.js` runs two compiled modules: the crates of Nspire
Desktop (`calc`) and Giac (`giac`). The compiled files are not in the repository.

## Build for a release

Set `NSPIRE_DESKTOP` to a clone of `nspire-desktop` (default: `../nspire-desktop` beside this repository):

```sh
engine/calc/build
```

It compiles the crates, writes `engine/calc/SHA256SUMS`, and checks the sums of all four compiled files. Then commit
`engine/calc/SHA256SUMS`, and `engine/calc/Cargo.lock` when the version of the crates changed. Publish the files of that
same build: another build can have other sums.

Needs:

- `rustup target add wasm32-unknown-unknown`
- `cargo install wasm-bindgen-cli --version 0.2.127`
- `npx`, from Node.js

## Demo and geometry

The demo and geometry modules are built the same way and committed in `site/demo/` and `site/app/`:

```sh
engine/demo/build
engine/demo/icons
engine/geo/build
```

## Giac

Giac does not depend on the crates. Copy `site/app/giac/giac.js` and `site/app/giac/giac.wasm` from an earlier build, or
compile them: [giac/README.md](giac/README.md).

## Check before the upload

```sh
cd site/app && sha256sum -c ../../engine/calc/SHA256SUMS ../../engine/giac/SHA256SUMS
```
