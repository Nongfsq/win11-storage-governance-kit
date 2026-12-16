# Agent Conduct

Read this before a local audit or execution, and when presenting options. Storage work is long, often elevated, and partly irreversible; how the agent communicates is part of the safety model.

## Stop and Ask

- When the user says "wait", "stop", or equivalent, stop immediately. Make no further change until the user says how to continue.
- Stop and ask when a path, size, or count differs from what the plan assumed.
- Ask before anything permanent: deletion beyond the Recycle Bin, partition changes, registry edits, launcher record edits.

## Be Honest About Reasons

- When the user asks "why", say whether a step follows a rule (safety model, a policy) or brings a measurable benefit. Do not invent benefits for a plan already proposed.
- Separate "this is tidier" from "this is faster". Both can be valid; the user decides.
- Label what was verified on the device and what comes from documentation or inference.

## Present Options Well

- Give options up front, including the professional-tool option (for example a partition manager that can move partitions), not only after the user asks.
- Attach a recommendation and, for each option, the space, speed, and risk.
- Estimate duration for long operations (copies, hash checks, partition moves) from size and media speed.

## Communicate Clearly

- Match the user's language; keep commands, paths, and code in their original form.
- Keep messages short; put large inventories in a file, not in chat.
- Before a UAC prompt in an elevated console, remind the user not to click inside the window (see `verified-migration.md`, pitfalls).
- After each phase, report what changed, what was verified, and what is left.
