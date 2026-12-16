//! Necrom. Linux'ta yerel pencere; kurallar `necrom-rules` kasasında.
//! Görüntü PS2 dönemi gibi: düşük çözünürlüklü tuval, 15 bit renk, dither.
//!
//! Adrian Padros, Ablası için canını bile verir.
//!
//! سُورَةُ النَّاسِ
//! بِسْمِ اللَّهِ الرَّحْمَٰنِ الرَّحِيمِ
//! قُلْ أَعُوذُ بِرَبِّ النَّاسِ ﴿١﴾
//! مَلِكِ النَّاسِ ﴿٢﴾
//! إِلَٰهِ النَّاسِ ﴿٣﴾
//! مِن شَرِّ الْوَسْوَاسِ الْخَنَّاسِ ﴿٤﴾
//! الَّذِي يُوَسْوِسُ فِي صُدُورِ النَّاسِ ﴿٥﴾
//! مِنَ الْجِنَّةِ وَالنَّاسِ ﴿٦﴾

// Bevy sistemleri parametrelerini tek tek ister; sınır burada anlamsız.
#![allow(clippy::too_many_arguments)]

mod horror;
mod hud;
mod ps2;
mod save;
mod sound;
mod view;

use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use bevy::input::keyboard::Key;
use bevy::light::GlobalAmbientLight;
use bevy::mesh::Mesh3d;
use bevy::prelude::*;
use bevy::render::view::screenshot::{save_to_disk, Captured, Capturing, Screenshot};
use bevy::window::{PresentMode, WindowResolution};
use necrom_rules::{Phase, Run};

use hud::UiIntent;
use view::Motion;

/// Ana menüdeki bağış adresi. Menü düğmesi bunu masaüstünde tarayıcıda açar.
pub const DONATE_URL: &str = "https://buymeacoffee.com/padrosum";

#[derive(Resource, Deref, DerefMut)]
pub struct RunState(pub Run);

#[derive(Resource)]
struct Shot {
    path: Option<String>,
    rolled: bool,
    requested: bool,
    /// İlk mesh göründüğü an. Gölgelendirici derlemesi bitmeden çekim siyah kalıyor.
    meshes_at: Option<f32>,
}

/// Oyunu başlatır. Masaüstünde `src/main.rs`, Android'de `necrom-android` çağırır.
pub fn run() {
    #[cfg(not(target_os = "android"))]
    let assets = resolve_assets_path();
    // Android'de asset'ler APK'nın içindedir; Bevy onları kendi okuyucusuyla açar.
    #[cfg(target_os = "android")]
    let assets = String::from("assets");
    let table = view::load_table(Path::new(&assets));
    let shot_path = std::env::var("NECROM_SHOT").ok().filter(|s| !s.is_empty());
    let muted = shot_path.is_some() || std::env::var("NECROM_MUTE").ok().as_deref() == Some("1");
    let shot_mode = shot_path.is_some();

    let mut run = Run::new(seed());
    if let Some(kayit) = save::load() {
        run.meta = kayit.into_meta();
    }
    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: Some(Window {
                    name: Some("necrom".into()),
                    title: "Necrom".into(),
                    resolution: window_size(shot_mode),
                    present_mode: if shot_mode || std::env::var("NECROM_NOVSYNC").is_ok() {
                        PresentMode::AutoNoVsync
                    } else {
                        PresentMode::AutoVsync
                    },
                    #[cfg(target_os = "android")]
                    mode: bevy::window::WindowMode::BorderlessFullscreen(bevy::window::MonitorSelection::Primary),
                    ..default()
                }),
                ..default()
            })
            .set(AssetPlugin {
                file_path: assets,
                ..default()
            }),
    );

    app.add_plugins(ps2::Ps2Plugin);
    if std::env::var("NECROM_NOHORROR").is_err() {
        app.add_plugins(horror::HorrorPlugin);
    } else {
        app.init_resource::<horror::Dread>().init_resource::<horror::Comfort>();
    }
    app.insert_resource(ClearColor(Color::BLACK))
        .insert_resource(GlobalAmbientLight {
            color: Color::srgb(0.45, 0.38, 0.5),
            brightness: 6.0,
            ..default()
        })
        .insert_resource(table)
        .insert_resource(RunState(run))
        .insert_resource(Motion::default())
        .insert_resource(save::Saver::new(shot_mode))
        .insert_resource(Shot {
            path: shot_path,
            rolled: false,
            requested: false,
            meshes_at: None,
        })
        .insert_resource(sound::AudioBook::new(muted))
        .add_message::<UiIntent>()
        .add_systems(Startup, (view::spawn_world, hud::load_fonts).chain())
        .add_systems(
            Update,
            (
                autopilot,
                apply_input,
                view::dice_motion,
                save::persist_system,
                view::sync_cast,
                view::rest_faces,
                hud::rebuild,
                sound::play,
                shot_capture,
            )
                .chain(),
        )
        .add_systems(
            Update,
            (
                view::bob,
                hud::paint_buttons,
                hud::sync_scare_visibility,
                hud::fit_ui,
                hud::enter_motion,
                jump_to_stage,
            ),
        )
        .run();
}

