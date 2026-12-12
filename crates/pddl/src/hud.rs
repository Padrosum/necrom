//! Kemik ve kurumuş kan. Yazı Noto Sans; Türkçe harfler eksilmez.

use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui::Pressed;
use bevy::ui_widgets::{observe, Activate, Button};
use pddl_rules::{Phase, TUTORIAL_STEPS, ITEMS};

use crate::RunState;

const BONE: Color = Color::srgb(0.86, 0.78, 0.64);
const BLOOD: Color = Color::srgb(0.55, 0.10, 0.08);
const GOLD: Color = Color::srgb(0.86, 0.68, 0.32);
const ASH: Color = Color::srgb(0.62, 0.56, 0.52);
const BUTTON: Color = Color::srgb(0.14, 0.07, 0.06);
const BUTTON_HOT: Color = Color::srgb(0.28, 0.10, 0.08);
const BUTTON_DOWN: Color = Color::srgb(0.42, 0.12, 0.09);
const PANEL: Color = Color::srgba(0.05, 0.02, 0.025, 0.84);

const PAGES: [(&str, &str); 5] = [
    (
        "Harabe",
        "Karşına çıkan iblisle zar düellosu. İki raunt alan düelloyu kazanır. Beraberlik raunt saymaz, zar yeniden atılır.",
    ),
    (
        "Zar",
        "Senin zarın her zaman d6. Rakibin zarı büyür. Bonus, yüz oturduktan sonra eklenir. Zarın üstündeki rakam doğal yüzdür; toplam bilgi şeridindedir.",
    ),
    (
        "Can ve altın",
        "Üç canla başlarsın. Düelloyu kaybedince bir can gider ve o karşılaşma tükenir: aynı iblise kilitlenmezsin, sonraki gelir. İki raunt alırsan ödül altını senindir. Doğal 6 ile ezici olmayan galibiyet 1,5×, rakibin iki katı ve üstü 2× altın verir.",
    ),
    (
        "Tüccar",
        "Atış beklerken ya da sonuç ekranında M ile tüccar açılır. 1 kan iksiri, 2 kara iksir, 3 yürek taşı. Fiyatlar aşamayla artar. Esc kapatır.",
    ),
    (
        "İniş",
        "Her aşamada üç iblis vardır. Aşamayı bitirince ek altın gelir, sonraki aşama daha ağır zarlar getirir. Canın sıfırsa iniş biter.",
    ),
];

#[derive(Clone, Copy, Message)]
pub enum UiIntent {
    NewGame,
    Help,
    Primary,
    CutRoll,
    SkipTutorial,
    Buy(u8),
    Close,
    Quit,
    Market,
}

#[derive(Component, Clone, Copy)]
struct Click(UiIntent);

#[derive(Resource)]
pub struct Fonts {
    regular: Handle<Font>,
    bold: Handle<Font>,
}

#[derive(Resource)]
pub(crate) struct HudGen {
    revision: u64,
}

#[derive(Component)]
pub(crate) struct HudRoot;

pub fn load_fonts(mut commands: Commands, assets: Res<AssetServer>) {
    commands.insert_resource(Fonts {
        regular: assets.load("fonts/NotoSans-Regular.ttf"),
        bold: assets.load("fonts/NotoSans-Bold.ttf"),
    });
    commands.insert_resource(HudGen { revision: 0 });
}

pub fn rebuild(
    mut commands: Commands,
    fonts: Option<Res<Fonts>>,
    run: Res<RunState>,
    mut drawn: ResMut<HudGen>,
    roots: Query<Entity, With<HudRoot>>,
) {
    let Some(fonts) = fonts else {
        return;
    };
    if drawn.revision == run.revision {
        return;
    }
    for entity in &roots {
        commands.entity(entity).despawn();
    }
    drawn.revision = run.revision;

    let root = commands
        .spawn((
            HudRoot,
            Node {
                width: percent(100),
                height: percent(100),
                ..default()
            },
            Pickable {
                should_block_lower: false,
                is_hoverable: false,
            },
        ))
        .id();

    match run.phase {
        Phase::Menu => menu(&mut commands, root, &fonts, &run.line),
        Phase::Tutorial => tutorial(&mut commands, root, &fonts, &run),
        Phase::Market => market(&mut commands, root, &fonts, &run),
        Phase::Dead => dead(&mut commands, root, &fonts, &run.line),
        _ => play_hud(&mut commands, root, &fonts, &run),
    }
}

