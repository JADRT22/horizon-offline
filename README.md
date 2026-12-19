# Horizon (Offline Fork)

**Minecraft 26.3, rewritten from scratch in Rust.**
Play on existing worlds and servers — online or offline.

[Repository](https://github.com/JADRT22/horizon-offline) · [Releases](https://github.com/JADRT22/horizon-offline/releases)

Languages: [English](README.md) · [Português](README.pt.md)

---

## What is this?

This is a fork of [Horizon](https://github.com/horizon-rust/horizon) with **offline (cracked) account support**.

The original Horizon launcher requires a Microsoft account that owns Minecraft: Java Edition to play. This fork adds the ability to play **offline** without owning the game, using offline (cracked) accounts.

### New features

- **Offline (cracked) accounts**: create, list, remove, and select offline accounts with a player name and skin model (classic or slim).
- **Offline play bypass**: when no Microsoft account that owns Minecraft is available, the launcher starts the game in offline mode instead of refusing to launch.
- **Glass UI**: a card in Settings to manage offline accounts directly from the launcher window.
- **CLI commands**: full command-line support for managing offline accounts (`offline-account add/list/remove/select`).
- **Developer offline mode**: the launcher's developer play path also works with offline accounts.

### How it works

1. Add an offline account via CLI or the Settings page:

   ```
   horizon-launcher offline-account add Steve --model classic
   ```

2. Select the account:

   ```
   horizon-launcher offline-account select Steve
   ```

3. Click **Play** in the launcher — the game starts offline as "Steve" without requiring a Microsoft account.

The offline account takes priority over Microsoft accounts and developer-offline mode when selected.

### Limitations

- **Download/preparation** of Minecraft still requires a Microsoft account that owns the game. Only **playing** works offline.
- **Custom skins** are not supported — only the classic and slim models.
- Offline accounts use a deterministic UUID derived from the player name.

### Want custom skins linked to your nickname?

This fork does not support that. Use **[Elyhorizon](https://github.com/kkerneldev/Elyhorizon)** instead: a fork of Horizon with free **[Ely.by](https://ely.by/)** accounts. You create a free account, pick a nickname and a skin, and the skin shows in game. Releases: https://github.com/kkerneldev/Elyhorizon/releases

### CLI reference

```
horizon-launcher offline-account list              # List all offline accounts
horizon-launcher offline-account add <name>        # Add an account (--model classic|slim)
horizon-launcher offline-account remove <name>     # Remove an account
horizon-launcher offline-account select <name>     # Select an account for play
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
