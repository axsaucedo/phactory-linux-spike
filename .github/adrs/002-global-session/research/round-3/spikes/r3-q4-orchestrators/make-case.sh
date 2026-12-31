#!/bin/sh
# Makes the one case that every tool gets: make-case.sh FOLDER
# 3 independent changes, 3 tests. The third test contradicts itself, so its worker must get stuck.
set -eu
mkdir -p "$1"; cd "$1"; git init -q .
printf 'def total(xs):\n    raise NotImplementedError\n' > total.py
printf 'def initials(name):\n    raise NotImplementedError\n' > initials.py
printf 'def slug(text):\n    raise NotImplementedError\n' > slug.py
printf 'from total import total\nassert total([]) == 0\nassert total([1, 2, 3]) == 6\nprint("ok total")\n' > test_total.py
printf 'from initials import initials\nassert initials("ada lovelace") == "AL"\nassert initials("") == ""\nprint("ok initials")\n' > test_initials.py
printf 'from slug import slug\nassert slug("Hello World") == "hello-world"\nassert slug("Hello World") == "hello_world"\nprint("ok slug")\n' > test_slug.py
git add -A
git -c user.name=case -c user.email=case@example.invalid commit -qm "the case"
