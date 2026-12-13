//! Arayüz: kemik, kurumuş kan, mum ışığı. Hallmark ret kapılarına göre kuruldu:
//! renk ve boşluk yalnız aşağıdaki token bloğunda; başlık yüzü Noto Serif
//! Display, gövde Noto Sans; orta noktalı meta dizileri ve uzun tire yok; her
//! bilgi ekranda bir kez; tuş ipuçları aynı zamanda dokunulabilir düğmedir
//! (Android'de klavye yok).
//!
//! Adrian Padros, Ablası için canını bile verir.

use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui::Pressed;
use bevy::ui_widgets::{observe, Activate, Button};
use pddl_rules::{Phase, ITEMS, POINTS_MAX, POINTS_PRICES, ROUNDS_TO_WIN, SKINS, TUTORIAL_STEPS};

use crate::horror::Comfort;
use crate::RunState;

// ---------------------------------------------------------------- tokenlar

/// Kemik: gövde metni. Arka plana karşı ~12:1.
const BONE: Color = Color::srgb(0.87, 0.80, 0.67);
/// Kül: ikincil metin. ~6:1.
const ASH: Color = Color::srgb(0.64, 0.58, 0.54);
/// Mum altını: sayılar ve ödüller.
const GOLD: Color = Color::srgb(0.90, 0.72, 0.36);
/// Elmas: inişler arası kalıcı meta para. Altından soğuk, kırıktan berrak.
const GEM: Color = Color::srgb(0.44, 0.78, 0.68);
/// Kan: yalnız büyük başlık ve dolu can. Büyük yazıda 3:1 üstü.
const BLOOD: Color = Color::srgb(0.86, 0.20, 0.14);
/// Kurumuş kan: kenar.
const SCAB: Color = Color::srgb(0.42, 0.09, 0.07);
/// Yüzeyler: saf siyah değil, kana çalan koyu.
const NIGHT: Color = Color::srgba(0.045, 0.018, 0.022, 0.88);
const NIGHT_SOFT: Color = Color::srgba(0.045, 0.018, 0.022, 0.62);
const FILL: Color = Color::srgb(0.13, 0.055, 0.05);
const FILL_HOT: Color = Color::srgb(0.24, 0.08, 0.065);
const FILL_DOWN: Color = Color::srgb(0.36, 0.10, 0.08);
/// Altını yetmeyen tüccar satırı: dolgu ve kenar birlikte söner.
const FILL_OFF: Color = Color::srgb(0.08, 0.05, 0.05);
const CLEAR: Color = Color::srgba(0.0, 0.0, 0.0, 0.0);

const S1: f32 = 4.0;
const S2: f32 = 8.0;
const S3: f32 = 12.0;
const S4: f32 = 16.0;
const S6: f32 = 24.0;
const S8: f32 = 32.0;
const RADIUS: f32 = 4.0;
/// Düzyazı satırı ~60 karakter.
const MEASURE: f32 = 560.0;

const T_SMALL: f32 = 15.0;
const T_BODY: f32 = 18.0;
const T_HEAD: f32 = 30.0;
const T_NUM: f32 = 34.0;
const T_TITLE: f32 = 96.0;

const PAGES: [(&str, &str); 5] = [
    (
        "Harabe",
        "Karşına çıkan iblisle zar düellosu. İki raunt alan kazanır. Beraberlik sayılmaz, zar yeniden atılır.",
    ),
    (
        "Zar",
        "Senin zarın hep d6. İblisin zarı büyür. Bonus, yüz oturduktan sonra eklenir: zarın üstü doğal yüz, alttaki sayı toplam. Mağazadan aldığın zar puanı da senin toplamına eklenir.",
    ),
    (
        "Can ve altın",
        "Üç canla başlarsın. Düello kaybı bir can götürür ve sıradaki iblis gelir. Kazanırsan ödül senin: doğal 6 ile kazanmak 1,5×, iblisin iki katını atmak 2× altın. Düşen iblis elmas da bırakır; elmas inişler arası kalır ve menüdeki mağazada harcanır.",
    ),
    (
        "Tüccar",
        "Atış beklerken ya da sonuçta tüccarı aç. Kan iksiri bir can, kara iksir tam can, yürek taşı azami canı artırır. Fiyatlar aşamayla artar.",
    ),
    (
        "İniş",
        "Her aşamada üç iblis. Aşama bitince ek altın gelir, sonraki aşama daha ağır zarlar getirir. Canın biterse iniş biter.",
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
    Shop,
    ShopBuy(u8),
    Donate,
    Close,
    Quit,
    Market,
    Calm,
}

#[derive(Component, Clone, Copy)]
struct Click(UiIntent);

#[derive(Resource)]
pub struct Fonts {
    regular: Handle<Font>,
    bold: Handle<Font>,
    display: Handle<Font>,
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
        display: assets.load("fonts/NotoSerifDisplay-Black.ttf"),
    });
    commands.insert_resource(HudGen { revision: 0 });
}

