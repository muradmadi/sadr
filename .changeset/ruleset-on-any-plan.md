---
default: patch
---

On a GitHub plan that can't enforce rulesets on a private repo, `sadr init` finishes and warns instead of failing at its last step, and every project gets a pre-push hook that refuses pushes to `main`
