# The header of a Bonsai skill

This is for people who write Bonsai's skills. It says nothing about a user's project.

Every skill declares its place in the catalog in the `metadata` of its front matter, with these five keys in this order:

```yaml
metadata:
  layer: stage
  stage: plan
  calls: prototype
  reads: spec decision-record design-notes
  writes: plan
```

Each key is always present, and sits on one line with its whole value. A value is one or more lowercase names, with a hyphen inside a name of several words and one space between names. It has no quotes, commas, brackets or comments, and no name twice. `none` says that there is nothing to declare.

The front matter holds `name`, `description` and `metadata`, and no other key. The description is one line that starts with a letter. It holds no colon before a space or at its end, and no `#` after a space, because YAML reads those as something else. It holds no `bonsai:` either, because a description loads nothing.

A skill's folder holds `SKILL.md`, Markdown files in `references/`, and nothing else.

- **`layer`** is one of `loop`, `stage`, `style`, `project` and `technique`. Two skills sit outside those five and are each a layer of their own: the front door is `front-door`, and the conventions are `conventions`.
- **`stage`** is the one lifecycle stage the skill owns, by its name in the list below. No two skills own the same stage. Every stage skill owns one. A loop skill, a technique skill or `style` may own one. A project skill, the front door and the conventions own none, and a skill that owns none says `none`.
- **`calls`** names the skills this one loads, by the two sections below. Every skill but the front door and the conventions loads `conventions` as it starts: its `SKILL.md` names `bonsai:conventions`, and no header lists it. The front door declares `any`, because it loads whichever skill it is given; no other skill may.
- **`reads`** names the kinds of document the skill takes as input, and **`writes`** the kinds it creates or updates. The kinds are the ten that the conventions name.

## Which skills a skill may call

Calls go downward only. The layers stand on three levels:

1. `loop`
2. `stage`, `style` and `project`
3. `technique`

A skill may call any skill on a level below its own, not only on the next one. It calls none on its own level and none above, so a technique calls nothing.

## How the text names another skill

This holds for a skill's `SKILL.md` and for its reference files.

- **`bonsai:<name>`** is a load, and a load is never written in another way. So `calls` and the text name the same skills, and only `conventions` is in the text alone. No test can see a load that is put in other words, or a `reads` or `writes` that is not true to the text: a review has to look for both.
- **`/bonsai <name>`** tells the user what they could start. It is no call.
- **`<name>`** alone speaks of a skill without loading it, such as the skill itself, or one that is not to be loaded.

## Stages

This is the closed list. `docs/PRODUCT.md`, in Bonsai's own repository, says which skill owns which stage.

| Loop | Stages |
| :--- | :--- |
| Product | `ideate`, `research`, `define`, `prioritise` |
| Feature | `specify`, `experience-design`, `system-design`, `plan`, `review-document`, `review-change`, `answer-review`, `integrate` |
| Inner | `implement`, `verify`, `debug`, `simplify`, `commit` |
| Release and upkeep | `release`, `triage`, `audit`, `track-debt`, `update-dependencies`, `learn` |
| Across all of them | `review-security` |
