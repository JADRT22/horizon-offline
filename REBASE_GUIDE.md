# Rebase Guide — Porting the Offline Bypass

This document describes how to port the offline (cracked) account bypass to a new version of Horizon.

## Files changed by the bypass

The bypass touches these files (all under `launcher/src/`):

| File | Change |
|------|--------|
| `lib.rs` | Add `pub mod offline_accounts;` |
| `offline_accounts.rs` | New module (account storage, add/list/remove/select) |
| `cli.rs` | Add `offline-account` subcommand |
| `main.rs` | Wire CLI to offline account handler |
| `launcher_setup.rs` | Initialize offline account state |
| `launcher_render.rs` | Render offline account card in Settings |
| `glass_account.rs` | Glass UI card for managing offline accounts |
| `glass_home.rs` | Show offline account in home view |
| `glass_home_lists.rs` | List offline accounts in UI |
| `home.rs` | Home page integration |
| `blocks_play.rs` | Allow play with offline account |
| `owner_page.rs` | Suppress owner gate when offline account selected |
| `launcher_play.rs` | Compute session with offline account |
| `developer_play.rs` | Handle game session with `--name` arg |
| `backend/developer_play.rs` | Bypass: offline account takes priority |
| `backend.rs` | `self_update_allowed()` returns `false` |

## Steps to port

1. Download the new Horizon version into a separate worktree (do not touch the main one).
   - If using `upstream/main` in later steps, first add the upstream remote: `git remote add upstream https://github.com/horizon-rust/horizon.git && git fetch upstream`.
2. Apply the bypass. Two options:
   - **Versioned patch**: use the patch file in `patches/` (if present) or generate one with `git diff upstream/main...HEAD > patches/bypass.patch`.
   - **Manual copy**: copy the changed files listed above from a previous ported version.
3. Fix compile errors (API changes, removed modules, renamed functions).
4. Run `cargo build` and `cargo test` (offline_accounts + owner_gate).
5. Test the full flow: add offline account → select → play.
6. Update `UPDATE_POLICY.md` if the version changes the launcher significantly.
7. Commit and push.

## Common breakage points

- Removed UI modules (e.g., `ui::edge` was removed in 0.2.112).
- Changed argument names (e.g., `--username` → `--name`).
- New self-update checks that need to be disabled.
- Changed game version / protocol (update docs accordingly).

## Release checklist

After porting and testing:

1. Verify the build: `cd launcher && cargo build --release`.
2. Run tests: `cargo test` (offline_accounts + owner_gate).
3. Tag the commit with the upstream version: `git tag v<version>-offline`.
4. Push the tag: `git push origin v<version>-offline`.
5. Create a GitHub Release with a changelog (in English).
6. The CI workflow will build and attach the Linux binary automatically.

## Notes

- The bypass does NOT change the game, server, or vanilla behavior.
- Download/preparation still requires a Microsoft account that owns Minecraft.
- Only classic and slim skin models are supported (no custom PNG skins).
