## Stage 2: loopback outbound `sniffing`

- Loopback outbound `settings.sniffing` is parsed as an inbound's and applied
  before the connection is routed again: `destOverride`, `domainsExcluded`/
  `ipsExcluded`, `metadataOnly` and `routeOnly` follow inbound sniffing rules,
  with sniffed protocol/domain/attributes used for the next routing hop.
- TCP sniffing covers SOCKS/HTTP `CONNECT`, HTTP plain forwarding, TUN TCP and
  reverse-bridge sessions; bytes read for sniffing are preserved and sent to
  the final outbound. UDP sniffing covers SOCKS and TUN flows with QUIC SNI
  reassembly and replayable datagrams.
- Loopback hops still do no DNS lookups and retain the 8-hop limit; a loopback
  without sniffing behaves as before.
- Added parser/model coverage and runtime tests for SOCKS/TUN TCP/UDP loopback
  sniffing, updated config-tooling fixtures and contract, and refreshed
  compatibility/status/parity/audit documentation.
