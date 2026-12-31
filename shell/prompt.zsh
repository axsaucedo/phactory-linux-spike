# phactory's colours for a powerlevel10k prompt. `ph setup` writes this file to ~/.ph, and
# `make dev-reinstall` that of the staging copy to ~/.ph-dev.
#
# `ph setup --zshrc` loads it at the end of ~/.zshrc:   [[ -z $PH_PANE ]] || source ${PH_DIR:-$HOME/.ph}/prompt.zsh
#
# Outside a ph pane it does nothing. It sets only colours: which segments there are, and what they say, stays
# yours. Two colours mean neon to ph (docs/look.md): in a Ghostty with ph's shader they turn and glow in the
# pane you are in and rest in the others, and everywhere else they are the theme's purple.
[[ -n $PH_PANE ]] || return 0

() {
  local neon='#b82cff' deep='#370d4d' ink='#0d0214' blue='#4aa3ff' amber='#ffb020' pink='#ff6ec7' red='#ff5c6c' grey='#8a8a8a'
  local s
  # paint SEGMENT LETTERS GROUND
  paint() { typeset -g "POWERLEVEL9K_$1_FOREGROUND=$2" "POWERLEVEL9K_$1_BACKGROUND=$3" }

  # Where you are: the bright piece.
  for s in DIR DIR_{DEFAULT,HOME,HOME_SUBFOLDER,ETC,NOT_WRITABLE}; do paint $s $ink $neon; done
  typeset -g POWERLEVEL9K_DIR_{SHORTENED,ANCHOR}_FOREGROUND=$ink

  # Git: clean is neon, changed files amber, untracked ones pink, a conflict red.
  paint VCS_CLEAN $neon $deep
  paint VCS_MODIFIED $amber $deep
  paint VCS_UNTRACKED $pink $deep
  paint VCS_CONFLICTED $red $deep
  paint VCS_LOADING $grey $deep

  # vi mode: quiet while you type, lit in command mode.
  paint VI_MODE_INSERT $neon $deep
  for s in NORMAL VISUAL OVERWRITE; do paint VI_MODE_$s $ink $blue; done

  # On the right. An error stays red.
  for s in OK OK_PIPE; do paint STATUS_$s $neon $deep; done
  for s in ERROR ERROR_PIPE ERROR_SIGNAL; do paint STATUS_$s $ink $red; done
  paint COMMAND_EXECUTION_TIME $blue $deep
  paint BACKGROUND_JOBS $amber $deep
  for s in VIRTUALENV ANACONDA; do paint $s $pink $deep; done
  paint KUBECONTEXT $blue $deep
  paint KUBECONTEXT_DEFAULT $blue $deep

  # The sign that is left of a prompt once its command ran (POWERLEVEL9K_TRANSIENT_PROMPT).
  typeset -g POWERLEVEL9K_PROMPT_CHAR_OK_{VIINS,VICMD,VIVIS,VIOWR}_FOREGROUND=$neon
  typeset -g POWERLEVEL9K_PROMPT_CHAR_ERROR_{VIINS,VICMD,VIVIS,VIOWR}_FOREGROUND=$red

  unfunction paint
  # powerlevel10k reads these when it starts. If it runs already (this file sourced by hand), again now.
  (( ! $+functions[p10k] )) || p10k reload
}