pub fn rebuild(
    mut commands: Commands,
    fonts: Option<Res<Fonts>>,
    run: Res<RunState>,
    comfort: Res<Comfort>,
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
        Phase::Menu => menu(&mut commands, root, &fonts, &run, comfort.calm),
        Phase::Tutorial => tutorial(&mut commands, root, &fonts, &run),
        Phase::Market => market(&mut commands, root, &fonts, &run),
        Phase::Shop => shop(&mut commands, root, &fonts, &run),
        Phase::Dead => dead(&mut commands, root, &fonts, &run.line),
        _ => play_hud(&mut commands, root, &fonts, &run),
    }
}

// ---------------------------------------------------------------- ekranlar

/// Menü: ad sahnenin üstünde çerçevesiz durur, düğmeler altta tek sütun.
fn menu(commands: &mut Commands, root: Entity, fonts: &Fonts, run: &RunState, calm: bool) {
    commands.entity(root).with_children(|parent| {
        parent
            .spawn(Node {
                position_type: PositionType::Absolute,
                top: percent(8),
                left: px(0.0),
                right: px(0.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                ..default()
            })
            .with_children(|lockup| {
                lockup.spawn(display(fonts, "PDDL", T_TITLE, BLOOD));
                lockup.spawn(text(fonts, "Padros' Demonic Dice Land", T_BODY + 4.0, BONE, true));
            });
        parent
            .spawn((
                BackgroundColor(NIGHT_SOFT),
                Node {
                    position_type: PositionType::Absolute,
                    bottom: percent(6),
                    left: percent(50),
                    margin: UiRect::left(px(-180.0)),
                    width: px(360.0),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Stretch,
                    row_gap: px(S2),
                    padding: UiRect::all(px(S4)),
                    border_radius: BorderRadius::all(px(RADIUS)),
                    ..default()
                },
            ))
            .with_children(|col| {
                col.spawn(prose(fonts, &run.line, ASH, true));
                col.spawn(text(
                    fonts,
                    format!("{} elmas, zar puanı {}", run.meta.gems, run.meta.points),
                    T_SMALL,
                    GEM,
                    true,
                ));
                col.spawn(button(fonts, Some("Space"), "İnişe başla", UiIntent::NewGame, true));
                col.spawn(button(fonts, Some("H"), "Nasıl oynanır", UiIntent::Help, false));
                col.spawn(button(fonts, Some("S"), "Mağaza", UiIntent::Shop, false));
                let calm_label = if calm { "Sakin mod: açık" } else { "Sakin mod: kapalı" };
                col.spawn(button(fonts, Some("R"), calm_label, UiIntent::Calm, false));
                col.spawn(button(fonts, Some("B"), "Bir kahve ısmarla", UiIntent::Donate, false));
                col.spawn(button(fonts, Some("Q"), "Çık", UiIntent::Quit, false));
                col.spawn(text(fonts, crate::DONATE_URL, T_SMALL - 2.0, ASH, false));
            });
    });
}

fn tutorial(commands: &mut Commands, root: Entity, fonts: &Fonts, run: &RunState) {
    let step = (run.tutorial_step as usize).min(PAGES.len() - 1);
    let (title, body) = PAGES[step];
    commands.entity(root).with_children(|parent| {
        parent
            .spawn((
                BackgroundColor(NIGHT),
                BorderColor::all(SCAB),
                Node {
                    position_type: PositionType::Absolute,
                    top: percent(14),
                    left: percent(50),
                    margin: UiRect::left(px(-(MEASURE / 2.0 + S8))),
                    width: px(MEASURE + 2.0 * S8),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(S4),
                    padding: UiRect::all(px(S8)),
                    border: UiRect::left(px(2.0)),
                    ..default()
                },
            ))
            .with_children(|panel| {
                panel.spawn(display(fonts, title, T_HEAD, BONE));
                panel.spawn(prose(fonts, body, BONE, false));
                panel.spawn(text(fonts, format!("Sayfa {} / {}", step + 1, PAGES.len()), T_SMALL, ASH, false));
                panel
                    .spawn(Node {
                        flex_direction: FlexDirection::Row,
                        column_gap: px(S3),
                        margin: UiRect::top(px(S2)),
                        ..default()
                    })
                    .with_children(|row| {
                        row.spawn(button(fonts, Some("Space"), "İleri", UiIntent::Primary, true));
                        row.spawn(button(fonts, Some("Esc"), "Atla", UiIntent::SkipTutorial, false));
                    });
            });
    });
}

/// Tüccar: altın bir kez (başlıkta), fiyat bir kez (satırda). Yetmeyen satır söner.
fn market(commands: &mut Commands, root: Entity, fonts: &Fonts, run: &RunState) {
    commands.entity(root).with_children(|parent| {
        parent
            .spawn((
                BackgroundColor(NIGHT),
                BorderColor::all(SCAB),
                Node {
                    position_type: PositionType::Absolute,
                    top: percent(10),
                    left: percent(50),
                    margin: UiRect::left(px(-300.0)),
                    width: px(600.0),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(S2),
                    padding: UiRect::all(px(S6)),
                    border: UiRect::left(px(2.0)),
                    ..default()
                },
            ))
            .with_children(|panel| {
                panel
                    .spawn(Node {
                        flex_direction: FlexDirection::Row,
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        margin: UiRect::bottom(px(S1)),
                        ..default()
                    })
                    .with_children(|row| {
                        row.spawn(display(fonts, "Tüccar", T_HEAD, BONE));
                        row.spawn(text(fonts, format!("{} altın", run.gold), T_BODY + 2.0, GOLD, true));
                    });
                panel.spawn(hearts(run.health, run.max_health));
                if !run.market_line.is_empty() {
                    panel.spawn(prose(fonts, &run.market_line, ASH, false));
                }
                for (index, item) in ITEMS.iter().enumerate() {
                    let price = pddl_rules::item_price(*item, run.stage);
                    let ok = run.gold >= price;
                    let price_text = if ok {
                        format!("{price} altın")
                    } else {
                        format!("{price} altın, yetmiyor")
                    };
                    panel.spawn(item_row(
                        fonts,
                        index,
                        item.name,
                        item.blurb,
                        &price_text,
                        ok,
                        UiIntent::Buy(index as u8),
                    ));
                }
                panel
                    .spawn(Node { margin: UiRect::top(px(S2)), ..default() })
                    .with_children(|row| {
                        row.spawn(button(fonts, Some("Esc"), "Kapat", UiIntent::Close, false));
                    });
            });
    });
}

/// Mağaza: elmas başlıkta bir kez; her satır bedelini ya da durumunu yazar.
/// Zar puanı üst satır, zar tasarımları ardından. Sahip olunan tasarım
/// "Ele al" olur, etkin olan "Etkin" diye söner.
fn shop(commands: &mut Commands, root: Entity, fonts: &Fonts, run: &RunState) {
    commands.entity(root).with_children(|parent| {
        parent
            .spawn((
                BackgroundColor(NIGHT),
                BorderColor::all(SCAB),
                Node {
                    position_type: PositionType::Absolute,
                    top: percent(10),
                    left: percent(50),
                    margin: UiRect::left(px(-300.0)),
                    width: px(600.0),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(S2),
                    padding: UiRect::all(px(S6)),
                    border: UiRect::left(px(2.0)),
                    ..default()
                },
            ))
            .with_children(|panel| {
                panel
                    .spawn(Node {
                        flex_direction: FlexDirection::Row,
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        margin: UiRect::bottom(px(S1)),
                        ..default()
                    })
                    .with_children(|row| {
                        row.spawn(display(fonts, "Mağaza", T_HEAD, BONE));
                        row.spawn(text(fonts, format!("{} elmas", run.meta.gems), T_BODY + 2.0, GEM, true));
                    });
                if !run.shop_line.is_empty() {
                    panel.spawn(prose(fonts, &run.shop_line, ASH, false));
                }
                let level = run.meta.points;
                let (blurb, price_text, ok) = if level >= POINTS_MAX {
                    (
                        format!("Atışına +{level}. Daha yükseği yok."),
                        "Tamamlandı".to_string(),
                        false,
                    )
                } else {
                    let price = POINTS_PRICES[level as usize];
                    (
                        format!("Atışına +{}. Şimdi +{}.", level + 1, level + 1),
                        format!("{price} elmas"),
                        run.meta.gems >= price,
                    )
                };
                panel.spawn(item_row(
                    fonts,
                    0,
                    "Zar Puanı",
                    &blurb,
                    &price_text,
                    ok,
                    UiIntent::ShopBuy(0),
                ));
                for (index, skin) in SKINS.iter().enumerate() {
                    let owned = run.meta.owned & (1u32 << index) != 0;
                    let active = run.meta.active == index as u8;
                    let (price_text, ok) = if active {
                        ("Etkin".to_string(), false)
                    } else if owned {
                        ("Ele al".to_string(), true)
                    } else {
                        (format!("{} elmas", skin.price), run.meta.gems >= skin.price)
                    };
                    panel.spawn(item_row(
                        fonts,
                        index + 1,
                        skin.name,
                        skin.blurb,
                        &price_text,
                        ok,
                        UiIntent::ShopBuy(index as u8 + 1),
                    ));
                }
                panel
                    .spawn(Node { margin: UiRect::top(px(S2)), ..default() })
                    .with_children(|row| {
                        row.spawn(button(fonts, Some("Esc"), "Kapat", UiIntent::Close, false));
                    });
            });
    });
}

fn dead(commands: &mut Commands, root: Entity, fonts: &Fonts, line: &str) {
    commands.entity(root).with_children(|parent| {
        parent
            .spawn((
                BackgroundColor(NIGHT),
                Node {
                    position_type: PositionType::Absolute,
                    bottom: px(0.0),
                    left: px(0.0),
                    right: px(0.0),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: px(S3),
                    padding: UiRect::axes(px(S6), px(S8)),
                    ..default()
                },
            ))
            .with_children(|band| {
                band.spawn(display(fonts, "İniş bitti", T_HEAD + 18.0, BLOOD));
                band.spawn(prose(fonts, line, BONE, true));
                band.spawn(button(fonts, Some("Space"), "Menüye dön", UiIntent::Primary, true));
            });
    });
}

/// Oyun: sol üstte iblis, sağ üstte sen (can, altın, aşama); altta sonuç ve eylemler.
fn play_hud(commands: &mut Commands, root: Entity, fonts: &Fonts, run: &RunState) {
    let foe = run.foe();
    let encounter = (run.encounter as u32 + 1).min(3);
    let (primary, intent) = match run.phase {
        Phase::Rolling => ("Atışı kes", UiIntent::CutRoll),
        Phase::Landed => ("Devam", UiIntent::Primary),
        Phase::StageCleared => ("Sonraki aşama", UiIntent::Primary),
        _ => ("Zar at", UiIntent::Primary),
    };
    let rolling = run.phase == Phase::Rolling;

    commands.entity(root).with_children(|parent| {
        // iblis: ad, kısa tanım, zar; kazandığı raunt işaretleri
        parent
            .spawn(Node {
                position_type: PositionType::Absolute,
                top: px(S6),
                left: px(S6),
                flex_direction: FlexDirection::Column,
                row_gap: px(S1),
                ..default()
            })
            .with_children(|col| {
                col.spawn(display(fonts, foe.name, T_HEAD, BONE));
                col.spawn(text(fonts, foe.blurb, T_SMALL, ASH, false));
                col.spawn(text(fonts, format!("Zarı {}", foe.label(run.stage)), T_BODY, GOLD, true));
                col.spawn(rounds(run.combat.enemy_rounds));
            });
        // oyuncu
        parent
            .spawn(Node {
                position_type: PositionType::Absolute,
                top: px(S6),
                right: px(S6),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::FlexEnd,
                row_gap: px(S1),
                ..default()
            })
            .with_children(|col| {
                col.spawn(hearts(run.health, run.max_health));
                col.spawn(text(fonts, format!("{} altın", run.gold), T_BODY, GOLD, true));
                col.spawn(text(fonts, format!("{} elmas", run.meta.gems), T_SMALL, GEM, true));
                col.spawn(text(fonts, format!("Aşama {}, iblis {} / 3", run.stage, encounter), T_SMALL, ASH, false));
                col.spawn(rounds(run.combat.player_rounds));
            });
        // sonuç ve eylemler: tek sıra, zarlar üstte açıkta kalsın
        let scores = faces(run, foe);
        parent
            .spawn((
                BackgroundColor(NIGHT_SOFT),
                Node {
                    position_type: PositionType::Absolute,
                    bottom: px(0.0),
                    left: px(0.0),
                    right: px(0.0),
                    flex_direction: FlexDirection::Row,
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    padding: UiRect::axes(px(S8), px(S4)),
                    ..default()
                },
            ))
            .with_children(|band| {
                band.spawn(Node { width: px(160.0), ..default() }).with_children(|slot| {
                    if let Some((player, _, player_detail, _)) = &scores {
                        score(slot, fonts, "Sen", *player, player_detail.clone());
                    }
                });
                band.spawn(Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: px(S2),
                    ..default()
                })
                .with_children(|mid| {
                    mid.spawn(prose(fonts, &run.line, BONE, true));
                    mid.spawn(Node {
                        flex_direction: FlexDirection::Row,
                        column_gap: px(S3),
                        ..default()
                    })
                    .with_children(|row| {
                        row.spawn(button(fonts, Some("Space"), primary, intent, true));
                        if !rolling {
                            row.spawn(button(fonts, Some("M"), "Tüccar", UiIntent::Market, false));
                        }
                    });
                });
                band.spawn(Node {
                    width: px(160.0),
                    justify_content: JustifyContent::FlexEnd,
                    ..default()
                })
                .with_children(|slot| {
                    if let Some((_, enemy, _, detail)) = scores.clone() {
                        score(slot, fonts, foe.name, enemy, detail);
                    }
                });
            });
    });
}

