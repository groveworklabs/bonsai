# Holds a plugin's skills to the header, the calls, the hand-offs and the budgets that the conventions and
# conventions/references/header.md describe. Prints one line for each fault, which starts with the skill's name.
# tests/skills.sh runs it in the folder of the skills, on the names Claude Code bundles and then on every Markdown file
# below that folder. It counts bytes, so it needs LC_ALL=C.

function fault(skill, what) { print skill ": " what }

# A fault in the front matter. One is enough: what follows it would only repeat it.
function unread(what) {
  if (!(skill in broken)) fault(skill, what)
  broken[skill] = 1
  unreadable = 1
}

# Puts each name that stands between backquotes in a list, with a value, and returns how many there were.
function names(text, list, value,    n) {
  while (match(text, /`[^`]+`/)) {
    list[substr(text, RSTART + 1, RLENGTH - 2)] = value
    text = substr(text, RSTART + RLENGTH)
    n++
  }
  return n
}

BEGIN {
  keys = split("layer stage calls reads writes", key, " ")
  name_form = "[a-z][a-z0-9]*(-[a-z0-9]+)*"
  # YAML reads these as a boolean or as nothing, where a name has to be a string.
  keyword = "^(true|false|yes|no|on|off|y|n|null)$"
  # The two skills outside the levels, with the layer of each.
  outside["bonsai"] = "front-door"
  outside["conventions"] = "conventions"
}

FNR == 1 {
  present[FILENAME] = 1
  depth = split(FILENAME, folder, "/")
  skill = folder[2]
  main = depth == 3 && folder[3] == "SKILL.md"
  front = main
  section = ""
  table = 0
  if (main) {
    skills[++count] = skill
    exists[skill] = 1
    next_key = 0
  }
}

FILENAME == ARGV[1] { bundled[$0]; next }

main { bytes[skill] += length($0) + 1 }

main && FNR == 1 {
  if ($0 == "---") next
  unread("has no front matter: line 1 of SKILL.md has to be `---`")
  front = 0
}

front && $0 == "---" {
  front = 0
  if (!(skill in name) || !(skill in description) || next_key <= keys)
    unread("its front matter needs `name`, `description` and `metadata` with " keys " keys, as header.md shows")
  next
}

front && next_key >= 1 && next_key <= keys {
  this = key[next_key++]
  if ($0 !~ "^  " this ": " name_form "( " name_form ")*$")
    unread("line " FNR " has to be `  " this ": ` and lowercase names, with one space between them and no more")
  value[skill, this] = substr($0, length(this) + 5)
  n = split(value[skill, this], word, " ")
  for (i = 1; i <= n; i++) {
    if (word[i] == "none" && n > 1) unread("line " FNR ": `none` stands alone")
    if (given[skill, this, word[i]]++) unread("line " FNR " names `" word[i] "` twice")
  }
  next
}

front {
  if ($0 == "metadata:" && !next_key) next_key = 1
  else if (/^name: ./ && !(skill in name)) name[skill] = substr($0, 7)
  else if (/^description: ./ && !(skill in description)) {
    description[skill] = substr($0, 14)
    # What a plain value of YAML can start with, and what would end it early.
    if (description[skill] !~ /^[A-Za-z\200-\377]/ || description[skill] ~ /:[ \t]|[ \t]#|:$/ || tolower(description[skill]) ~ keyword)
      unread("line " FNR ": YAML reads this description as something else: start with a letter, and write no `: `, no ` #` and no `:` at the end")
    if (/bonsai:[A-Za-z0-9_-]/) unread("line " FNR ": a description loads no skill: write its name without `bonsai:`")
  } else unread("line " FNR " does not belong in the front matter: it holds `name`, `description` and `metadata`, once each, on one line, and no other key")
  next
}

# The lists that are closed, each from the one place that states it.
/^## / { section = $0 }
FILENAME == "./conventions/references/header.md" {
  if (section == "## Which skills a skill may call" && /^[0-9]+\. /) levels += names($0, level, $1 + 0)
  if (section == "## Stages" && /^\|/) stages += names($0, stage, 1)
}
!/^\|/ { table = 0 }
FILENAME == "./conventions/SKILL.md" && table { split($0, cell, "|"); kinds += names(cell[2], kind, 1) }
/^\| Kinds / { table = 1 }

