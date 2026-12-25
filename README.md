# Horizon (Offline Fork)

Languages: [English](README.md) · [Português](README.pt.md)

**Minecraft 26.4, rewritten from scratch in Rust.**
Play on existing worlds and servers — online or offline.

[Repository](https://github.com/JADRT22/horizon-offline) · [Releases](https://github.com/JADRT22/horizon-offline/releases)

---

## What is this?

This is a fork of [Horizon](https://github.com/horizon-rust/horizon) with **offline (cracked) account support**.

The original Horizon launcher requires a Microsoft account that owns Minecraft: Java Edition to play. This fork adds the ability to play **offline** without owning the game, using offline (cracked) accounts.

### New features

- **Offline (cracked) accounts**: create, list, remove, and select offline accounts with a player name and skin model (classic or slim).
- **Custom skin and cape, fully offline**: pick a local PNG skin (64x64 or 64x32) and cape (up to 64x32) for each offline account in Settings -> Accounts, or with the CLI. The launcher copies both images into `offline-looks/` in its data folder and passes them to the game at start. Only you see them, and the change applies when the game starts again.
- **Offline play bypass**: when no Microsoft account that owns Minecraft is available, the launcher starts the game in offline mode instead of refusing to launch.
- **Glass UI**: a card in Settings to manage offline accounts directly from the launcher window.
- **CLI commands**: full command-line support for managing offline accounts (`offline-account add/list/remove/select/skin/cape/model`).
- **Developer offline mode**: the launcher's developer play path also works with offline accounts.

### Why this fork?

This fork exists for one reason: **play Minecraft offline without owning the game (with game files already prepared)**.

Compared to other offline launchers:
- **Simple**: skins and capes are local PNG files you pick in the launcher, with no online account and no manual .jar selection.
- **Focused**: only the offline play bypass and local offline looks are added. The game, server, and vanilla behavior are unchanged.
- **Documented**: clear CLI commands, UI card, and this README in English and Portuguese.

If you need manual .jar selection, consider other forks (e.g., gerdaroot/Horizon-Offline-Launcher).

### How it works

1. Add an offline account via CLI or the Settings page:

   ```
   horizon-launcher offline-account add Steve --model classic
   ```

2. Select the account:

   ```
   horizon-launcher offline-account select Steve
   ```

3. Optional: in Settings -> Accounts, on the offline account's row, click **Skin...** and choose a 64x64 or 64x32 PNG, and **Cape...** and choose a cape PNG (at most 64x32). Use **x** to remove one and the **Model** button to switch between classic and slim.
4. Click **Play** in the launcher — the game starts offline as "Steve" without requiring a Microsoft account, with your skin and cape on your own player.

The offline account takes priority over Microsoft accounts and developer-offline mode when selected.

### Security notice

This repository is maintained by a single person. The pre-built binaries in Releases are built by the CI workflow (GitHub Actions) and **have not been independently audited**.

For maximum safety:
- **Build from source** instead of downloading binaries: `cd launcher && cargo build --release`. (Windows and macOS builds are still manual; only Linux x86_64 is built by CI.)
- Review the changes in this fork against the upstream: [horizon-rust/horizon](https://github.com/horizon-rust/horizon).
- The bypass only touches account authentication — it does not modify game logic, networking, or rendering.

### Limitations

- **Download/preparation** of Minecraft still requires a Microsoft account that owns the game. Only **playing** works offline.
- **Custom skin and cape** are applied only to your own player, on your own client. Other players still see the default skin, and a change takes effect the next time the game starts.
- Offline accounts use a deterministic UUID derived from the player name.

### CLI reference

```
horizon-launcher offline-account list                  # List all offline accounts (shows skin/cape when set)
horizon-launcher offline-account add <name>            # Add an account (--model classic|slim)
horizon-launcher offline-account remove <name>         # Remove an account (and its copied skin and cape)
horizon-launcher offline-account select <name>         # Select an account for play
horizon-launcher offline-account skin <name> <png>     # Set a skin (64x64 or 64x32 PNG); --clear removes it
horizon-launcher offline-account cape <name> <png>     # Set a cape (at most 64x32 PNG); --clear removes it
horizon-launcher offline-account model <name> classic|slim  # Change the skin model
```

### Screenshots

Offline accounts card in Settings:

![Offline accounts card](docs/media/readme/offline-accounts-card.png)

Playing offline banner shown when no Microsoft account that owns Minecraft is available:

![Playing offline banner](docs/media/readme/offline-play-banner.png)

---

## Original Horizon features

- **Vanilla Minecraft**: survival, creative and hardcore in every dimension, with the same terrain, mobs, villagers and redstone. Your saves open as they are.
- **Multiplayer**: play on vanilla and Horizon servers or over LAN, or share your world with friends by invite code.
- **Mods**: Horizon's own mod system, with mods like zoom and a minimap, and shader packs.
- **Beyond vanilla**: terrain up to 1,024 chunks away, HDR, controller support, graphics presets and dynamic lights.
- **Dedicated server**: Server software for high performance, low memory usage, and near instant startup.

## What you need

- **Windows, macOS or Linux**: Windows on x64 or ARM64, macOS 12 or later, Linux on x86-64.
- For downloading/preparing Minecraft: your own copy of Minecraft: Java Edition.
- For offline play only: no Minecraft purchase needed.

## Build

```bash
cd launcher
cargo build --release
```

The binary will be at `launcher/target/release/horizon-launcher`.

## License

This fork inherits the original Horizon license (GNU LGPL v3 or later). See [LICENSE](LICENSE).

NOT AN OFFICIAL MINECRAFT PRODUCT. NOT APPROVED BY OR ASSOCIATED WITH MOJANG OR MICROSOFT. Minecraft is a trademark of Mojang Synergies AB.
