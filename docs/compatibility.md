# Compatibility

## Agents

The kit is plain Markdown in the portable Agent Skill layout: a folder with `SKILL.md` (name and description in its frontmatter) and one level of `references/`. It needs no runtime, script, or package.

- Agents that support the `SKILL.md` format load `skills/win11-storage-governance` as a skill. The install prompt in the README asks the agent to copy that folder into its own skills directory.
- Agents without a skill mechanism can read the repository directly: start at `SKILL.md` and follow its reference table.
- People without an agent can read the guides in `docs/`.

## Windows

- Windows 11. Dev Drive guidance applies only to builds that support Dev Drive; every plan has a no-Dev-Drive path.
- Commands in the references are single-line examples of built-in or common tools. Any equivalent works.
- Partition guidance covers Windows' built-in tools; third-party partition managers are an option, not a requirement.

## Execution Boundary

The kit produces plans without inspecting a machine. Local audits and changes require an explicit user request.
