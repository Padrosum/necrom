//! Sunak, zarlar ve iblisler. Zarın üstündeki yüz kuralların seçtiği doğal yüzdür.

use std::collections::HashMap;
use std::f32::consts::TAU;
use std::path::Path;

use bevy::camera::Exposure;
use bevy::pbr::FogFalloff;
use bevy::prelude::*;
use necrom_rules::{EnemyId, Phase};
use serde::Deserialize;

use crate::horror::{CamRest, Dread};
use crate::ps2::{camera_bundle, Canvas};
use crate::RunState;

const TUMBLE: f32 = 1.15;

#[derive(Deserialize)]
struct DiceFile {
    dice: HashMap<String, DieFile>,
}

#[derive(Deserialize)]
struct DieFile {
    file: String,
    seat: f32,
    faces: Vec<[f32; 4]>,
}

#[derive(Deserialize)]
struct SceneFile {
    table_y: f32,
    braziers: Vec<BrazierFile>,
    demon: [f32; 3],
    player_die: [f32; 2],
    enemy_die: [f32; 2],
    camera: [f32; 3],
    target: [f32; 3],
}

#[derive(Deserialize)]
struct BrazierFile {
    position: [f32; 3],
    color: [f32; 3],
    intensity: f32,
    range: f32,
}

pub struct Die {
    pub file: String,
    pub seat: f32,
    pub faces: Vec<Quat>,
}

#[derive(Resource)]
pub struct Table {
    pub table_y: f32,
    pub dice: HashMap<String, Die>,
    demon: Vec3,
    player_die: [f32; 2],
    enemy_die: [f32; 2],
    camera: Vec3,
    target: Vec3,
    braziers: Vec<BrazierFile>,
}

#[derive(Resource)]
pub struct AltarMesh(pub Handle<WorldAsset>);

#[derive(Resource)]
pub struct Motion {
    pub playing: bool,
    pub skip: bool,
    elapsed: f32,
    from_player: Quat,
    from_enemy: Quat,
    to_player: Quat,
    to_enemy: Quat,
}

impl Default for Motion {
    fn default() -> Self {
        Self {
            playing: false,
            skip: false,
            elapsed: 0.0,
            from_player: Quat::IDENTITY,
            from_enemy: Quat::IDENTITY,
            to_player: Quat::IDENTITY,
            to_enemy: Quat::IDENTITY,
        }
    }
}

#[derive(Resource)]
pub(crate) struct Cast {
    demon: EnemyId,
    enemy_key: String,
    player_key: String,
}

#[derive(Component)]
pub(crate) struct PlayerDie;

#[derive(Component)]
pub(crate) struct EnemyDie;

#[derive(Component)]
pub(crate) struct Demon;

#[derive(Component)]
pub(crate) struct Bob(Vec3);

#[derive(Component)]
pub(crate) struct Brazier(pub f32);

/// Jumpscare anında iblisin çenesinin altından yüzüne patlayan soğuk/kanlı ışık.
#[derive(Component)]
pub(crate) struct ScareLight;

#[derive(Component)]
pub(crate) struct MainCamera;

pub fn load_table(assets: &Path) -> Table {
    let dice_file: DiceFile = read_json(assets, "dice.json");
    let scene: SceneFile = read_json(assets, "scene.json");
    let mut dice = HashMap::new();
    for (key, die) in dice_file.dice {
        let digits = key.trim_start_matches('d').split('-').next().unwrap_or("");
        let expect: usize = digits
            .parse()
            .unwrap_or_else(|_| panic!("{key} bir zar anahtarı değil"));
        if die.faces.len() != expect {
            panic!(
                "{key} {} yüz yazmış, beklenen {expect}. ./build-assets.sh yeniden çalışsın.",
                die.faces.len()
            );
        }
        dice.insert(
            key,
            Die {
                file: die.file,
                seat: die.seat,
                faces: die.faces.into_iter().map(quat_of).collect(),
            },
        );
    }
    for key in ["d6", "d8", "d10", "d12"] {
        if !dice.contains_key(key) {
            panic!("dice.json içinde {key} yok. ./build-assets.sh çalıştır.");
        }
    }
    Table {
        table_y: scene.table_y,
        dice,
        demon: Vec3::from_array(scene.demon),
        player_die: scene.player_die,
        enemy_die: scene.enemy_die,
        camera: Vec3::from_array(scene.camera),
        target: Vec3::from_array(scene.target),
        braziers: scene.braziers,
    }
}

