_gpm() {
    local IFS=$'\n'
    COMPREPLY=($(gpm complete --current="${COMP_WORDS[COMP_CWORD]}" -- "${COMP_WORDS[@]:0:COMP_CWORD}"))
    COMPREPLY=("${COMPREPLY[@]%%$'\t'*}")
}
complete -o default -F _gpm gpm
