# Stage 2 client data-plane gap audit

Reference: Xray-core **v26.12.22**
(`cb0b20ee851d7fd68a903756b0c6ae3cd6486349`). Scope: local client inbounds,
client outbounds, routing, DNS, sniffing, policy, Vision, UDP/TUN and the
client transports that carry them. Server-side protocols, reverse portal/server
API, Windows/macOS/Android host integration and reference upgrades stay
deferred. This is an inventory and working priority list, not a claim of full
Xray-core parity.

Detailed behaviour and evidence for implemented subsets stay in
[configuration compatibility](config-compatibility.md),
[Xray-core differences](xray-core-differences.md) and
[project status](status.md).

## Inbounds

| Inbound | Implemented client behaviour | Stage 2 gaps / boundaries |
| --- | --- | --- |
| `socks` / `mixed` | SOCKS5 `CONNECT`, Tor `RESOLVE`, `UDP ASSOCIATE` when `udp: true`, SOCKS 4/4a `CONNECT`, HTTP `CONNECT` and plain HTTP on the same port, `auth: noauth`/`password`, `userLevel`, sniffing, loopback-only listener rule | Password-protected UDP needs a declared client endpoint; no GSSAPI or `BIND`; absent/`null` `udp` now refuses as in Xray-core |
| `http` | HTTP `CONNECT` and plain HTTP forwarding, Basic accounts, `userLevel`, sniffing; `allowTransparent` origin-form requests with `Host` now accepted | Accounts capped at 64 (Xray-core has no cap); framing/header/body limits and 503/400 details listed in `docs/config-compatibility.md`; no generic HTTP/2 inbound transport |
| `tun` | Packet boundary or registered fd, TCP/UDP, sniffing, DNS/FakeIP, policy and connection inventory | Platform interface/route ownership stays with the host; full-cone UDP semantics have the documented differences; Linux-first priority |
| `dokodemo-door` / `tunnel` | Forwarder with `address`, `port`, `portMap`, `network`, `userLevel`, sniffing; Linux TPROXY form with `followRedirect` and `sockopt.tproxy` | REDIRECT mode, UNIX sockets, port ranges/lists, other `portMap` keys; no Apple/Android/Windows TPROXY |
| `loopback` (outbound routing) | Re-routes by `inboundTag`, optional own `sniffing` before routing again, keeps source/local/user, no DNS lookups for re-route, bounded 8-hop chain | Documented 8-hop limit; sniffed protocol/domain/attrs and UDP QUIC SNI route the next hop with bytes preserved |

## Outbounds and transports

| Outbound / transport | Implemented client behaviour | Stage 2 gaps / boundaries |
| --- | --- | --- |
| `freedom` / `direct` | TCP/UDP, DNS, fragment/header/noise/xdns masks, `proxyProtocol`, `redirect`, `finalRules`, `dialerProxy`, socket options | Deliberate mask/scope and chain limitations documented in `docs/config-compatibility.md` |
| `blackhole` / `block` | `none`/`http` responses for SOCKS/HTTP/TUN TCP/UDP | None known in client scope |
| `vless` | TCP/UDP/XUDP, TLS/REALITY, Vision, encryption 1-RTT/0-RTT, Mux, WS/HTTPUpgrade/gRPC/XHTTP, reverse bridge, `dialerProxy` | Server/portal side and transport variants outside documented subset remain deferred |
| `vmess` | VMess AEAD with UUID `alterId` ignored, TCP/UDP/Mux/stream transports, security selection | Legacy VMess authentication intentionally unsupported |
| `trojan` | TCP/UDP, TLS/REALITY, Vision, Mux, stream transports, flat/legacy opt-in forms | Server-side protocol outside scope |
| `shadowsocks` | SS2022 methods and classic AEAD-2017 methods, TCP/UDP/Mux | Stream ciphers and `none` intentionally unsupported; `settings.servers` always rejected |
| `socks` outbound | TCP `CONNECT`, UDP `UDP ASSOCIATE`, optional RFC 1929 credentials, transports, chaining subset | No Mux; documented credential/default/limits |
| `http` outbound | `CONNECT` over HTTP/1.1 or HTTP/2 when TLS picks `h2`, header templates, accounts, transports, chaining subset | No UDP/Mux; documented listener/transport constraints |
| `wireguard` | Bounded TCP/UDP through userspace stack, DNS, masks, network-change rebind | Documented flow/buffer/stack differences |
| `hysteria` | Hysteria 2 QUIC, Salamander, hopping, Brutal/BBR profiles, realm/turn/xdns/xicmp masks, network-change rebind | QUIC v2 transport and socket overrides unsupported |
| `masque` / `warp` | CONNECT-IP over HTTP/3 and HTTP/2, capsules, datagrams, xmux pool, WARP client | Stack/flow and certificate-resumption boundaries documented |
| `dns` outbound | Static/ordered/routed UDP/TCP/DoT/DoH/DoQ, FakeIP, `UseSystem`, cache/stale/failover, Hijack/Return/Drop rules | Full Xray DNS/EDNS/policy/statistics surface not implemented |
| `loopback` | See inbounds table | Own `sniffing` is applied on TCP/UDP client flows before routing again; 8-hop limit remains documented |
| XHTTP / gRPC / WS / HTTPUpgrade / mKCP / XDRIVE | Client transports, `downloadSettings`, XMUX, `h2Params`, Vision restrictions and streams as documented | Generic HTTP/2 and QUIC transports outside these clients; protocol-layer chaining beyond transport-layer TCP subset |

