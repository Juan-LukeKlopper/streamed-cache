# Visual documentation

Interactive design notes for `streamed-cache`, published at:

**https://juan-lukeklopper.github.io/streamed-cache/**

## Structure

```text
index.html                 authored walkthrough page
assets/styles.css          external stylesheet, unminified and sectioned
assets/theme-init.js       early theme selection (dark/light)
assets/app.js              theme toggle, diagram frame theming and auto-fit
diagrams/*.html            self-contained interactive Archify viewers (generated)
diagrams/source/*.json     readable diagram definitions used to generate the viewers
```

## Regenerating diagrams

The viewers are generated with Archify 3.1.0 from the JSON files in `diagrams/source/`. From the
`streamed-cache/` directory, using the Archify CLI/skill:

```sh
archify finalize architecture docs/diagrams/source/architecture.json docs/diagrams/architecture.html --quality showcase
archify finalize sequence docs/diagrams/source/slow-fetch-race.json docs/diagrams/slow-fetch-race.html --quality showcase
archify finalize workflow docs/diagrams/source/default-vs-streamed.json docs/diagrams/default-vs-streamed.html --quality showcase
```

The generated HTML files are self-contained and should not be hand-edited.
