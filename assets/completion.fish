function __gpm_complete
    set -l cur (commandline -ct)
    gpm complete --current="$cur" -- (commandline -opc)
end
complete -c gpm -a '(__gpm_complete)'
