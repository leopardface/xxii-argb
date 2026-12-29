use serde_json::Value;

#[derive(Debug, PartialEq)]
pub struct TraySettings {
    pub minimize: bool,
    pub close: bool,
}

impl TraySettings {
    pub fn read(settings: &Value, available: bool) -> Self {
        // Before this release, every saved project contained minTray=false by default.
        // Only apply the old flag once the new pair of choices has been saved.
        let migrated = settings["closeTray"].is_boolean();
        Self {
            minimize: available && (!migrated || settings["minTray"] != false),
            close: available && settings["closeTray"] != false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn upgrade_defaults_and_preference_changes() {
        for prefs in [Value::Null, json!({"minTray":false}), json!({"minTray":true})] {
            let s = TraySettings::read(&prefs, true);
            assert!(s.minimize && s.close);
        }
        for minimize in [false, true] {
            for close in [false, true] {
                let prefs = json!({"minTray":minimize, "closeTray":close});
                assert_eq!(TraySettings::read(&prefs, true), TraySettings {minimize, close});
                let s = TraySettings::read(&prefs, false);
                assert!(!s.minimize && !s.close);
            }
        }
    }
}
