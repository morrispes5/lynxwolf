# Lynxwolf handoff

Start each milestone by writing its goal, risks, acceptance tests and next step in
[the milestone log](docs/MILESTONES.md). Keep [the handoff](docs/HANDOFF.md) current
before pausing. Record branch, PR, verified results and remaining checks. Read
[project conventions](CLAUDE.md), [facts](docs/FACTS.md) and [source map](docs/SOURCE_MAP.md).
Check git status and the latest workflow runs before resuming.

## M27 · Android updates and portable saves

The working checklist is in [M27](docs/M27.md). Read it before changing releases or
storage. Preserve the installed game, verify the signer before publishing and keep
signing keys, passwords and player files out of git, logs, PRs and chat. Never replace a
lost release key silently. Never tell a player to uninstall the only copy of a save.

Run cargo fmt, clippy with warnings denied, focused tests, then the full CI suite.
Regenerate the source map with WRITE_DOCS=1 cargo test --test docs after adding Rust
files. Report separately what ran on a device, in a simulator and in CI. Keep owner
tasks open until verified. For the next milestone update this entry and link its plan first.