fn menu(commands: &mut Commands, root: Entity, fonts: &Fonts, line: &str) {
    commands.entity(root).with_children(|parent| {
        parent
            .spawn((
                panel(),
                Node {
                    position_type: PositionType::Absolute,
                    top: percent(18),
                    left: percent(22),
                    right: percent(22),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: px(14),
                    padding: UiRect::all(px(28)),
                    border: UiRect::all(px(1)),
                    border_radius: BorderRadius::all(px(8)),
                    ..default()
                },
            ))
            .with_children(|panel| {
                panel.spawn(text(fonts, "Padros' Demonic Dice Land", 36.0, BONE, true));
                panel.spawn(text(fonts, "PDDL", 16.0, GOLD, true));
                panel.spawn(text(fonts, line, 18.0, ASH, false));
                panel.spawn(button(fonts, "İnişe başla", UiIntent::NewGame));
                panel.spawn(button(fonts, "Nasıl oynanır", UiIntent::Help));
                panel.spawn(button(fonts, "Çık", UiIntent::Quit));
                panel.spawn(text(fonts, "Space iniş  ·  Q çık", 14.0, ASH, false));
            });
    });
}

fn tutorial(commands: &mut Commands, root: Entity, fonts: &Fonts, run: &RunState) {
    let step = (run.tutorial_step as usize).min(PAGES.len() - 1);
    let (title, body) = PAGES[step];
    commands.entity(root).with_children(|parent| {
        parent
            .spawn((
                panel(),
                Node {
                    position_type: PositionType::Absolute,
                    top: percent(16),
                    left: percent(16),
                    right: percent(16),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(12),
                    padding: UiRect::axes(px(28), px(24)),
                    border: UiRect::all(px(1)),
                    border_radius: BorderRadius::all(px(8)),
                    ..default()
                },
            ))
            .with_children(|panel| {
                panel.spawn(text(
                    fonts,
                    format!("{}  ·  {}/{}", title, step + 1, PAGES.len()),
                    26.0,
                    GOLD,
                    true,
                ));
                panel.spawn(text(fonts, body, 18.0, BONE, false));
                panel.spawn(button(fonts, "İleri", UiIntent::Primary));
                panel.spawn(button(fonts, "Atla", UiIntent::SkipTutorial));
                panel.spawn(text(fonts, "Space ileri  ·  Esc atla", 14.0, ASH, false));
            });
    });
}

fn market(commands: &mut Commands, root: Entity, fonts: &Fonts, run: &RunState) {
    commands.entity(root).with_children(|parent| {
        parent
            .spawn((
                panel(),
                Node {
                    position_type: PositionType::Absolute,
                    top: percent(12),
                    left: percent(18),
                    right: percent(18),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(10),
                    padding: UiRect::all(px(24)),
                    border: UiRect::all(px(1)),
                    border_radius: BorderRadius::all(px(8)),
                    ..default()
                },
            ))
            .with_children(|panel| {
                panel.spawn(text(fonts, "Tüccar", 28.0, GOLD, true));
                panel.spawn(text(
                    fonts,
                    format!("{} altın  ·  can {}/{}", run.gold, run.health, run.max_health),
                    16.0,
                    BONE,
                    false,
                ));
                panel.spawn(text(fonts, &run.market_line, 16.0, ASH, false));
                for (index, item) in ITEMS.iter().enumerate() {
                    let price = pddl_rules::item_price(*item, run.stage);
                    let key = index + 1;
                    panel.spawn(button(
                        fonts,
                        format!("{key}  {} — {price} altın", item.name),
                        UiIntent::Buy(index as u8),
                    ));
                    panel.spawn(text(fonts, item.blurb, 14.0, ASH, false));
                }
                panel.spawn(button(fonts, "Kapat", UiIntent::Close));
                panel.spawn(text(fonts, "1 2 3 al  ·  Esc kapat", 14.0, ASH, false));
            });
    });
}

fn dead(commands: &mut Commands, root: Entity, fonts: &Fonts, line: &str) {
    commands.entity(root).with_children(|parent| {
        parent
            .spawn((
                panel(),
                Node {
                    position_type: PositionType::Absolute,
                    bottom: px(80),
                    left: percent(18),
                    right: percent(18),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: px(12),
                    padding: UiRect::all(px(24)),
                    border: UiRect::all(px(1)),
                    border_radius: BorderRadius::all(px(8)),
                    ..default()
                },
            ))
            .with_children(|panel| {
                panel.spawn(text(fonts, "İniş bitti", 28.0, BLOOD, true));
                panel.spawn(text(fonts, line, 18.0, BONE, false));
                panel.spawn(button(fonts, "Menü", UiIntent::Primary));
                panel.spawn(text(fonts, "Space menü", 14.0, ASH, false));
            });
    });
}

