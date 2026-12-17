# Your first change

This takes you from a fresh clone of sadr to a merged pull request, through one small
[forge](https://github.com/scottfeltham/forge-skill) cycle. You need git,
[mise](https://mise.jdx.dev), the [GitHub CLI](https://cli.github.com), logged in, and Claude Code
with the forge skill.

1. Clone the repo, then install its tools and the git hooks from inside it:

   ```sh
   mise install
   just setup
   ```

2. Start a branch from an up-to-date `main`:

   ```sh
   git switch main
   git pull --ff-only
   git switch -c fix-the-typo
   ```

3. Start a HIL cycle for the change: ask Claude to "start a HIL forge cycle to fix the typo in the
   README". forge writes the acceptance criteria first (Refine), then makes the change test-first
   (Generate), then checks it against the criteria (Evaluate), committing after each step with the
   phase as the prefix, such as `refine: …` or `generate: …`.

4. Run the gate, the same one CI runs:

   ```sh
   just check
   ```

   It runs every check and stops at the first failure. Fix what it reports, commit, and run it
   again until it passes. `just format` fixes formatting.

5. Push the branch and open the pull request. Its title becomes the merge commit's title on `main`,
   so say what changed for someone using sadr:

   ```sh
   git push -u origin fix-the-typo
   gh pr create --title "Spell the project's name right"
   ```

   Fill in the template's sections, with the gate's real output under Verification.

6. Wait for its checks, then merge it:

   ```sh
   gh pr checks --watch
   gh pr merge --merge
   ```

`main` now has your change, with each of the cycle's commits under one merge commit.
[How we work](../explanation/how-we-work.md) says why each step is there.