# The rows of the front door's table, each as its layer and its skill.
FILENAME == "./bonsai/SKILL.md" && /^ *\|/ {
  if (separated) {
    split($0, cell, "|")
    row = cell[2] " " cell[3]
    gsub(/[ `]+/, " ", row)
    gsub(/^ | $/, "", row)
    if (!listed[row]++) rows[++row_count] = row
  }
  if (/^ *\| *:?-/) separated = 1
}

# `bonsai:<name>` in a skill's text stands for loading that skill.
{
  text = $0
  while (match(text, /bonsai:[A-Za-z0-9_-]+/)) {
    loaded = substr(text, RSTART + 7, RLENGTH - 7)
    if (main) loads_at_start[skill, loaded] = 1
    if (!((skill, loaded) in loads)) loading[skill] = loading[skill] " " loaded
    loads[skill, loaded] = 1
    text = substr(text, RSTART + RLENGTH)
  }
}

# A link from a SKILL.md to one of the skill's reference files.
main {
  text = $0
  while (match(text, /\]\(references\/[^)#]+/)) {
    links[++link_count] = skill " " substr(text, RSTART + 2, RLENGTH - 2)
    text = substr(text, RSTART + RLENGTH)
  }
}

# The level a skill stands on: above them all for the front door, and below for the conventions.
function place(skill) {
  if (skill == "conventions") return 99
  return (value[skill, "layer"] in level) ? level[value[skill, "layer"]] : 0
}

function check_name(skill) {
  if (skill !~ "^" name_form "$")
    fault(skill, "a name is lowercase letters and digits, starts with a letter, and has single hyphens between words")
  else if (skill ~ keyword || skill == "none" || skill == "any")
    fault(skill, "YAML or a header gives this word another meaning: choose another name")
  if (skill in bundled) fault(skill, "Claude Code bundles a command of this name: choose another")
}

function check_place(skill, layer, own) {
  if (skill in outside) {
    if (layer != outside[skill]) fault(skill, "its layer has to be `" outside[skill] "`")
  } else if (!(layer in level)) {
    fault(skill, "`" layer "` is not one of the layers in header.md")
    return
  }
  if (own == "none") {
    if (layer == "stage") fault(skill, "a stage skill owns a stage: name it, or choose another layer")
  } else if (!(own in stage)) fault(skill, "`" own "` is not one of the stages in header.md")
  else if (layer == "project" || skill in outside) fault(skill, "a skill of the layer `" layer "` owns no stage: write `none`")
  else if (own in owner) fault(skill, "the stage `" own "` belongs to `" owner[own] "` already: only one skill may own it")
  else owner[own] = skill
}

function check_calls(skill, calls,    n, i, call, to) {
  if (skill == "bonsai" && calls != "any") fault(skill, "the front door has to declare `calls: any`")
  n = split(calls, call, " ")
  for (i = 1; i <= n; i++) {
    to = call[i]
    declared[skill, to] = 1
    if (to == "none") continue
    if (to == "any") {
      if (skill != "bonsai") fault(skill, "`calls: any` is for the front door only: name the skills")
    } else if (to == "conventions") fault(skill, "`conventions` is not listed in `calls`, because every skill loads it")
    else if (!(to in exists)) fault(skill, "calls `" to "`, but there is no such skill")
    else {
      # A layer that is not known has no level to compare.
      if ((to in outside || (value[to, "layer"] in level)) && place(to) <= place(skill))
        fault(skill, "calls `" to "`, which is not on a level below its own: calls go downward only")
      if (!((skill, to) in loads)) fault(skill, "declares that it calls `" to "`, but its text never says `bonsai:" to "`")
    }
  }
  n = split(loading[skill], call, " ")
  for (i = 1; i <= n; i++) {
    to = call[i]
    if (to == "conventions" || (skill, to) in declared) continue
    if (!(to in exists)) fault(skill, "its text says `bonsai:" to "`, but there is no such skill")
    else if (calls != "any")
      fault(skill, "its text says `bonsai:" to "`, which `calls` does not list: add it, write `/bonsai " to "` to tell the user of it, or write `" to "` without the prefix if this is no call")
  }
  if (!(skill in outside) && !((skill, "conventions") in loads_at_start))
    fault(skill, "its SKILL.md has to say that it loads `bonsai:conventions`")
}

function check_documents(skill, way,    n, i, document) {
  n = split(value[skill, way], document, " ")
  for (i = 1; i <= n; i++) {
    if (document[i] == "none") continue
    if (!(document[i] in kind)) fault(skill, "`" way ": " document[i] "` is not one of the kinds in the conventions")
    else if (way == "writes") written[document[i]] = 1
    else readers[++reading] = skill " " document[i]
  }
}

# Claude Code re-attaches the skills after compaction, the last one loaded first, and keeps 25,000 tokens in all and the
# first 5,000 of each. Version 2.1.358 counts four characters as a token. The models' own count was one for 3.1 to 3.2
# bytes of the conventions, and about 240 for what comes with each load, so this takes 3 and 250. By that a SKILL.md
# within its budget is never near 5,000.
function check_chain(skill,    n, i, j, m, chain, seen, call, total, tokens) {
  chain[n = 1] = skill
  chain[++n] = "conventions"
  seen[skill] = seen["conventions"] = seen["none"] = 1
  for (i = 1; i <= n; i++) {
    total += bytes[chain[i]]
    m = split(value[chain[i], "calls"], call, " ")
    for (j = 1; j <= m; j++) if (!seen[call[j]]++) chain[++n] = call[j]
  }
  tokens = total / 3 + 250 * n
  if (tokens > 25000)
    fault(skill, "the skills it can load come to more than the 25000 tokens Claude Code keeps after compaction: " int(tokens) " in " n " skills; shorten them, or call fewer")
}

END {
  if (!levels) fault("conventions", "cannot read the layers and their levels in references/header.md")
  if (!stages) fault("conventions", "cannot read the table of stages in references/header.md")
  if (!kinds) fault("conventions", "cannot read the table of document kinds in SKILL.md")

  for (i = 1; i <= count; i++) {
    skill = skills[i]
    check_name(skill)
    if (bytes[skill] >= 8000) fault(skill, "SKILL.md holds " bytes[skill] " bytes and has to stay under 8000: move text into references/")
    if (skill in broken) continue
    if (name[skill] != skill) fault(skill, "the name in its front matter is not the name of its folder")
    # Without the bytes that continue a character, the bytes are the characters.
    gsub(/[\200-\277]/, "", description[skill])
    described += length(description[skill])
    if (length(description[skill]) >= 200)
      fault(skill, "its description holds " length(description[skill]) " characters and has to stay under 200")
    check_place(skill, value[skill, "layer"], value[skill, "stage"])
    check_calls(skill, value[skill, "calls"])
    check_documents(skill, "reads")
    check_documents(skill, "writes")
    if (value[skill, "layer"] == "loop") check_chain(skill)
    row = value[skill, "layer"] " " skill
    if (listed[row] != 1) fault(skill, "the front door has to list it once, with its layer")
    delete listed[row]
  }

  if (described >= 7000) fault("all skills", "their descriptions hold " described " characters and have to stay under 7000: shorten the longest")
  for (i = 1; i <= reading; i++) {
    split(readers[i], pair, " ")
    # A skill whose header cannot be read may be the one that writes it.
    if (!unreadable && !(pair[2] in written)) fault(pair[1], "reads `" pair[2] "`, which no skill writes: declare it once a skill does")
  }
  for (i = 1; i <= link_count; i++) {
    split(links[i], pair, " ")
    if (!("./" pair[1] "/" pair[2] in present)) fault(pair[1], "links to `" pair[2] "`, which is not there or is empty")
  }
  for (i = 1; i <= row_count; i++) {
    split(rows[i], pair, " ")
    if (rows[i] in listed && !(pair[2] in broken)) fault("bonsai", "its table lists `" rows[i] "`, but there is no such skill in that layer")
  }
}
