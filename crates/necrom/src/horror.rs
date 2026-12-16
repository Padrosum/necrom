//! Korku: iblisin başı seğirir, çenesi takırdar; gerilimde masaya sokulur;
//! yenilgi ve ölümde ışıklar zifiri söner, kısa bir nefeslik sessizliğin
//! ardından iblis doğrudan kameranın yüzüne fırlar, altından soğuk-kanlı ışık
//! patlar ve CRT yırtılır. Sakin mod tüm flaş, sarsıntı ve ani sıçramaları kapatır.
//!
//! Adrian Padros, Ablası için canını bile verir.

use bevy::audio::{AudioPlayer, PlaybackSettings, Volume};
use bevy::prelude::*;
use necrom_rules::{AfterRoll, Outcome, Phase};

use crate::ps2::Ps2Fx;
use crate::sound::AudioBook;
use crate::view::{Brazier, Demon, MainCamera, ScareLight};
use crate::RunState;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ScareKind {
    #[default]
    None,
    /// Tek raunt kaybı: ani yarım sıçrama ve metalik stinger.
    RoundJolt,
    /// Düello yenilgisi: karartma + yüz-yüze atılış + çığlık.
    Defeat,
    /// Ölüm: uzun karartma + tam kadraj kâbus atılışı + kükreme.
    Death,
}

/// Basit, tohumlu rastgele: korku zamanlaması oyun kurallarının zarını etkilemesin.
#[derive(Resource)]
pub struct Dread {
    rng: u64,
    /// Etkin korku şiddeti (0..1)
    pub scare: f32,
    kind: ScareKind,
    elapsed: f32,
    duration: f32,
    anticipation: f32,
    impact_played: bool,
    pact_boost: f32,
    /// Ekran görüntüsü için sabitlenmiş tepe korku modu (`NECROM_SHOT_SCENE=scare`).
    frozen_shot: bool,
    scare_rev: u64,
    /// İblis düelloyu kaybetti: geri sıçrar, kolları savrulur.
    recoil: f32,
    recoil_rev: u64,
    /// İblisin gerilimde masaya sokulma miktarı (metre).
    pub creep: f32,
    /// Aktif iblisin ölçülmüş kafa yüksekliği (metre); atılışı merceğe hizalar.
    head_y: f32,
    next_twitch: f32,
    twitch: f32,
    twitch_rot: Quat,
    next_whisper: f32,
    next_knock: f32,
    heart: Option<Entity>,
}

impl Default for Dread {
    fn default() -> Self {
        Self {
            rng: 0x9E37_79B9_7F4A_7C15,
            scare: 0.0,
            kind: ScareKind::None,
            elapsed: 0.0,
            duration: 0.0,
            anticipation: 0.0,
            impact_played: false,
            pact_boost: 1.0,
            frozen_shot: false,
            scare_rev: 0,
            recoil: 0.0,
            recoil_rev: 0,
            creep: 0.0,
            head_y: 1.55,
            next_twitch: 2.0,
            twitch: 0.0,
            twitch_rot: Quat::IDENTITY,
            next_whisper: 22.0,
            next_knock: 34.0,
            heart: None,
        }
    }
}

