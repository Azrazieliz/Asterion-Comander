# EH02 operational reconstruction — implementation checkpoint handoff

## Authority and source identity

- Repository: `Azrazieliz/Asterion-Comander`
- Isolated branch: `work/control-eh02-operational-reconstruction-20261214`
- Exact common base: `d2952e469a306a7c531488b0b9e44b2b0159a95e`; tree `a9b70fb1203724483e51ba8d6c611f445c405abe`.
- Reviewed production-source checkpoint (parent of this handoff): `b6648031517380dd55677834f50a6d8eed5e998a`; tree `da633745fbed917462f81c413aa0bbb5ef96f087`.
- 15 published implementation checkpoints, 40 changed files; no merge, force-push or CI invocation. Ref updates used the previous exact head, and commit/tree/ref identities were read back. This document commit is separate from the source checkpoint; its own commit identity is obtainable from the branch history.
- **Incomplete/inadequate; not a release candidate or physical acceptance.** The Campaign 06 source and original tested tree could not be recovered. The changes here are a reconstruction against the cumulative baseline, not the historical commits or the historical 285-test result. All 85 physical acceptance obligations remain open.
- Incident and original private Bridge README were read. Missing original audit R2/work order artifacts remain an evidence gap. No live Bridge jobs, owner devices, services, production activation, credentials, signing, or protected evaluation accessed or changed.

## Ordered source checkpoints and exact trees

| Checkpoint | Commit | Tree | Change |
|---|---|---|---|
| 1 | `410de8680b689ed6cdb29641671199dd292e4bf6` | `0a5a2d074e020c5a864c4cb3f93338f48193da68` | Retire native phone frame authority across input and track multipart read admissions |
| 2 | `a717177c277a512af1cb9628984508561da807c0` | `a25aa5fb6bccbecd713599d4d45ad1d0262a2a39` | Persist command claims, independent completion recorders and finite script batches |
| 3 | `221a8652414c58caab1db028dd4222f563dd124d` | `ead77c9655f214cbe3ab776c1f4f22419fe80ed2` | Separate Bridge admission from API health and reconcile immutable native command receipts |
| 4 | `02f898dabf863a08c6a030df3d2de1685eedb703` | `85b11ed35fc89e760354c552520bbce205491958` | Separate Windows API and phone relay capability evidence with scope and freshness |
| 5 | `42ff5e4d13f9d6ad41450e98bfbcf83ed5ef74f8` | `a8c7db2b65c76a7a6bb2590003f0f839b8d5cf1b` | Bind recovery admission, exact durable receipts and safe escalation to OS locks |
| 6 | `19d34069d3a8a36931222a3a6f577129bdb75ea8` | `874afb09b3a680945b5203c665e7073946b80c77` | Retain Android repair identity before contact and prohibit uncertain successor dispatch |
| 7 | `c16c9fea052c91e054500ad0594dfb9079a4bd05` | `f76b8f0f5f029b9a89f93f514d88853e1abd3090` | Reserve per-transfer append ownership and persist cancellation during blocked I/O |
| 8 | `9e776976b9731a41c95b6ff3914c89ffa8fced8b` | `86e715ca0a58ba7cb4926ef44fe4a14d7ed688ad` | Persist inference cancellation and cycle withdrawal before executor contact |
| 9 | `f7f48b359011b056a98854d6a51b099224130479` | `9a60694d23ea6881eda0481bed2437820d4da290` | EH02 checkpoint 9: independent watchdog and exact native restart admission |
| 10 | `ca4eb491876050464fc068db5b0f4026e4ad2acb` | `537a5b87b24e86755139b4b5bce92680013d5528` | EH02 checkpoint 10: exact gated execution receipts, recorder resource ownership and verified log compaction |
| 11 | `0bf98af11aeec638162bcb3b4fe4a288d7b6419b` | `edf43f3bd053e12993c5e82f0b820636318f5cf8` | EH02 checkpoint 11: independent native relay drain and exact restart release fencing |
| 12 | `59e75c3f45feb6d041890c44a258b1e602cbb742` | `99b24ca93dc1177eb61dc657905398e3414ca3b7` | EH02 checkpoint 12: exact saved-script and batch Bridge admission and verified child outcomes |
| 13 | `d7271b54f511d3f9126ed4caed59b1a42f84818b` | `555e9f9084f836a37efa0071822acd987108a370` | EH02 checkpoint 13: original-time component observations and paired receipt evidence |
| 14 | `482ebc054e99d40333d68758e19c768c9c821007` | `fe22230ef2fbda44e328b35d704245d71e93fdd3` | EH02 checkpoint 14: bind Android operational evidence and exact recovery to native route |
| 15 | `b6648031517380dd55677834f50a6d8eed5e998a` | `da633745fbed917462f81c413aa0bbb5ef96f087` | EH02 checkpoint 15: correct scoped telemetry consumer, frame age and route coexistence |