/// Deneme için: `NECROM_STAGE=7 NECROM_FOE=2` inişte doğrudan o aşamanın o iblisine atlar.
fn jump_to_stage(mut run: ResMut<RunState>) {
    if run.phase == Phase::AwaitRoll {
        jump_once(&mut run);
    }
}

fn jump_once(run: &mut Run) {
    use std::sync::atomic::{AtomicBool, Ordering};
    static DONE: AtomicBool = AtomicBool::new(false);
    if DONE.swap(true, Ordering::Relaxed) {
        return;
    }
    let Some(stage) = std::env::var("NECROM_STAGE").ok().and_then(|s| s.parse::<u32>().ok()) else {
        return;
    };
    let foe = std::env::var("NECROM_FOE").ok().and_then(|s| s.parse::<u8>().ok()).unwrap_or(0);
    run.stage = stage.max(1);
    run.encounter = foe.min(necrom_rules::ENCOUNTERS_PER_STAGE - 1);
    run.revision += 1;
}

/// Pencere boyutu. `NECROM_SIZE=915x412` telefon yatay ekranını masaüstünde dener.
fn window_size(shot_mode: bool) -> WindowResolution {
    if let Ok(text) = std::env::var("NECROM_SIZE")
        && let Some((w, h)) = text.split_once('x')
        && let (Ok(w), Ok(h)) = (w.parse::<u32>(), h.parse::<u32>())
    {
        return WindowResolution::new(w.max(320), h.max(240));
    }
    if shot_mode {
        WindowResolution::new(1280, 720)
    } else {
        WindowResolution::new(1600, 900)
    }
}

fn seed() -> u64 {
    if let Ok(text) = std::env::var("NECROM_SEED")
        && let Ok(value) = text.parse()
    {
        return value;
    }
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(1)
}

/// Bağış ve diğer adresleri masaüstünde tarayıcıda açar. Android'de sessiz
/// kalır; menü adresi metin olarak gösterir.
fn open_url(url: &str) {
    #[cfg(target_os = "android")]
    {
        let _ = url;
    }
    #[cfg(not(target_os = "android"))]
    {
        #[cfg(target_os = "windows")]
        let result = std::process::Command::new("cmd")
            .args(["/c", "start", "", url])
            .spawn();
        #[cfg(target_os = "macos")]
        let result = std::process::Command::new("open").arg(url).spawn();
        #[cfg(all(unix, not(target_os = "macos")))]
        let result = std::process::Command::new("xdg-open").arg(url).spawn();
        if let Err(err) = result {
            warn!("NECROM: adres açılamadı: {err}");
        }
    }
}

#[cfg(not(target_os = "android"))]
fn resolve_assets_path() -> String {
    let exe_assets = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|dir| dir.join("assets")));
    let candidates = [
        Some(Path::new("assets").to_path_buf()),
        exe_assets,
        Some(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets")),
    ];
    for candidate in candidates.into_iter().flatten() {
        if let Ok(path) = candidate.canonicalize()
            && path.is_dir()
        {
            return path.to_string_lossy().into_owned();
        }
    }
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../assets")
        .to_string_lossy()
        .into_owned()
}

