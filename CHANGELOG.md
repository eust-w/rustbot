# Changelog

## 0.1.0

The first release: a chatbot made of rules, in nine languages, written with reference to [pybot-cn](https://github.com/eust-w/pybot-cn).

- **English**, with rules translated from [PyBot](https://github.com/huggingface/pybot); no real difference was found in 76,295 turns.
- **Chinese**, ported from [pybot-cn](https://github.com/eust-w/pybot-cn).
- **Japanese, Korean, Spanish, French, German, Russian and Arabic**, with rules written for this project.
- Each line is answered in its own language. Names, and questions about capitals and dates, carry over from one language to another.

### Which file?

`rustbot-EDITION-SYSTEM`. The edition `multi` has all nine languages (25 MB); `en`, `zh`, `ja`, `ko`, `es`, `fr`, `de`, `ru` and `ar` have one (about 1 MB each, except `en`, 25 MB).

| System | File name ends in |
|---|---|
| Linux, x86_64 | `x86_64-unknown-linux-musl.tar.gz` |
| Linux, ARM64 | `aarch64-unknown-linux-musl.tar.gz` |
| Linux, ARMv7 | `armv7-unknown-linux-musleabihf.tar.gz` |
| Linux, RISC-V 64 | `riscv64gc-unknown-linux-musl.tar.gz` |
| macOS, Apple silicon | `aarch64-apple-darwin.tar.gz` |
| macOS, Intel | `x86_64-apple-darwin.tar.gz` |
| Windows, x86_64 | `x86_64-pc-windows-msvc.zip` |
| Windows, ARM64 | `aarch64-pc-windows-msvc.zip` |

`SHA256SUMS` has the checksums. The programs are not signed, so macOS and Windows may ask before running them.

### Please note

RustBot has answers for emergencies and crises, but rules miss things, and it is no substitute for a doctor or for emergency services. No native speaker has reviewed the seven languages written for this project, or their helpline numbers.