## Implemented behavior and limits by mandatory work package

| WP | Reconstructed and connected source | Remaining / boundary |
|---|---|---|
| 1 Transport | Original private Git command/result path, native WSS/LAN and existing reverse RPC preserved. Exact native identity binding; no alternate pairing, signer, public tunnel or gateway. | Incident root cause undetermined; absent diagnostic receipts do not prove PC-off or network cause. Exact missing historical source remains unavailable. |
| 2 Capability state | Scoped bounded Android evidence inventory (32 capabilities), separates Windows API/telemetry/phone roundtrip from phone relay, capture, input authorization and local network; original wire and delivered-frame timestamps; paired receipt, Git worker/sync/dispatch/local/published receipt and supervisor observations. Unknown/unavailable/stale separate; same route/pair/session check before accepting callbacks. Removed phone-only false Windows-online writer. Home, Connections, Health use common model. | Full device-rendered UI, persisted capability history across process restart, all contradictory and route handover fault cases not qualified. Historical observations not live proof; executor ledger readability not successful execution. |
| 3 Repair | Exact per-request journal before current pointer, predecessor binding, affirmative safe escalation, cross-process locks, valid exact receipt despite corrupt pointer, explicit unique-chain reconciliation preserving corrupt evidence; native child state directory, late finalizers cannot supersede newer pointer. Android retains mode/ID/pairing before dispatch; reattaches by exact ID, never blindly resends after uncertain response, Stop/lifecycle withdraw callback authority. Reverse RPC permits only validated exact recovery paths. | Existing repair force during active/uncertain repair remains conservative reattachment/refusal, not automatic escalation. Windows repair subprocess and lock interoperability unqualified. Complete recovery UI for irrecoverable journals, authenticated reconstruction and active independent restoration still require integration. |
| 4 Supervision/execution | Durable SQLite command claim/fingerprint, exact execution and completion recorder ownership independent of API, gated child, persisted Stop, actual parallel child reservations and ordered batches, retained result/log and indexed histories with verified compressed log compaction. Windows Job Object ownership, exact Win32 handle and creation time, startup-before-admission distinction; authenticated drain plus OS release fence. Native relay/Git/API checks independent of Git maintenance; Git dependency error distinct from stalled worker. | Windows 5.1 target, Job Object/Win32 and actual watchdog/hidden launcher not executed. Startup before ownership descriptor cannot authorize termination; legacy/ambiguous owner fails closed. Corrupt cooldown fallback remains conservative; refine and qualify all recovery/health scenarios. |
| 5 Bridge | Precommit exact deterministic job and fingerprint, separate native admission/status and terminal outcome; no new Windows claims when API unavailable; independent phone-native dispatch after verified Git sync; read-only existing status reconciliation during sync failure; Boolean false not exit zero; exact saved-script/batch identity and every child checked. Immutable terminal result and local/publish conflict preservation; independent liveness observation. | Bridge isolated-repository tests authored, not executed; full publication interruption/rebase, durable history compaction preserving unresolved receipts, cross-process stale claims and generic non-command operation outcome reconciliation need additional verification and implementation. Script intent binds resolved argv/cwd, not a separate immutable saved-script file-content snapshot. |
| 6 Frames/transfers | Timed JPEG byte-segment prefix and consumption, input admission epoch and prior ticket retirement; original WSS/LAN and OS consent retained. Android append reservation is per-job; no global monitor over chunk reads/writes; persisted cancellation and exact offset rollback/ambiguous checkpoint preservation. Existing Windows direction/source/destination/extent and publication/readback receipts reused, new paired receipt index. | Android append and full native WebSocket/MediaProjection untested; additional actual foreground/window/view binding and postcondition routes, cancel/resume lost ACK/process-loss, queue/progress UI and sustained representative >2 GiB transfer qualification remain open. |
| 7 Automation/diagnostics | Existing Campaign 07 schedule/cycle/continuation persistence kept. Persisted inference cancellation before executor, late result rejected, cycle checkpoint fsync/readback and fail-closed dispatch, exact queued cancellation after durable Stop authority withdrawal. Existing route inventory extended with observable Wi-Fi/cellular/VPN coexistence, MTU, DNS/route counts, IPv4/IPv6/global/default-route evidence, no guessed NAT. Existing diagnostic components and receipts used; no duplicate engine. | Full Action/Task/native Work ownership and provider-specific continuation behavior not requalified; conditional observation, recovery and migration faults require further integration. R01/R02/R08 end-to-end component correlation and regression lock, transfer/workspace/Resource Governor/Network Route Lab presentation, signed partner diagnostics coordination, actual throughput and latency remain incomplete. |
| 8 Faults/corrections | Actual focused host tests and iterative corrections below; authored Bridge tests and Java assertions. | Full required fault matrix, Windows, Android, live outage, real sustained transfer and all physical acceptance remain open. |

