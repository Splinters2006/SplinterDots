# Machine-specific settings can override these defaults.
: ${EDITOR:=nano}
: ${VISUAL:=$EDITOR}
export EDITOR VISUAL

typeset -U path PATH
path=("$HOME/.local/bin" $path)

HISTFILE="${XDG_STATE_HOME:-$HOME/.local/state}/arch-dotfiles/zsh/history"
HISTSIZE=20000
SAVEHIST=10000
local completion_dir="${XDG_CACHE_HOME:-$HOME/.cache}/arch-dotfiles/zsh"
(umask 077; mkdir -p "${HISTFILE:h}" "$completion_dir")

setopt auto_cd hist_ignore_dups hist_ignore_space hist_reduce_blanks share_history
bindkey -e
bindkey '^[[A' history-beginning-search-backward
bindkey '^[[B' history-beginning-search-forward

autoload -Uz compinit
compinit -i -d "$completion_dir/zcompdump-$ZSH_VERSION"
zstyle ':completion:*' menu select

alias ls='ls --color=auto'
alias ll='ls -lh'
alias la='ls -A'
alias ..='cd ..'
alias ...='cd ../..'

PROMPT='%F{cyan}%~%f %(?.%F{green}.%F{red})❯%f '
[[ ! -r "$ZDOTDIR/local.zsh" ]] || source "$ZDOTDIR/local.zsh"

if [[ ${ARCH_DOTFILES_STARSHIP:-1} == 1 ]] && (( $+commands[starship] )); then
    export STARSHIP_CONFIG="${STARSHIP_CONFIG:-${ZDOTDIR:h}/starship.toml}"
    eval "$(starship init zsh)"
fi
if [[ ${ARCH_DOTFILES_ZOXIDE:-0} == 1 ]] && (( $+commands[zoxide] )); then
    eval "$(zoxide init zsh)"
fi
