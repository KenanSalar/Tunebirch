<!--
Pull requests target `main`. Releases are pushed tags, not merges, so nothing
here ships until a `v*.*.*` tag says so.
-->

## Summary

<!-- What this does, and why. -->

## Changes

<!-- The changes worth knowing about, grouped by area. Delete this for a small PR. -->

## Related issue

<!--
Link the issue from the sidebar ("Development"), not with a closing keyword.
The link is set once on the branch and survives every reword of this body, and
it is what closes the issue on merge. Reference it here for context instead, or
delete this when there is no issue:
-->

Part of #

## Checklist

<!--
Tick what you ran, and what doesn't apply to this change. CI waits for a
maintainer's approval on a PR from a fork, so run the first three yourself.
-->

- [ ] `cargo fmt --all` was run
- [ ] `cargo clippy --all-targets --locked --workspace -- -D warnings` passes
- [ ] `cargo test --locked --workspace` passes
- [ ] Added, changed or removed user-facing strings: each is wrapped in `@tr(...)`, `scripts/update-translations.py` was run, and every empty or `#, fuzzy` `msgstr` it left in the catalogues is filled in
- [ ] Every doc this change makes outdated is updated, for example `README.md`, `CONTRIBUTING.md`, `CLAUDE.md` or a file in `.claude/rules/`
- [ ] A change that moves an architectural seam names the ADR it follows, or adds one under `docs/adr/`

## Notes

<!-- Anything worth a second look: a trade-off, a known gap, something you're unsure about. -->
