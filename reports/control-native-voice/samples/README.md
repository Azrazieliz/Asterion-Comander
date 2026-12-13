# Original experimental native output

These are actual native Control formant-synthesis outputs, encoded by its native
streaming RIFF writer. No recording, pretrained speech model, stock TTS engine,
real-speaker identity or Character voice was used. They are retained as reproducible
engineering samples under the owner's native voice assignment.

**Intelligibility is unverified.** Text below is the intended input, not an
independent transcription or listening result. The independent review endpoint
could not consume audio. These files do not establish native speech recognition,
Character fidelity, a full dialogue exchange, or device playback.

| File | Explicit input | Format and duration | SHA-256 |
| --- | --- | --- | --- |
| `native-English-137.wav` | `The total is 137.` (en) | Mono PCM16, 16 kHz, 52,080 frames / 3.255 s | `c894f5556fd58cefaca945e94caa7c2d118dc146320a9e44d60f760bbb6879fb` |
| `native-French-91.wav` | `Le total est 91.` (fr) | Mono PCM16, 16 kHz, 32,800 frames / 2.050 s | `1955f5f6b9b7794486b7e922152cb2e894740f73705fe7f475396884cb0cf432` |

Both were produced with `scripts/export_native_voice_wav.py --allow-experimental`
and `asterion.experimental.formant`. Native byte/sample clocks, exact RIFF length,
Python standard-library `wave` decoding and read-back hashes passed. Receipts in
`../followon/native-wav-English.json` and `native-wav-French.json` record the exact
executable hash and execution scope. Unsupported text fails without leaving a
partial file; existing files are not overwritten.