impl Dread {
    fn rand(&mut self) -> f32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 7;
        self.rng ^= self.rng << 17;
        (self.rng >> 40) as f32 / (1u64 << 24) as f32
    }

    fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.rand()
    }

    pub fn head_height(&self) -> f32 {
        self.head_y
    }

    pub fn is_death_scare(&self) -> bool {
        self.kind == ScareKind::Death
    }

    /// Karartma bekleme anı mı? (atılıştan hemen önceki zifiri boşluk)
    pub fn in_blackout(&self) -> bool {
        matches!(self.kind, ScareKind::Defeat | ScareKind::Death) && self.elapsed < self.anticipation
    }

    /// İblisin kamera yüzüne atılış oranı (0..1).
    pub fn lunge(&self) -> f32 {
        if self.frozen_shot {
            return 0.96;
        }
        if self.in_blackout() {
            return 0.0;
        }
        match self.kind {
            ScareKind::None => 0.0,
            ScareKind::RoundJolt => self.scare * 0.42,
            ScareKind::Defeat => (self.scare * 1.15).min(1.0),
            ScareKind::Death => (self.scare * 1.25).min(1.0),
        }
    }

    /// Tepe korku anında HUD'u gizlemek için eşik.
    pub fn hide_hud(&self) -> bool {
        if self.frozen_shot {
            return true;
        }
        matches!(self.kind, ScareKind::Defeat | ScareKind::Death) && (self.in_blackout() || self.scare > 0.34)
    }

    /// Ekran görüntüsü testi için jumpscare'in tam tepe karesini sabitler.
    pub fn force_scare_frame(&mut self) {
        self.kind = ScareKind::Death;
        self.elapsed = 0.24;
        self.anticipation = 0.17;
        self.duration = 2.6;
        self.scare = 0.94;
        self.impact_played = true;
        self.pact_boost = 1.2;
        self.frozen_shot = true;
    }

    fn start(&mut self, kind: ScareKind, pact: bool) {
        self.kind = kind;
        self.elapsed = 0.0;
        self.impact_played = false;
        self.pact_boost = if pact { 1.22 } else { 1.0 };
        match kind {
            ScareKind::None => {
                self.anticipation = 0.0;
                self.duration = 0.0;
                self.scare = 0.0;
            }
            ScareKind::RoundJolt => {
                self.anticipation = 0.0;
                self.duration = 0.46;
                self.scare = 0.72;
            }
            ScareKind::Defeat => {
                self.anticipation = 0.13;
                self.duration = 1.55;
                self.scare = 0.0;
            }
            ScareKind::Death => {
                self.anticipation = 0.17;
                self.duration = 2.65;
                self.scare = 0.0;
            }
        }
    }
}

/// glTF'teki iblis düğümleri; dinlenme dönüşü ve ölçeği saklanır.
#[derive(Clone, Copy, PartialEq)]
enum Part {
    Head,
    Jaw,
    /// kol, işaret: -1 sol, +1 sağ
    Arm(f32),
    Body,
}

#[derive(Component)]
pub struct Joint {
    part: Part,
    rest: Quat,
    scale: Vec3,
}

/// Sakin mod: kamera sarsıntısı, nefes salınımı, ani baş seğirmesi, negatif flaş
/// ve mum sönmeleri kapanır. Menüden R ile ya da `NECROM_CALM=1` ile açılır.
#[derive(Resource)]
pub struct Comfort {
    pub calm: bool,
}

impl Default for Comfort {
    fn default() -> Self {
        Self { calm: std::env::var("NECROM_CALM").is_ok_and(|v| v == "1") }
    }
}

/// Kameranın kıpırtısız konumu.
#[derive(Component)]
pub struct CamRest(pub Transform);

pub struct HorrorPlugin;

impl Plugin for HorrorPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Dread>().init_resource::<Comfort>().add_systems(
            Update,
            (
                find_joints,
                measure_head,
                trigger_scare,
                animate_joints,
                candles,
                breathe,
                ambience,
            )
                .chain(),
        );
    }
}

fn find_joints(mut commands: Commands, named: Query<(Entity, &Name, &Transform), Without<Joint>>) {
    for (entity, name, t) in &named {
        let part = match name.as_str() {
            "Head" => Part::Head,
            "Jaw" => Part::Jaw,
            "ArmL" => Part::Arm(-1.0),
            "ArmR" => Part::Arm(1.0),
            "Body" => Part::Body,
            _ => continue,
        };
        commands.entity(entity).insert(Joint { part, rest: t.rotation, scale: t.scale });
    }
}

/// Aktif iblisin kafa yüksekliğini sakin anlarda ölçer ki her iblis tam lens hizasına atılsın.
fn measure_head(
    mut dread: ResMut<Dread>,
    demons: Query<&GlobalTransform, With<Demon>>,
    heads: Query<(&Joint, &GlobalTransform)>,
) {
    if dread.scare > 0.05 || dread.in_blackout() {
        return;
    }
    let Some(demon_tf) = demons.iter().next() else {
        return;
    };
    let demon_y = demon_tf.translation().y;
    for (joint, head_tf) in &heads {
        if joint.part == Part::Head {
            let h = (head_tf.translation().y - demon_y).clamp(0.75, 2.35);
            dread.head_y = h;
            break;
        }
    }
}

