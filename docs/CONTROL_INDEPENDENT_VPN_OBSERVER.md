# Independent VPN observations

The observer is an optional, separately operated HTTPS receiver. Control does not install it or expose it through the Windows worker or public Control relay. It uses no Control bearer, pairing secrets, VPN keys, device files, or model data.

## Provisioning for a separately authorized deployment

- Run `asterion_remote.vpn_upload_observer` under the operator's Python 3.11+ environment, with `ASTERION_VPN_OBSERVER_KEY` set privately to a new high-entropy key (43–86 URL-safe base64 characters). Provide a publicly trusted certificate and its private key through the receiver's CLI options. Keep the key and private certificate material out of Git and logs.
- The observer terminates TLS itself. Put it at an independent Internet address reached through both the phone's direct connection and the configured VPN. Do not put an HTTP forwarding proxy in front of it. It reports the actual socket peer, not a forwarded header. Its default bind is loopback; an explicit owner-configured public listener and firewall arrangement are required.
- For DNS observations, delegate a test zone to a nameserver hostname outside the delegated zone. Configure `--dns-zone`, `--dns-nameserver` and an appropriate `--dns-bind` and port. The minimal UDP observer serves only the apex and active random challenge names. It is not a recursive resolver and does not forward arbitrary DNS queries. A deployment needing TCP DNS service or more extensive authoritative compatibility needs an independently configured edge capable of preserving genuine resolver source addresses.
- In Control, use **Verify IP → Upload and DNS checks → Configure receiver**. Enter the exact HTTPS URL ending in `/vpn-upload/v1`, its independent key, and optionally the exact delegated zone and expected public VPN resolver addresses. The configuration is encrypted and never returned through a status endpoint.

## What the receipt establishes

Each upload uses fresh generated data, an independent nonce, fixed extent and validated SHA-256. The short comparison is the median of three acknowledged samples. In the 30-second mode, late or unacknowledged chunks are not credited, and a 512 MiB cap reached before the required window is not a completed result. Direct and VPN comparisons require the same receiver revision, boot, physical network and measured IP family within 15 minutes; the VPN comparison additionally requires an externally observed change in that address family and actual tunnel traffic. Upload and download are reported separately.

DNS evidence lists recursive resolvers seen by the authoritative server for the selected Android network, using a fresh name and independently corroborated client egress. A shared resolver can be reached legitimately through both routes; a different resolver is not proof of leak-free routing. The optional expected-address list reports observed deviations, not a whole-device certificate. App-owned DNS, encrypted DNS bypasses, exchange across network handovers, failure recovery, automatic exit rotation, and physical qualification remain separate. No observer was started and no public samples were sent during source implementation.
