# Model training plan

This release does not include a complete language-model training loop.

Required milestones:
1. Implement tensor-level autodiff and numerical gradient checks.
2. Implement token embeddings, positional encoding, RMSNorm and residuals.
3. Implement multi-head/GQA causal attention and SwiGLU.
4. Implement decoder stack and vocabulary projection.
5. Implement next-token cross-entropy and optimizer integration.
6. Add dataset streaming, sequence packing and deterministic shuffling.
7. Add checkpoint save/load and resume tests.
8. Evaluate on held-out data and document results.

Data must be legally usable. Track provenance, license, preprocessing,
deduplication and split boundaries. Evaluate memorization, factuality, safety,
robustness and multilingual performance.

Do not infer capability from parameter count alone.