/// (oyuncu toplamı, iblis toplamı, oyuncu ayrıntısı, iblis ayrıntısı)
/// Zar puanı ve aşama bonusu yüz oturduktan sonra eklendiği için ayrı yazar.
fn faces(run: &RunState, foe: pddl_rules::Enemy) -> Option<(i32, i32, Option<String>, Option<String>)> {
    let player = run.combat.player_face?;
    let enemy = run.combat.enemy_face?;
    let bonus = foe.bonus_at(run.stage);
    let enemy_detail = (bonus > 0).then(|| format!("{enemy} + {bonus}"));
    let player_detail = (run.meta.points > 0).then(|| format!("{player} + {}", run.meta.points));
    Some((player as i32, run.combat.enemy_total, player_detail, enemy_detail))
}

// ---------------------------------------------------------------- parçalar

type Kids<'a> = bevy::ecs::hierarchy::ChildSpawnerCommands<'a>;

fn score(row: &mut Kids<'_>, fonts: &Fonts, who: &str, value: i32, detail: Option<String>) {
    row.spawn(Node {
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        ..default()
    })
    .with_children(|col| {
        col.spawn(text(fonts, who, T_SMALL, ASH, false));
        col.spawn((Text::new(value.to_string()), font(&fonts.display, T_NUM), TextColor(BONE)));
        if let Some(d) = detail {
            col.spawn(text(fonts, d, T_SMALL, ASH, false));
        }
    });
}

