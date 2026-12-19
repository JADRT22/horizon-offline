//! Account and unsigned-developer policy for CLI Play.
use super::*;

/// [`client`], playing as `who` for this launch only (`play --account`).
pub fn client_as(tag: &str, who: Option<&str>) -> Result<Command, String> {
    if let Some(error) = game_architecture_launch_error(tag) {
        return Err(error);
    }
    play_step("reading the sign-in");
    let hint = |refused: String| format!("{refused} {}", crate::i18n::tr(SIGN_IN_HINT));
    // Developer builds keep their offline-only path (single player, no account features).
    let developer = crate::developer_offline::enabled(tag)
        && who.is_none()
        && crate::offline_accounts::OfflineAccounts::load().selected().is_none();
    let session = if developer {
        crate::developer_offline::require_capability(tag)?;
        None
    } else if who.is_none() {
        // Microsoft account that owns the game, when there is one; otherwise play offline
        // (no session file, the game uses its offline name) instead of refusing to start.
        match account::session_for_game(&game_home()) {
            Ok(session) => Some(session),
            Err(_) => None,
        }
    } else {
        Some(account::session_for_game_as(&game_home(), who.unwrap()).map_err(hint)?)
    };
    if let Err(e) = need_prepared(tag) {
        account::discard_unread_sessions();
        return Err(e);
    }
    play_step("checking the game's assets");
    complete_assets(tag);
    crate::browser::horizon::before_play(&game_home());
    let mut cmd = client_command(tag);
    if let Some(session) = session {
        if let Some(file) = session.file {
            cmd.arg("--session-file").arg(file);
        }
        cmd.envs(session.env);
        if let Some(e) = session.offline {
            eprintln!("Playing offline: {e}");
        }
        if let Some(e) = account::take_unsaved() {
            eprintln!("{e}");
        }
    } else if developer {
        crate::developer_offline::mark(&mut cmd);
        eprintln!("{}", crate::i18n::tr(crate::developer_offline::NOTICE));
    } else {
        let offline_account = crate::offline_accounts::OfflineAccounts::load().selected().cloned();
        if let Some(acc) = &offline_account {
            cmd.arg("--username").arg(&acc.name);
            cmd.arg("--uuid")
                .arg(crate::offline_accounts::OfflineAccounts::offline_uuid(&acc.name));
            eprintln!("Playing offline as {}.", acc.name);
        } else {
            eprintln!("Playing offline (no Microsoft account that owns Minecraft: Java Edition).");
        }
    }
    append_game_args(&mut cmd);
    Ok(cmd)
}
