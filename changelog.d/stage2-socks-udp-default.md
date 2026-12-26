## Stage 2: SOCKS inbound absent `udp` now defaults to false

- `SocksInboundSettings` now follows Xray-core's Go boolean default: an absent
  or `null` `settings.udp` reads as `false` instead of `true`.
- `UDP ASSOCIATE` is accepted only with explicit `"udp": true`; false,
  absent, and `null` all receive `REP = 0x07` with the zero IPv4 bind and close
  without a relay socket or dial. `CONNECT` and password login behavior are
  unchanged.
- Updated parser/model tests and the SOCKS UDP runtime suite, made SOCKS
  configurations that exercise UDP state `udp: true` explicitly, refreshed the
  Stage 2 audit/parity/compatibility/difference docs, and regenerated
  `docs/config-contract.json`.
- This closes the open SOCKS inbound `udp` compatibility question in
  `docs/xray-core-differences.md`; profiles that rely on UDP must set
  `"udp": true` explicitly.