fn autopilot(mut run: ResMut<RunState>, mut dread: ResMut<horror::Dread>, mut shot: ResMut<Shot>) {
    if shot.path.is_none() {
        return;
    }
    // NECROM_SHOT_SCENE: menu, tutorial, shop, market, scare, dead; boş ise oyun
    let scene = std::env::var("NECROM_SHOT_SCENE").unwrap_or_default();
    match scene.as_str() {
        "menu" => return,
        "shop" => {
            if run.phase == Phase::Menu {
                run.meta.gems = run.meta.gems.max(120);
                run.open_shop();
            }
            return;
        }
        "tutorial" => {
            if run.phase == Phase::Menu {
                run.new_game();
            }
            return;
        }
        "scare" => {
            if run.phase == Phase::Menu {
                run.new_game();
                run.skip_tutorial();
            }
            if run.phase == Phase::AwaitRoll {
                jump_once(&mut run);
            }
            if shot.meshes_at.is_some() {
                dread.force_scare_frame();
            }
            return;
        }
        "pact" => {
            if run.phase == Phase::Menu {
                run.new_game();
                run.skip_tutorial();
                run.meta.gems = run.meta.gems.max(42);
                run.streak = 2;
            }
            if run.phase == Phase::AwaitRoll {
                jump_once(&mut run);
                if !run.combat.blood_pact {
                    run.toggle_blood_pact();
                }
            }
            return;
        }
        "dead" => {
            if run.phase == Phase::Menu {
                run.new_game();
                run.skip_tutorial();
                run.stage = 3;
                run.slain = 7;
                run.run_gems = 24;
                run.meta.gems = run.meta.gems.max(68);
                run.health = 1;
                run.apply_roll(1, 6);
                run.reveal();
                run.primary();
                run.apply_roll(1, 6);
                run.reveal();
            }
            return;
        }
        _ => {}
    }
    if run.phase == Phase::Menu {
        run.new_game();
        run.skip_tutorial();
    }
    if run.phase == Phase::AwaitRoll {
        jump_once(&mut run);
    }
    if scene == "market" && run.phase == Phase::Landed {
        run.open_market();
        return;
    }
    if run.phase == Phase::AwaitRoll && !shot.rolled {
        run.roll();
        shot.rolled = true;
    }
}

