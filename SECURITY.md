# Security and permission model

All permissions default to deny. The current permission struct is a policy
representation, not an operating-system sandbox.

Future external tools must have:
- explicit user authorization;
- narrow per-tool scopes and allowlists;
- isolated processes or containers;
- CPU, memory, disk and time limits;
- restricted filesystem mounts;
- no ambient credentials;
- audit logs and cancellation;
- input/output validation.

Only conduct security testing on systems you own or have written authorization
to assess. Do not implement credential theft, stealth, persistence, evasion or
unauthorized access. Never commit API keys, cookies or passwords.
