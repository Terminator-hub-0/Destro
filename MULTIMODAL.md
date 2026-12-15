# Multimodal and file input plan

## Input handling pipeline

1. Validate path and file size.
2. Detect file type from extension and, in a production parser, verify magic bytes.
3. Parse content using a dedicated parser.
4. Normalize extracted text, tables, page boundaries or media frames.
5. Attach source/page/time metadata.
6. Chunk large content and index it in memory/retrieval storage.
7. Route image/audio/video inputs to trained modality encoders.
8. Return evidence-linked analysis.

## Current release behavior

- Text-like UTF-8 files and JSON: bounded local text reading is implemented.
- PDF, DOCX, PPTX, XLSX: extension classification only.
- Images: extension classification only; no OCR or vision inference.
- Audio/video: extension classification only; no speech or scene model.
- ZIP: not extracted by this release.

Never claim a file was analyzed just because its extension was recognized.

## Planned adapters

- PDF: page extraction with page references.
- DOCX/PPTX/XLSX: document structure and table extraction.
- Images: OCR + vision-language encoder.
- Audio: speech-to-text + audio event understanding.
- Video: timestamped frame sampling + temporal summarization.

All archive extraction must defend against path traversal, decompression bombs,
oversized files and nested archive abuse.
