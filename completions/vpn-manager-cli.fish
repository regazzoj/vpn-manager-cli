# Disable files
complete -c vpn-manager-cli -f

# All subcommands that vpn-manager-cli knows.
set -l commands connect disconnect edit list toggle

complete -c vpn-manager-cli -n "not __fish_seen_subcommand_from $commands" \
    -a "$commands"

# List all subcommands
complete -c vpn-manager-cli -n '__fish_use_subcommand' -a connect    -d 'Connect VPN'
complete -c vpn-manager-cli -n '__fish_use_subcommand' -a disconnect -d 'Disconnect VPN'
complete -c vpn-manager-cli -n '__fish_use_subcommand' -a edit       -d 'Edit VPN folders and connection to toggle'
complete -c vpn-manager-cli -n '__fish_use_subcommand' -a list       -d 'List all VPN configurations'
complete -c vpn-manager-cli -n '__fish_use_subcommand' -a toggle     -d 'Toggle connection on/off according to configuration'

# List with optional arguments
complete -c vpn-manager-cli -f -n "__fish_seen_subcommand_from list" \
    -l protocol -s p -ra "openvpn\tOpenVPN wireguard\tWireGuard" -d 'Protocol to filter on'

# Dynamic completions from list
set -l commands_for_list connect disconnect toggle

complete -c vpn-manager-cli -n "__fish_seen_subcommand_from $commands_for_list" \
    -a '(vpn-manager-cli list 2>/dev/null)' -d 'VPN connection'


# Help to display subcommands
complete -c vpn-manager-cli -n '__fish_seen_subcommand_from help' \
    -a 'connect disconnect edit list toggle'

# Global options
complete -c vpn-manager-cli -s v -l verbose -d 'Add verbosity (can be use multiple times)' -k
complete -c vpn-manager-cli -s h -l help -d 'Print help'
complete -c vpn-manager-cli -s V -l version -d 'Print version'