fn play_hud(commands: &mut Commands, root: Entity, fonts: &Fonts, run: &RunState) {
    let foe = run.foe();
    let encounter = (run.encounter as u32 + 1).min(3);
    let header = format!(
        "Aşama {}  ·  {}/3    {}  {}",
        run.stage,
        encounter,
        foe.name,
        foe.label(run.stage)
    );
    let score = format!(
        "Raunt {}–{}    {} altın",
        run.combat.player_rounds, run.combat.enemy_rounds, run.gold
    );
    let faces = face_line(run, foe);
    let hint = match run.phase {
        Phase::Rolling => "Space atışı keser",
        Phase::Landed => "Space devam  ·  M tüccar",
        Phase::StageCleared => "Space sonraki aşama  ·  M tüccar",
        _ => "Space zar at  ·  M tüccar",
    };

    commands.entity(root).with_children(|parent| {
        parent
            .spawn(Node {
                position_type: PositionType::Absolute,
                top: px(16),
                left: px(22),
                right: px(22),
                flex_direction: FlexDirection::Column,
                row_gap: px(4),
                ..default()
            })
            .with_children(|bar| {
                bar.spawn(Node {
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: px(12),
                    ..default()
                })
                .with_children(|row| {
                    spawn_hearts(row, run.health, run.max_health);
                    row.spawn(text(fonts, header, 20.0, BONE, true));
                });
                bar.spawn(text(fonts, score, 16.0, GOLD, false));
            });
        parent
            .spawn(Node {
                position_type: PositionType::Absolute,
                bottom: px(28),
                left: percent(10),
                right: percent(10),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: px(6),
                ..default()
            })
            .with_children(|bar| {
                if let Some(faces) = faces {
                    bar.spawn(text(fonts, faces, 18.0, GOLD, true));
                }
                bar.spawn(text(fonts, &run.line, 18.0, BONE, false));
                bar.spawn(text(fonts, hint, 14.0, ASH, false));
            });
    });
}

fn face_line(run: &RunState, foe: pddl_rules::Enemy) -> Option<String> {
    let player = run.combat.player_face?;
    let enemy = run.combat.enemy_face?;
    let bonus = foe.bonus_at(run.stage);
    let enemy_text = if bonus > 0 {
        format!("{enemy}+{bonus} = {}", run.combat.enemy_total)
    } else {
        format!("{enemy}")
    };
    Some(format!(
        "Sen {player}    ·    {} {enemy_text}",
        foe.name
    ))
}

fn spawn_hearts(row: &mut bevy::ecs::hierarchy::ChildSpawnerCommands<'_>, health: u8, max: u8) {
    row.spawn(Node {
        flex_direction: FlexDirection::Row,
        align_items: AlignItems::Center,
        column_gap: px(5),
        ..default()
    })
    .with_children(|hearts| {
        for index in 0..max {
            let filled = index < health;
            hearts.spawn((
                Node {
                    width: px(12),
                    height: px(12),
                    border: UiRect::all(px(2)),
                    border_radius: BorderRadius::all(px(6)),
                    ..default()
                },
                BackgroundColor(if filled {
                    BLOOD
                } else {
                    Color::srgba(0.0, 0.0, 0.0, 0.0)
                }),
                BorderColor::all(if filled { BLOOD } else { ASH }),
            ));
        }
    });
}

fn panel() -> (BackgroundColor, BorderColor) {
    (BackgroundColor(PANEL), BorderColor::all(BLOOD))
}

fn text(fonts: &Fonts, value: impl Into<String>, size: f32, color: Color, bold: bool) -> impl Bundle {
    (
        Text::new(value.into()),
        TextFont {
            font: if bold {
                fonts.bold.clone().into()
            } else {
                fonts.regular.clone().into()
            },
            font_size: FontSize::Px(size),
            ..default()
        },
        TextColor(color),
        Node {
            max_width: px(720),
            ..default()
        },
    )
}

fn button(fonts: &Fonts, label: impl Into<String>, intent: UiIntent) -> impl Bundle {
    let label = label.into();
    let bold = fonts.bold.clone();
    (
        Button,
        Click(intent),
        Hovered::default(),
        Node {
            min_width: px(280),
            height: px(48),
            padding: UiRect::horizontal(px(18)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(6)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BackgroundColor(BUTTON),
        BorderColor::all(BLOOD),
        children![(
            Text::new(label),
            TextFont {
                font: bold.into(),
                font_size: FontSize::Px(18.0),
                ..default()
            },
            TextColor(BONE),
        )],
        observe(on_click),
    )
}

fn on_click(activate: On<Activate>, clicks: Query<&Click>, mut commands: Commands) {
    let Ok(click) = clicks.get(activate.entity) else {
        return;
    };
    commands.write_message(click.0);
}

pub fn paint_buttons(
    mut buttons: Query<(&Hovered, Has<Pressed>, &mut BackgroundColor), With<Button>>,
) {
    for (hovered, pressed, mut color) in &mut buttons {
        *color = if pressed {
            BUTTON_DOWN.into()
        } else if hovered.get() {
            BUTTON_HOT.into()
        } else {
            BUTTON.into()
        };
    }
}

const _: () = assert!(PAGES.len() as u8 == TUTORIAL_STEPS);