fn trigger_scare(
    mut commands: Commands,
    run: Res<RunState>,
    book: Res<AudioBook>,
    comfort: Res<Comfort>,
    mut dread: ResMut<Dread>,
    time: Res<Time>,
) {
    let dt = time.delta_secs();

    // Gerilimde iblisin yavaşça masaya sokulması
    let target_creep = if !run.in_descent() {
        0.0
    } else {
        let mut c = 0.0;
        if run.combat.enemy_rounds >= 1 {
            c += 0.24;
        }
        if run.health <= 1 {
            c += 0.18;
        }
        if run.combat.blood_pact {
            c += 0.16;
        }
        c
    };
    dread.creep += (target_creep - dread.creep) * (1.0 - (-dt * 2.5).exp());

    if dread.frozen_shot {
        return;
    }

    // Yeni tetikleyiciler (revizyon başına bir kez)
    if dread.scare_rev != run.revision {
        if run.phase == Phase::Dead {
            dread.scare_rev = run.revision;
            dread.start(ScareKind::Death, run.combat.blood_pact);
            if !comfort.calm
                && let Some(intake) = book.intake()
            {
                commands.spawn((AudioPlayer::new(intake), PlaybackSettings::DESPAWN.with_volume(Volume::Linear(0.85))));
            }
        } else if run.phase == Phase::Landed && run.after_roll == AfterRoll::Defeat {
            dread.scare_rev = run.revision;
            dread.start(ScareKind::Defeat, run.combat.blood_pact);
            if !comfort.calm
                && let Some(intake) = book.intake()
            {
                commands.spawn((AudioPlayer::new(intake), PlaybackSettings::DESPAWN.with_volume(Volume::Linear(0.8))));
            }
        } else if run.phase == Phase::Landed
            && run.after_roll == AfterRoll::NextRound
            && run.combat.outcome == Some(Outcome::Enemy)
        {
            dread.scare_rev = run.revision;
            dread.start(ScareKind::RoundJolt, run.combat.blood_pact);
            if let Some(stinger) = book.stinger() {
                let vol = if comfort.calm { 0.45 } else { 0.82 };
                commands.spawn((AudioPlayer::new(stinger), PlaybackSettings::DESPAWN.with_volume(Volume::Linear(vol))));
            }
            dread.impact_played = true;
        }
    }

    // Zaman akışı: karartma -> patlama -> geri çekiliş
    if dread.kind != ScareKind::None {
        dread.elapsed += dt;
        let ant = if comfort.calm { 0.0 } else { dread.anticipation };
        if dread.elapsed >= ant && !dread.impact_played {
            dread.impact_played = true;
            let vol = if comfort.calm { 0.5 } else { 0.98 };
            let clip = match dread.kind {
                ScareKind::Death => book.death_scare().or_else(|| book.scare()),
                ScareKind::Defeat => book.scare(),
                ScareKind::RoundJolt => book.stinger(),
                ScareKind::None => None,
            };
            if let Some(src) = clip {
                commands.spawn((AudioPlayer::new(src), PlaybackSettings::DESPAWN.with_volume(Volume::Linear(vol))));
            }
        }

        if dread.elapsed < ant {
            dread.scare = 0.0;
        } else {
            let after = dread.elapsed - ant;
            let body_dur = (dread.duration - ant).max(0.1);
            let p = (after / body_dur).clamp(0.0, 1.0);
            // İlk 0.08 sn'de bıçak gibi 1'e vurur, biraz tutar, sonra sönerek çekilir
            let attack = (after / 0.06).clamp(0.0, 1.0);
            let hold_decay = match dread.kind {
                ScareKind::Death => {
                    if p < 0.28 {
                        1.0
                    } else {
                        (1.0 - (p - 0.28) / 0.72).powf(1.35)
                    }
                }
                ScareKind::Defeat => {
                    if p < 0.22 {
                        1.0
                    } else {
                        (1.0 - (p - 0.22) / 0.78).powf(1.5)
                    }
                }
                ScareKind::RoundJolt => (1.0 - p).powf(1.6) * 0.78,
                ScareKind::None => 0.0,
            };
            dread.scare = (attack * hold_decay).clamp(0.0, 1.0);
            if p >= 1.0 {
                dread.kind = ScareKind::None;
                dread.scare = 0.0;
            }
        }
    }

    // İblis yenildiğinde geri savrulur
    let beaten = run.phase == Phase::Landed && run.after_roll == AfterRoll::Victory;
    if beaten && dread.recoil_rev != run.revision {
        dread.recoil_rev = run.revision;
        dread.recoil = 1.0;
    }
    dread.recoil = (dread.recoil - dt * 0.75).max(0.0);
}

