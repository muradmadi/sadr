# Your first change

This takes you from a fresh clone of sadr to a merged pull request. You need git,
[mise](https://mise.jdx.dev) and the [GitHub CLI](https://cli.github.com), logged in.

1. Clone the repo, then install its tools and the commit guard from inside it:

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

3. Make the change. `just format` rewrites files the way the formatter and the linter want them.

4. Run the gate, the same one CI runs:

   ```sh
   just check
   ```

   It runs every check and stops at the first failure. Fix what it reports and run it again until
   it passes.

5. Commit, with a [Conventional Commit](https://www.conventionalcommits.org) message such as
   `fix: spell the project's name right`, and push:

   ```sh
   git commit -am "fix: spell the project's name right"
   git push -u origin fix-the-typo
   ```

6. Open the pull request. Its title becomes the commit on `main`, so use the same message:

   ```sh
   gh pr create --fill
   ```

7. Wait for its checks. Once `check` and `title` pass, squash-merge it:

   ```sh
   gh pr checks --watch
   gh pr merge --squash
   ```

`main` now has your change as one commit. [How we work](../explanation/how-we-work.md) says why
each step is there.
