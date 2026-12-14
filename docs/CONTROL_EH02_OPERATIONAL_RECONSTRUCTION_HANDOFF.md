# EH02 operational reconstruction — implementation checkpoint handoff

> Updated through checkpoint 24. The continuation section below records the current source identity and disposition; the initial checkpoint 1–15 record is retained for audit.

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

## Continuation 2026-12-14 — checkpoints 16–24

**Current disposition: additional production implementation and focused verification, not complete EH02 or release qualification.** This section supersedes earlier statements about volatile capability history, absent Bridge history testing, and absent transfer Stop/history and repair review support. Earlier evidence remains historical. The final implementation commit is `c1630042f659f157b3b795b3e8dd046600620e80`; exact tree `3491cf57b6a061c84c3c7736145cd9607bf86085`. The previous handoff commit was `5abf6c3c9dbce4514fbb2f1d8bfdecc4122327f6`. Nine further source checkpoints are published, affecting 19 files; 24 implementation checkpoints overall. No production merge, owner-device operation, live Bridge dispatch, signing, CI, or modification of the private Bridge repository.

| Checkpoint | Commit | Tree | Change |
|---|---|---|---|
| 16 | `7911106c41a9d7236c3a9e7382d93fe798848d74` | `4f6ceeccf7c292ae6b913adf361ddd6bbf0e2109` | EH02 continuation 16: persist Bridge replay fences and recover interrupted exact receipts |
| 17 | `88a98ce4727341757a704a46104f037bf491fe00` | `d89fc1cf080a73d209bb30b4d0fd724a2c9d6303` | EH02 continuation 17: persist transfer Stop, exact cancellation and publication-only reconciliation |
| 18 | `1fe3d2c93783adcc8a62ea746f92e664545feec8` | `849a0086150e1961f5f0739c4d0c4b35264659fa` | EH02 continuation 18: persist scoped historical connection observations without live promotion |
| 19 | `f2b4d0f2dc17ea9cf1ff740a68cb866301be1fef` | `f343af1493d3b233f5047dadf20b013960708eb5` | EH02 continuation 19: transactional batch withdrawal and child identity fence |
| 20 | `d5493e5f0ce6e51b5a7ad230f6045000bbf0e2ba` | `d3d39730567e938c6ab7872668e640a8274faf07` | EH02 continuation 20: correct batch Stop schema initialization |
| 21 | `95483d02e17bafcb1d1e81e86a599a2b05c845b8` | `f5fe2f67c424adedc364c696c45dfdd84e0a785d` | EH02 continuation 21: freeze original observation time and guard history restore |
| 22 | `f0f3641ba37d5c0421fd32befe14a10da32b9eb4` | `0949229b3311377000644891cddf4cf9d522e1de` | EH02 continuation 22: indexed paired transfer receipt history and read-only review |
| 23 | `a58b10c6a7a27279d7dfd0ee1883435b1d45f593` | `38a10b0282197f46bc15af4d836951c4f312a720` | EH02 continuation 23: original repair receipt age and read-only journal review |
| 24 | `c1630042f659f157b3b795b3e8dd046600620e80` | `3491cf57b6a061c84c3c7736145cd9607bf86085` | EH02 continuation 24: reject conflicting upstream receipt history before reconciliation |

### Implemented and connected in the continuation

