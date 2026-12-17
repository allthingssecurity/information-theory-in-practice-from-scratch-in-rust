# Chapter 7: war stories

## `taar xent` was "no command" a minute after it was built

- **What happened.** taar 0.7.0 was built with `taar-check.sh` into the shared build folder (the main checkout's
  `target/`, as env.sh sets it for a worktree). A minute later, `target/release/taar xent ...` answered `taar: no
  command "xent"`, and `taar --version` printed 0.6.0.
- **The evidence.** The binary's time stamp was newer than this chapter's build: another worktree had built its own
  taar 0.6.0 into the same folder in between.
- **The cause.** One shared `target/` for several worktrees at once: the last build wins, and a run.sh that builds
  and then runs can pick up another writer's binary if a build lands in between.
- **What this chapter did.** Its runs used their own `CARGO_TARGET_DIR` (a scratch folder outside the repository), so
  its results come from its own build; env.sh lets the variable be overridden. Reported to the lead.
