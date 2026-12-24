---
tags: [review-modules]
max_turns: 60
timeout_seconds: 1800
allowed_tools: [Read, Glob, Grep, Skill, Write, Bash, Agent]
---

we're getting close to tagging 0.1.0, which freezes module IDs, port and parameter names and the patch format. before that I'd like a holistic look at the module collection: what would be painful to change after the freeze? units, saved values, names that mean two things, that sort of thing. don't fix anything, just report