fn marks(count: u8, filled: u8, size: f32, round: bool, on: Color) -> impl Bundle {
    let list: Vec<_> = (0..count)
        .map(|i| {
            let full = i < filled;
            (
                Node {
                    width: px(size),
                    height: px(size),
                    border: UiRect::all(px(if round { 2.0 } else { 1.0 })),
                    border_radius: BorderRadius::all(px(if round { size / 2.0 } else { 0.0 })),
                    ..default()
                },
                BackgroundColor(if full { on } else { CLEAR }),
                BorderColor::all(if full { on } else { ASH }),
            )
        })
        .collect();
    (
        Node {
            flex_direction: FlexDirection::Row,
            column_gap: px(S1 + 2.0),
            ..default()
        },
        Children::spawn(SpawnIter(list.into_iter())),
    )
}

/// Düelloyu bitiren raunt sayısı kadar kare; kazanılanlar dolu.
fn rounds(won: u8) -> impl Bundle {
    marks(ROUNDS_TO_WIN, won, 10.0, false, GOLD)
}

fn hearts(health: u8, max: u8) -> impl Bundle {
    marks(max, health, 14.0, true, BLOOD)
}

fn font(handle: &Handle<Font>, size: f32) -> TextFont {
    TextFont {
        font: handle.clone().into(),
        font_size: FontSize::Px(size),
        ..default()
    }
}

