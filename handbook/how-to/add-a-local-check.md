# Add a check that runs on your machine

Some checks are too slow or heavy to run on GitHub for every pull request: a browser walk of every
screen, mutation testing, building a production image. Run one on your machine instead, and make
pull requests wait for it: its recipe ends by posting a status on the pull request, and the `main`
ruleset requires that status. [CI](../reference/ci.md#checks-run-on-your-machine) says how the
pieces fit.

1. Write the check as a recipe in `justfile`, and end it with `just post-status <name>`. A recipe
   stops at the first command that fails, so it posts only once everything before it passed:

   ```just
   # Walk every screen, then post `shots` on the pull request
   shots:
       bun scripts/shots.ts
       just post-status shots
   ```

   If it's needed only before a release, such as building the production image, name it
   `release-<something>`. Every other pull request then passes it without running it.

2. Make the ruleset require it. This changes the repo's settings, so `gh` has to be logged in as
   someone who can administer the repo:

   ```sh
   just require-check shots
   ```

3. Add it to the CI section of `AGENTS.md`, so every contributor runs it, for example: "Run
   `just shots` after the last push to a pull request; it posts the `shots` status the pull request
   needs to merge."

4. Add it to the list in [CI](../reference/ci.md#what-a-pull-request-needs-to-merge).

From then on a pull request waits for `shots` until someone runs `just shots` on its head, with
nothing uncommitted, and the check passes. A status belongs to one commit, so a push after that
needs the check run again.

Renovate's pull requests wait for it too, so they stop merging themselves: run the check on them,
or name it `release-…` if it can wait until a release.

To stop requiring a check, remove it from the `main` ruleset in the repo's settings on GitHub, under
Rules, then Rulesets.