- CP16/18/24: durable SQLite Bridge identity and terminal receipt fence outside the Git worktree; bounded exact precommit marker; complete interrupted pending receipt recovery; missing-result protection; prospective validation before fast-forward; divergence validation also covers unrelated upstream receipts and rejects malformed/non-regular blobs, inconsistent native binding, and changed terminal outcomes before moving HEAD. The existing Git object journal and original recovery ref are preserved. No additional transport or execution path.
- CP17: single-transfer Stop and remote-cancellation claims persisted before signaling; exact paired receipt checked; lost cancellation response is not a new mutation authorization; original source binding required for forward resume; reverse publication admission distinguished from pre-publication cancellation. Stopped reverse receipt review can verify the exact destination but cannot republish. Android represents retained Stop/uncertainty without automatic replay.
- CP18/21: bounded checksummed historical capability store, separate original elapsed and wall-clock observation times, restore only as stale and never live; route and pairing invalidation; asynchronous restore/write ordering, rejection of contradictory equal-time observations, and verified phone round-trip conditioned on fresh Windows API evidence.
- CP19/20: additive batch Stop journal and manifest/parent/child identity constraints. Parent withdrawal and child stop requests are journaled transactionally without disturbing worker revision. Corrected schema table initialization before verification. **Not connected to the actual batch cancellation worker or child-admission caller.** The attempted worker-integration write was refused by the execution tool and was not committed. Do not treat these journal tests as proof of end-to-end batch Stop.
- CP22: indexed paired transfer receipt history for single and batch receipts, bounded pagination, exact read-only review through the existing authenticated transport; independent of the current active/uncertain transfer; no replay or new transfer mutation.
- CP23: original repair receipt age and read-only unique-terminal repair journal candidate, authenticated GET routes and explicit review UI; corrupt pointer retained, disconnected history refused, and no new mutation or pending-repair replacement introduced.

### Actual continuation verification

Isolated Linux fixture workspace `/tmp/eh02-cont`; selected exact published blobs reconstructed locally and verified against Git object hashes. Full repository checkout still unavailable via direct Git network. No production services or native dispatch imported or started. Actual final run: `PYTHONPATH=. python -m unittest discover -s tests -p 'test_eh02_*' -v`: **22 passed, 0 failed, 0 skipped, 0.978s**. These are 22 continuation cases, separate from the 22 earlier cases above (earlier cases not rerun here).

| Test scope | Cases | Evidence boundary |
|---|---:|---|
| Bridge receipt history | 5 | Actual local SQLite and file recovery; exact final module blob `e80cde6f73488379501343827f4519d87fe0eae1`; test `52261696939fc5029968f6bff28264ed6b7c70fe`. |
| Bridge divergent convergence | 4 | Actual temporary Git repository and synthetic receipts, no remote access or live worker. Exact test blob `b53c41d0d892c4598469615b3cedea332c623220`. Selected production functions from blob `1078a3aee2647687ec95c90be515b9defc5b4719`, 6490 ASCII chars, FNV64 `d00f21b7b3b330d9`. Functions `git`, `_compact_unpublished_receipts`, `_read_upstream_receipt`, `verify_upstream_receipts` executed using AST extraction. |
| Single-transfer Stop journal | 4 | Actual local SQLite, stale worker/restart and publication/cancel claim cases; not physical transfer. Test `8275536b78e19ed4cf4ab712ede54744677be98c`. |
| Batch withdrawal journal | 3 | Exact parent/child binding and monotonic withdrawal, completed child not reclassified. Actual journal, not worker integration. Test `46c3285efaf901361c7ca67904bfce571117af45`. |
| Paired transfer history | 3 | Exact module `23d24d23b07ba1df62fb6df04dc2538f9c822418`, test `6090d93d64e3ef51c95c448b29b98fe9017e93bf`; >2 GiB logical progress metadata and pairing/pagination, not sustained byte transfer. |
| Repair review | 3 | Original observation age, corrupt pointer preservation, disconnected-chain refusal; test `8bef3e02fbabdb8b8d5a096332ae1e0121b20f6c`, actual read-only recovery prefix. |

Journal fixture used published `session_journal.py` blob `be3a4a478f7a618d5826e22e7c25ce5100769718` slices `[0,3269)` + `[13038,27150)`, 17381 ASCII chars, FNV64 `9be24a152089fbf0` (unrelated session/partner code excluded). Repair fixture used prefix through read-only candidate of blob `226c2df693643dcde1360af78fe61f71105b1ea7`, 8757 chars, FNV64 `ecb73a2ca9a5622`; exact lock and security blobs `b825bd541974198a81f76ad8e2362969ecb320bd` and `40ea514c21874cbd873455102eabbc4ecfb7bc50`. This is explicit selected-function verification, not full module/application integration.

