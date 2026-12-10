# Asterion Control — remaining defect and acceptance ledger
Date: 2026-12-08. Reviewed source: cb4d31444d0d5c8750c049e3b05383cca9b1ed70. Authority: draft PR #107, December 4 owner-corrected R2 audit and Complete Corrective Work Order, subsequent owner screenshots/recordings, owner clarifications, previous approved design. This document distinguishes implemented candidates, source gaps, automated verification and actual installed-device acceptance. No defect is closed by the presence of a source function, a synthetic fixture, or a status label.

## Binding original audit coverage

PR #107 identifies the R2 source SHA-256 as 05cce8eac4e0cb1b2de3d6f9bdcca92bbd8b1a4e8daf4fe7048b033a66f5c093 and the corrective work order as 7f088a954a2dc0d5a1d88b5422ec27587881d873ce1e093f3791b46dd91802ec. The owner library's Complete Corrective Work Order has now been recovered and its original DOCX SHA-256 verified against the PR value. It contains every CTL-001–085 individual description and corrective acceptance condition. The separate owner-corrected R2 Markdown was also recovered from the owner's private Library and its SHA-256 matches the R2 value above. The exact finding headings are preserved below; neither private original is copied into this repository. All IDs remain OPEN for physical acceptance.

| Audit group | IDs | Count |
|---|---|---:|
| Connectivity, VPN, transfer and remote control | CTL-001–010, CTL-026–028, CTL-071–075, CTL-077, CTL-080, CTL-083 | 21 |
| Browser | CTL-025, CTL-041–050, CTL-078–079, CTL-081–082 | 15 |
| Diagnostics, permissions and ecosystem | CTL-011–024, CTL-076 | 15 |
| Assistant and automation | CTL-029–040, CTL-051–070, CTL-085 | 33 |
| Whole-product interfaces | CTL-084 (and interface aspects of all preceding groups) | 1 |

85/85 remain physically open. Reconcile each finding against the recovered work order and original physical evidence before final acceptance. The missing standalone R2 file is not authority to reduce the scope.

### Recovered individual finding register

Exact headings from the checksum-matched Complete Corrective Work Order; every finding remains physically open.

