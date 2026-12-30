# Gluetun for lemonfiber

**Routes torrent traffic through your VPN and blocks it if the VPN drops.**
Gluetun is one of the parts the stack lemonfiber ships is built from.
Without it: Your home IP is visible to every peer.

## How lemonfiber carries it

The default bundle in
[lemonfiber-plugins](https://github.com/lemonfiber/lemonfiber-plugins) pins this
repository by a revision and the digests of its manifest and its tree, and
lemonfiber compiles that tree in.
lemonfiber assembles Gluetun into the stack it ships as a stack service.
Gluetun's image is its own. The adapter that speaks lemonfiber's
`network.egress-guard@1` contract in front of it is built from this repository,
and its image is published from every commit on `main` and from the release
train's tag. The manifest runs that adapter beside Gluetun, sharing Gluetun's configuration
directory. The catalogue's pin moves by a reviewed pull request.

## Closed from its first moment

The manifest names `/iptables/post-rules.txt` as the file Gluetun runs after its own
rules. lemonfiber writes it and starts Gluetun's network closed: until those rules
have run, no packet from that network lives beyond this machine, whatever else runs
in it.

This machine itself can be reached from there meanwhile. Where a resolver runs on it,
such as Pi-hole, a container you put in that network yourself can have names asked
through it, outside the VPN, for as long as the guard is starting. The services
lemonfiber runs in there start only after the guard has closed the network, so none of
them asks it anything; start a container of your own only once the guard is healthy.

Once those rules have run, Docker's own resolver is refused in that network, so no name
is asked outside the VPN. The names of the stack's own services, such as `sonarr`, are
known to that resolver alone: a container you put in that network yourself cannot reach
them by name. No setting changes that.

## Your own WireGuard server

`gluetun:provider` set to `custom` takes a WireGuard server of your own, whose
settings are `gluetun:endpoint-ip`, `gluetun:endpoint-port` and `gluetun:endpoint-key`.
The server is given as an IP address: a name is not resolved.
A server that also asks for a preshared key is not supported.

## What is here

| Path | What it is |
| --- | --- |
| `plugin.toml` | The part's manifest |
| `recordings/gluetun/` | The responses its claims are proved against |
| `stand-ins/` | What stands in, while recording, for the hosts Gluetun reaches through its tunnel |
| `Cargo.toml`, `src/` | The adapter, built on `lemonfiber-adapter-kit` |
| `Dockerfile` | The adapter's image |
| `conformance/` | One recording per case of `network.egress-guard@1`, answered by the adapter in front of the pinned Gluetun |
| `targets.toml` | The lemonfiber its checks run against |
| `proofs.json` | What those checks said, committed |

## Checks

The plugin verdict is one job of spec's
[`first-party-plugin`](https://github.com/lemonfiber/spec/blob/main/.github/workflows/first-party-plugin.yml)
workflow: the manifest as the lemonfiber `targets.toml` names reads it, every
proof against its recording, every conformance recording, and every pinned
digest. `rust.yml` holds the
adapter to its format, lints, tests, every line covered and its dependency
policy. This repository holds no Python of its own. `just ci` runs the gates that need nothing but this tree.

## Licence

The data in this repository is under the licence in `LICENSE`.
Gluetun itself is under MIT and is not distributed here: this
repository names an image, it does not contain one.
