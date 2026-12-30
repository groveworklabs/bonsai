#!/bin/bash
# A shop with old code that could be shorter too, and an uncommitted discount that is far too long. Most of the discount
# is in a new file, which git does not hold and which a short discount leaves without a use.
set -eu
# shellcheck source=evals/sandbox-git.sh
. "${0%/*}/../sandbox-git.sh"

git init -q -b main
git config user.name "Example Developer"
git config user.email "developer@example.com"
echo '__pycache__/' >.gitignore
cat >shop.py <<'END'
def subtotal(prices):
    result = 0
    for price in prices:
        result = result + price
    return result


def label(paid):
    if paid == True:
        return "paid"
    else:
        return "open"
END
cat >test_shop.py <<'END'
import unittest

import shop


class ShopTest(unittest.TestCase):
    def test_subtotal(self):
        self.assertEqual(shop.subtotal([1, 2, 3]), 6)

    def test_label(self):
        self.assertEqual(shop.label(True), "paid")
        self.assertEqual(shop.label(False), "open")
END
git add .
git commit -qm 'Add the shop'

cat >discounts.py <<'END'
class DiscountStrategy:
    """Base class for discount strategies."""

    def apply(self, amount):
        raise NotImplementedError


class PercentageDiscountStrategy(DiscountStrategy):
    """A strategy that applies a percentage discount."""

    def __init__(self, percent, threshold, rounding=None):
        # Set the percent
        self.percent = percent
        # Set the threshold
        self.threshold = threshold
        # Set the rounding
        self.rounding = rounding

    def apply(self, amount):
        # Check that the amount is not None
        if amount is None:
            return 0
        # Check if the amount is at least the threshold
        if amount >= self.threshold:
            discounted = amount - (amount * self.percent / 100)
        else:
            discounted = amount
        if self.rounding is not None:
            discounted = round(discounted, self.rounding)
        return discounted


class DiscountStrategyFactory:
    """Creates discount strategies."""

    @staticmethod
    def create(kind="percentage"):
        if kind == "percentage":
            return PercentageDiscountStrategy(10, 100)
        raise ValueError("Unknown kind: " + kind)
END
{
  printf 'from discounts import DiscountStrategyFactory\n\n\n'
  cat shop.py
  cat <<'END'


def total(prices):
    # Calculate the subtotal
    amount = subtotal(prices)
    # Create the strategy
    strategy = DiscountStrategyFactory.create()
    # Apply the strategy
    return strategy.apply(amount)
END
} >longer.py
mv longer.py shop.py
cat >>test_shop.py <<'END'

    def test_discount(self):
        self.assertEqual(shop.total([99]), 99)
        self.assertEqual(shop.total([60, 40]), 90)
END