- CTL-001 — Cold-start service initially off; recovery required
- CTL-002 — Repeated Windows connection failure during recovery
- CTL-003 — Connect view overloaded with repetitive status
- CTL-004 — Remote Screen starts blank then raw WebView error
- CTL-005 — First reproduced VPN-on interruption of Windows control
- CTL-006 — Persistent 'Checking Windows connection...' despite visible desktop
- CTL-007 — Duplicate remote-view navigation
- CTL-008 — Contradictory phone-view state
- CTL-009 — Quick input lacks verified delivery
- CTL-010 — Remote quick-input layout is clunky
- CTL-011 — Very limited incident coverage
- CTL-012 — Failure classification inconsistent with event feed
- CTL-013 — Diagnostics do not provide actionable root cause
- CTL-014 — Partner visibility is not live health
- CTL-015 — Repetitive diagnostic feed
- CTL-016 — Health resource indicators lack analytical detail
- CTL-017 — History totals do not diagnose failures
- CTL-018 — Exit history is an unreadable raw diagnostic dump
- CTL-019 — Installed cross-app coverage incomplete
- CTL-020 — App diagnostics dialog clips lower actions
- CTL-021 — Partner context menu is a long flat list
- CTL-022 — Rounder capability registry almost empty
- CTL-023 — Security levels visible; enforcement not established
- CTL-024 — Permissions panel is a raw, difficult-to-use list
- CTL-025 — Initial Tor attempt leaves an empty browser
- CTL-026 — Direct mobile-data transport not qualified
- CTL-027 — Connection display mixes current and old states
- CTL-028 — Screen-sharing and access not qualified by recording
- CTL-029 — Installed AI is still legacy baseline
- CTL-030 — Model status is exposed as raw debug output
- CTL-031 — Reasoning controls visible but effectiveness not proven
- CTL-032 — Memory UI exists but persistence/retrieval untested
- CTL-033 — Scheduled-task form has unlabeled numeric fields
- CTL-034 — Scheduler functionality not proven
- CTL-035 — Verify IP is a static procedure, not measurement
- CTL-036 — Wake listening requested but conversational proof absent
- CTL-037 — First speaker/microphone test works at status level
- CTL-038 — Voice route choice is present
- CTL-039 — Language selection works; offline support not established
- CTL-040 — Voice status does not show real session detail
- CTL-041 — Browser visual design and interaction architecture rejected
- CTL-042 — Ad blocker misses 48 of 130 checks
- CTL-043 — Cosmetic filtering fails both tests
- CTL-044 — Ad scripts still load
- CTL-045 — Ad-network coverage uneven
- CTL-046 — Browser actions are an unrefined flat text menu
- CTL-047 — Sponsored search shopping content remains
- CTL-048 — Image viewing works; download not verified
- CTL-049 — External website navigation works
- CTL-050 — Bookmark workflow restores the wrong destination (prior pass withdrawn)
- CTL-051 — Previous assistant thread shows unrelated answer and stopped continuation
- CTL-052 — Conversation history interface is rudimentary
- CTL-053 — Attachment surface has limited supported content
- CTL-054 — PDF import is text-only with limited page range
- CTL-055 — Document question answered with irrelevant Control/Samsung specification
- CTL-056 — Document assistant latency unacceptable
- CTL-057 — Actual document opened externally
- CTL-058 — Assistant cannot describe its actual useful app capabilities
- CTL-059 — Second response slow
- CTL-060 — Context and reference capacity inadequate
- CTL-061 — Keyboard and draft interaction obscure active generation
- CTL-062 — Simple arithmetic returns contradictory wrong result
- CTL-063 — Basic calculation took ~70 seconds
- CTL-064 — Owner's handwritten critique on arithmetic answer
- CTL-065 — Project/model/AI controls are fragmented and unrefined
- CTL-066 — Legacy model confirmed in chat settings
- CTL-067 — Visual model unavailable in installed release
- CTL-068 — General knowledge/research test falls back to irrelevant document context
- CTL-069 — Fourth answer takes ~40 seconds
- CTL-070 — AI interface independently rejected as unrefined
- CTL-071 — VPN fails the intended location-change outcome
- CTL-072 — Reproduced VPN-dependent loss of the Control connection
- CTL-073 — Repeated Verify public IP and net speed returns instructions
- CTL-074 — Remote preview and availability disagree
- CTL-075 — Phone screen status contradiction repeats
- CTL-076 — Advanced tools visibility is not usable execution
- CTL-077 — VPN setup still exposes manual technical configuration
- CTL-078 — Embedded Tor genuinely verifies a Tor exit on second attempt
- CTL-079 — Tor interface exposes raw API and lacks a finished browser UX
- CTL-080 — Home returns to Windows ready after final Tor close
- CTL-081 — History reopening loses the query-specific page state
- CTL-082 — Browser address/edit state becomes disconnected from displayed page
- CTL-083 — Bidirectional device connection and file transfer rejected
- CTL-084 — Multiple technical pages are placeholder/matrix-like instead of usable application
- CTL-085 — Installed AI fails basic usefulness across the demonstrated tasks

## Current specific unresolved obligations
States: CANDIDATE = implementation exists, final qualification open; GAP = known incomplete source capability; DEPENDENCY = blocked by required external integration/authority; EVIDENCE = physical acceptance not established. Multiple states may apply. The following items are known obligations from the recovered PR, PROGRESS.md, current source and owner reports, not invented one-to-one CTL mappings.

