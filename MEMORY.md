# Memory architecture

Target layers:
- Working: active task context.
- Episodic: time-stamped interaction/event records.
- Semantic: stable facts and concepts.
- Procedural: validated workflows and instructions.
- Associative: links among entities and concepts.
- Temporal: time-dependent facts and event history.
- Source/provenance: where each remembered fact came from.

Memory requirements:
- explicit retention and deletion controls;
- source and timestamp metadata;
- contradiction detection rather than silent overwrites;
- retrieval evaluation;
- encryption and access controls for sensitive stores;
- user consent before retaining personal information.

The current `MemoryStore` is an in-memory keyword-search prototype only.
