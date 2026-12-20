# Borno Bengali suggestion data

`borno-bn-v1.tsv` is a data-only adaptation of the Bengali (`bn`) validated
sentence list from Mozilla Common Voice Scripted Speech 21.0
(data cut-off 2025-03-14), contributed and validated by the Common Voice
community, stewarded by Mozilla. The source language data is [CC0 1.0
Universal](https://creativecommons.org/publicdomain/zero/1.0/).
The pack itself is marked CC0-1.0. This notice applies to the data only, not
to the Borno software or its brand. Neither Mozilla nor the source
contributors endorse Borno.

- [Mozilla's release and text format](https://github.com/common-voice/cv-dataset/blob/main/datasets/scripted-speech/README.md)
- [Mozilla's statement of text rights](https://common-voice.github.io/common-voice-docs/en/datasets/data-rights/)
- [Exact public text mirror](https://huggingface.co/datasets/fsicoli/common_voice_21_0/blob/6516e5e8eef5f4dee99f431f502959ac78821909/transcript/bn/validated_sentences.tsv),
  mirrored by Fabio Sicoli (`fsicoli`)
- Source SHA-256: `6ac9cc2de1a15c845de32bf6b19f4b59da3527bc80a8369603e56b1c2f456b48`
- Related publication: Ardila et al. (2020),
  [Common Voice: A Massively-Multilingual Speech Corpus](https://aclanthology.org/2020.lrec-1.520/).

No clips, clip transcripts, speaker identifiers, source sentences or speaker
metadata are included in the keyboard. The pack contains normalized Bengali
word forms, original ASCII reading keys and ranked per-sentence frequency
weights. It does not send typing or dictionary data anywhere. It is not a
copy of the BornoTSF, Lekho, Bongo, Avro or Kiebord dictionary.

See [the generator instructions](../../tools/dictionary/README.md) for
filtering, validation and measurements. `borno-bn-v1.json` records the
result and pinned source checksums.
