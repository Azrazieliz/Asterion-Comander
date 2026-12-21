# Independent recorded audio for CI-040

These are **input-only verification fixtures**. They are not a synthesis voice,
training corpus, transcript lookup, wake-word model, or evidence that Control
recognizes either word. Native ingestion receives only PCM and an explicitly
selected language. The expected words below are source attribution; they are
never supplied to the engine as hypotheses or answers.

## English

- Original: `en-us-hello.ogg`, pronunciation of “hello”.
- Author: Dvortygirl, own recording, 13 August 2005.
- Source and rights: <https://commons.wikimedia.org/w/index.php?title=File:En-us-hello.ogg&oldid=1229136883>.
- Released into the public domain by its copyright holder (`PD-self`).
- Original download: <https://upload.wikimedia.org/wikipedia/commons/5/52/En-us-hello.ogg>.
- Source SHA-1 checked before admission: `4cda0527da53ae7534968dcba6ec986c243ff072`.
- Source SHA-256: `ade8485f1cfd454e27ec1bb93cc0234d3187b2507230f72e96f46ac686e82972`.

## French

- Original: `fr-bonjour.ogg`, pronunciation of “bonjour”.
- Author: Vion Nicolas, The Shtooka Project, 10 June 2006.
- Source and rights: <https://commons.wikimedia.org/w/index.php?title=File:Fr-bonjour.ogg&oldid=1114887157>.
- License: Creative Commons Attribution 2.0 France, <https://creativecommons.org/licenses/by/2.0/fr/>.
- Original download: <https://upload.wikimedia.org/wikipedia/commons/b/bc/Fr-bonjour.ogg>.
- Source SHA-1 checked before admission: `242bf620d6120b3fcfd82a62196e529d8c79afd7`.
- Source SHA-256: `9f60a623dd5ea98f1a57f81ef93f220e2d4e0193ae4275d596453a3428d8d925`.

## Conversion and scope

Both originals were obtained on 13 December 2026 after the source rights were
checked. The `*-16000.wav` copies are conversions to mono signed 16-bit PCM at
16,000 Hz using the already installed FFmpeg codec. No trimming, denoising,
splicing, pitch change, transcription, or voice fitting was performed. The
French converted recording remains attributed to Vion Nicolas under the same
CC BY 2.0 France license. Neither author endorses Control or this campaign.

Reproduce the codec conversion (adjust each filename):

```sh
ffmpeg -nostdin -v error -i en-us-hello.ogg -map_metadata -1 -ac 1 -ar 16000 -c:a pcm_s16le en-us-hello-16000.wav
```

The engine's own strict WAVE parser reopens the converted bytes. Tests vary the
transport chunk size and run silence/truncation/gap negatives. Any mixed-language
stream is explicitly labeled a test concatenation of the two recordings with
silence; it is not an independently recorded bilingual utterance. No speaker
identity is inferred or copied into the experimental native synthesizer.

`en-us-hello-44100.wav` preserves the recording's 44,100 Hz source clock in mono
PCM16. It was decoded with the same command using `-ar 44100`; native session
tests then perform the actual 44,100-to-16,000 Hz conversion with the new
bounded anti-aliasing filter, including its explicitly omitted boundary support.
