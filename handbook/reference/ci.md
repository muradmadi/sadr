# CI

What runs on GitHub and what runs on your machine, when, and what a pull request needs before it
can merge.

## Workflows

| Workflow | Runs on | What it does |
| --- | --- | --- |
| `.github/workflows/ci.yml` | Every pull request | The `check` job: a change note required, then `just ci`. It also passes the `release-` checks on every pull request but the release PR |
| `.github/workflows/cache.yml` | A push to `main` that changes what the caches hold, as its `paths` list | Fills the caches pull requests start from |
| `.github/workflows/release.yml` | Every push to `main` | knope: releases a new version once its release PR merges, and keeps the release PR up to date |

A merge to `main` runs no gate: the pull request passed it already. Two pull requests that pass
alone can still clash once both are merged; the release PR's `check` runs on `main` as it is by
then, so a clash is caught before it's released.

## Releases

On every push to `main`, `release.yml` does two things in order. If the commit carries a version
with no tag yet, as merging the release PR does, it tags that commit, publishes a GitHub Release
with the version's notes from `CHANGELOG.md`, and starts `publish.yml` if the project has one; on
any other commit it releases nothing. Then it runs `knope prepare-release` on the `release` branch,
from `main` as it is: that bumps the version from the change notes, moves them into `CHANGELOG.md`
and deletes them, and the workflow opens or updates the release PR, or closes it once `main` has
no notes left. GitHub holds the release PR's workflows until someone approves them, as the
workflow's own token opened it; `just approve-release` does. If a release failed, re-run its job
from the run's page: it tags the same commit and finishes what it started.

## Caches

`.github/actions/setup-mise/action.yml` installs mise from its own CDN, checked against a pinned
checksum, and the tools in `mise.toml`, and caches both. A Rust project's `check` also caches the
dependencies it built. A pull request can restore a cache saved on `main` or by an earlier run of
its own, but not one another pull request saved; `cache.yml` keeps the caches on `main` current, so
a new pull request needn't download every tool or build every dependency again.

## What a pull request needs to merge

The `main` ruleset requires:

- the `check` job to pass, which needs the pull request to add a change note in `.changeset/`
  ([Write a change note](../how-to/write-a-change-note.md)), unless it's the release PR or
  Renovate's;
- each check added with `just require-check` to have posted a passing status, listed here:
  - none yet;
- a merge commit, titled with the pull request's title, so a cycle's commits stay on `main`;
- every review thread resolved.

The branch needn't be up to date with `main`.

GitHub enforces rulesets on a private repo only on a paid plan. On a free one, `sadr init` warns
that it couldn't create the ruleset, and nothing on GitHub stops a merge: merge only once the
checks pass. The pre-push hook in `.githooks/pre-push` refuses pushes to `main` on every clone
either way.

## Checks run on your machine

A check too slow or heavy for every pull request on GitHub runs on a developer's machine and
reports to the pull request with a commit status; [Add a check that runs on your
machine](../how-to/add-a-local-check.md) sets one up.

- `just post-status <name>` posts `<name>` as passed on the head of this branch's pull request. It
  posts only from a tree with nothing uncommitted whose `HEAD` is the pull request's head, so the
  status is for exactly what was checked. Anywhere else it says why and posts nothing.
- `just require-check <name>` adds `<name>` to the checks the `main` ruleset requires.
- A check whose name starts with `release-` is required only on the release PR. On every other pull
  request `ci.yml` passes it without running it; on the release PR it waits at pending until it's
  run and posted.

A status says that someone who can push to the repo ran the check; GitHub can't tell whether they
did. So the checks every change must pass stay in `check`, on GitHub, and checks on your machine are
for what's too slow or heavy for that.

## The gate

`just ci` runs `just check`, the gate, as CI needs it. Its recipes are in `sadr.just`, which
`sadr init` rewrites; `just --list` shows them all. A recipe of the same name in `justfile`
replaces one in `sadr.just`.

`just docs`, part of the gate, checks this handbook: every page in one of the four folders and on
the map in [`handbook/README.md`](../README.md), and every link and `#anchor` in it and in
`AGENTS.md` working. It checks links offline, so a link to another website isn't followed.
