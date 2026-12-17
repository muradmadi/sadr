# How we work

Why a change reaches `main` the way it does.

## One gate, the same everywhere

`just check` is the gate, and CI runs the same recipes. A change that passes on your machine passes
in CI, and a failure in CI can be reproduced with one command. The tools are pinned in `mise.toml`,
so everyone runs the same versions, and Renovate proposes newer ones once a month.

## Light on GitHub, heavy on your machine

GitHub's minutes are limited, so CI spends them only where they buy something. The gate runs once
for each pull request, and a merge to `main` runs nothing: the pull request passed already. Checks
too slow or heavy for that, such as a browser walk or mutation testing, run on a developer's machine
and post a status that the ruleset requires, so a pull request still can't merge without them.

The checks every change must pass stay on GitHub, because a status posted from a machine says only
that someone ran the check; GitHub can't tell. Heavy checks are trusted that far, and no further.

## Pull requests only

Nothing reaches `main` except through a pull request whose `check` passed; a ruleset on GitHub
enforces it, for the owner too. That keeps `main` in a state that passes its own gate, which is
what lets a release be made from it at any time.

## Cycles and merge commits

Work happens in [forge](https://github.com/scottfeltham/forge-skill) cycles: a full cycle plans
before it builds (Focus, Orchestrate), a HIL cycle starts from what "done" means (Refine), and both
build test-first (Generate) and check the result against the criteria (Evaluate). forge commits
after each step, so a cycle's commits read as the work's history.

One cycle is one pull request, and it lands with a merge commit rather than a squash. Every phase
commit stays on `main`, under a merge commit titled with the pull request's title, which says what
changed for someone using the project. `git log --first-parent` reads as one line per change;
the full log shows how each was made.

## Releases from change notes

Each pull request adds a change note saying what it changes for someone using the project, and
whether that's a major, minor or patch change. knope makes each release from the notes since the
last one. The notes, not the commit messages, decide the version, so forge's phase commits can say
what happened in the cycle while the notes say what changed for the user. Requiring a note on
every pull request keeps releases from falling behind the work.

## Agents merge too

Agents work here as contributors do, and may merge a pull request once its required checks pass.
The checks are the bar, not who presses the button. GitHub holds the workflows on the release
pull request, which the workflow's own token opens, until someone approves them; an agent can do
that with `just approve-release`.

## Docs in four kinds

The handbook follows [Diátaxis](https://diataxis.fr): a tutorial teaches, a how-to guide gets one
thing done, reference states facts, and explanation, like this page, says why. Keeping them apart
keeps each page short and easy to find, and `just docs` keeps every page on the map and every link
working.