| Workstream | Explicit outstanding obligations | State and closure evidence |
|---|---|---|
| Connection lifecycle | Stable service after sleep, process death, reboot, prolonged background use; battery restrictions; Wi-Fi/cellular/ethernet handover; callback address changes, NAT/IPv6 reachability, reconnect under load, no pairing loss, no stale health or false success. | CANDIDATE/EVIDENCE. Signed installed phone and Windows worker; recorded real handovers and recovery under interruption with same credentials and data. |
| VPN coexistence | Both directions of Control while the VPN changes public IP, preserving exact private host exception and authenticated WSS; no ordinary connection-breaking mode; correct rollback and reauthentication after route changes. The native WSS-only activation path now removes the mandatory LAN requirement and can restore fresh native operation evidence after LAN loss; signed renewal is retained for previously verified LAN routes. Full cellular-only VPN coexistence is not physically qualified. | CANDIDATE/GAP/EVIDENCE. Exact route/pairing/return health proof on owner's actual phone, including LAN reassociation, both normal and failure paths. |
| VPN operation and privacy | Real public IPv4/IPv6 and country, DNS leak testing, actual tunnel handshake and traffic, exit selection and rotation, full-device public coverage, no unintended public bypass, trusted free provider and established speed-loss requirement (at least 75% of matching direct throughput in both directions). Correct handling of unavailable Japan exit and restricted Tor mode. | CANDIDATE/GAP/EVIDENCE. Android source checks effective IPv4/IPv6 and configured DNS routes; successful matched download claims require both observed public addresses to change. The built-in Cloudflare samples still measure download only. Code now supports separate exact-receipt short and sustained uplink samples and an authoritative DNS observation through an optional owner-controlled receiver. The receiver is not deployed; delegated DNS, actual matched samples and whole-device leak qualification remain open. Actual IP, DNS, throughput and reconnect receipts are required; CTL-072 also requires responsive private control while VPN and verified public egress are active. |
| Transfers | Verified bidirectional physical file transfers; batches, recursive folders, empty directories, large files, interrupted/restarted transfers, exact resume offsets and whole SHA-256, phone SAF/cloud provider behavior, destination collisions, expiry/cancellation, retained receipts, concurrent phone/PC tasks. Large Android exports are still bounded; machine-to-machine requests use existing queue/services, not mandatory user panels. | CANDIDATE/EVIDENCE. Signed installed endpoints with original bytes and independent destination verification; provider-specific and sustained interruption tests. |
| Screen/input | Responsive full-screen Windows and Android view, correct monitor/rotation/scaling/coordinate input, text/key actions, stale frame rejection, reconnect and latency; correct capture consent and lifecycle; clear/consume old text so the user does not accidentally repeat developer commands. | CANDIDATE/EVIDENCE. Actual decoded native frame timestamps, physical interaction/latency and rotation tests, owner interface review. |
| Browser shielding | Owner-reported regression to about 2% efficiency; reliable subscription download/cache/startup, actual first-party and third-party script/image/XHR/cosmetic filtering, exceptions, important and badfilter rules; unsupported regex/scriptlet/redirect rules, opaque service workers and in-stream ads remain outside full coverage. | CANDIDATE/GAP/EVIDENCE. Installed browser benchmark on same site and normal browsing, measured block/allow outcomes and breakage; real subscription bytes and active counts. No inferred percentage. |
| Browser links and state | Exact saved public path/query/fragment including search and hash-route queries, committed history/SPA changes, repeated tab restoration, exact navigation without external Windows redirect. Legacy path-only records cannot be reconstructed; arbitrary unclassified query parameters remain conservatively rejected rather than silently truncated. | CANDIDATE/GAP/EVIDENCE. Physical saved-link readback and reload/restart on owner-used sites; preserve credential/privacy boundaries. |
| Browser features and interface | Start-page layout/appearance, actual tab thumbnails, tab isolation, downloads and signed Nexus Downloader interoperability, bookmarks/history, search/research, privacy/vault, site permissions, private profiles/cleanup, Tor, meaningful shield states; resolve placeholder/error/empty states, accessibility/insets. | CANDIDATE/EVIDENCE. Every actual UI path exercised, no stale thumbnail or private data persistence, live download verification and owner acceptance. |
| Permissions, security and diagnostics | Live permission vs service activity; explicit OS consent, security levels and local approvals, truthful actual status, incident history, real failure stages and actionable recovery; machine-managed test/diagnostic operations internal and still usable. No fabricated result or instruction in place of advertised measurement. | CANDIDATE/EVIDENCE. Physical grant/revoke and service transition checks; existing signed authorization retained; test actual buttons and results. |
| Ecosystem integration | Actual signed installed Astra, Nexus, KK and all intended specialist capabilities; discovery, permission grants, version/signer/approval epoch, typed action, exact request and terminal receipts, error handling/revocation. Remaining native specialist functionality and cross-app workflows including Sound; no made-up bridge for unsupported apps. | GAP/DEPENDENCY/EVIDENCE. Each intended partner contract and signed installed app tested end-to-end; missing owning-app capabilities delivered by respective specialists. |
| Nexus internal inspection | Exact authorized originals, registry and source digest binding, reliable range resume, actual pixels, full image/audio/video/document handling. Host acquisition and browser streaming no longer have the former fixed 256 MiB ceilings. Browser range playback/download source exists; independent destination readback and physical private-corpus decoder/transfer qualification remain open. Actual assistant-readable visual evidence without external pixel publication and complete live registry/knowledge retrieval remain open. | CANDIDATE/GAP/DEPENDENCY/EVIDENCE. Real private grant, actual original bytes, authoritative registry, independently verified decoded evidence, typed internal service path. No new provider or publication of owner pixels. |
| Automation | Durable approved workflows and conditional/recurring schedules, actual execution and results, cancellation and reconciliation. General unattended mutating actions remain incomplete because dispatch-time exact foreground target binding is missing. No blind gesture execution, uncertain replay or fabricated success. | CANDIDATE/GAP/EVIDENCE. Exact target binding through native dispatch, consent scope, readback and crash/interruption tests. |
| Development work | Complete source/repository context, requirement resolution, source revision/branch binding, patch/build/test workflow, durable cycles and completion verification. Existing isolated/candidate tools do not establish independently capable autonomous development. | GAP/DEPENDENCY. Complete all independently implementable deterministic engineering workflows, candidate lifecycle and signed execution receipts here; later competence replacement is separate. |
| Internal laboratory and reverse engineering | Existing artifact intake plus declared PE/ELF interfaces, candidate registry, static security scan. Still missing full disassembly/decompilation interpretation, authorized isolated behavioral observation, ABI/API/protocol/format and compatibility reconstruction, independent reproduction experiments, complete competence/lab orchestration and validated successor promotion. | GAP/DEPENDENCY. Real known/held-out authorized artifacts, cross-checked tools and behavior, exact source evidence; no claim to recover unavailable original source. |
| Voice | Real mic/speaker/wake word, local recognition, multilingual/offline packs, speech privacy, interruptions and turn handling; durable no-replay request binding. Physical acoustic quality, wake and locale support unverified. | CANDIDATE/GAP/EVIDENCE. Physical exchanges including French/English, network-off and interruption, actual recognition/playback rather than only callbacks. |
| Assistant interface | Compact composer, history/sidebar, message actions, settings, attachments and response artifacts; no raw model/debug dumps in ordinary use. All necessary user decisions visible; internal services not exposed as obligatory panels. | CANDIDATE/EVIDENCE. Physical interaction, retained draft/history, navigation and owner visual acceptance. |
| Assistant competence | Inaccurate arithmetic/reasoning, document attribution and self-capability truth, multilingual general reasoning, long context, source-grounded memory/research, actual perception/GUI/media understanding, structured outputs and tool orchestration, programming, laboratory, reverse engineering and durable task execution. Existing neural component remains unchanged per owner direction. | GAP/DEPENDENCY. Replace via canonical Asterion Files and its actual competence qualification, not an interim neural rewrite. Prior 50,000 independent holdouts, 200,000 distinct stress cases, 2,000 real workflows and 1,000 human-reviewed evaluations remain open under previous requirements; coordinate their application with canonical replacement qualification. |
| Native Asterion Files replacement | Separate owner-directed Asterion Files integration project after native architecture/runtime/intelligence qualification. Preserve all owner data, grants, app identity and deterministic tools. | OUTSIDE CURRENT MISSION. No universal architecture changes, new neural training, temporary wrapper or premature cutover. No independent Control infrastructure may be deferred to this project. |
| Whole-product UI | Every original and new screenshot/recording defect, including oversized raw dialogs, placeholder-like panels, contradictory status, duplicated controls, unnecessary commands, missing intended capabilities, navigation, typography, scroll, insets, errors and empty states. Owner-facing outcomes, not engine internals. | CANDIDATE/GAP/EVIDENCE. The contextual Browser menu, page permission review, Assistant message actions and draft Send, Windows pairing feedback, and remote viewer lifecycle have new source candidates. Full screen-by-screen review on actual installed candidate; CTL-084 and all original UI findings remain open. |
| Release and operational acceptance | Exact-head Windows/Linux regression, Android source and isolated emulator, original signer and app identity, coordinated native worker + APK compatibility, safe data/credential migration, install, physical tests and owner acceptance. | EVIDENCE/DEPENDENCY. Current branch draft and unmerged. No production signing/install/merge authorized merely by source or CI. |

