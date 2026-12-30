use serde::{Deserialize, Serialize};

// Only local display and interaction choices belong here. Use an allowlist so
// invalid input cannot change transfer safety policies or inject arbitrary CSS.
#[derive(Serialize, Deserialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
pub struct Behavior {
    open_files: bool,
    default_auth: String,
    connect_timeout: u8,
    keep_alive: u8,
    monitor_interval: u8,
    font: String,
    line_height: u8,
    cursor: String,
    blink: bool,
    scrollback: u32,
    scroll_on_input: bool,
    right_paste: bool,
    copy_selection: bool,
    touch_keys: String,
    show_hidden: bool,
    folders_first: bool,
    sort_by: String,
    exact_size: bool,
    utc: bool,
    recent_dirs: bool,
    confirm_uploads: bool,
    skip_existing: bool,
    notifications: bool,
    editor_size: u8,
    wrap: bool,
    tab_width: u8,
    match_case: bool,
}

impl Default for Behavior {
    fn default() -> Self {
        Self {
            open_files: false,
            default_auth: "password".into(),
            connect_timeout: 15,
            keep_alive: 15,
            monitor_interval: 5,
            font: "auto".into(),
            line_height: 114,
            cursor: "block".into(),
            blink: true,
            scrollback: 10000,
            scroll_on_input: true,
            right_paste: false,
            copy_selection: false,
            touch_keys: "full".into(),
            show_hidden: false,
            folders_first: true,
            sort_by: "name".into(),
            exact_size: false,
            utc: false,
            recent_dirs: true,
            confirm_uploads: false,
            skip_existing: false,
            notifications: false,
            editor_size: 0,
            wrap: false,
            tab_width: 4,
            match_case: true,
        }
    }
}

impl Behavior {
    pub(super) fn connection_options(&self) -> ease_core::ConnectionOptions {
        use std::time::Duration;
        ease_core::ConnectionOptions {
            timeout: Duration::from_secs(self.connect_timeout.into()),
            keepalive: (self.keep_alive > 0).then(|| Duration::from_secs(self.keep_alive.into())),
        }
    }
    fn valid(&self) -> bool {
        matches!(self.default_auth.as_str(), "password" | "key" | "agent")
            && matches!(self.connect_timeout, 5 | 10 | 15 | 30 | 60)
            && matches!(self.keep_alive, 0 | 15 | 30 | 60 | 120)
            && matches!(self.monitor_interval, 5 | 10 | 30)
            && matches!(
                self.font.as_str(),
                "auto"
                    | "mono"
                    | "cascadia"
                    | "consolas"
                    | "menlo"
                    | "jetbrains"
                    | "fira"
                    | "dejavu"
                    | "sf"
                    | "ubuntu"
                    | "courier"
            )
            && matches!(self.line_height, 100 | 114 | 125 | 140 | 160)
            && matches!(self.cursor.as_str(), "block" | "bar" | "underline")
            && matches!(self.scrollback, 1000 | 5000 | 10000 | 25000 | 50000)
            && matches!(
                self.touch_keys.as_str(),
                "full" | "basic" | "symbols" | "off"
            )
            && matches!(self.sort_by.as_str(), "name" | "modified" | "size")
            && matches!(self.editor_size, 0 | 12..=28)
            && matches!(self.tab_width, 2 | 4 | 8)
    }
    pub(super) fn decode(raw: &str) -> Self {
        serde_json::from_str::<Self>(raw)
            .ok()
            .filter(Self::valid)
            .unwrap_or_default()
    }
    pub(super) fn encode(&self) -> Result<String, String> {
        if !self.valid() {
            return Err("无效的显示设置".into());
        }
        serde_json::to_string(self).map_err(super::err)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn connection_options_apply_to_the_next_handshake() {
        use std::time::Duration;
        let s = Behavior::decode(r#"{"connectTimeout":30,"keepAlive":0,"defaultAuth":"key"}"#);
        assert_eq!(s.connection_options().timeout, Duration::from_secs(30));
        assert_eq!(s.connection_options().keepalive, None);
        let bad = Behavior::decode(r#"{"connectTimeout":0,"keepAlive":1}"#);
        assert_eq!(bad, Behavior::default());
        assert_eq!(
            bad.connection_options().keepalive,
            Some(Duration::from_secs(15))
        );
    }
    #[test]
    fn defaults_and_boundaries() {
        let default = Behavior::default();
        assert_eq!(Behavior::decode("{}"), default);
        assert_eq!(Behavior::decode("invalid"), default);
        let partial = Behavior::decode(r#"{"cursor":"bar","confirmUploads":true}"#);
        assert!(partial.confirm_uploads && partial.blink && partial.cursor == "bar");
        assert_eq!(Behavior::decode(&partial.encode().unwrap()), partial);
        assert!(serde_json::from_str::<Behavior>(r#"{"password":"unexpected"}"#).is_err());
        for raw in [
            r#"{"font":"invalid"}"#,
            r#"{"monitorInterval":1}"#,
            r#"{"editorSize":31}"#,
            r#"{"scrollback":50001}"#,
            r#"{"lineHeight":0}"#,
            r#"{"cursor":"hidden"}"#,
            r#"{"tabWidth":9}"#,
        ] {
            assert!(serde_json::from_str::<Behavior>(raw)
                .unwrap()
                .encode()
                .is_err());
            assert_eq!(Behavior::decode(raw), default);
        }
    }
}
