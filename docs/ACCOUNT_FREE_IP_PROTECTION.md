# Account-free public IP protection

The normal Control setting is **IP and location protection**. The account-free route does not create, purchase, log in to, or import a VPN provider profile. It uses the public Tor network and Android's authorized packet-routing interface. Private web access remains available independently.

## Why a signed network component is necessary

The Tor daemon must reach Tor relays outside the route it provides. Android gives a package one application UID, even across ordinary separate processes. Excluding the entire Control UID would leak Control traffic. The small signed `com.asterion.control.egress` component has its own UID and no independent launcher, so the Android route excludes exactly that daemon package while routing Control and ordinary apps. The main app verifies the signer and explicitly prompts through Android's installer once. No installation or system authorization is silent.

The app uses Guardian Project Tor Android `0.4.9.17` and the official MIT-licensed HevSocks5Tunnel `2.21.0` AAR, published at https://github.com/heiher/hev-socks5-tunnel/releases/tag/2.21.0 and fixed to the publisher SHA-256 `1bbdf035cf1185bcff63a3c8396b4949cff8cf385023d3f4d16dff786902ad34`. Control's build verifies this digest before use. Upstream: https://github.com/heiher/hev-socks5-tunnel and https://github.com/guardianproject/tor-android.

## Qualification boundary

The system route captures IPv4 and IPv6 and supplies the mapped DNS address. Tor transports TCP, not arbitrary UDP; unsupported traffic cannot be represented as successfully routed. The source does not configure direct fallback, per-app bypass, or a foreign-country constant. Independent Tor Project and public-IP observations must establish real numerical replacement, and foreign country is reported only when observed. A different circuit request is not automatically a different exit. A functioning system route does not itself establish exhaustive DNS or IPv6 leak prevention, uninterrupted background behavior, speed, or anonymity. If the daemon fails while the tunnel exists, the connection is held rather than deliberately falling back to the direct route. Android can revoke or kill a service; device-level lockdown, relay exclusions, reconnect behavior, and network handoffs require independent actual qualification.

The isolated Android instrumentation executes the real Control entry and system permission UI, using both the signed debug component and the real native Tor/packet-routing dependencies. A source build or an isolated emulator result does not qualify the owner handset. Production signing, packaging, installation and the full owner acceptance process remain distinct.