Actual standalone Java compile/run: `javac -encoding UTF-8 -d classes java/com/asterion/control/*.java`, followed by `java -ea -cp classes com.asterion.control.OperationalConnectionEvidenceTest` and `java -ea -cp classes com.asterion.control.OperationalEvidenceStoreTest`; both passed. Exact model `f6f484040d6f6f1e0f6e463927eb8e6e5ae8039e`, model test `c80be9c80fa1bb9447a02a2fffff62523f654f6a`, store `df2ef02554ea173c50be0d66178343659e972953`, store test `96605b82e7691f027841aff860612889e90f1c86`. No Android application compilation.

### Continuation changed paths (relative to prior handoff)

- `android/app/src/main/java/com/asterion/control/MainActivity.java` — modified, +157/-11
- `android/app/src/main/java/com/asterion/control/OperationalConnectionEvidence.java` — modified, +107/-7
- `android/app/src/main/java/com/asterion/control/OperationalEvidenceStore.java` — added, +112/-0
- `android/app/src/main/java/com/asterion/control/WindowsReverseRpc.java` — modified, +3/-1
- `asterion_remote/bridge_receipt_history.py` — added, +297/-0
- `asterion_remote/github_bridge_git.py` — modified, +114/-70
- `asterion_remote/native_routes.py` — modified, +17/-1
- `asterion_remote/native_transfer.py` — modified, +154/-31
- `asterion_remote/recovery.py` — modified, +33/-2
- `asterion_remote/session_journal.py` — modified, +96/-4
- `asterion_remote/transfer_history.py` — added, +99/-0
- `asterion_remote/windows_reverse_rpc.py` — modified, +4/-1
- `tests/java/com/asterion/control/OperationalEvidenceStoreTest.java` — added, +45/-0
- `tests/test_eh02_batch_stop.py` — added, +44/-0
- `tests/test_eh02_bridge_convergence.py` — added, +110/-0
- `tests/test_eh02_bridge_history.py` — added, +76/-0
- `tests/test_eh02_repair_review.py` — added, +38/-0
- `tests/test_eh02_transfer_history.py` — added, +45/-0
- `tests/test_eh02_transfer_stop.py` — added, +46/-0

### Outstanding obligations and integration constraints

- **Batch Stop worker integration is unfinished**: the actual batch worker still uses a volatile event; actual transfer callers do not supply the new parent binding. Tool refused the attempted integration write. The additive journal and its tests are preserved, not deployed.
- Full Action/Task/native Work ownership and schedule/conditional/provider-specific continuation behavior still need integration evidence and completion. R01/R02/R08 diagnostic correlation, complete regression lock, transfer/workspace/Resource Governor/Network Route Lab presentation and signed partner coordination are not complete.
- Native frame foreground/window/view binding and postcondition routes, full Android streaming/transfer cancellation/resume under actual faults, sustained representative >2 GiB transfer, throughput and latency evidence remain open. No source-only or metadata fixture establishes these.
- Full Windows PowerShell 5.1/Win32 watchdog, launcher, lock and actual recovery qualification; full Android and integrated repository builds; complete fault matrix, coordinated peer-lane integration, and all 85 physical acceptance obligations remain open. The missing original Campaign 06 source and evidence remain unavailable.
- Preserve the Bridge sibling `*.receipt-history.sqlite3` and initialized seal with the worktree and original Git recovery refs; never silently recreate the index or reinterpret a deleted receipt as new authority. Additive transfer DB tables/indexes and retained Stop/unknown records must survive rollback. Historical capability storage is bounded and stale on restore; never convert persisted evidence into a live connection claim. Read-only review is not publication or execution authority.

Do not mark EH02 complete. These checkpoints advance the existing mechanisms and provide actual focused evidence. The remaining implementation and qualification requirements are not waived.