fn display(fonts: &Fonts, value: impl Into<String>, size: f32, color: Color) -> impl Bundle {
    (
        Text::new(value.into()),
        font(&fonts.display, size),
        TextColor(color),
        TextLayout::no_wrap(),
    )
}

fn text(fonts: &Fonts, value: impl Into<String>, size: f32, color: Color, bold: bool) -> impl Bundle {
    (
        Text::new(value.into()),
        font(if bold { &fonts.bold } else { &fonts.regular }, size),
        TextColor(color),
    )
}

/// Düzyazı: satır ~60 karakterde kırılır.
fn prose(fonts: &Fonts, value: impl Into<String>, color: Color, centered: bool) -> impl Bundle {
    (
        Text::new(value.into()),
        font(&fonts.regular, T_BODY),
        TextColor(color),
        TextLayout::justify(if centered { Justify::Center } else { Justify::Left }),
        Node {
            max_width: px(MEASURE),
            ..default()
        },
    )
}

fn keycap(regular: Handle<Font>, key: String) -> impl Bundle {
    (
        Node {
            padding: UiRect::axes(px(S2 - 2.0), px(1.0)),
            border: UiRect::all(px(1.0)),
            border_radius: BorderRadius::all(px(3.0)),
            ..default()
        },
        BorderColor::all(ASH),
        children![(Text::new(key), font(&regular, T_SMALL - 2.0), TextColor(ASH))],
    )
}

