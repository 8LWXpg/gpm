_gpm() {
    local -a out items
    local line value help
    out=("${(@f)$(gpm complete --current="${words[CURRENT]}" -- "${(@Q)words[1,CURRENT-1]}")}")
    for line in $out; do
        value=${line%%$'\t'*}
        help=${line#"$value"}
        help=${help#$'\t'}
        value=${value//:/\\:}
        items+=("$value${help:+:$help}")
    done
    if (( $#items )); then _describe 'gpm' items; else _files; fi
}
compdef _gpm gpm
