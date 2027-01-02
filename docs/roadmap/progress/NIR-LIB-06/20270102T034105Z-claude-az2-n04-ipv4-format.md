# Progress event

- Blueprint: v1
- Milestone ID: NIR-LIB-06 (assignment N04)
- Event: TESTED
- UTC date/time: 2027-01-02
- Worker and role: Muse (implementation, A-Z continue slice N01-N05)
- Unique attempt/event ID: claude-az2-n04-ipv4-format
- Prior/superseded/reopened event paths: NIR-LIB-06 20270102T015406Z-claude-az-n04-ipv4-parse.md (extended)
- Scope / acceptance slice: IPv4 format + connect-by-text, loopback isolation
- Dependencies and evidence paths: lib/net/net.nirmal, lib/net/net_test.nirmal (existing gate entry)
- Base SHA: d83e53fb0a52d374a5474bf538fa932e650f4f14
- Tested exact SHA: working tree of this commit
- Branch / PR: muse/nirmal-platform-readiness / PR #586 draft

## Changes and evidence

ਪਤਾਲਿਖਤਜਾਲ formats four octets as dotted text (inverse of the strict
parser; invalid octet = empty text; returned text aliases the binary
staging buffer, documented). ਜੁੜੋਪਤਾਜਾਲ parses strictly then connects;
invalid text/hostname = -1 and opens no socket. Tests: format exact,
parse(format(x)) round-trip, boundary lengths 7/15, connect by text to
a loopback listener, split-send reassembly, two queued connections
isolated (bytes never cross), peer closure is EOF on that connection
only while the sibling still works. net_test exit 42 exact; gate 82/82
in both clean builds.

## Gate results

G2 PASS for this slice. N04 stays IN PROGRESS: IPv6 and half-close
remain BLOCKED (no hosted hook takes an IPv6 address or shutdown);
DNS resolution is a separate module and hostname connect is not
claimed.

## Review and next action

Independent review pending. Next: IPv6/half-close need hosted-hook
work in the compiler runtime, owner-reviewed.