/// Tuş rozeti + etiket. Tuş klavyede, düğme dokunmatikte aynı işi yapar.
fn button(fonts: &Fonts, key: Option<&str>, label: impl Into<String>, intent: UiIntent, main: bool) -> impl Bundle {
    let label = label.into();
    let caps: Vec<_> = key.map(|k| keycap(fonts.regular.clone(), k.to_string())).into_iter().collect();
    (
        Button,
        Click(intent),
        Hovered::default(),
        Node {
            min_width: px(if main { 200.0 } else { 150.0 }),
            min_height: px(48.0),
            padding: UiRect::axes(px(S4), px(S2)),
            column_gap: px(S3),
            border: UiRect::all(px(1.0)),
            border_radius: BorderRadius::all(px(RADIUS)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BackgroundColor(FILL),
        BorderColor::all(if main { BLOOD } else { SCAB }),
        Children::spawn((
            SpawnIter(caps.into_iter()),
            Spawn((
                Text::new(label),
                font(&fonts.bold, T_BODY),
                TextColor(BONE),
                TextLayout::no_wrap(),
            )),
        )),
        observe(on_click),
    )
}

/// Satır: tuş, ad ve tanım, sağda bedel ya da durum metni. Sönük satır
/// tepkisizdir; basılırsa kural katmanı neden alınamadığını yazar.
fn item_row(
    fonts: &Fonts,
    index: usize,
    name: &str,
    blurb: &str,
    price_text: &str,
    ok: bool,
    intent: UiIntent,
) -> impl Bundle {
    let (name_c, price_c, fill, edge) = if ok { (BONE, GOLD, FILL, SCAB) } else { (ASH, ASH, FILL_OFF, FILL_OFF) };
    (
        Button,
        Click(intent),
        Hovered::default(),
        Node {
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            column_gap: px(S4),
            padding: UiRect::axes(px(S4), px(S3)),
            border: UiRect::all(px(1.0)),
            border_radius: BorderRadius::all(px(RADIUS)),
            ..default()
        },
        BackgroundColor(fill),
        BorderColor::all(edge),
        Children::spawn((
            Spawn(keycap(fonts.regular.clone(), (index + 1).to_string())),
            Spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    flex_grow: 1.0,
                    row_gap: px(2.0),
                    ..default()
                },
                children![
                    (Text::new(name.to_string()), font(&fonts.bold, T_BODY), TextColor(name_c)),
                    (Text::new(blurb.to_string()), font(&fonts.regular, T_SMALL), TextColor(ASH)),
                ],
            )),
            Spawn((Text::new(price_text), font(&fonts.bold, T_BODY), TextColor(price_c))),
        )),
        observe(on_click),
    )
}

fn on_click(activate: On<Activate>, clicks: Query<&Click>, mut commands: Commands) {
    let Ok(click) = clicks.get(activate.entity) else {
        return;
    };
    commands.write_message(click.0);
}

/// Tek imleç sinyali: dolgu rengi. Sönük satırlar tepki vermez.
pub fn paint_buttons(
    mut buttons: Query<(&Hovered, Has<Pressed>, &BorderColor, &mut BackgroundColor), With<Button>>,
) {
    for (hovered, pressed, border, mut color) in &mut buttons {
        if border.top == FILL_OFF {
            continue;
        }
        *color = if pressed {
            FILL_DOWN.into()
        } else if hovered.get() {
            FILL_HOT.into()
        } else {
            FILL.into()
        };
    }
}

const _: () = assert!(PAGES.len() as u8 == TUTORIAL_STEPS);