fn read_json<T: for<'de> Deserialize<'de>>(assets: &Path, name: &str) -> T {
    // Android'de dosya yolu yok: iki küçük tablo ikilinin içine gömülür.
    #[cfg(target_os = "android")]
    let text = {
        let _ = assets;
        match name {
            "dice.json" => include_str!("../../../assets/dice.json").to_string(),
            "scene.json" => include_str!("../../../assets/scene.json").to_string(),
            other => panic!("{other} gömülü değil"),
        }
    };
    #[cfg(not(target_os = "android"))]
    let text = {
        let path = assets.join(name);
        std::fs::read_to_string(&path).unwrap_or_else(|_| {
            panic!(
                "{} yok. Proje kökünde ./build-assets.sh çalıştır.",
                path.display()
            )
        })
    };
    serde_json::from_str(&text).unwrap_or_else(|err| panic!("{name} okunamadı: {err}"))
}

fn quat_of(q: [f32; 4]) -> Quat {
    Quat::from_xyzw(q[0], q[1], q[2], q[3])
}

/// Sahip olunan ve tabloda bulunan tasarım; yoksa Kemik Zar.
pub(crate) fn player_key(table: &Table, run: &RunState) -> String {
    let key = run.meta.active_skin();
    if table.dice.contains_key(key) {
        key.to_string()
    } else {
        "d6".to_string()
    }
}

pub fn spawn_world(
    mut commands: Commands,
    assets: Res<AssetServer>,
    table: Res<Table>,
    run: Res<RunState>,
    canvas: Res<Canvas>,
) {
    let altar = assets.load(GltfAssetLabel::Scene(0).from_asset("models/altar.glb"));
    commands.spawn(WorldAssetRoot(altar.clone()));
    commands.insert_resource(AltarMesh(altar));

    // PS2: tek kamera, düşük çözünürlüklü tuvale; gölge haritası yok, sis kara.
    let eye = Transform::from_translation(table.camera).looking_at(table.target, Vec3::Y);
    commands.spawn((
        Camera3d::default(),
        camera_bundle(&canvas),
        // 52°: uzun iblislerin boynuzu da masadaki zarlar da kadraja girer
        Projection::Perspective(PerspectiveProjection {
            fov: 52f32.to_radians(),
            ..default()
        }),
        Exposure::BLENDER,
        DistanceFog {
            color: Color::srgb(0.004, 0.002, 0.003),
            directional_light_color: Color::NONE,
            directional_light_exponent: 8.0,
            falloff: FogFalloff::Linear { start: 2.5, end: 9.0 },
        },
        eye,
        CamRest(eye),
        MainCamera,
    ));

    // oyuncunun arkasında tek mum: zarların ön yüzleri seçilsin, gerisi karanlık
    commands.spawn((
        PointLight {
            color: Color::srgb(1.0, 0.7, 0.42),
            intensity: 9000.0,
            range: 4.0,
            radius: 0.05,
            shadow_maps_enabled: false,
            ..default()
        },
        Brazier(9000.0),
        Transform::from_translation(table.camera + Vec3::new(-0.35, 0.05, -0.25)),
    ));

    for brazier in &table.braziers {
        commands.spawn((
            PointLight {
                color: Color::srgb(brazier.color[0], brazier.color[1], brazier.color[2]),
                intensity: brazier.intensity,
                range: brazier.range,
                radius: 0.1,
                shadow_maps_enabled: false,
                ..default()
            },
            Brazier(brazier.intensity),
            Transform::from_translation(Vec3::from_array(brazier.position)),
        ));
    }

    // Jumpscare ışığı: kamera önüne atılan iblisin yüzünü ve dişlerini karanlıktan bıçak gibi çıkarır.
    let forward = (table.target - table.camera).normalize_or_zero();
    commands.spawn((
        PointLight {
            color: Color::srgb(1.0, 0.42, 0.32),
            intensity: 0.0,
            range: 5.5,
            radius: 0.05,
            shadow_maps_enabled: false,
            ..default()
        },
        ScareLight,
        Transform::from_translation(table.camera + forward * 0.55 + Vec3::new(0.0, -0.10, 0.0)),
    ));

    let key = player_key(&table, &run);
    spawn_die(&mut commands, &assets, &table, &key, table.player_die, PlayerDie);
    spawn_die(&mut commands, &assets, &table, "d6", table.enemy_die, EnemyDie);
    spawn_demon(&mut commands, &assets, &table, EnemyId::Imp);
    commands.insert_resource(Cast {
        demon: EnemyId::Imp,
        enemy_key: "d6".into(),
        player_key: key,
    });
}

