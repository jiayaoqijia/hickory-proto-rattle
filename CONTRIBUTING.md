# Contributing

Use [private reporting](SECURITY.md) for sensitive issues and synthetic DNS messages in public discussions.

1. Identify the relevant wire field or upstream behavior and its definition in [the model](hickory_proto/specs/Lib.antt).
2. Add a small regression test. Keep the matrix of all flag words, short inputs and trailing bytes.
3. Preserve the guarantees for all inputs. Check code normalization, Z, AD and CD in both directions.
4. Run the [quickstart](README.md#quickstart) on x86-64 Linux. Report the build status and comparison count.
5. Include timings from both benchmark drivers for performance changes.

Submit work under GPL-3.0-only. Include attribution and applicable licenses for third-party material.