## Executed evidence (not a full product build)

Host direct Git network failed DNS; authenticated repository operations were available. Isolated Linux workspace copied/verifiably reconstructed selected blobs and compared `git hash-object` to exact published Git blob identities. This is not a full checkout. Python and JDK available; no Windows/PowerShell 5.1 or Android SDK/Gradle qualification. No CI used.

All commands from isolated fixture workspace, `PYTHONPATH=.`:

| Focus | Exact command | Result / boundary |
|---|---|---|
| Frame admission CP1 | `python -m unittest discover -s tests -p test_eh02_frame_admission.py -v` | 4 passed; exact frame module and test, extracted existing JPEG parser only; no full WebSocket or device capture. |
| Command store CP2 | `python -m unittest discover -s tests -p test_eh02_durable_commands.py -v` | 4 passed; real inert subprocesses, recorder ResourceWarning found. Corrected in CP10. |
| Command store CP10 / CP12 current | `python -W default -m unittest discover -s tests -p test_eh02_durable_commands.py -v` | 7 passed on CP10; 7 passed on current unchanged CP12 store, 14.463s latest. No recorder warning. Real subprocesses, submitter exit, Stop, identity conflict, batch order/parallel slots, compaction. Not Windows Job Objects. Current store blob `93b715ba241877eb4008b7890fb20634bd92c147`, test `d46f600688008d1e82b78056fcc0b2dd7c6f44ad`. |
| Repair CP9 | `python -m unittest discover -s tests -p test_eh02_repair_ownership.py -v` | 4 passed; real local lock and journal, PowerShell launch replaced with Popen boundary double; no Windows recovery execution. |
| Drain CP9 | `python -m unittest discover -s tests -p test_eh02_restart_guard.py -v` | 4 passed; actual host restart admission gate, no production process termination. |
| Saved script CP12 | `python -m unittest discover -s tests -p test_eh02_script_intents.py -v` | 3 passed; exact shared canonicalizer and result checker, 0.000s. Blobs `a42827f9c8ac18846625a9fe6d0f40896ba61de` and `46d5dfb5feea17c8501f6258c2b0a21194e646c`. |
| Connection CP4 | `javac -encoding UTF-8 -d java-classes java/com/asterion/control/*.java && java -ea -cp java-classes com.asterion.control.OperationalConnectionEvidenceTest` | Compiled standalone Java model and assertion suite passed, not Android Activity or application. |

Unique latest executed Python test cases: 22 (4 frame + 7 durable + 4 repair + 4 drain + 3 script). No skips in these focused executions. Java standalone assertions passed separately. Bridge `test_eh02_bridge_reconciliation.py` authored, not run; Android, PowerShell, full Python API and full repository tests not run. No historical test counts reused.

## Exact changed paths and overlap

