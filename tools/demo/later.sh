#!/bin/sh
# After tools/demo/setup.sh, while you watch the sidebar: a hidden session asks, one breaks off, and a hidden one finishes.
# The pauses are for you, to see each come.
set -u
PH=${PH_DEMO:-$HOME/.local/bin/ph-dev}
PAUSE=${PH_DEMO_PAUSE:-5}
"$PH" send water "needs The water shader needs a 40 MB texture pack. Download it?" --enter || exit 1
echo "water, hidden, asks: a row under HOLDS UP, and a banner after 2 s unless you are in it. ph focus --waiting goes there"
sleep "$PAUSE"
"$PH" send harness die --enter || exit 1
echo "harness broke off while it worked: a row under BROKE OFF"
sleep "$PAUSE"
"$PH" send sound finish --enter || exit 1
echo "sound, hidden, has finished: a row under TO READ, and no banner, since that can wait"
