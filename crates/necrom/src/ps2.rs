//! PS2 görüntü hattı. Sahne pencereden küçük bir tuvale (≈300 satır) çizilir,
//! tuval son işlemden geçer (15 bit renk, dither, tane, vinyet) ve ikinci bir
//! kamerayla pencereye keskin piksellerle büyütülür. Arayüz tam çözünürlükte
//! kalır. Düşük piksel sayısı, gölge haritası ve MSAA olmaması zayıf
//! donanımda da 60 kareyi korur.
//!
//! Adrian Padros, Ablası için canını bile verir.

use bevy::asset::AssetEvent;
use bevy::camera::visibility::RenderLayers;
use bevy::camera::RenderTarget;
use bevy::core_pipeline::fullscreen_material::{FullscreenMaterial, FullscreenMaterialPlugin};
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::extract_component::ExtractComponent;
use bevy::render::render_resource::{Extent3d, ShaderType, TextureFormat};
use bevy::render::RenderApp;
use bevy::shader::ShaderRef;
use bevy::window::PrimaryWindow;

/// Pencere katmanı: yalnız tuval ve arayüz.
pub const SCREEN_LAYER: usize = 1;

/// Hedef iç çözünürlük yüksekliği. PS2 oyunları çoğunlukla 448–512 satır
/// geçmeli çizerdi; burada 300 dolayı, televizyonun yumuşaklığı yerine
/// keskin piksel.
const TARGET_LINES: f32 = 300.0;

#[derive(Component, ExtractComponent, Clone, Copy, ShaderType)]
#[extract_app(RenderApp)]
pub struct Ps2Fx {
    pub time: f32,
    /// 0..1 kırmızı parlama (yenilgi, ölüm)
    pub flash: f32,
    /// 1 normal, 0 zifiri karanlık
    pub dark: f32,
    /// film tanesi gücü
    pub grain: f32,
    /// 0..1 CRT yatay yırtılma ve tarama çizgisi
    pub glitch: f32,
    /// 0..1 kromatik RGB ayrışması
    pub chroma: f32,
    /// 0..1 kısa negatif/kemik parlama (sakin modda 0)
    pub invert: f32,
    /// 0..1 korkuda daralan kan tüneli vinyeti
    pub tunnel: f32,
}

impl Default for Ps2Fx {
    fn default() -> Self {
        Self {
            time: 0.0,
            flash: 0.0,
            dark: 1.0,
            grain: 0.05,
            glitch: 0.0,
            chroma: 0.0,
            invert: 0.0,
            tunnel: 0.0,
        }
    }
}

impl FullscreenMaterial for Ps2Fx {
    fn fragment_shader() -> ShaderRef {
        "shaders/ps2.wesl".into()
    }
}

#[derive(Resource)]
pub struct Canvas {
    pub image: Handle<Image>,
    pub size: UVec2,
}

#[derive(Component)]
pub struct CanvasSprite;

pub struct Ps2Plugin;

impl Plugin for Ps2Plugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(FullscreenMaterialPlugin::<Ps2Fx>::default())
            .add_systems(PreStartup, make_canvas)
            .add_systems(Update, (fit_canvas, tick_fx, retro_materials, frame_rate, no_fx));
    }
}

/// İç çözünürlük: pencerenin tam bölenine yakın, ≈300 satır. `NECROM_RES=480x270` ile zorlanır.
fn canvas_size(window: Option<&Window>) -> UVec2 {
    if let Ok(text) = std::env::var("NECROM_RES")
        && let Some((w, h)) = text.split_once('x')
        && let (Ok(w), Ok(h)) = (w.parse::<u32>(), h.parse::<u32>())
    {
        return UVec2::new(w.max(64), h.max(64));
    }
    let (w, h) = window.map(|w| (w.width(), w.height())).unwrap_or((1600.0, 900.0));
    let k = (h / TARGET_LINES).round().max(1.0);
    UVec2::new(((w / k).round() as u32).max(64), ((h / k).round() as u32).max(64))
}

fn make_canvas(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    window: Query<&Window, With<PrimaryWindow>>,
) {
    let size = canvas_size(window.iter().next());
    let mut image = Image::new_target_texture(size.x, size.y, TextureFormat::Rgba8UnormSrgb, None);
    image.sampler = ImageSampler::nearest();
    let handle = images.add(image);
    info!("NECROM: PS2 tuvali {}×{}", size.x, size.y);

    commands.spawn((
        Sprite::from_image(handle.clone()),
        CanvasSprite,
        RenderLayers::layer(SCREEN_LAYER),
    ));
    commands.spawn((
        Camera2d,
        Camera { order: 1, clear_color: ClearColorConfig::Custom(Color::BLACK), ..default() },
        Msaa::Off,
        IsDefaultUiCamera,
        RenderLayers::layer(SCREEN_LAYER),
    ));
    commands.insert_resource(Canvas { image: handle, size });
}

