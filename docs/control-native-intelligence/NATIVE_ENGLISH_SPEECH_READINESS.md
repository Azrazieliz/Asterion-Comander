# Native English speech readiness

Source traced at `b5dfebcddd21176813ca533f53afb378da306c73`. This is a
readiness and refusal result, not evidence of speech recognition.

## What blocks the first microphone turn

1. Chat's **Native speech** panel asks the package-internal voice host for
   `voice.accepted.active`. This looks only in the independently initialized
   temporal model registry. With no registry, it returns `E_ACCEPTANCE_HOST`.
   No binding means no Start, wake arm, or microphone permission request from
   this surface. It cannot pick a candidate or use system speech.
2. There is no production caller of `initialize_host_registry` and no
   production Android trust provisioner in this source. An initialized and
   current empty registry still returns `E_ACCEPTANCE_MISSING` until a signed,
   compatible model is installed and explicitly selected.
3. The accepted artifact is the original temporal CTC v2 binary, not the
   development candidate JSON from `voice.sequence.fit` (CTC v1). The v2
   trainer, optimizer checkpoint, and model encoder exist in Rust. This tree
   does not expose a production v2 fitting/calibration operator workflow.
   Android assets contain no accepted English acoustic artifact. The small
   independently recorded “hello”/“bonjour” fixtures are verification-only
   and are not a training corpus or a speech qualification suite.
4. The missing fit inputs are authorized recorded PCM and reference
   transcripts, with source, speaker and work identities, exact source audio
   profile and separately admitted disjoint fit, calibration and evaluation
   partitions. The training input path checks source and transcript pins,
   not authorization. Historical held-out source, speaker and work exclusions
   remain in force. Feed an actual held-out set through this engine and report
   word/character errors, wrong wake triggers, abstentions, and latency;
   publish no recognition claim from synthetic or transport evidence.
5. The evaluator's signed record binds the exact fitted v2 artifact, native
   build input digest, model and temporal contract, English audio profile,
   evidence, evaluation manifest/report, and policy. The signed revocation
   state and evaluator/revocation trust pins need independent provisioning.
   A hash, candidate model, permission grant, or fixture signature is not that
   authority. After valid selection, the Android host must still obtain its
   usual permissions, explicit owner action, and a valid current lease.

## Verified host slice

- Host wake regression: a valid accepted English final with the natural
  transcript prefix “Hey, Asterion, ” reaches the existing one-shot dialogue
  guard. Confusable, unseparated, and stray prefixes remain rejected. This
  exercises a controlled recognition boundary, not acoustic decoding.
- Actual JNI harness verifies the new-process admission denial for both
  read-only active lookup and an explicit accepted-session open. It preserves
  the existing checks that independent human input never manufactures a
  transcript without qualification. The existing linked Linux shared
  library reports revision `3999898`, dirty at native build time; its voice,
  lib and build source files have no committed diff to the inspected
  `b5dfebc` base. This does not substitute for an exact-build clean native
  artifact or a Samsung receipt.

Remaining CI-040 gates include English acoustic competence, true wake and
false-trigger measurement, actual on-device microphone and output routing,
intelligibility, physical interruption and barge-in, offline continuity, and
an approved real voice action with independent postcondition.
