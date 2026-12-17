---
default: major
---

Releases come from knope change notes instead of release-please: every pull request adds a note in `.changeset/`, `check` fails without one, and knope keeps a release PR open with the next version and changelog
