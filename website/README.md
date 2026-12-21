# Cinder website

A standalone, dependency-free static website for Cinder Client.

## Preview locally

Open \`index.html\` in a browser, or serve this folder with any static file server.

## Deploy

The GitHub Actions workflow at \`.github/workflows/website.yml\` publishes this folder to GitHub Pages on pushes to \`main\` that change \`website/**\`.

The page is intentionally product-focused: it presents the current launcher UI as an early-build preview, labels planned client modules as roadmap items, and does not advertise an installer or public release that does not exist yet.

## Artwork

Minecraft Java shader screenshots are loaded from the original 9Minecraft image CDN. See the repository's \`IMAGE-CREDITS.md\` for source pages and attribution notes.