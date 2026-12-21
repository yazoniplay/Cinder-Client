# Cinder website

A standalone, dependency-free static landing page for Cinder Client.

## Preview locally

Open `index.html` in a browser, or serve this folder with any static file server.

## Deploy

The GitHub Actions workflow at `.github/workflows/website.yml` publishes this folder to GitHub Pages on pushes to `main` that change `website/**`.

Before the first deploy, enable GitHub Pages in repository Settings → Pages and set **Build and deployment → Source** to **GitHub Actions**. The workflow does not have permission to create the Pages site automatically.

## Content notes

The site intentionally describes Cinder as in development. It links to the repository instead of advertising a nonexistent installer or release. Feature descriptions are based on the project's current design direction and may change as implementation progresses.