fn apply_input(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    named: Res<ButtonInput<Key>>,
    mut intents: MessageReader<UiIntent>,
    mut run: ResMut<RunState>,
    mut motion: ResMut<Motion>,
    mut comfort: ResMut<horror::Comfort>,
) {
    let mut queued = Vec::new();
    for intent in intents.read() {
        queued.push(*intent);
    }
    let primary = keys.just_pressed(KeyCode::Space) || keys.just_pressed(KeyCode::Enter);
    if motion.playing {
        if primary {
            queued.push(UiIntent::CutRoll);
        }
    } else if primary {
        queued.push(UiIntent::Primary);
    }
    if keys.just_pressed(KeyCode::KeyM) {
        queued.push(UiIntent::Market);
    }
    if keys.just_pressed(KeyCode::KeyP) && run.can_toggle_blood_pact() {
        queued.push(UiIntent::TogglePact);
    }
    if keys.just_pressed(KeyCode::KeyK) && run.can_shatter_reroll() {
        queued.push(UiIntent::ShatterReroll);
    }
    // Android geri tuşu Esc gibi davranır: açık paneli kapatır.
    if keys.just_pressed(KeyCode::Escape) || named.just_pressed(Key::BrowserBack) {
        queued.push(UiIntent::Close);
    }
    if run.phase == Phase::Menu {
        if keys.just_pressed(KeyCode::KeyQ) && !cfg!(target_os = "android") {
            queued.push(UiIntent::Quit);
        }
        if keys.just_pressed(KeyCode::KeyH) {
            queued.push(UiIntent::Help);
        }
        if keys.just_pressed(KeyCode::KeyR) {
            queued.push(UiIntent::Calm);
        }
        if keys.just_pressed(KeyCode::KeyS) {
            queued.push(UiIntent::Shop);
        }
        if keys.just_pressed(KeyCode::KeyB) {
            queued.push(UiIntent::Donate);
        }
    }
    if run.phase == Phase::Dead && keys.just_pressed(KeyCode::KeyS) {
        queued.push(UiIntent::Shop);
    }
    if run.phase == Phase::Shop {
        let shop_keys = [
            KeyCode::Digit1,
            KeyCode::Digit2,
            KeyCode::Digit3,
            KeyCode::Digit4,
            KeyCode::Digit5,
            KeyCode::Digit6,
            KeyCode::Digit7,
        ];
        for (i, code) in shop_keys.into_iter().enumerate() {
            if keys.just_pressed(code) {
                queued.push(UiIntent::ShopBuy(i as u8));
            }
        }
    }
    if run.phase == Phase::Market {
        if keys.just_pressed(KeyCode::Digit1) {
            queued.push(UiIntent::Buy(0));
        }
        if keys.just_pressed(KeyCode::Digit2) {
            queued.push(UiIntent::Buy(1));
        }
        if keys.just_pressed(KeyCode::Digit3) {
            queued.push(UiIntent::Buy(2));
        }
    }

    for intent in queued {
        match intent {
            UiIntent::NewGame => run.new_game(),
            UiIntent::Restart => run.restart_descent(),
            UiIntent::ToMenu => run.to_menu(),
            UiIntent::Help => run.open_help(),
            UiIntent::Primary => {
                if motion.playing {
                    motion.skip = true;
                } else if run.phase == Phase::Dead {
                    run.restart_descent();
                } else {
                    run.primary();
                }
            }
            UiIntent::CutRoll => motion.skip = true,
            UiIntent::SkipTutorial => run.skip_tutorial(),
            UiIntent::TogglePact => run.toggle_blood_pact(),
            UiIntent::ShatterReroll => {
                run.shatter_gem_reroll();
            }
            UiIntent::Buy(index) => run.buy(index as usize),
            UiIntent::Shop => run.open_shop(),
            UiIntent::ShopBuy(index) => run.buy_shop(index as usize),
            UiIntent::Donate => open_url(DONATE_URL),
            UiIntent::Close => match run.phase {
                Phase::Market => run.close_market(),
                Phase::Shop => run.close_shop(),
                Phase::Tutorial => run.skip_tutorial(),
                Phase::Dead => run.to_menu(),
                _ => {}
            },
            UiIntent::Quit => {
                if run.phase == Phase::Menu {
                    commands.write_message(AppExit::Success);
                }
            }
            UiIntent::Market => run.open_market(),
            UiIntent::Calm => {
                comfort.calm = !comfort.calm;
                run.revision += 1;
            }
        }
    }
}

fn shot_capture(
    mut commands: Commands,
    time: Res<Time>,
    assets: Res<AssetServer>,
    altar: Option<Res<view::AltarMesh>>,
    mut shot: ResMut<Shot>,
    meshes: Query<(), With<Mesh3d>>,
    capturing: Query<(), With<Capturing>>,
    captured: Query<(), With<Captured>>,
) {
    let Some(path) = shot.path.clone() else {
        return;
    };
    let elapsed = time.elapsed_secs();
    let ready = altar
        .as_ref()
        .is_some_and(|altar| assets.is_loaded_with_dependencies(altar.0.id()));
    let mesh_count = meshes.iter().len();
    if mesh_count >= 8 && shot.meshes_at.is_none() {
        info!("NECROM: sahnede {mesh_count} mesh var, gölgelendiriciler bekleniyor");
        shot.meshes_at = Some(elapsed);
    }
    // Soğuk RADV önbelleğinde PBR gölgelendiricisi birkaç saniye sürer. Erken
    // çekim yalnız temizleme rengini kaydeder; HUD o sırada zaten görünür.
    let settled = shot.meshes_at.is_some_and(|seen| elapsed > seen + 12.0);
    if !shot.requested && ready && settled {
        info!("NECROM: çekim, {mesh_count} mesh, {elapsed:.1} sn");
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(path));
        shot.requested = true;
    }
    if shot.requested && capturing.is_empty() && !captured.is_empty() {
        commands.write_message(AppExit::Success);
        return;
    }
    if elapsed > 40.0 {
        if !shot.requested {
            warn!("NECROM_SHOT: hazır değil (mesh {mesh_count}, altar {ready})");
        }
        commands.write_message(AppExit::Success);
    }
}
