# Vendored assets

`dagre.min.js` is the browser bundle of [`@dagrejs/dagre`](https://github.com/dagrejs/dagre)
version 1.1.4 (MIT, see `LICENSE-dagre.txt`), fetched from
`https://unpkg.com/@dagrejs/dagre@1.1.4/dist/dagre.min.js`.

It supplies the Sugiyama-style DAG layout positions for the topic view; the
viewer's own `app.js` renders the SVG. Serving it from the same origin keeps
the viewer self-contained (no CDN) and the CSP at `script-src 'self'`.