pub fn sync_cast(
    mut commands: Commands,
    assets: Res<AssetServer>,
    table: Res<Table>,
    run: Res<RunState>,
    mut cast: ResMut<Cast>,
    demons: Query<Entity, With<Demon>>,
    enemy_dice: Query<Entity, With<EnemyDie>>,
    player_dice: Query<Entity, With<PlayerDie>>,
) {
    let demon_id = shown_demon(&run);
    let foe = necrom_rules::enemy(demon_id);
    let enemy_key = format!("d{}", foe.sides);
    let player_key = player_key(&table, &run);

    if cast.demon != demon_id {
        for entity in &demons {
            commands.entity(entity).despawn();
        }
        spawn_demon(&mut commands, &assets, &table, demon_id);
        cast.demon = demon_id;
    }
    if cast.enemy_key != enemy_key {
        for entity in &enemy_dice {
            commands.entity(entity).despawn();
        }
        spawn_die(
            &mut commands,
            &assets,
            &table,
            &enemy_key,
            table.enemy_die,
            EnemyDie,
        );
        cast.enemy_key = enemy_key;
    }
    if cast.player_key != player_key {
        for entity in &player_dice {
            commands.entity(entity).despawn();
        }
        spawn_die(
            &mut commands,
            &assets,
            &table,
            &player_key,
            table.player_die,
            PlayerDie,
        );
        cast.player_key = player_key.clone();
    }
    if player_dice.is_empty() {
        spawn_die(
            &mut commands,
            &assets,
            &table,
            &player_key,
            table.player_die,
            PlayerDie,
        );
    }
}

fn shown_demon(run: &RunState) -> EnemyId {
    match run.phase {
        Phase::Menu | Phase::Tutorial | Phase::Shop => EnemyId::Imp,
        _ => run.foe().id,
    }
}

fn spawn_die(
    commands: &mut Commands,
    assets: &AssetServer,
    table: &Table,
    key: &str,
    xz: [f32; 2],
    marker: impl Component,
) {
    let die = &table.dice[key];
    let rest = Vec3::new(xz[0], table.table_y + die.seat, xz[1]);
    let rotation = die.faces.first().copied().unwrap_or(Quat::IDENTITY);
    commands.spawn((
        WorldAssetRoot(assets.load(GltfAssetLabel::Scene(0).from_asset(die.file.clone()))),
        Transform::from_translation(rest).with_rotation(rotation),
        marker,
    ));
}

fn spawn_demon(commands: &mut Commands, assets: &AssetServer, table: &Table, id: EnemyId) {
    let file = match id {
        EnemyId::Imp => "models/imp.glb",
        EnemyId::Shade => "models/shade.glb",
        EnemyId::Wraith => "models/wraith.glb",
        EnemyId::Hellhound => "models/hound.glb",
        EnemyId::Demon => "models/brute.glb",
        EnemyId::Archdemon => "models/archdemon.glb",
        EnemyId::Witch => "models/witch.glb",
        EnemyId::Ghoul => "models/ghoul.glb",
        EnemyId::Albasti => "models/albasti.glb",
        EnemyId::Karakoncolos => "models/karakoncolos.glb",
        EnemyId::BlindNun => "models/nun.glb",
        EnemyId::SpiderMother => "models/spider.glb",
    };
    commands.spawn((
        WorldAssetRoot(assets.load(GltfAssetLabel::Scene(0).from_asset(file))),
        Transform::from_translation(table.demon),
        Demon,
        Bob(table.demon),
    ));
}

pub fn dice_motion(
    time: Res<Time>,
    table: Res<Table>,
    mut run: ResMut<RunState>,
    mut motion: ResMut<Motion>,
    mut player: Query<&mut Transform, With<PlayerDie>>,
    mut enemy: Query<&mut Transform, (With<EnemyDie>, Without<PlayerDie>)>,
) {
    if run.phase == Phase::Rolling && !motion.playing {
        motion.from_player = player
            .iter()
            .next()
            .map(|t| t.rotation)
            .unwrap_or(Quat::IDENTITY);
        motion.from_enemy = enemy
            .iter()
            .next()
            .map(|t| t.rotation)
            .unwrap_or(Quat::IDENTITY);
        let foe = run.foe();
        motion.to_player = face_quat(&table, &player_key(&table, &run), run.combat.player_face.unwrap_or(1));
        motion.to_enemy = face_quat(
            &table,
            &format!("d{}", foe.sides),
            run.combat.enemy_face.unwrap_or(1),
        );
        motion.elapsed = 0.0;
        motion.skip = false;
        motion.playing = true;
    }

    if !motion.playing {
        return;
    }
    if !motion.skip {
        motion.elapsed += time.delta_secs();
    }
    let u = if motion.skip {
        1.0
    } else {
        (motion.elapsed / TUMBLE).clamp(0.0, 1.0)
    };
    let settle = smooth(u);
    let player_pose = tumble(
        &table,
        &player_key(&table, &run),
        table.player_die,
        motion.from_player,
        motion.to_player,
        u,
        settle,
        1.0,
    );
    let foe = run.foe();
    let key = format!("d{}", foe.sides);
    let enemy_pose = tumble(
        &table,
        &key,
        table.enemy_die,
        motion.from_enemy,
        motion.to_enemy,
        u,
        settle,
        -1.0,
    );
    if let Some((pos, rot)) = player_pose {
        for mut transform in &mut player {
            transform.translation = pos;
            transform.rotation = rot;
        }
    }
    if let Some((pos, rot)) = enemy_pose {
        for mut transform in &mut enemy {
            transform.translation = pos;
            transform.rotation = rot;
        }
    }
    if u >= 1.0 {
        motion.playing = false;
        motion.skip = false;
        run.reveal();
    }
}

