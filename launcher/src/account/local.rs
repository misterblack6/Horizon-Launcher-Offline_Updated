//! A local name identifies a player in Horizon. No authentication data belongs to this mode.
use std::process::Command;

pub fn valid_offline_name(name: &str) -> bool {
    (3..=16).contains(&name.len()) && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

#[derive(Debug, PartialEq, Eq)]
pub struct LocalPlayer<T>(Option<T>);

impl<'a> LocalPlayer<&'a str> {
    /// A fresh launcher uses the game's own saved/generated name until one is chosen.
    /// Existing Microsoft accounts stay online unless a local name was explicitly selected.
    pub(super) fn resolve(
        has_accounts: bool,
        selected: bool,
        name: Option<&'a str>,
    ) -> Option<Self> {
        let name = name.filter(|n| valid_offline_name(n));
        (!has_accounts || (!selected && name.is_some())).then_some(Self(name))
    }

    pub(super) fn name(&self) -> Option<&'a str> {
        self.0
    }

    pub(super) fn owned(self) -> LocalPlayer<String> {
        LocalPlayer(self.0.map(str::to_owned))
    }
}

impl LocalPlayer<String> {
    pub(super) fn apply(&self, cmd: &mut Command) {
        cmd.env_remove("HORIZON_SESSION_FILE")
            .env_remove("HORIZON_ACCOUNT_SESSIONS")
            .env_remove("HORIZON_LAUNCHER_EXE");
        if let Some(name) = &self.0 {
            cmd.arg("--name").arg(name);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fresh_install_uses_the_games_name() {
        let mut cmd = Command::new("client");
        let player = LocalPlayer::resolve(false, false, None).unwrap();
        assert_eq!(player.name(), None);
        player.owned().apply(&mut cmd);
        assert_eq!(cmd.get_args().count(), 0);
    }

    #[test]
    fn microsoft_selection_and_fallback_stay_online() {
        assert!(LocalPlayer::resolve(true, true, Some("Builder_1")).is_none());
        assert!(LocalPlayer::resolve(true, false, None).is_none());
        assert!(LocalPlayer::resolve(true, false, Some("../bad")).is_none());
    }

    #[test]
    fn local_launch_retains_world_and_drops_inherited_credentials() {
        let mut cmd = Command::new("client");
        let keys = [
            "HORIZON_SESSION_FILE",
            "HORIZON_ACCOUNT_SESSIONS",
            "HORIZON_LAUNCHER_EXE",
        ];
        cmd.arg("--world").arg("My World");
        for key in keys {
            cmd.env(key, "inherited");
        }
        LocalPlayer::resolve(true, false, Some("Builder_1"))
            .unwrap()
            .owned()
            .apply(&mut cmd);
        assert!(cmd
            .get_args()
            .eq(["--world", "My World", "--name", "Builder_1"]));
        for key in keys {
            assert!(cmd.get_envs().any(|(k, v)| k == key && v.is_none()));
        }
    }

    #[test]
    fn local_names_are_safe_for_the_client() {
        for bad in [
            "",
            "ab",
            "abcdefghijklmnopq",
            "a b",
            "foo/bar",
            "--name",
            "Año",
        ] {
            assert!(!valid_offline_name(bad), "{bad}");
        }
        for good in ["a_1", "Player0123456789"] {
            assert!(valid_offline_name(good), "{good}");
        }
    }
}
