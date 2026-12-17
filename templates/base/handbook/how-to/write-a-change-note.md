# Write a change note

Every pull request adds a change note: a short file in `.changeset/` that says what the pull
request changes for someone using the project, and how much. knope turns the notes into the next
release's version and `CHANGELOG.md`. `check` fails a pull request that adds none.

1. Pick the kind of change:

   | Kind    | When                                                              |
   | ------- | ----------------------------------------------------------------- |
   | `major` | Something that worked before stops working, or works differently  |
   | `minor` | Something new someone can do                                      |
   | `patch` | A fix, or a change nobody using the project would notice         |

   Before 1.0, knope shifts each kind down one place: a `major` note makes `0.4.2` into `0.5.0`,
   and a `minor` or `patch` note makes it `0.4.3`.

2. Add a file to `.changeset/` named after the change, such as `.changeset/cook-step-by-step.md`.
   Between the `---` lines goes `default:` and the kind; under them, the summary as it should read
   in the changelog:

   ```markdown
   ---
   default: minor
   ---

   Cook a recipe one step at a time, with timers read from the recipe
   ```

   `knope document-change` asks for the kind and summary and writes the same file.

3. Commit it with the rest of the pull request.

A pull request with nothing to say to someone using the project, such as a refactor or a docs fix,
still adds a `patch` note: it makes a release, and the changelog says what it was. The release
pull request and Renovate's dependency updates need no note.