fn tumble(
    table: &Table,
    key: &str,
    xz: [f32; 2],
    from: Quat,
    to: Quat,
    u: f32,
    settle: f32,
    spin_sign: f32,
) -> Option<(Vec3, Quat)> {
    let die = table.dice.get(key)?;
    let rest = Vec3::new(xz[0], table.table_y + die.seat, xz[1]);
    let hop = 4.0 * settle * (1.0 - settle) * 0.28;
    let spin = Quat::from_euler(EulerRot::YXZ, spin_sign * u * TAU * 2.2, u * 9.0, u * 5.0);
    let blended = from.slerp(to, settle);
    let rotation = Quat::IDENTITY.slerp(spin, 1.0 - settle) * blended;
    Some((rest + Vec3::Y * hop, rotation))
}

pub fn rest_faces(
    table: Res<Table>,
    run: Res<RunState>,
    motion: Res<Motion>,
    mut player: Query<&mut Transform, With<PlayerDie>>,
    mut enemy: Query<&mut Transform, (With<EnemyDie>, Without<PlayerDie>)>,
) {
    if motion.playing || run.combat.player_face.is_some() {
        return;
    }
    let player_face = table.dice
        .get(&player_key(&table, &run))
        .and_then(|die| die.faces.first())
        .copied()
        .unwrap_or(Quat::IDENTITY);
    for mut transform in &mut player {
        transform.rotation = player_face;
    }
    let foe = shown_demon(&run);
    let key = format!("d{}", necrom_rules::enemy(foe).sides);
    let face = table.dice[&key].faces[0];
    for mut transform in &mut enemy {
        transform.rotation = face;
    }
}

/// İblis hafifçe soluklanır; gerilimde masaya sokulur; jumpscare'de tam kameranın yüzüne fırlar.
pub fn bob(
    time: Res<Time>,
    table: Res<Table>,
    dread: Res<Dread>,
    comfort: Res<crate::horror::Comfort>,
    mut demons: Query<(&Bob, &mut Transform), With<Demon>>,
) {
    let t = time.elapsed_secs();
    let offset = (t * 1.4).sin() * 0.025;
    let forward = (table.target - table.camera).normalize_or_zero();
    let head_h = dread.head_height();
    let lunge = dread.lunge();
    let creep = dread.creep;
    let death_mode = dread.is_death_scare();

    // Kamera merceğinin tam önüne hizalanan yakın hedef: her boydaki iblisin yüzü ve pençeleri kadrajı doldurur.
    let dist = if death_mode { 1.32 } else { 1.52 };
    let face_target = table.camera + forward * dist;
    let lunge_dest = Vec3::new(face_target.x, face_target.y - head_h + 0.05, face_target.z);

    for (bob, mut transform) in &mut demons {
        let rest = bob.0 + Vec3::new(0.0, offset, creep);
        if comfort.calm {
            let calm_lunge = Vec3::new(0.0, 0.0, 0.42 * lunge);
            transform.translation = rest + calm_lunge;
            transform.rotation = Quat::IDENTITY;
            continue;
        }
        let eased = 1.0 - (1.0 - lunge).powi(3);
        let mut pos = rest.lerp(lunge_dest, eased);
        if lunge > 0.15 {
            let spasm = lunge * lunge * if death_mode { 0.045 } else { 0.032 };
            pos.x += (t * 73.0).sin() * spasm;
            pos.y += (t * 59.0).cos() * spasm * 0.7;
            let tilt = (t * 41.0).sin() * 0.11 * lunge;
            let pitch = 0.08 * lunge;
            transform.rotation = Quat::from_euler(EulerRot::YXZ, 0.0, pitch, tilt);
        } else {
            transform.rotation = Quat::IDENTITY;
        }
        transform.translation = pos;
    }
}

fn face_quat(table: &Table, key: &str, face: u32) -> Quat {
    let Some(die) = table.dice.get(key) else {
        return Quat::IDENTITY;
    };
    let index = face.saturating_sub(1) as usize;
    die.faces.get(index).copied().unwrap_or(Quat::IDENTITY)
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
