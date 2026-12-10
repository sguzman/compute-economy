//! Small versioned local preference file, independent of company saves.
use compute_economy::presentation::{Density, Preferences, Theme};
use std::{fs, io::{self, Read, Write}, path::{Path, PathBuf}};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Settings {
    pub prefs: Preferences,
    pub effects: bool,
    pub effects_volume: u8,
    pub music_volume: u8,
}
impl Default for Settings {
    fn default() -> Self { Self { prefs: Preferences::default(), effects: false, effects_volume: 100, music_volume: 0 } }
}
impl Settings {
    pub fn encode(self) -> String {
        format!("CE_SETTINGS_2\ntheme={:?}\ndensity={:?}\neffects={}\neffects_volume={}\nmusic_volume={}\n", self.prefs.theme, self.prefs.density, self.effects, self.effects_volume, self.music_volume)
    }
    pub fn decode(text: &str) -> Option<Self> {
        let mut lines = text.lines();
        let version = match lines.next()? { "CE_SETTINGS_1" => 1, "CE_SETTINGS_2" => 2, _ => return None };
        let theme = match lines.next()? { "theme=Dark" => Theme::Dark, "theme=Light" => Theme::Light, _ => return None };
        let density = match lines.next()? { "density=Compact" => Density::Compact, "density=Standard" => Density::Standard, "density=Comfortable" => Density::Comfortable, _ => return None };
        let effects = match lines.next()? { "effects=true" => true, "effects=false" => false, _ => return None };
        let (effects_volume, music_volume) = if version == 1 { (100, 0) } else {
            let effects: u8 = lines.next()?.strip_prefix("effects_volume=")?.parse().ok()?;
            let music: u8 = lines.next()?.strip_prefix("music_volume=")?.parse().ok()?;
            if effects > 100 || music > 100 { return None; }
            (effects, music)
        };
        if lines.next().is_some() { return None; }
        Some(Self { prefs: Preferences { theme, density }, effects, effects_volume, music_volume })
    }
    pub fn read(path: &Path) -> io::Result<Self> {
        let mut text = String::new();
        match fs::File::open(path) {
            Ok(file) => { file.take(4097).read_to_string(&mut text)?; }
            Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(err) => return Err(err),
        }
        if text.len() > 4096 { return Err(io::Error::new(io::ErrorKind::InvalidData, "settings too large")); }
        Self::decode(&text).ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "invalid or unsupported settings"))
    }
    pub fn write(self, path: &Path) -> io::Result<()> {
        if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) { fs::create_dir_all(parent)?; }
        let nonce = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_err(io::Error::other)?.as_nanos();
        let temporary = path.with_extension(format!("{}.{}.tmp", std::process::id(), nonce));
        let mut file = fs::OpenOptions::new().write(true).create_new(true).open(&temporary)?;
        let result = (|| {
            file.write_all(self.encode().as_bytes())?;
            file.sync_all()?;
            drop(file);
            fs::rename(&temporary, path)
        })();
        if result.is_err() { let _ = fs::remove_file(&temporary); }
        result
    }
}
pub fn path() -> PathBuf {
    if let Some(path) = std::env::var_os("COMPUTE_ECONOMY_SETTINGS") { return path.into(); }
    let root = std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|p| PathBuf::from(p).join(".config")))
        .unwrap_or_else(|| PathBuf::from("."));
    root.join("compute-economy").join("settings.ce")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn roundtrip_all_preferences_and_reject_invalid() {
        for theme in [Theme::Dark, Theme::Light] {
            for density in [Density::Compact, Density::Standard, Density::Comfortable] {
                for effects in [false, true] {
                    let s = Settings { prefs: Preferences { theme, density }, effects, effects_volume: 65, music_volume: 28 };
                    assert_eq!(Settings::decode(&s.encode()), Some(s));
                }
            }
        }
        assert!(Settings::decode("CE_SETTINGS_99\n").is_none());
        assert_eq!(Settings::decode("CE_SETTINGS_1\ntheme=Dark\ndensity=Standard\neffects=false\n"), Some(Settings::default()));
        assert!(Settings::decode("CE_SETTINGS_2\ntheme=Dark\ndensity=Standard\neffects=false\neffects_volume=101\nmusic_volume=0\n").is_none());
        assert!(Settings::decode("CE_SETTINGS_1\ntheme=Blue\ndensity=Standard\neffects=false\n").is_none());
        assert!(Settings::decode("CE_SETTINGS_1\ntheme=Dark\ndensity=Standard\neffects=false\nextra").is_none());
    }
    #[test]
    fn atomic_file_roundtrip_and_replace() {
        let nonce = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let root = std::env::temp_dir().join(format!("ce-settings-{}-{nonce}", std::process::id()));
        let path = root.join("settings.ce");
        assert_eq!(Settings::read(&path).unwrap(), Settings::default());
        let s = Settings { prefs: Preferences { theme: Theme::Light, density: Density::Comfortable }, effects: true, effects_volume: 80, music_volume: 30 };
        s.write(&path).unwrap();
        assert_eq!(Settings::read(&path).unwrap(), s);
        Settings::default().write(&path).unwrap();
        assert_eq!(Settings::read(&path).unwrap(), Settings::default());
        fs::write(&path, "broken").unwrap();
        assert!(Settings::read(&path).is_err());
        fs::remove_dir_all(root).unwrap();
    }
}
