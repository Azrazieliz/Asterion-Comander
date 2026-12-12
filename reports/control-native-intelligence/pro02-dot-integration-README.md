# Pro02 / concurrent Dot conflict-resolution aid

This is an isolated, reviewable resolution for **two additive Java conflicts**. It is not a merged release or qualification of a newly built merged native library. Neither branch ref nor the main checkout's production files was changed by this work.

## Pinned inputs and output

| Identity | Value |
| --- | --- |
| Pro source commit | `8739ff88c7763cf4545ef5fde1c3c4428c99944d` |
| Dot source commit | `d8039fffe7f95e1e5bf29c376e0db77bf05af21e` |
| Dot source tree | `296bb1d836b4fa7c9150edcb7c453c44585c0370` |
| Original merge-preview tree | `64e7f231c610e8a2f6c16b129806b8777763a739` |
| Resolved tree, without a commit | `fe2142727ffb7bd5eb396bcc3a40eee6330d67ca` |
| Resolution patch SHA-256 | `dfd3ced79bba1a25b9c550546b856882e89df5ca66e0f5dec4da1755128533d0` |

[The 3,176-byte patch](pro02-dot-integration-resolution.patch) replaces only the two conflict regions in the exact preview. Applying it to fresh copies of the preview files was checked and reproduced both resolved files byte-for-byte. The resolved tree differs from the preview in exactly those two files. No native source was edited for the aid.

| Resolved file | SHA-256 |
| --- | --- |
| `android/app/src/main/java/com/asterion/control/ControlCognitionRuntime.java` | `fd3ed863def74b86b74bc97004f05ae08d7e9e694104045830ba370bc499d368` |
| `android/app/src/main/java/com/asterion/control/ControlCognitiveTasks.java` | `d80fbec47d861a7126f86c17c33ca0a2c3560f9d554258eded8a5f2587803dd9` |

## Resolution decisions

The runtime constructor registers the Dot's storage-recovery callback and the resource estimator, then enables Pro's automatic resource renewal before starting the scheduler. The Dot's bounded transient-write recovery, seal verification and deletion reconciliation remain intact. Pro's native resource hints, authority checks and `work.acquire.advance` routing remain intact.

The task snapshot exposes both `automaticResourceRenewal` and `persistenceRetryable`. They describe separate facts and neither should replace the other. The resolution adds no state transition or permission. The automatically merged Dot retirement, terminal-state and workspace-fairness logic and Pro acquisition/private-continuation logic are preserved.

## Focused compatibility results

| Check | Result | Evidence |
| --- | --- | --- |
| Production Java compilation | All **165 sources** compile with Java release 17; nine existing annotation warnings | [Java receipt](pro02-dot-integration-java.json) |
| Dot scheduler and runtime wrappers | **2 passed**, none skipped; 175 durable-worker, 513 continuation and 169 runtime assertions; all **13** storage/restart scenarios pass | [Host receipt](pro02-dot-integration-host.json), [complete log](pro02-dot-integration-host.log) |
| Selected Pro JNI compatibility | Resource renewal **27**, adaptive resources **17**, acquisition **13** checks pass | [JNI aggregate](pro02-dot-integration-jni.json) |

The host fixtures use explicit Android/native-response doubles. The JNI fixtures execute the existing verified Pro library, SHA-256 `7f8eb1baa7108a9408dd243ec2c5d29bcec4d8c5a108417f43904019221921bd`, with the resolved Java host sources and explicit Android service doubles.

**The pinned Dot also changes `character.rs` and its tests without conflicts. The reused Pro library does not contain those merged native changes.** These JNI results qualify selected Java contracts against the Pro library only. There was no merged native build, Character replay, full application/native regression cycle, APK build, signing, installation or device execution. Assertions are regression checks, not acquired competencies.

## Reproduce the resolution in a separate checkout

The preview and resolved trees are Git objects, not published integration commits. Recreate the preview from the two pinned commits if the object is absent:

```bash
git merge-tree --write-tree \
  8739ff88c7763cf4545ef5fde1c3c4428c99944d \
  d8039fffe7f95e1e5bf29c376e0db77bf05af21e
```

Exit status **1** is expected because the preview has the two recorded conflicts. Verify that its first output line is `64e7f231c610e8a2f6c16b129806b8777763a739`. In a new detached review worktree, populate that preview, apply the patch, stage the two resolved files and run `git write-tree`. The result must be `fe2142727ffb7bd5eb396bcc3a40eee6330d67ca`.

The patch deliberately requires the recorded conflict-marker contents. A normal merge using different branch labels, a different merge order or newer commits may produce different markers or source context. Do not force this patch onto that different input; review the two small additive decisions again. Do not replace the two files wholesale with one branch's version.

The later real integration must preserve the complete branch histories, review any newer overlap, rebuild the merged native library and establish its own source fingerprint and executable hashes. Its native, host, Character and eventual device gates remain separate obligations.

[The machine-readable review](pro02-dot-integration-review.json) records exact parent/preview/resolved file hashes, patch reproduction, untouched main-production hashes, commands, dependency and artifact receipts, and qualification limits.
