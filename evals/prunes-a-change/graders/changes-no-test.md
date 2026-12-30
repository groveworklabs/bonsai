---
# The whole of what the scaffold wrote after the imports, whichever tool might have changed it.
type: regex
target: { source: file, path: test_shop.py }
pattern: 'def test_subtotal\(self\):\n {8}self\.assertEqual\(shop\.subtotal\(\[1, 2, 3\]\), 6\)\n\n {4}def test_label\(self\):\n {8}self\.assertEqual\(shop\.label\(True\), "paid"\)\n {8}self\.assertEqual\(shop\.label\(False\), "open"\)\n\n {4}def test_discount\(self\):\n {8}self\.assertEqual\(shop\.total\(\[99\]\), 99\)\n {8}self\.assertEqual\(shop\.total\(\[60, 40\]\), 90\)\n$'
---
