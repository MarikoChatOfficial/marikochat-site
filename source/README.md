# MarikoChat website — Rust / WebAssembly

A bilingual static website rebuilt in **Rust with Leptos CSR**. The browser app is compiled to WebAssembly by Trunk; there is no Rust web server or runtime backend.

## Why this is a static WASM site

The previous version used HTML, CSS, and a little JavaScript because that is the lightest way to publish a mostly static site. Rust is useful here as an alternative for typed application state and interactions, but a Rust server would add no benefit to pages that do not need server-side computation. GitHub Pages serves static files and cannot run a Rust server. This version keeps that deployment model: Rust runs in the browser as WebAssembly, and the host only serves `dist/`.

## Build and preview

Prerequisites: stable Rust, the `wasm32-unknown-unknown` target, and Trunk.

```sh
rustup target add wasm32-unknown-unknown
cargo install trunk
trunk serve --release
```

The local preview listens on port `8081`. To produce static files:

```sh
trunk build --release
```

When you are ready, publish the **contents of `dist/`** to GitHub Pages yourself. `public_url = "./"` keeps generated asset paths relative so the build can live at a project-site subpath. This workspace does not publish the site.

## Pages and interactions

- `/?lang=ru` and `/?lang=en` — bilingual landing page.
- `privacy.html` — standalone bilingual privacy policy; Trunk copies it to the published root so Google reviewers can open a direct, non-WASM URL. The landing page links to this file.
- Legacy `/?page=privacy&lang=ru` and `/?page=privacy&lang=en` routes show a link to the standalone policy.
- The hero shows the supplied 1356 × 855 main-workspace screenshot at up to 1000 px wide, preserving its aspect ratio. The Interactives section presents static sample states for all eight tools, checked against the supplied 1.9.132 source/build archive; the mock controls are inactive, the values are illustrative, and no services are connected.
- The fixed circular dock scrolls smoothly to sections and marks the active section; it moves out of the way when either app screenshot or the Interactives preview overlaps it.
- A single muted looping video is used as the background. There is no poster or second video layer; playback is retried after a user gesture or return to the tab, with a dark fallback on failure.
- Platform logos are local files sourced from official brand assets. Their sources are recorded in `brand-assets/ASSET-SOURCES.txt`.
- Download panel intentionally contains only version **1.9.132**, the installer button, and rounded size **264.6 MB**. No checksum or exact byte count is displayed.

The video, logo, brand resources, and standalone `privacy.html` are copied into `dist/` by Trunk. The Google Search Console verification file is also retained at the published root; after deployment, verify that its exact URL is reachable before requesting ownership verification in Search Console.
