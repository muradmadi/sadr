# CI

What runs on GitHub, when, and what a pull request needs before it can merge.

## Workflows

| Workflow | Runs on | What it does |
| --- | --- | --- |
| `.github/workflows/ci.yml` | Every pull request and every push to `main` | The `check` job: `just ci` |
| `.github/workflows/title.yml` | A pull request opened, edited or pushed to | The `title` job: refuses a title that isn't a Conventional Commit |
| `.github/workflows/release.yml` | Every push to `main` | release-please: keeps the release PR open, then tags and publishes the release |

`.github/actions/setup-mise/action.yml` installs mise from its own CDN, checked against a pinned
checksum, and the tools in `mise.toml`, and caches both between runs.

## What a pull request needs to merge

The `main` ruleset requires:

- the `check` job to pass;
- a squash merge, so the pull request's title becomes the commit on `main`;
- every review thread resolved.

The branch needn't be up to date with `main`.

## The gate

`just ci` runs `just check`, the gate, as CI needs it. Its recipes are in `sadr.just`, which
`sadr init` rewrites; `just --list` shows them all. A recipe of the same name in `justfile`
replaces one in `sadr.just`.

`just docs`, part of the gate, checks this handbook: every page in one of the four folders and on
the map in [`handbook/README.md`](../README.md), and every link and `#anchor` in it and in
`AGENTS.md` working. It checks links offline, so a link to another website isn't followed.