## Cross-cutting areas

- **Routing**: ordered `field` rules, geosite/geoip, source/destination
  selectors, domain strategies, balancers/observatory, hot policy replacement,
  loopback re-route. Full policy/statistics app semantics and some chaining
  edges remain absent.
- **DNS**: routed managed UDP/TCP/DoT/DoH/DoQ, FakeDNS, cache and TTL/stale
  bounds, TUN/SOCKS/HTTP integration. Full Xray DNS ecosystem (EDNS/RRsig and
  policy/statistics) remains outside current scope.
- **Sniffing**: HTTP/TLS/QUIC/BitTorrent/fakedns metadata, `destOverride`,
  `domainsExcluded`/`ipsExcluded`, `metadataOnly`, `routeOnly`, SOCKS/HTTP/TUN
  and reverse bridge. Loopback's own sniffing is the open client-parity gap;
  Xray's statistics/policy sniffing behaviors are not claimed.
- **Policy and stats**: timeout phases and bounded relay buffers are implemented;
  system statistics flags are modeled for config compatibility, not the Xray
  statistics service.
- **UDP/TUN**: full-cone legs, batching, UDP masks and TUN diagnostics are
  bounded as documented; host interface management stays with the platform.
- **Network changes**: WireGuard/QUIC rebind and retirement rules are covered;
  external device evidence remains a release-stage obligation.

## Ordered Stage 2 work

1. **Finish the audit into a differential corpus**: the audited client
   surface has focused regression and runtime tests plus live pinned
   Xray-core v26.12.22 probes for the closed gaps. Deliberate boundaries are
   recorded in [Xray-core differences](xray-core-differences.md), not open
   implementation gaps.
2. **Close small client-parity gaps**: loopback outbound `sniffing` is
   applied before routing again on TCP and UDP flows (including HTTP/TUN
   forwarding, QUIC SNI and preserved bytes); SOCKS inbound absent-`udp` and
   HTTP `allowTransparent` match Xray-core.
3. **Broader where client demand requires**: protocol/transport breadth beyond
   the documented client surface (server-side protocols, removed legacy
   transports, full DNS/policy/statistics APIs and new protocol families)
   remains deliberately outside the supported subset and is tracked from
   Stage 3/4 or future demand, not as a Stage 2 defect.
4. **Keep certification work in Stage 4**: performance, hardening, device
   evidence and release gates; no server-side parity in this program.

## First block delivered in this audit

- HTTP inbound `allowTransparent` is parsed (Go boolean; absent/`null` false)
  and reaches the HTTP listener.
- Origin-form plain requests (`GET /path HTTP/1.1` with `Host`) are forwarded
  when enabled; absolute URL hosts retain precedence over `Host`; with the
  flag off or a malformed authority the existing close/400 behavior remains.
- Parser, HTTP message and runtime tests plus config-tooling fixture and
  generated contract were updated. Live pinned Xray-core checks cover valid
  origin-form forwarding, malformed `Host` close, and empty `Host` routing
  (freedom 503, blackhole 403).

## Second block delivered in this audit

- SOCKS inbound `settings.udp` follows Go boolean decoding: absent or `null`
  reads false, matching pinned Xray-core; explicit `udp: true` keeps
  `UDP ASSOCIATE` relaying and `udp: false`/absent refuses with `REP = 0x07`
  before a relay or dial.
- Updated parser, runtime, ignored/live test configurations that require UDP
  to state `udp: true` explicitly, and regenerated the configuration contract
  and compatibility documentation.

## Third block delivered in this audit

- Loopback outbound `sniffing` is parsed and applied before routing the
  connection again: protocol/domain/attributes, `destOverride`,
  `domainsExcluded`/`ipsExcluded`, `metadataOnly` and `routeOnly`, with
  sniffed bytes preserved and replayed to the final outbound.
- TCP paths cover SOCKS/HTTP CONNECT, HTTP plain forwarding, TUN TCP and the
  reverse bridge; UDP paths cover SOCKS and TUN QUIC/SNI sniffing with
  replayable datagrams. Loopback hops still perform no DNS lookups and retain
  the 8-hop bound.
- Added parser, multi-hop/routing and runtime tests for SOCKS/TUN TCP and UDP
  loopback sniffing, and updated compatibility/status/contract docs, with a
  live pinned v26.12.22 probe confirming TLS SNI loopback routing and bytes.

## Stage 2 closure

The audited client data-plane gaps are closed for the documented client
surface. Verified live against pinned Xray-core v26.12.22: HTTP origin-form
forwarding (`allowTransparent`, including missing/malformed `Host` behavior),
SOCKS inbound absent/`null` `udp` refusal (`REP = 0x07`) vs explicit `true`,
and loopback outbound `sniffing` by TLS SNI routing. Documented deliberate
boundaries (8-hop loopback cap, password SOCKS UDP endpoint restriction,
bounded DNS/policy/statistics surface, TUN/smoltcp differences, removed
upstream legacy transports and server-side features) remain in
[xray-core-differences.md](xray-core-differences.md) and
[config-compatibility.md](config-compatibility.md). Stage 3 (CLI/control plane)
and Stage 4 (certification, performance, device evidence and releases) are
separate stages.
