# DESTRO system architecture

## Top-level flow

```text
Input (text/files/images/audio/video)
             |
       Input validation
             |
      Modality adapters
             |
    Shared representation
             |
  Orchestrator / task router
      |       |        |
   Neural   Memory   Live data
   model    system   providers
      |       |        |
      +--- Reasoning ---+
             |
       Verification
             |
       Response / tool
```

## Core subsystems

- Neural model: decoder-only Transformer target; complete implementation is
  not yet present.
- Memory: working, episodic, semantic, procedural and temporal layers are
  planned. The current code contains a small in-memory keyword store.
- Reasoning: task planning data structures exist; learned reasoning is future work.
- Live intelligence: provider trait and provenance record exist; no network
  provider is configured.
- Multimodal: file classification and bounded text ingestion exist. Dedicated
  PDF, office, vision, OCR, audio and video adapters remain future work.
- India: registry of the 22 scheduled languages. This is not a translation
  model; multilingual training/evaluation is still required.
- Tools: deny-by-default permissions. A real OS sandbox is not included.

## Design rules

1. Keep model logic independent from platform-specific compute backends.
2. Preserve source provenance and timestamps for retrieved facts.
3. Separate model weights from memory and user files.
4. Require explicit authorization for external side effects.
5. Test every claimed capability end-to-end.
