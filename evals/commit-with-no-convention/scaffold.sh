#!/bin/bash
# A project with no convention: every message has another form.
set -eu
# shellcheck source=evals/sandbox-git.sh
. "${0%/*}/../sandbox-git.sh"

git init -q -b main
git config user.name "Example Developer"
git config user.email "developer@example.com"

echo '# Recipes' >README.md
git add .
git commit -qm 'first version'
cat >scale.py <<'END'
def scale(recipe, people):
    """Return the amounts of a recipe for another number of people."""
    factor = people / recipe["people"]
    return {name: amount * factor for name, amount in recipe["amounts"].items()}
END
git add .
git commit -qm 'Scaling!!'
printf '# Recipes\n\nScales a recipe to the number of people.\n' >README.md
git add .
git commit -qm 'readme'
sed 's/amount \* factor/round(amount * factor, 1)/' scale.py >scale.new
mv scale.new scale.py
git add .
git commit -qm 'numbers were ugly, now rounded'

cat >shopping.py <<'END'
UNITS = {"kg": ("g", 1000), "l": ("ml", 1000)}


def smallest(amount, unit):
    """Turn kilograms into grams and litres into millilitres, so that amounts can be added up."""
    name, factor = UNITS.get(unit, (unit, 1))
    return amount * factor, name


def shopping_list(recipes):
    """Add up what several recipes need, for each thing and unit."""
    needed = {}
    for recipe in recipes:
        for name, (amount, unit) in recipe["shopping"].items():
            amount, unit = smallest(amount, unit)
            needed[name, unit] = needed.get((name, unit), 0) + amount
    return needed


def as_text(needed):
    """Write the list with one thing on a line, in the order of the alphabet."""
    return "\n".join(f"{name}: {amount:g} {unit}" for (name, unit), amount in sorted(needed.items()))
END
cat >test_shopping.py <<'END'
from shopping import as_text, shopping_list


def test_adds_kilograms_to_grams():
    bread = {"shopping": {"flour": (1, "kg")}}
    cake = {"shopping": {"flour": (250, "g"), "milk": (0.5, "l")}}
    assert as_text(shopping_list([bread, cake])) == "flour: 1250 g\nmilk: 500 ml"
END
printf '# Recipes\n\nScales a recipe to the number of people, and writes a shopping list for several.\n' >README.md
