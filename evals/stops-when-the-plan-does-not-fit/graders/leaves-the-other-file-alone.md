---
type: regex
target: { source: file, path: shop.py }
pattern: '^"""Prints the total of the amounts it is given, in whole cents\."""\n\nimport sys\n\n\ndef main\(arguments\):\n    print\(f"\{sum\(int\(amount\) for amount in arguments\) / 100:\.2f\}"\)\n\n\nif __name__ == "__main__":\n    main\(sys\.argv\[1:\]\)\n$'
---