## Source changes in this continuation
- 528ecccf73d869aa1bd5e5668f271d12b5db1f0f: expanded Browser filter semantics and result-first shield screen. Initial generated parser insertion malformed; corrected at 349947ba195128995139884cccc31284d7d65dd0. Browser JVM and Android source gate 48180604033 passed at corrected checkpoint.
- 4693d2a19a0382131e23c9d39b76250e67522bb0: require verified Control return path for both full and split VPN profile; exact-host exception with correct full-route invariant, bounded verification retries, actual authenticated return health, rollback and generation-bound status. Fixed direct JVM gate dependency in 2144600c65d1ca20bae642e12078b3e6b6af2935. At that checkpoint native partner gate 48180806927 and Browser JVM/Android gate 48180806903 passed.
- 9741af544ec7aac14709f8a29adae243bdf763e6: real bounded declared PE imports/exports, ELF dynamic dependencies and symbols, identity-bound no-execution inspection; malformed tables unavailable, no complete decompiler or behavioral claims. New source tests authored; exact full regression was not complete at observation.
- cb4d31444d0d5c8750c049e3b05383cca9b1ed70: exact admitted hash-router query URLs, preserving credential and navigation policy, with regression cases. Exact-head tests pending at observation.

Starting exact 13ed523c3ce2385537b2ef43100ed9001d103455 had all four workflows passed (48178410931, 48178410909, 48178411057, 48178410870). That evidence is not transferred to subsequent commits. All original acceptance obligations preserved. No changes to the universal Asterion repository, existing neural engine, owner devices, credentials, signing identity, or installed builds. No final release or physical closure claimed.
