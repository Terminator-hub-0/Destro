# Live intelligence

A trained model's weights are not a live news feed. Current information must
come from configured external providers or user-supplied sources.

Each record should preserve:
- publisher/source name and URL;
- publication timestamp when available;
- retrieval timestamp;
- query and provider metadata;
- corroboration status;
- uncertainty and corrections.

Provider adapters must use permitted APIs or public sources, obey terms and
rate limits, and never bypass authentication or access controls. The current
repository defines a provider trait but includes no active provider.
