#!/bin/sh
# official.sh DIR   makes DIR/claude.pam, codex.pam and copilot.pam from DIR/../svg/{claude,openai,githubcopilot}.svg,
# fetching those from the public icon set lobehub/icons if they are not there. For your own eyes: the logos belong to
# their companies, so DIR has to be outside of the repository or ignored by it. Needs rsvg-convert and magick.
set -e
dir=${1:-$(git -C "$(dirname "$0")" rev-parse --show-toplevel)/tmp/agent-logos/official}; mkdir -p "$dir" "$dir/../svg"; svg=$(cd "$dir/../svg" && pwd)
one() { # FILE NAME COLOUR
    [ -f "$svg/$1.svg" ] || curl -fsSL --max-time 20 -o "$svg/$1.svg" "https://unpkg.com/@lobehub/icons-static-svg@latest/icons/$1.svg"
    sed 's/ height="1em"//; s/ width="1em"//' "$svg/$1.svg" | sed "s/fill=\"currentColor\"/fill=\"$3\" width=\"256\" height=\"256\"/" | rsvg-convert -o "$svg/$2.png"
    magick "$svg/$2.png" -depth 8 -define pam:tuple-type=RGB_ALPHA "PAM:$dir/$2.pam"
}
one claude claude '#D97757'; one openai codex '#EBEDF7'; one githubcopilot copilot '#998CFF'
ls "$dir"
