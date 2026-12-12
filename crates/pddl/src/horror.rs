//! Korku: iblisin başı seğirir, çenesi takırdar; yenilgide ışıklar söner,
//! iblis öne atılır ve çığlık atar. Kamera nefes alır. Son canda kalp atışı,
//! ara sıra karanlıktan fısıltı.
//!
//! Adrian Padros, Ablası için canını bile verir.

use bevy::audio::{AudioPlayer, PlaybackSettings, Volume};
use bevy::prelude::*;
use pddl_rules::{AfterRoll, Phase};

use crate::ps2::Ps2Fx;
use crate::sound::AudioBook;
use crate::view::{Brazier, MainCamera};
use crate::RunState;

/// Basit, tohumlu rastgele: korku zamanlaması oyun kurallarının zarını etkilemesin.
#[derive(Resource)]
pub struct Dread {
    rng: u64,
    /// yenilgi korkusu: 0 → 1 → söner
    pub scare: f32,
    scare_rev: u64,
    /// iblis düelloyu kaybetti: geri sıçrar, kolları savrulur
    recoil: f32,
    recoil_rev: u64,
    next_twitch: f32,
    twitch: f32,
    twitch_rot: Quat,
    next_whisper: f32,
    heart: Option<Entity>,
}

impl Default for Dread {
    fn default() -> Self {
        Self {
            rng: 0x9E37_79B9_7F4A_7C15,
            scare: 0.0,
            scare_rev: 0,
            recoil: 0.0,
            recoil_rev: 0,
            next_twitch: 2.0,
            twitch: 0.0,
            twitch_rot: Quat::IDENTITY,
            next_whisper: 25.0,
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

/// Sakin mod: kamera sarsıntısı, nefes salınımı, ani baş seğirmesi ve mum
/// sönmeleri kapanır. Menüden R ile ya da `PDDL_CALM=1` ile açılır.
#[derive(Resource)]
pub struct Comfort {
    pub calm: bool,
}

impl Default for Comfort {
    fn default() -> Self {
        Self { calm: std::env::var("PDDL_CALM").is_ok_and(|v| v == "1") }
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
            (find_joints, trigger_scare, animate_joints, candles, breathe, ambience).chain(),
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

fn trigger_scare(
    mut commands: Commands,
    run: Res<RunState>,
    book: Res<AudioBook>,
    mut dread: ResMut<Dread>,
    time: Res<Time>,
) {
    let lost = (run.phase == Phase::Landed && run.after_roll == AfterRoll::Defeat) || run.phase == Phase::Dead;
    if lost && dread.scare_rev != run.revision {
        dread.scare_rev = run.revision;
        dread.scare = 1.0;
        if let Some(scare) = book.scare() {
            commands.spawn((AudioPlayer::new(scare), PlaybackSettings::DESPAWN.with_volume(Volume::Linear(0.8))));
        }
    }
    let fade = if run.phase == Phase::Dead { 0.12 } else { 0.55 };
    dread.scare = (dread.scare - time.delta_secs() * fade).max(0.0);
    let beaten = run.phase == Phase::Landed && run.after_roll == AfterRoll::Victory;
    if beaten && dread.recoil_rev != run.revision {
        dread.recoil_rev = run.revision;
        dread.recoil = 1.0;
    }
    dread.recoil = (dread.recoil - time.delta_secs() * 0.7).max(0.0);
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
    // ani seğirme: rastgele aralıkla, çok hızlı bir baş kırılması
    dread.next_twitch -= dt;
    if dread.next_twitch <= 0.0 {
        let roll = dread.range(-0.45, 0.45);
        let yaw = dread.range(-0.35, 0.35);
        let pitch = dread.range(-0.15, 0.25);
        dread.twitch_rot = Quat::from_euler(EulerRot::YXZ, yaw, pitch, roll);
        dread.twitch = dread.range(0.25, 0.7);
        dread.next_twitch = dread.range(1.5, 5.0);
    }
    dread.twitch = (dread.twitch - dt).max(0.0);
    let snap = if dread.twitch > 0.0 && !comfort.calm { 1.0 } else { 0.0 };
    let scare = dread.scare;
    let recoil = dread.recoil;
    let waiting = run.phase == Phase::AwaitRoll;
    let rolling = run.phase == Phase::Rolling;
    // glTF'te +Z kameraya bakar: X çevresinde eksi dönüş kolu öne, oyuncuya kaldırır
    for (joint, mut tr) in &mut joints {
        match joint.part {
            Part::Jaw => {
                // hafif takırtı, atışta sabırsız açılıp kapanma, korkuda çığlık
                let chatter = if waiting {
                    ((t * 23.0).sin() * 0.5 + 0.5) * 0.06
                } else if rolling {
                    ((t * 9.0).sin() * 0.5 + 0.5) * 0.22
                } else {
                    0.02
                };
                let open = chatter + scare * 0.6 + recoil * 0.35;
                tr.rotation = joint.rest * Quat::from_rotation_x(open);
            }
            Part::Head => {
                // yavaş yan yatış + seğirme; atışta zara eğilir; korkuda kameraya kırılır
                let sway = Quat::from_euler(
                    EulerRot::YXZ,
                    (t * 0.4).sin() * 0.12,
                    (t * 0.31).sin() * 0.05,
                    (t * 0.23).sin() * 0.08,
                );
                let twitch = Quat::IDENTITY.slerp(dread.twitch_rot, snap);
                let watch = Quat::from_rotation_x(if rolling { 0.22 } else { 0.0 });
                let lunge = Quat::from_euler(EulerRot::YXZ, 0.0, scare * 0.35, scare * 0.5);
                let reel = Quat::from_euler(EulerRot::YXZ, (t * 17.0).sin() * recoil * 0.3, -recoil * 0.5, 0.0);
                let target = joint.rest * sway * twitch * watch * lunge * reel;
                let k = if snap > 0.0 || scare > 0.5 { 1.0 } else { 1.0 - (-dt * 6.0).exp() };
                tr.rotation = tr.rotation.slerp(target, k);
            }
            Part::Arm(side) => {
                // boşta ağır sallanma; atışta parmaklar sabırsızca seğirir ve kollar
                // öne gelir; korkuda oyuncuya uzanır; yenilince havaya savrulur
                let phase = side * 1.3;
                let idle = (t * 1.1 + phase).sin() * 0.07;
                let fidget = if rolling { (t * 14.0 + phase).sin() * 0.05 - 0.25 } else { 0.0 };
                let grab = -scare * 0.9;
                let flail = -recoil * (1.1 + (t * 11.0 + phase).sin() * 0.35);
                let pitch = idle + fidget + grab + flail;
                let spread = side * ((t * 0.7 + phase).sin() * 0.04 + recoil * 0.4);
                let target = joint.rest * Quat::from_euler(EulerRot::XYZ, pitch, 0.0, spread);
                let k = if scare > 0.5 { 1.0 } else { 1.0 - (-dt * 8.0).exp() };
                tr.rotation = tr.rotation.slerp(target, k);
            }
            Part::Body => {
                // soluk alıp verme: göğüs kalkar; korkuda irileşir, yenilince büzülür
                let breath = (t * 1.6).sin() * 0.012 + if waiting { 0.0 } else { (t * 3.2).sin() * 0.006 };
                let y = 1.0 + breath + scare * 0.06 - recoil * 0.05;
                let xz = 1.0 - breath * 0.4 + scare * 0.03;
                tr.scale = joint.scale * Vec3::new(xz, y, xz);
            }
        }
    }
}

/// Mum titremesi; yenilgide ışık çöker, sonra tek tek geri gelir.
fn candles(
    time: Res<Time>,
    comfort: Res<Comfort>,
    mut dread: ResMut<Dread>,
    mut lights: Query<(&Brazier, &mut PointLight)>,
    mut fx: Query<&mut Ps2Fx>,
) {
    let t = time.elapsed_secs();
    let scare = dread.scare;
    // ara sıra bütün alevler aynı anda bir an söner
    let gutter = if !comfort.calm && dread.range(0.0, 1.0) < 0.004 { 0.35 } else { 1.0 };
    for (index, (brazier, mut light)) in lights.iter_mut().enumerate() {
        let i = index as f32;
        let wobble = (t * (7.1 + i * 1.3)).sin() * 0.09 + (t * (13.7 + i * 2.1)).sin() * 0.06
            + (t * (2.3 + i * 0.4)).sin() * 0.05;
        let out = 1.0 - (scare * 1.6).min(1.0) * (0.92 - i * 0.05);
        light.intensity = brazier.0 * (1.0 + wobble) * out * gutter;
    }
    for mut fx in &mut fx {
        fx.flash = (scare * 1.3).min(1.0) * 0.75;
        fx.dark = 1.0 - scare * 0.25;
        fx.grain = 0.05 + scare * 0.12;
    }
}

/// Kamera nefes alır; korkuda sarsılır ve iblise doğru kayar.
fn breathe(time: Res<Time>, dread: Res<Dread>, comfort: Res<Comfort>, mut cams: Query<(&CamRest, &mut Transform), With<MainCamera>>) {
    let t = time.elapsed_secs();
    for (rest, mut tr) in &mut cams {
        let s = dread.scare;
        if comfort.calm {
            tr.translation = rest.0.translation + rest.0.forward().as_vec3() * s * 0.08;
            tr.rotation = rest.0.rotation;
            continue;
        }
        let shake = Vec3::new((t * 61.0).sin(), (t * 47.0).cos(), 0.0) * s * s * 0.03;
        let drift = Vec3::new((t * 0.21).sin() * 0.012, (t * 0.33).sin() * 0.01, 0.0);
        let push = rest.0.forward().as_vec3() * s * 0.18;
        tr.translation = rest.0.translation + drift + shake + push;
        let tilt = Quat::from_rotation_z((t * 0.17).sin() * 0.008 + s * 0.04 * (t * 9.0).sin());
        tr.rotation = rest.0.rotation * tilt;
    }
}

/// Son canda kalp atışı, ara sıra fısıltı.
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
    let last_life = run.health == 1 && !matches!(run.phase, Phase::Menu | Phase::Tutorial | Phase::Dead);
    match (last_life, dread.heart) {
        (true, None) => {
            if let Some(h) = book.heartbeat() {
                let e = commands
                    .spawn((AudioPlayer::new(h), PlaybackSettings::LOOP.with_volume(Volume::Linear(0.7))))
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
    dread.next_whisper -= time.delta_secs();
    if dread.next_whisper <= 0.0 {
        dread.next_whisper = dread.range(22.0, 50.0);
        if let Some(w) = book.whisper() {
            let pan = dread.range(-1.0, 1.0);
            let speed = dread.range(0.85, 1.1);
            commands.spawn((
                AudioPlayer::new(w),
                PlaybackSettings::DESPAWN
                    .with_volume(Volume::Linear(0.35 + 0.1 * pan.abs()))
                    .with_speed(speed),
            ));
        }
    }
}