/// 3B kameranın tuvale çizmesi için gereken bileşenler.
pub fn camera_bundle(canvas: &Canvas) -> impl Bundle {
    (
        Camera { order: -1, clear_color: ClearColorConfig::Custom(Color::srgb(0.0, 0.0, 0.0)), ..default() },
        RenderTarget::Image(canvas.image.clone().into()),
        Msaa::Off,
        bevy::core_pipeline::tonemapping::Tonemapping::None,
        bevy::core_pipeline::tonemapping::DebandDither::Disabled,
        Ps2Fx::default(),
    )
}

/// Pencere boyutu değişince tuval yeniden kurulur; tuval pencereye en boy
/// oranını koruyarak sığar (kenarlar siyah).
fn fit_canvas(
    mut canvas: ResMut<Canvas>,
    mut images: ResMut<Assets<Image>>,
    window: Query<&Window, With<PrimaryWindow>>,
    mut sprite: Query<&mut Sprite, With<CanvasSprite>>,
) {
    let Ok(window) = window.single() else {
        return;
    };
    let want = canvas_size(Some(window));
    if want != canvas.size
        && let Some(mut image) = images.get_mut(&canvas.image)
    {
        image.resize(Extent3d { width: want.x, height: want.y, depth_or_array_layers: 1 });
        canvas.size = want;
        info!("NECROM: PS2 tuvali {}×{}", want.x, want.y);
    }
    let c = canvas.size.as_vec2();
    let s = (window.width() / c.x).min(window.height() / c.y);
    for mut sprite in &mut sprite {
        let want = Some(c * s);
        if sprite.custom_size != want {
            sprite.custom_size = want;
        }
    }
}

fn tick_fx(time: Res<Time>, mut fx: Query<&mut Ps2Fx>) {
    for mut fx in &mut fx {
        fx.time = time.elapsed_secs() % 1000.0;
    }
}

/// glTF'ten gelen malzemeleri PS2 ışığına çeker: parlama yok, mat yüzey.
fn retro_materials(
    mut events: MessageReader<AssetEvent<StandardMaterial>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let added: Vec<_> = events
        .read()
        .filter_map(|e| match e {
            AssetEvent::Added { id } => Some(*id),
            _ => None,
        })
        .collect();
    for id in added {
        if let Some(mut m) = materials.get_mut(id) {
            m.perceptual_roughness = m.perceptual_roughness.max(0.8);
            m.reflectance = 0.15;
            m.metallic = m.metallic.min(0.25);
        }
    }
}

/// `NECROM_FPS=1`: beş saniyede bir ortalama kare hızı ve en uzun kare.
#[derive(Default)]
struct FpsWindow {
    frames: u32,
    time: f32,
    worst: f32,
    slow: u32,
}

fn frame_rate(time: Res<Time>, mut win: Local<FpsWindow>, mut on: Local<Option<bool>>) {
    let enabled = *on.get_or_insert_with(|| {
        std::env::var("NECROM_FPS").ok().as_deref() == Some("1") || std::env::var("NECROM_SHOT").is_ok()
    });
    if !enabled {
        return;
    }
    let dt = time.delta_secs();
    win.frames += 1;
    win.time += dt;
    win.worst = win.worst.max(dt);
    if dt > 0.025 {
        win.slow += 1;
    }
    if win.time >= 5.0 {
        info!(
            "NECROM: {:.1} kare/sn, en uzun kare {:.1} ms, 25 ms üstü {} kare",
            win.frames as f32 / win.time,
            win.worst * 1000.0,
            win.slow
        );
        *win = FpsWindow::default();
    }
}

/// Tanı: `NECROM_NOFX=1` son işlemi kaldırır.
fn no_fx(mut commands: Commands, fx: Query<Entity, With<Ps2Fx>>, mut checked: Local<Option<bool>>) {
    if !*checked.get_or_insert_with(|| std::env::var("NECROM_NOFX").is_ok()) {
        return;
    }
    for e in &fx {
        commands.entity(e).remove::<Ps2Fx>();
    }
}
