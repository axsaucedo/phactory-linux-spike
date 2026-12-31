#!/bin/sh
# names-check.sh FOLDER: no home folder and no name of whoever builds ph stands in what ph ships, which others then read: the texts
# for the phantom and the agents, and all else in src/ and skills/. The names are asked for here and now, so none stands in this
# file. The public address of a repository may have one. A login that is a plain word, such as "user", finds that word too.
cd "$1" || exit 2
names=$({ id -un; git config user.name | tr ' ' '\n'; } | awk 'length > 2')
lines() { git grep -nI '' -- src skills | sed -E 's#github\.com/[A-Za-z0-9-]+##g'; }
found=$(lines | grep -E '/(Users|home)/[A-Za-z0-9._-]'; [ -z "$names" ] || lines | grep -wF "$names")
[ -z "$found" ] || { echo "$found"; echo "These lines have a home folder or the name of who builds this. ph ships them to everybody: say it without."; exit 1; }
