# Tag every merge to main with a version

Status: Decided (Nate's standing rule, 5 Dec 2026; implemented 6 Dec 2026)

Every push to `main` gets an annotated git tag, made by `.github/workflows/tag-main.yml`. Default bump is patch;
`[minor]` and `[major]` in the commit subject bump higher. Details: `docs/workflow/version-tags.md`.

Why: Nate wants every merge addressable by version. The in-game version (Cargo.toml and the changelog) is still set by
hand at milestones, so the two numbers can differ until they are linked.
