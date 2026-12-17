# sadr's handbook

These pages are for the people and agents who work on sadr. They follow
[Diátaxis](https://diataxis.fr): each page is one of four kinds, kept in its own folder, and doesn't
mix them.

| Kind | Answers | Write it as |
| --- | --- | --- |
| [Tutorials](#tutorials) | "Teach me, I'm new here" | One path, start to finish, that always works |
| [How-to guides](#how-to) | "How do I get this done?" | Steps toward one goal, for someone who knows the project |
| [Reference](#reference) | "What exactly is…?" | Facts, complete and dry, shaped like the thing they describe |
| [Explanation](#explanation) | "Why is it like this?" | Background, reasons and trade-offs |

[`AGENTS.md`](../AGENTS.md), at the root, is the short list of rules every contributor follows,
with pointers into these pages.

## Adding a page

Pick the kind first: a page that teaches and also lists every option is two pages. Put it in its
folder with a name that says what it covers, such as `how-to/deploy-a-release.md`, and add it to
the list below. `just docs`, part of `just check`, fails on a page outside the four folders, a page
missing from this list, and a broken link or `#anchor`.

## Tutorials

- [Your first change](tutorials/first-change.md): from a fresh clone to a merged pull request.

## How-to

- [Add a check that runs on your machine](how-to/add-a-local-check.md): a check too heavy for
  GitHub, which pull requests still have to pass.
- [Write a change note](how-to/write-a-change-note.md): what every pull request adds, so the next
  release says what it changed.

## Reference

- [CI](reference/ci.md): what runs on GitHub and on your machine, and what a pull request needs to
  merge.

## Explanation

- [How we work](explanation/how-we-work.md): why changes reach `main` the way they do.
