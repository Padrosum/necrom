//! Arka plan müziği, mahzen uğultusu, zar atış ve düşüş sesleri. `PDDL_MUTE=1` veya ekran görüntüsü hepsini keser.

use bevy::audio::{AudioPlayer, PlaybackSettings, Volume};
use bevy::prelude::*;
use pddl_rules::{AfterRoll, Phase};

use crate::RunState;

#[derive(Resource)]
pub struct AudioBook {
    muted: bool,
    drone: Handle<AudioSource>,
    music: Handle<AudioSource>,
    land: Handle<AudioSource>,
    roll: Handle<AudioSource>,
    win: Handle<AudioSource>,
    lose: Handle<AudioSource>,
    scare: Handle<AudioSource>,
    heartbeat: Handle<AudioSource>,
    whisper: Handle<AudioSource>,
    drone_on: bool,
    roll_rev: u64,
    sting_rev: u64,
    was_rolling: bool,
}

impl AudioBook {
    pub fn muted(&self) -> bool {
        self.muted || !self.drone_on
    }
    fn live(&self, h: &Handle<AudioSource>) -> Option<Handle<AudioSource>> {
        (!self.muted() && *h != Handle::default()).then(|| h.clone())
    }
    pub fn scare(&self) -> Option<Handle<AudioSource>> {
        self.live(&self.scare)
    }
    pub fn heartbeat(&self) -> Option<Handle<AudioSource>> {
        self.live(&self.heartbeat)
    }
    pub fn whisper(&self) -> Option<Handle<AudioSource>> {
        self.live(&self.whisper)
    }

    pub fn new(muted: bool) -> Self {
        Self {
            muted,
            drone: Handle::default(),
            music: Handle::default(),
            land: Handle::default(),
            roll: Handle::default(),
            win: Handle::default(),
            lose: Handle::default(),
            scare: Handle::default(),
            heartbeat: Handle::default(),
            whisper: Handle::default(),
            drone_on: false,
            roll_rev: 0,
            sting_rev: 0,
            was_rolling: false,
        }
    }
}

pub fn play(mut commands: Commands, assets: Res<AssetServer>, mut book: ResMut<AudioBook>, run: Res<RunState>) {
    if book.muted {
        return;
    }
    if !book.drone_on {
        book.drone = assets.load("sfx/drone.wav");
        book.music = assets.load("sfx/music.wav");
        book.land = assets.load("sfx/land.wav");
        book.roll = assets.load("sfx/roll.wav");
        book.win = assets.load("sfx/win.wav");
        book.lose = assets.load("sfx/lose.wav");
        book.scare = assets.load("sfx/scare.wav");
        book.heartbeat = assets.load("sfx/heartbeat.wav");
        book.whisper = assets.load("sfx/whisper.wav");
        commands.spawn((
            AudioPlayer::new(book.drone.clone()),
            PlaybackSettings::LOOP.with_volume(Volume::Linear(0.3)),
        ));
        commands.spawn((
            AudioPlayer::new(book.music.clone()),
            PlaybackSettings::LOOP.with_volume(Volume::Linear(0.5)),
        ));
        book.drone_on = true;
    }

    if run.phase == Phase::Rolling && book.roll_rev != run.revision {
        sting(&mut commands, &book.roll, 0.75);
        book.roll_rev = run.revision;
    }
    // zarlar masaya oturduğu an (atlanınca da) düşüş sesi
    let rolling = run.phase == Phase::Rolling;
    if book.was_rolling && !rolling {
        sting(&mut commands, &book.land, 0.9);
    }
    book.was_rolling = rolling;

    let source = match run.phase {
        Phase::Landed if run.after_roll == AfterRoll::Victory => Some(book.win.clone()),
        Phase::Landed if run.after_roll == AfterRoll::Defeat => Some(book.lose.clone()),
        Phase::StageCleared => Some(book.win.clone()),
        Phase::Dead => Some(book.lose.clone()),
        _ => None,
    };
    if let Some(source) = source
        && book.sting_rev != run.revision
    {
        sting(&mut commands, &source, 0.7);
        book.sting_rev = run.revision;
    }
}

fn sting(commands: &mut Commands, source: &Handle<AudioSource>, volume: f32) {
    commands.spawn((
        AudioPlayer::new(source.clone()),
        PlaybackSettings::DESPAWN.with_volume(Volume::Linear(volume)),
    ));
}
