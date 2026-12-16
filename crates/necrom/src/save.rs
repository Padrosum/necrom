//! Elmas, zar puanı ve zar tasarımları inişler arası kalır: küçük bir JSON,
//! kullanıcının veri dizininde. Bozuk ya da eksik kayıt sessizce baştan başlar;
//! oyun asla kayıt yüzünden açılmaz.
//!
//! Android'de kayıt uygulamanın iç veri dizinindedir (`files/kayit.json`);
//! yol GameActivity'nin `AndroidApp` tanıtıcısından gelir, JNI gerekmez.

use std::path::PathBuf;

use bevy::prelude::{Resource, Res, ResMut};
use serde::{Deserialize, Serialize};

use necrom_rules::{Meta, SKINS};

/// Kayıt izleyici: meta_revision değişince diske yazar.
#[derive(Resource, Default)]
pub struct Saver {
    last: Option<u64>,
    /// Ekran görüntüsü kipinde otopilot elması şişirir; gerçek kayda yazılmaz.
    disabled: bool,
}

impl Saver {
    pub fn new(disabled: bool) -> Self {
        Self { last: None, disabled }
    }
}

pub fn persist(run: &necrom_rules::Run, saver: &mut Saver) {
    if saver.disabled || saver.last == Some(run.meta_revision) {
        return;
    }
    store(&Kayit::of(&run.meta));
    saver.last = Some(run.meta_revision);
}

/// Sahiplik SKINS bit maskesinden anahtar listesine çevrilir; şema ileride
/// değişirse eski kayıt anahtar bilinmeyenlerine sadakatle yoksayar.
#[derive(Clone, Serialize, Deserialize, Default)]
pub struct Kayit {
    pub elmas: i32,
    pub puan: u8,
    #[serde(default)]
    pub kese: u8,
    pub sahip: Vec<String>,
    pub etkin: String,
}

impl Kayit {
    pub fn of(meta: &Meta) -> Self {
        Self {
            elmas: meta.gems,
            puan: meta.points,
            kese: meta.greed,
            sahip: SKINS
                .iter()
                .enumerate()
                .filter(|(i, _)| meta.owned & (1u32 << i) != 0)
                .map(|(_, s)| s.key.to_string())
                .collect(),
            etkin: meta.active_skin().to_string(),
        }
    }

    pub fn into_meta(self) -> Meta {
        let mut meta = Meta::starter();
        meta.gems = self.elmas.max(0);
        meta.points = self.puan.min(necrom_rules::POINTS_MAX);
        meta.greed = self.kese.min(necrom_rules::GREED_MAX);
        for key in &self.sahip {
            if let Some(index) = SKINS.iter().position(|s| s.key == key) {
                meta.owned |= 1u32 << index;
            }
        }
        if let Some(index) = SKINS.iter().position(|s| s.key == self.etkin)
            && meta.owned & (1u32 << index) != 0
        {
            meta.active = index as u8;
        }
        meta
    }
}

/// Bevy sistemi: meta_revision değişince kaydı yazar.
pub fn persist_system(run: Res<crate::RunState>, mut saver: ResMut<Saver>) {
    persist(&run, &mut saver);
}

pub fn load() -> Option<Kayit> {
    let new = path()?;
    #[cfg(not(target_os = "android"))]
    migrate_legacy(&new);
    let text = std::fs::read_to_string(new).ok()?;
    serde_json::from_str(&text).ok()
}

/// Eski ad (pddl) altındaki kayıt varsa bir kez yeni konuma taşınır.
#[cfg(not(target_os = "android"))]
fn migrate_legacy(new: &std::path::Path) {
    if new.exists() || std::env::var("NECROM_SAVE").is_ok() {
        return;
    }
    let old = new.to_string_lossy().replace("/necrom/", "/pddl/");
    if old != new.to_string_lossy() && std::path::Path::new(&old).exists() {
        if let Some(dir) = new.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let _ = std::fs::copy(&old, new);
    }
}

/// Önce geçici dosyaya yazar, sonra adını değiştirir: telefonda süreç yazma
/// ortasında öldürülse bile eski kayıt bozulmadan kalır.
pub fn store(kayit: &Kayit) {
    let Some(file) = path() else {
        return;
    };
    let Some(dir) = file.parent() else {
        return;
    };
    if std::fs::create_dir_all(dir).is_err() {
        return;
    }
    let Ok(text) = serde_json::to_string_pretty(kayit) else {
        return;
    };
    let tmp = file.with_extension("json.tmp");
    if std::fs::write(&tmp, text).is_ok() {
        let _ = std::fs::rename(&tmp, &file);
    }
}

#[cfg(target_os = "android")]
fn path() -> Option<PathBuf> {
    let app = bevy::android::ANDROID_APP.get()?;
    Some(app.internal_data_path()?.join("kayit.json"))
}

#[cfg(not(target_os = "android"))]
fn path() -> Option<PathBuf> {
    if let Ok(path) = std::env::var("NECROM_SAVE")
        && !path.is_empty()
    {
        return Some(PathBuf::from(path));
    }
    if let Ok(dir) = std::env::var("XDG_DATA_HOME")
        && !dir.is_empty()
    {
        return Some(PathBuf::from(dir).join("necrom").join("kayit.json"));
    }
    let home = std::env::var("HOME").ok()?;
    Some(PathBuf::from(home).join(".local/share/necrom/kayit.json"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn meta_round_trips_through_the_record() {
        let mut meta = Meta::starter();
        meta.gems = 317;
        meta.points = 2;
        meta.greed = 2;
        meta.owned |= 1u32 << 1 | 1u32 << 3;
        meta.active = 3;
        let round = Kayit::of(&meta).into_meta();
        assert_eq!(round, meta);
    }

    #[test]
    fn legacy_save_without_kese_deserializes_cleanly() {
        let legacy = r#"{"elmas":55,"puan":1,"sahip":["d6","d6-kan"],"etkin":"d6-kan"}"#;
        let kayit: Kayit = serde_json::from_str(legacy).expect("eski kayıt okunmalı");
        let meta = kayit.into_meta();
        assert_eq!(meta.gems, 55);
        assert_eq!(meta.points, 1);
        assert_eq!(meta.greed, 0);
        assert_eq!(meta.active_skin(), "d6-kan");
    }

    #[test]
    fn broken_records_do_not_trust_themselves() {
        let mut meta = Meta::starter();
        meta.owned |= 1u32 << 2;
        meta.active = 2;
        let mut kayit = Kayit::of(&meta);
        // Sahip olunmayan tasarım ele alınamaz.
        kayit.etkin = "d6-kral".into();
        assert_eq!(kayit.clone().into_meta().active_skin(), "d6");
        // Bilinmeyen anahtarlar sessizce düşer.
        kayit.sahip.push("d6-hayalet".into());
        assert_eq!(kayit.clone().into_meta().owned, Meta::starter().owned | 4);
        // Negatif elmas kaydı sıfıra oturur.
        kayit.elmas = -5;
        assert_eq!(kayit.into_meta().gems, 0);
    }
}
