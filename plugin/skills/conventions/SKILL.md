---
name: conventions
description: The conventions every Bonsai skill follows. Use when a Bonsai skill says to load them, or when writing or checking the header of a Bonsai skill.
metadata:
  layer: conventions
  calls: none
  reads: none
  writes: none
---

# Conventions

## The header of a skill

Every skill declares its place in the catalog in the `metadata` of its front matter, with these four keys in this order:

```yaml
metadata:
  layer: stage
  calls: test-first prove
  reads: spec design-notes
  writes: plan
```

Each key is always present, and sits on one line with its whole value. A value is one or more lowercase names, with a hyphen inside a name of several words and one space between names. It has no quotes, commas, brackets or comments. `none` says that there is nothing to declare.

- **`layer`** is one of `loop`, `stage`, `technique`, `project` and `style`. Two skills sit outside those five and are each a layer of their own: the front door is `front-door`, and this skill is `conventions`.
- **`calls`** names the skills this one loads. Calls go downward only: a loop skill calls stage skills, and a stage skill calls technique skills. Every skill but the front door and this one loads `conventions` as it starts, so no header lists it. The front door declares `any`, because it loads whichever skill it is given; no other skill may.
- **`reads`** names the kinds of document the skill takes as input.
- **`writes`** names the kinds of document it creates or updates.