fn animate_joints(
    time: Res<Time>,
    run: Res<RunState>,
    comfort: Res<Comfort>,
    mut dread: ResMut<Dread>,
    mut joints: Query<(&Joint, &mut Transform)>,
) {
    let t = time.elapsed_secs();
    let dt = time.delta_secs();
    let tense = run.in_descent() && (run.combat.enemy_rounds >= 1 || run.health <= 1 || run.combat.blood_pact);

    // Ani baş kırılması: gerilimde daha sık ve keskin
    dread.next_twitch -= dt * if tense { 1.8 } else { 1.0 };
    if dread.next_twitch <= 0.0 {
        let amp = if tense { 1.35 } else { 1.0 };
        let roll = dread.range(-0.52, 0.52) * amp;
        let yaw = dread.range(-0.4, 0.4) * amp;
        let pitch = dread.range(-0.18, 0.28) * amp;
        dread.twitch_rot = Quat::from_euler(EulerRot::YXZ, yaw, pitch, roll);
        dread.twitch = dread.range(0.18, 0.55);
        dread.next_twitch = dread.range(1.2, 4.2);
    }
    dread.twitch = (dread.twitch - dt).max(0.0);
    let snap = if dread.twitch > 0.0 && !comfort.calm { 1.0 } else { 0.0 };
    let scare = dread.scare;
    let lunge = dread.lunge();
    let recoil = dread.recoil;
    let waiting = run.phase == Phase::AwaitRoll;
    let rolling = run.phase == Phase::Rolling;

    for (joint, mut tr) in &mut joints {
        match joint.part {
            Part::Jaw => {
                // Boşta sinir bozucu takırtı; jumpscare'de çene sonuna kadar ayrılıp titrer
                let chatter = if waiting {
                    let freq = if tense { 31.0 } else { 23.0 };
                    let amp = if tense { 0.11 } else { 0.06 };
                    ((t * freq).sin() * 0.5 + 0.5) * amp
                } else if rolling {
                    ((t * 11.0).sin() * 0.5 + 0.5) * 0.24
                } else {
                    0.02
                };
                let scream_snap = if scare > 0.1 {
                    0.78 * scare + ((t * 47.0).sin() * 0.5 + 0.5) * 0.28 * scare
                } else {
                    0.0
                };
                let open = chatter + scream_snap + recoil * 0.35;
                tr.rotation = joint.rest * Quat::from_rotation_x(open);
            }
            Part::Head => {
                let sway = Quat::from_euler(
                    EulerRot::YXZ,
                    (t * 0.4).sin() * 0.12,
                    (t * 0.31).sin() * 0.05,
                    (t * 0.23).sin() * 0.08,
                );
                let twitch = Quat::IDENTITY.slerp(dread.twitch_rot, snap);
                let watch = Quat::from_rotation_x(if rolling { 0.22 } else { 0.0 });
                let broken_neck = if lunge > 0.1 && !comfort.calm {
                    let jitter_roll = (t * 53.0).sin() * 0.22 * lunge + 0.38 * lunge;
                    let jitter_yaw = (t * 37.0).cos() * 0.14 * lunge;
                    Quat::from_euler(EulerRot::YXZ, jitter_yaw, 0.22 * lunge, jitter_roll)
                } else {
                    Quat::from_euler(EulerRot::YXZ, 0.0, scare * 0.2, scare * 0.2)
                };
                let reel = Quat::from_euler(EulerRot::YXZ, (t * 17.0).sin() * recoil * 0.3, -recoil * 0.5, 0.0);
                let target = joint.rest * sway * twitch * watch * broken_neck * reel;
                let k = if snap > 0.0 || scare > 0.3 { 1.0 } else { 1.0 - (-dt * 6.0).exp() };
                tr.rotation = tr.rotation.slerp(target, k);
            }
            Part::Arm(side) => {
                let phase = side * 1.3;
                let idle = (t * 1.1 + phase).sin() * 0.07;
                let fidget = if rolling { (t * 14.0 + phase).sin() * 0.06 - 0.26 } else { 0.0 };
                // Jumpscare'de kollar ekranın iki yanından kameraya pençe gibi uzanır
                let grab = -lunge * 1.35 + (t * 39.0 + phase).sin() * 0.16 * lunge;
                let flail = -recoil * (1.1 + (t * 11.0 + phase).sin() * 0.35);
                let pitch = idle + fidget + grab + flail;
                let spread = side * ((t * 0.7 + phase).sin() * 0.04 + recoil * 0.4 + lunge * 0.38);
                let target = joint.rest * Quat::from_euler(EulerRot::XYZ, pitch, 0.0, spread);
                let k = if scare > 0.3 { 1.0 } else { 1.0 - (-dt * 8.0).exp() };
                tr.rotation = tr.rotation.slerp(target, k);
            }
            Part::Body => {
                let breath = (t * 1.6).sin() * 0.012 + if waiting { 0.0 } else { (t * 3.2).sin() * 0.006 };
                let y = 1.0 + breath + lunge * 0.11 - recoil * 0.05;
                let xz = 1.0 - breath * 0.4 + lunge * 0.07;
                tr.scale = joint.scale * Vec3::new(xz, y, xz);
            }
        }
    }
}

