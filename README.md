# Nspire Website

[![CI](https://github.com/MattFor/nspire.mattfor.com/actions/workflows/ci.yml/badge.svg?branch=master)](https://github.com/MattFor/nspire.mattfor.com/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

The website of Nspire Desktop, Nspire Driver, Nspire MCP and Nspire Compute, free programs for TI-Nspire calculators.

![Four views of nspire.mattfor.com: the live Nspire Desktop window, interactive geometry on the Mathematics page, Nspire Driver commands with the file manager, and an Nspire MCP tool call with its plot](docs/images/showcase.png)

## Features

- The window of Nspire Desktop in the page: calculator, graphs, geometry, spreadsheet, statistics, notes and Python
- Exact algebra in the browser: Giac and MicroPython run as WebAssembly, without a server
- Ten live examples of mathematics, from geometry to differential equations
- Light and dark. No cookie, no tracker, no request to another host
- Open to every search engine, AI crawler and archive: `robots.txt`, `sitemap.xml`, `llms.txt` and JSON-LD

## Requirements

- Python or another static HTTP server to preview `site/`.
- Node.js to run the site checks and Prettier.
- Optional, to rebuild the WebAssembly modules in `engine/`: Rust with `wasm32-unknown-unknown`, `wasm-bindgen-cli`, a clone of `nspire-desktop` and Emscripten for Giac.

## Building

Clone the repository and serve `site/` locally:

```sh
git clone https://github.com/MattFor/nspire.mattfor.com
cd nspire.mattfor.com
python3 -m http.server 8000 --bind 127.0.0.1 -d site
```

Open `http://127.0.0.1:8000/` in a browser. Add `?engine` to the address to load the local Giac and Calculator WebAssembly modules when present in `site/app/`.

The link preview `site/images/share.gif` is a recording of `share/index.html`.

Run Prettier and the site test suite:

```sh
npx --yes prettier@3.9.6 --check .
node --test test/site.test.mjs
```

To rebuild the WebAssembly modules from a clone of `nspire-desktop` (default `../nspire-desktop`, or set `NSPIRE_DESKTOP`), run `engine/demo/build`, `engine/demo/icons`, `engine/geo/build` or `engine/calc/build`. See [engine/README.md](engine/README.md) and [engine/giac/README.md](engine/giac/README.md).

## License

MIT, see [LICENSE](LICENSE). By [MattFor](https://github.com/MattFor).

Bundled parts keep their own licences: [Giac](site/app/giac/LICENSE) (GPL-3), [MicroPython](site/app/micropython/LICENSE.txt) (MIT), [Cantarell](site/fonts/OFL.txt) (OFL-1.1) and [DejaVu](site/fonts/DEJAVU-LICENSE.txt).