- `android/app/src/main/java/com/asterion/control/AssistantSchedules.java` — modified, +23/-4
- `android/app/src/main/java/com/asterion/control/ContinuationCycle.java` — modified, +52/-18
- `android/app/src/main/java/com/asterion/control/ContinuationLedger.java` — modified, +19/-0
- `android/app/src/main/java/com/asterion/control/ControlAssistantMemory.java` — modified, +1/-1
- `android/app/src/main/java/com/asterion/control/MainActivity.java` — modified, +260/-155
- `android/app/src/main/java/com/asterion/control/OnDeviceAiJobs.java` — modified, +10/-4
- `android/app/src/main/java/com/asterion/control/OperationalConnectionEvidence.java` — added, +46/-0
- `android/app/src/main/java/com/asterion/control/PhoneDirectMcp.java` — modified, +8/-4
- `android/app/src/main/java/com/asterion/control/TransferStore.java` — modified, +66/-45
- `android/app/src/main/java/com/asterion/control/TransportConnectivity.java` — modified, +40/-0
- `android/app/src/main/java/com/asterion/control/WindowsReverseRpc.java` — modified, +2/-2
- `asterion_remote/app.py` — modified, +229/-153
- `asterion_remote/command_intents.py` — added, +93/-0
- `asterion_remote/control_services.py` — modified, +2/-0
- `asterion_remote/durable_commands.py` — added, +788/-0
- `asterion_remote/frame_admission.py` — added, +91/-0
- `asterion_remote/github_bridge.py` — modified, +35/-3
- `asterion_remote/github_bridge_git.py` — modified, +173/-22
- `asterion_remote/live_stream.py` — modified, +43/-19
- `asterion_remote/native_phone_relay.py` — modified, +99/-10
- `asterion_remote/operational_evidence.py` — added, +81/-0
- `asterion_remote/recovery.py` — modified, +189/-72
- `asterion_remote/restart_guard.py` — added, +108/-0
- `asterion_remote/session_journal.py` — modified, +52/-0
- `asterion_remote/windows_reverse_rpc.py` — modified, +18/-0
- `asterion_remote/workflow_automation.py` — modified, +6/-2
- `scripts/control_finalize_restart.ps1` — modified, +35/-2
- `scripts/control_full_repair.ps1` — modified, +58/-2
- `scripts/control_process_ownership.ps1` — added, +181/-0
- `scripts/control_repair_journal.ps1` — added, +59/-0
- `scripts/control_repair_watchdog.ps1` — modified, +72/-81
- `scripts/restart_control_worker.ps1` — modified, +43/-14
- `scripts/start_windows.ps1` — modified, +23/-6
- `tests/java/com/asterion/control/OperationalConnectionEvidenceTest.java` — added, +17/-0
- `tests/test_eh02_bridge_reconciliation.py` — added, +92/-0
- `tests/test_eh02_durable_commands.py` — added, +111/-0
- `tests/test_eh02_frame_admission.py` — added, +71/-0
- `tests/test_eh02_repair_ownership.py` — added, +55/-0
- `tests/test_eh02_restart_guard.py` — added, +47/-0
- `tests/test_eh02_script_intents.py` — added, +41/-0

Shared integration points: `MainActivity` connection, recovery, remote status only; `PhoneDirectMcp` wire/session observations; `WindowsReverseRpc` exact recovery allowlist; `OnDeviceAiJobs` cancellation and `AssistantSchedules/ControlAssistantMemory/ContinuationCycle/ContinuationLedger` withdrawal/cycle persistence only; `app.py` native command/script endpoints, device health, API lifetime/restart gate; `workflow_automation` admission guard; `session_journal` operational receipt indices. Coordinate with EH01/EH03/EH04/EH05; do not overwrite whole shared files on merge. WP09 and shared runtime pins unchanged. No manifest, signer, build or native core repin. Original package and credentials untouched.

## Migration, rollback and safe integration

- Native command store is new, schema v2 additive execution contract. Never reclassify old claim as new or resume uncertain mutations; prior v1 active claim retained for review. Legacy process lacking exact drain contract cannot be automatically terminated. Drain lease must match current epoch and held OS lock. SQLite DB, WAL and logs/archives form coherent evidence; retain on rollback, do not delete or silently reset. Never downgrade a running recorder, API, relay or journal contract while claims unresolved.
- Repair per-operation journal and pointer retained together; malformed pointer evidence preserved for explicit reconciliation. Exact retained legacy operation lacking pairing binding requires operator review. Do not copy isolated historical script deployment; use coherent candidate including Python, PowerShell, and Android source.
- New diagnostic indices additive, only new exact paired observations indexed; old entries not interpreted as new observations. Bounded capability model volatile; previous process observations default unknown until actual sources report. Scope credentials kept in memory, no secrets exposed by diagnostics.
- Android persisted schedule/continuation authority changes must merge with the existing encrypted storage, key, roots, referenced spans and journal as one unit. No key migration/replacement, no data reset. Source rollback requires compatible readers and retained unresolved receipt state. 
- Merge exact feature commits into cumulative candidate only with owner-authorized coordinated integration. Check source compatibility with EH01 and all peers; then complete remaining source gaps before qualification. No approval to deploy, sign, run a live Bridge job, or interrupt actual owner services.

The operational lane is not finished; all mandatory gaps above remain obligations, not waived. Publication preserves every material checkpoint. Continue independently implementable work rather than treating host tests as physical acceptance.