/// Mum titremesi, karartma, çene altı jumpscare flaşı ve PS2 son işlem kanalları.
fn candles(
    time: Res<Time>,
    run: Res<RunState>,
    comfort: Res<Comfort>,
    mut dread: ResMut<Dread>,
    mut lights: Query<(&Brazier, &mut PointLight), Without<ScareLight>>,
    mut scare_lights: Query<&mut PointLight, (With<ScareLight>, Without<Brazier>)>,
    mut fx: Query<&mut Ps2Fx>,
) {
    let t = time.elapsed_secs();
    let scare = dread.scare;
    let blackout = dread.in_blackout() && !comfort.calm;
    let boost = dread.pact_boost;
    let tense = run.in_descent() && (run.combat.enemy_rounds >= 1 || run.health <= 1 || run.combat.blood_pact);

    // Ara sıra bütün alevler bir an söner; gerilimde olasılık artar
    let gutter_chance = if tense { 0.009 } else { 0.004 };
    let gutter = if !comfort.calm && dread.range(0.0, 1.0) < gutter_chance { 0.22 } else { 1.0 };

    for (index, (brazier, mut light)) in lights.iter_mut().enumerate() {
        let i = index as f32;
        let wobble = (t * (7.1 + i * 1.3)).sin() * 0.09
            + (t * (13.7 + i * 2.1)).sin() * 0.06
            + (t * (2.3 + i * 0.4)).sin() * 0.05;
        let out = if blackout {
            0.01
        } else {
            1.0 - (scare * 1.8).min(1.0) * (0.96 - i * 0.04)
        };
        light.intensity = brazier.0 * (1.0 + wobble) * out * gutter;
    }

    // Jumpscare'de iblisin çenesinin altından patlayan strobo ışık
    for mut sl in &mut scare_lights {
        if comfort.calm || blackout || scare < 0.08 {
            sl.intensity = 0.0;
        } else {
            let strobe = if dread.frozen_shot {
                1.0
            } else {
                0.55 + 0.45 * (t * 58.0).sin().abs()
            };
            let cold_mix = if dread.frozen_shot {
                0.55
            } else if (t * 42.0).sin() > 0.55 {
                0.85
            } else {
                0.25
            };
            sl.color = Color::srgb(1.0, 0.22 + cold_mix * 0.65, 0.16 + cold_mix * 0.68);
            let peak = if dread.is_death_scare() { 420_000.0 } else { 300_000.0 };
            sl.intensity = peak * scare * strobe * boost;
        }
    }

    // PS2 son işlem parametreleri
    let after_ant = (dread.elapsed - dread.anticipation).max(0.0);
    let invert_pulse = if comfort.calm || blackout || dread.frozen_shot {
        0.0
    } else if matches!(dread.kind, ScareKind::Defeat | ScareKind::Death) && after_ant < 0.075 {
        0.82
    } else if dread.kind == ScareKind::Death && (0.31..0.37).contains(&after_ant) {
        0.72
    } else {
        0.0
    };

    for mut fx in &mut fx {
        if blackout {
            fx.dark = 0.04;
            fx.flash = 0.0;
            fx.grain = 0.18;
            fx.glitch = 0.25;
            fx.chroma = 0.0;
            fx.invert = 0.0;
            fx.tunnel = 0.95;
        } else if comfort.calm {
            fx.dark = 1.0 - scare * 0.22;
            fx.flash = (scare * 1.1).min(1.0) * 0.5;
            fx.grain = 0.05 + scare * 0.06;
            fx.glitch = 0.0;
            fx.chroma = 0.0;
            fx.invert = 0.0;
            fx.tunnel = scare * 0.35;
        } else {
            let base_tunnel = if run.combat.blood_pact { 0.22 } else { 0.0 };
            fx.dark = 1.0 - scare * 0.08;
            fx.flash = (scare * 1.05 * boost).min(1.0) * 0.48;
            fx.grain = 0.05 + scare * 0.16;
            fx.glitch = (scare * 0.95 * boost).min(1.0) * 0.68;
            fx.chroma = (scare * 1.0 * boost).min(1.0) * 0.78;
            fx.invert = invert_pulse;
            fx.tunnel = (base_tunnel + scare * 0.65).clamp(0.0, 0.85);
        }
    }
}

