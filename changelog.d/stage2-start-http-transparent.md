## Stage 2 start: HTTP inbound `allowTransparent`

- Started Stage 2 with a client data-plane gap audit
  (`docs/stage2-client-data-plane-gap-audit.md`) covering inbounds, outbounds,
  transports and cross-cutting routing/DNS/sniffing/UDP/TUN boundaries.
- `http` inbound `settings.allowTransparent` is supported: Go boolean parsing
  (absent or `null` reads false), model/runtime plumbing, and forwarding of
  plain origin-form requests through their `Host` header when enabled.
  Absolute request targets keep precedence over `Host`; with the flag off,
  origin-form requests without a host still receive Xray's 400. With it on,
  an absent or empty `Host` routes an empty domain authority as Go does
  (freedom 503, blackhole 403), and a malformed authority closes the
  connection.
- Added parser, HTTP message and runtime coverage; updated config fixture,
  generated configuration contract and compatibility/status/parity docs.
- Remaining Stage 2 items (loopback outbound sniffing, SOCKS inbound absent
  `udp` default decision, broader differential corpus) are tracked in the gap
  audit.
