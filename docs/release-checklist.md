# Release Checklist

- [ ] `README.md` explains project purpose and privacy boundary.
- [ ] `skill-pack.json` lists every skill and document.
- [ ] `skills/win11-storage-governance/SKILL.md` has no TODO placeholders.
- [ ] Detailed guidance lives in `references/`, not the skill body.
- [ ] Long guide is generic and privacy-preserving.
- [ ] `scripts/install.ps1` does not overwrite without `-Force`.
- [ ] `scripts/validate-pack.py --self-test` and `scripts/validate-pack.py .` pass.
- [ ] `VERSION`, `skill-pack.json` version, and the top `CHANGELOG.md` entry agree.
- [ ] `README.md` and `README.zh-CN.md` have matching sections.
- [ ] Drive letters other than `C:` appear only as role placeholders.
- [ ] System `quick_validate.py` passes for the skill when available.
- [ ] Examples are marked as dry-runs, not real replay evidence.
