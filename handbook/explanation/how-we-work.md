# How we work

Why a change reaches `main` the way it does.

## One gate, the same everywhere

`just check` is the gate, and CI runs the same recipes. A change that passes on your machine passes
in CI, and a failure in CI can be reproduced with one command. The tools are pinned in `mise.toml`,
so everyone runs the same versions, and Renovate proposes newer ones once a month.

## Pull requests only

Nothing reaches `main` except through a pull request whose `check` passed; a ruleset on GitHub
enforces it, for the owner too. That keeps `main` in a state that passes its own gate, which is
what lets a release be made from it at any time.

## Squash merges and Conventional Commit titles

Each pull request is squash-merged, so it becomes one commit on `main` whose message is the pull
request's title. The titles are Conventional Commits (`feat: …`, `fix: …`), and release-please
reads them to choose the next version and write the changelog: `feat` is a minor release, `fix`
and `perf` a patch, and a `!` after the type a major one. So a title is written for whoever reads
the changelog, saying what changed for them.

## Docs in four kinds

The handbook follows [Diátaxis](https://diataxis.fr): a tutorial teaches, a how-to guide gets one
thing done, reference states facts, and explanation, like this page, says why. Keeping them apart
keeps each page short and easy to find, and `just docs` keeps every page on the map and every link
working.