/// Kamera nefes alır; jumpscare'de şiddetle sarsılır, yana kırılır ve geri teper.
fn breathe(
    time: Res<Time>,
    dread: Res<Dread>,
    comfort: Res<Comfort>,
    mut cams: Query<(&CamRest, &mut Transform), With<MainCamera>>,
) {
    let t = time.elapsed_secs();
    let s = dread.scare;
    let boost = dread.pact_boost;
    for (rest, mut tr) in &mut cams {
        if comfort.calm {
            tr.translation = rest.0.translation + rest.0.forward().as_vec3() * s * 0.08;
            tr.rotation = rest.0.rotation;
            continue;
        }
        let drift = Vec3::new((t * 0.21).sin() * 0.012, (t * 0.33).sin() * 0.01, 0.0);
        let shake_amp = s * s * if dread.is_death_scare() { 0.095 } else { 0.068 } * boost;
        let shake = if dread.frozen_shot {
            Vec3::new(0.025, -0.018, 0.0)
        } else {
            Vec3::new(
                (t * 79.0).sin() + 0.5 * (t * 131.0).cos(),
                (t * 63.0).cos() + 0.5 * (t * 113.0).sin(),
                (t * 47.0).sin() * 0.4,
            ) * shake_amp
        };
        // Ölümde kamera hafif geri savrulup yana devrilir, yenilgide öne gerilir
        let push = if dread.is_death_scare() {
            -rest.0.forward().as_vec3() * s * 0.14
        } else {
            rest.0.forward().as_vec3() * s * 0.16
        };
        tr.translation = rest.0.translation + drift + shake + push;
        let roll = if dread.frozen_shot {
            -0.09
        } else {
            (t * 0.17).sin() * 0.008 + s * (0.14 * (t * 27.0).sin() + if dread.is_death_scare() { -0.11 } else { 0.0 })
        };
        let pitch = if dread.frozen_shot {
            0.03
        } else {
            s * 0.05 * (t * 33.0).cos()
        };
        tr.rotation = rest.0.rotation * Quat::from_euler(EulerRot::YXZ, 0.0, pitch, roll);
    }
}

/// Son canda kalp atışı, ara sıra fısıltı ve karanlıkta kapı tıkırtısı.
fn ambience(
    mut commands: Commands,
    time: Res<Time>,
    run: Res<RunState>,
    book: Res<AudioBook>,
    mut dread: ResMut<Dread>,
) {
    if book.muted() {
        return;
    }
    let dt = time.delta_secs();
    let last_life = run.health == 1 && !matches!(run.phase, Phase::Menu | Phase::Tutorial | Phase::Dead);
    match (last_life, dread.heart) {
        (true, None) => {
            if let Some(h) = book.heartbeat() {
                let e = commands
                    .spawn((AudioPlayer::new(h), PlaybackSettings::LOOP.with_volume(Volume::Linear(0.78))))
                    .id();
                dread.heart = Some(e);
            }
        }
        (false, Some(e)) => {
            commands.entity(e).despawn();
            dread.heart = None;
        }
        _ => {}
    }

    let tense = run.in_descent() && (run.combat.enemy_rounds >= 1 || run.health <= 1 || run.combat.blood_pact);
    dread.next_whisper -= dt * if tense { 1.5 } else { 1.0 };
    if dread.next_whisper <= 0.0 {
        dread.next_whisper = dread.range(18.0, 42.0);
        if let Some(w) = book.whisper() {
            let pan = dread.range(-1.0, 1.0);
            let speed = dread.range(0.82, 1.12);
            commands.spawn((
                AudioPlayer::new(w),
                PlaybackSettings::DESPAWN
                    .with_volume(Volume::Linear(0.38 + 0.12 * pan.abs()))
                    .with_speed(speed),
            ));
        }
    }

    dread.next_knock -= dt * if tense { 1.6 } else { 1.0 };
    if dread.next_knock <= 0.0 {
        dread.next_knock = dread.range(28.0, 62.0);
        if run.in_descent()
            && let Some(k) = book.knock()
        {
            let speed = dread.range(0.88, 1.08);
            commands.spawn((
                AudioPlayer::new(k),
                PlaybackSettings::DESPAWN
                    .with_volume(Volume::Linear(0.42))
                    .with_speed(speed),
            ));
        }
    }
}
