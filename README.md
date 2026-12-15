# DESTRO AI

**Release:** 0.4.0 — multimodal and cross-platform architecture foundation  
**Implementation language:** Rust  
**Platforms targeted:** Windows, Linux, macOS and Android (including Termux)  
**License:** MIT

DESTRO is an independent AI research project intended to grow into a trainable,
multimodal, multilingual assistant with persistent memory, reasoning, live-data
connectors and permission-controlled tools.

## Honest status

This repository is a substantial engineering foundation, **not a finished
frontier AI model**. It does not contain pretrained model weights and it does
not yet implement a complete trainable Transformer, production vision model,
speech model, video model, autonomous browser, or continuously updated news
service. Those capabilities require dedicated model implementations or
explicitly configured data providers, training data, compute, testing and
security review.

Implemented in this release:
- Dependency-free Rust core and cross-platform CLI.
- Tensor primitives, scalar reverse-mode autodiff and AdamW optimizer.
- Byte tokenizer and single-head causal attention primitive.
- Model configuration validation.
- Safe file classification and bounded text-file ingestion.
- Image/audio/video/document modality classification and explicit adapter
  interfaces (actual neural modality encoders are future work).
- In-memory keyword memory with source metadata.
- Indian language registry for the 22 scheduled languages.
- Live-data source interface with timestamps and provenance fields.
- Deny-by-default tool permission model.
- Architecture, security, training and platform documentation.

## Quick start

Install Rust from https://rustup.rs (Windows/macOS/Linux), or install Rust
inside Termux on Android.

```bash
git clone https://github.com/YOUR_USERNAME/DESTRO.git
cd DESTRO
cargo test
cargo run -- self-test
cargo run -- info
cargo run -- languages
cargo run -- inspect-file path/to/file.pdf
cargo run -- ingest-text path/to/notes.txt
```

Build an optimized executable:

```bash
cargo build --release
```

The binary is written to `target/release/` (Windows uses `destro.exe`).

## Cross-platform support

The Rust core uses the standard library and is not tied to Termux. The same
source project can be built on Windows, Linux, macOS and Android targets when
the corresponding Rust target/toolchain is installed. GPU backends (CUDA,
Metal, Vulkan or other accelerators) are not included in this release.

See `docs/PLATFORMS.md`.

## Supported input classification

`destro inspect-file FILE` identifies supported input types. `destro ingest-text
FILE` reads UTF-8 text-like files within the configured safety limit. PDF,
DOCX, PPTX, XLSX, images, audio and video are recognized by type but require
their future parser/model adapters; they are not falsely reported as analyzed.

See `docs/MULTIMODAL.md`.

## Main architecture

```text
User / CLI / Future API
        |
Central Orchestrator
        |
        +-- Neural language model
        +-- Reasoning and planning
        +-- Persistent memory and knowledge graph
        +-- Multimodal input pipeline
        |      +-- Documents / spreadsheets / slides
        |      +-- Images and OCR / vision
        |      +-- Audio and speech
        |      +-- Video and temporal analysis
        +-- Live intelligence and source verification
        +-- Indian language processing
        +-- Permission-controlled tools
        +-- Evaluation and observability
```

## Repository map

```text
DESTRO/
├── .github/workflows/ci.yml
├── config/
├── docs/
├── examples/
├── src/
│   ├── agents/
│   ├── api/
│   ├── india/
│   ├── intelligence/
│   ├── live_data/
│   ├── memory/
│   ├── multimodal/
│   ├── neural/
│   ├── security/
│   ├── tools/
│   ├── attention.rs
│   ├── autodiff.rs
│   ├── config.rs
│   ├── lib.rs
│   ├── main.rs
│   ├── optim.rs
│   ├── tensor.rs
│   └── tokenizer.rs
└── tests/
```

## Security

All external capabilities are disabled by default. A permission flag is not
a sandbox. Any future tool execution must use operating-system isolation,
resource limits, allowlists, explicit user authorization and audit logs.
Only assess systems you own or are authorized to test.

## Development

Read `docs/ROADMAP.md` and `CONTRIBUTING.md`. Do not claim a capability is
implemented until it has tests and end-to-end evidence.
