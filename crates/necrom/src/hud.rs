//! Arayüz: kemik, kurumuş kan, mum altını ve soğuk elmas.
//! Hallmark anti-slop disiplininde kuruldu: tek token paleti, Noto Serif Display
//! başlık + Noto Sans gövde, orta noktalı meta dizileri ve uzun tire yok, her
//! bilgi ekranda bir kez, klavye tuşları ile dokunmatik düğmeler bire bir eşit.
//!
//! Adrian Padros, Ablası için canını bile verir.

use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui::Pressed;
use bevy::ui_widgets::{observe, Activate, Button};
use necrom_rules::{
    GemDrop, Outcome, Phase, GREED_MAX, GREED_PRICES, ITEMS, MAX_HEALTH_CAP, POINTS_MAX,
    POINTS_PRICES, ROUNDS_TO_WIN, SKINS, TUTORIAL_STEPS,
};

use crate::horror::{Comfort, Dread};
use crate::RunState;

// ---------------------------------------------------------------- tokenlar

/// Kemik: ana metin. Arka plana karşı yüksek okunurluk.
const BONE: Color = Color::srgb(0.90, 0.84, 0.72);
/// Kül: ikincil metin.
const ASH: Color = Color::srgb(0.64, 0.58, 0.54);
/// Soluk kül: dipnotlar ve kapalı satırlar.
const DIM: Color = Color::srgb(0.42, 0.37, 0.35);
/// Mum altını: altın, iblis zarı ve galibiyet vurgusu.
const GOLD: Color = Color::srgb(0.92, 0.74, 0.38);
const GOLD_DIM: Color = Color::srgb(0.46, 0.35, 0.16);
/// Elmas: kalıcı meta para, elmas kırma ve mağaza vurgusu.
const GEM: Color = Color::srgb(0.42, 0.85, 0.75);
const GEM_DIM: Color = Color::srgb(0.16, 0.40, 0.35);
/// Kan: başlık, dolu can, kan bahsi ve tehlike.
const BLOOD: Color = Color::srgb(0.86, 0.18, 0.14);
const SCAB: Color = Color::srgb(0.38, 0.08, 0.07);
const SCAB_BRIGHT: Color = Color::srgb(0.62, 0.14, 0.11);

/// Yüzeyler: saf siyah değil, kana çalan obsidyen.
const OBSIDIAN: Color = Color::srgba(0.036, 0.015, 0.019, 0.92);
const VEIL: Color = Color::srgba(0.036, 0.015, 0.019, 0.78);
const CHIP_BG: Color = Color::srgba(0.10, 0.045, 0.042, 0.92);
const HAIRLINE: Color = Color::srgba(0.42, 0.14, 0.12, 0.45);
const CLEAR: Color = Color::srgba(0.0, 0.0, 0.0, 0.0);

/// Düğme dolgu durumları (normal / hover / basılı).
const FILL: Color = Color::srgb(0.11, 0.045, 0.045);
const FILL_HOT: Color = Color::srgb(0.20, 0.072, 0.064);
const FILL_DOWN: Color = Color::srgb(0.31, 0.095, 0.080);

const HERO_FILL: Color = Color::srgb(0.26, 0.055, 0.048);
const HERO_HOT: Color = Color::srgb(0.38, 0.085, 0.068);
const HERO_DOWN: Color = Color::srgb(0.50, 0.11, 0.085);

const GEM_FILL: Color = Color::srgb(0.055, 0.15, 0.135);
const GEM_HOT: Color = Color::srgb(0.09, 0.23, 0.205);
const GEM_DOWN: Color = Color::srgb(0.13, 0.31, 0.27);

const PACT_FILL: Color = Color::srgb(0.34, 0.045, 0.045);
const PACT_HOT: Color = Color::srgb(0.46, 0.07, 0.06);
const PACT_DOWN: Color = Color::srgb(0.56, 0.09, 0.075);

const FILL_OFF: Color = Color::srgb(0.065, 0.04, 0.042);

const S1: f32 = 4.0;
const S2: f32 = 8.0;
const S3: f32 = 12.0;
const S4: f32 = 16.0;
const S5: f32 = 20.0;
const S6: f32 = 24.0;
const S8: f32 = 32.0;
const RADIUS: f32 = 3.0;
const MEASURE: f32 = 560.0;

const T_MICRO: f32 = 13.0;
const T_SMALL: f32 = 15.0;
const T_BODY: f32 = 17.0;
const T_SUB: f32 = 20.0;
const T_HEAD: f32 = 28.0;
const T_NUM: f32 = 36.0;
const T_TITLE: f32 = 84.0;

const PAGES: [(&str, &str); 5] = [
    (
        "Harabe",
        "Karşına çıkan iblisle zar düellosu. İki raunt alan kazanır. Beraberlik sayılmaz, zar yeniden atılır. Her aşamada üç iblis vardır.",
    ),
    (
        "Zar ve Puan",
        "Senin zarın hep d6, iblisin zarı aşamayla büyür. Bonus yüz oturduktan sonra eklenir: masadaki zar doğal yüzü, alttaki büyük sayı toplamı gösterir. Mağazadan aldığın zar puanı senin toplamına eklenir.",
    ),
    (
        "Elmas ve Kan Bahsi",
        "Düşen her iblis değişken miktarda elmas bırakır. Üstün atış (1,5× / 2×), galibiyet serisi ve aşama sonu sandığı ek elmas verir. İlk atıştan önce Kan Bahsi açarsan iblis +1 alır ama kazanırsan hem altın hem elmas ikiye katlanır.",
    ),
    (
        "Elmas Kırma",
        "Bir raundu ya da ölümcül olmayan bir düelloyu kaybettiğinde elmas kırıp zarları yeniden attırabilirsin. Bu hamle o kaybı geri alır, ama iniş boyunca her kullanımda elmas bedeli artar.",
    ),
    (
        "Tüccar ve Mağaza",
        "İniş sırasında altınını Tüccar'da can ve yürek taşına harcarsın. İnişler arası saklanan elmaslarınla Mağaza'dan kalıcı zar puanı, elmas kesesi ve yeni zar tasarımları açarsın.",
    ),
];

#[derive(Clone, Copy, Message)]
pub enum UiIntent {
    NewGame,
    Restart,
    ToMenu,
    Help,
    Primary,
    CutRoll,
    SkipTutorial,
    TogglePact,
    ShatterReroll,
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

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(crate) enum BtnStyle {
    Normal,
    Primary,
    Gem,
    Pact,
    Off,
}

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
    dread: Res<Dread>,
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

    let initial_vis = if dread.hide_hud() {
        Visibility::Hidden
    } else {
        Visibility::Inherited
    };

    let root = commands
        .spawn((
            HudRoot,
            initial_vis,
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
        Phase::Dead => dead(&mut commands, root, &fonts, &run),
        _ => play_hud(&mut commands, root, &fonts, &run),
    }
}

/// Jumpscare'in en şiddetli anında arayüzü tamamen gizler; iblis yüzü temiz görünür.
pub fn sync_scare_visibility(
    dread: Res<Dread>,
    mut roots: Query<&mut Visibility, With<HudRoot>>,
) {
    let want = if dread.hide_hud() {
        Visibility::Hidden
    } else {
        Visibility::Inherited
    };
    for mut vis in &mut roots {
        if *vis != want {
            *vis = want;
        }
    }
}

// ---------------------------------------------------------------- ekranlar

/// Ana Menü: sol sütun sunak şeridi. Merkez ve sağdaki 3B iblis ile zarlar tamamen açık kalır.
fn menu(commands: &mut Commands, root: Entity, fonts: &Fonts, run: &RunState, calm: bool) {
    let skin = run.meta.active_skin_info();
    let mut perk_parts = Vec::new();
    if run.meta.points > 0 {
        perk_parts.push(format!("Zar +{}", run.meta.points));
    }
    if run.meta.greed > 0 {
        perk_parts.push(format!("Kese +{}", run.meta.greed));
    }
    let loadout = if perk_parts.is_empty() {
        skin.name.to_string()
    } else {
        format!("{} ({})", skin.name, perk_parts.join(", "))
    };

    commands.entity(root).with_children(|parent| {
        parent
            .spawn((
                BackgroundColor(OBSIDIAN),
                BorderColor::all(BLOOD),
                Node {
                    position_type: PositionType::Absolute,
                    top: px(36.0),
                    bottom: px(36.0),
                    left: px(40.0),
                    width: px(396.0),
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::SpaceBetween,
                    padding: UiRect::all(px(S6)),
                    border: UiRect::left(px(3.0)),
                    ..default()
                },
            ))
            .with_children(|rail| {
                // Üst: başlık kilidi ve kalıcı kasa özeti
                rail.spawn(Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: px(S2),
                    ..default()
                })
                .with_children(|top| {
                    top.spawn(display(fonts, "NECROM", T_TITLE, BLOOD));
                    top.spawn(text(fonts, "Korku zar düellosu", T_SUB, BONE, true));
                    top.spawn(prose(fonts, &run.line, ASH, false));

                    // Kalıcı elmas ve zar durumu şeridi
                    top.spawn((
                        BackgroundColor(CHIP_BG),
                        BorderColor::all(GEM_DIM),
                        Node {
                            margin: UiRect::top(px(S3)),
                            padding: UiRect::axes(px(S3), px(S3)),
                            border: UiRect::left(px(2.0)),
                            flex_direction: FlexDirection::Row,
                            justify_content: JustifyContent::SpaceBetween,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                    ))
                    .with_children(|vault| {
                        vault.spawn(text(fonts, format!("{} elmas", run.meta.gems), T_BODY, GEM, true));
                        vault.spawn(text(fonts, loadout, T_SMALL, BONE, false));
                    });
                });

                // Orta: ana eylem yığını
                rail.spawn(Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Stretch,
                    row_gap: px(S2 + 2.0),
                    ..default()
                })
                .with_children(|nav| {
                    nav.spawn(styled_button(
                        fonts,
                        Some("Space"),
                        "İnişe başla",
                        UiIntent::NewGame,
                        BtnStyle::Primary,
                        true,
                    ));
                    nav.spawn(styled_button(
                        fonts,
                        Some("S"),
                        "Mağaza",
                        UiIntent::Shop,
                        BtnStyle::Gem,
                        false,
                    ));
                    nav.spawn(styled_button(
                        fonts,
                        Some("H"),
                        "Nasıl oynanır",
                        UiIntent::Help,
                        BtnStyle::Normal,
                        false,
                    ));
                    let calm_label = if calm { "Sakin mod: açık" } else { "Sakin mod: kapalı" };
                    nav.spawn(styled_button(
                        fonts,
                        Some("R"),
                        calm_label,
                        UiIntent::Calm,
                        BtnStyle::Normal,
                        false,
                    ));
                });

                // Alt: destek ve çıkış yan yana + sade bağlantı
                rail.spawn(Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: px(S2),
                    ..default()
                })
                .with_children(|foot| {
                    foot.spawn(hairline());
                    foot.spawn(Node {
                        flex_direction: FlexDirection::Row,
                        column_gap: px(S2),
                        ..default()
                    })
                    .with_children(|row| {
                        row.spawn(compact_button(fonts, Some("B"), "Destek ol", UiIntent::Donate));
                        row.spawn(compact_button(fonts, Some("Q"), "Çık", UiIntent::Quit));
                    });
                    foot.spawn(text(fonts, crate::DONATE_URL, T_MICRO, DIM, false));
                });
            });
    });
}

fn tutorial(commands: &mut Commands, root: Entity, fonts: &Fonts, run: &RunState) {
    let step = (run.tutorial_step as usize).min(PAGES.len() - 1);
    let (title, body) = PAGES[step];
    commands.entity(root).with_children(|parent| {
        parent
            .spawn((
                BackgroundColor(OBSIDIAN),
                BorderColor::all(SCAB_BRIGHT),
                Node {
                    position_type: PositionType::Absolute,
                    top: percent(14),
                    left: percent(50),
                    margin: UiRect::left(px(-(MEASURE / 2.0 + S8))),
                    width: px(MEASURE + 2.0 * S8),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(S4),
                    padding: UiRect::all(px(S8)),
                    border: UiRect::left(px(3.0)),
                    ..default()
                },
            ))
            .with_children(|panel| {
                panel
                    .spawn(Node {
                        flex_direction: FlexDirection::Row,
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        ..default()
                    })
                    .with_children(|head| {
                        head.spawn(display(fonts, title, T_HEAD, BONE));
                        head.spawn(marks(PAGES.len() as u8, step as u8 + 1, 9.0, false, BLOOD));
                    });
                panel.spawn(hairline());
                panel.spawn(prose(fonts, body, BONE, false));
                panel
                    .spawn(Node {
                        flex_direction: FlexDirection::Row,
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        margin: UiRect::top(px(S2)),
                        ..default()
                    })
                    .with_children(|row| {
                        row.spawn(Node {
                            flex_direction: FlexDirection::Row,
                            column_gap: px(S3),
                            ..default()
                        })
                        .with_children(|btns| {
                            let next_label = if step + 1 >= PAGES.len() { "Bitir" } else { "İleri" };
                            btns.spawn(styled_button(
                                fonts,
                                Some("Space"),
                                next_label,
                                UiIntent::Primary,
                                BtnStyle::Primary,
                                false,
                            ));
                            btns.spawn(styled_button(
                                fonts,
                                Some("Esc"),
                                "Atla",
                                UiIntent::SkipTutorial,
                                BtnStyle::Normal,
                                false,
                            ));
                        });
                        row.spawn(text(
                            fonts,
                            format!("{} / {}", step + 1, PAGES.len()),
                            T_SMALL,
                            ASH,
                            false,
                        ));
                    });
            });
    });
}

/// Tüccar: iniş içi altın tezgâhı. Sıcak altın vurgu çizgisi.
fn market(commands: &mut Commands, root: Entity, fonts: &Fonts, run: &RunState) {
    commands.entity(root).with_children(|parent| {
        parent
            .spawn((
                BackgroundColor(OBSIDIAN),
                BorderColor::all(GOLD),
                Node {
                    position_type: PositionType::Absolute,
                    top: percent(10),
                    left: percent(50),
                    margin: UiRect::left(px(-320.0)),
                    width: px(640.0),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(S3),
                    padding: UiRect::all(px(S6)),
                    border: UiRect::left(px(3.0)),
                    ..default()
                },
            ))
            .with_children(|panel| {
                panel
                    .spawn(Node {
                        flex_direction: FlexDirection::Row,
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        ..default()
                    })
                    .with_children(|row| {
                        row.spawn(Node {
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            column_gap: px(S4),
                            ..default()
                        })
                        .with_children(|left| {
                            left.spawn(display(fonts, "Tüccar", T_HEAD + 4.0, BONE));
                            left.spawn(hearts(run.health, run.max_health));
                        });
                        row.spawn(text(fonts, format!("{} altın", run.gold), T_SUB + 2.0, GOLD, true));
                    });
                panel.spawn(hairline());
                let note = if run.market_line.is_empty() {
                    format!("Aşama {} fiyatları. Altınını harca, ayakta kal.", run.stage)
                } else {
                    run.market_line.clone()
                };
                panel.spawn(prose(fonts, note, ASH, false));
                for (index, item) in ITEMS.iter().enumerate() {
                    let price = necrom_rules::item_price(*item, run.stage);
                    let blocked = match item.id {
                        necrom_rules::ItemId::Blood | necrom_rules::ItemId::Elixir => run.health >= run.max_health,
                        necrom_rules::ItemId::Heart => run.max_health >= MAX_HEALTH_CAP,
                    };
                    let ok = run.gold >= price && !blocked;
                    let price_text = if blocked {
                        "Dolu".to_string()
                    } else if run.gold >= price {
                        format!("{price} altın")
                    } else {
                        format!("{price} altın (yetmiyor)")
                    };
                    panel.spawn(item_row(
                        fonts,
                        index,
                        item.name,
                        item.blurb,
                        &price_text,
                        if ok { GOLD } else { DIM },
                        if ok { BtnStyle::Normal } else { BtnStyle::Off },
                        UiIntent::Buy(index as u8),
                    ));
                }
                panel
                    .spawn(Node { margin: UiRect::top(px(S2)), ..default() })
                    .with_children(|row| {
                        row.spawn(styled_button(
                            fonts,
                            Some("Esc"),
                            "Kapat",
                            UiIntent::Close,
                            BtnStyle::Normal,
                            false,
                        ));
                    });
            });
    });
}

/// Mağaza: soğuk elmas sandığı. Üstte 2 kalıcı güç yan yana, altta 5 zar tasarımı.
fn shop(commands: &mut Commands, root: Entity, fonts: &Fonts, run: &RunState) {
    commands.entity(root).with_children(|parent| {
        parent
            .spawn((
                BackgroundColor(OBSIDIAN),
                BorderColor::all(GEM),
                Node {
                    position_type: PositionType::Absolute,
                    top: percent(5),
                    left: percent(50),
                    margin: UiRect::left(px(-380.0)),
                    width: px(760.0),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(S3),
                    padding: UiRect::all(px(S6)),
                    border: UiRect::left(px(3.0)),
                    ..default()
                },
            ))
            .with_children(|panel| {
                // Başlık
                panel
                    .spawn(Node {
                        flex_direction: FlexDirection::Row,
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        ..default()
                    })
                    .with_children(|row| {
                        row.spawn(display(fonts, "Mağaza", T_HEAD + 4.0, BONE));
                        row.spawn(text(fonts, format!("{} elmas", run.meta.gems), T_SUB + 2.0, GEM, true));
                    });
                panel.spawn(hairline());
                if !run.shop_line.is_empty() {
                    panel.spawn(prose(fonts, &run.shop_line, ASH, false));
                }

                // Bölüm 1: Kalıcı güçler (yan yana iki kart)
                panel.spawn(text(fonts, "KALICI GÜÇLER", T_MICRO, GEM, true));
                panel
                    .spawn(Node {
                        flex_direction: FlexDirection::Row,
                        column_gap: px(S3),
                        ..default()
                    })
                    .with_children(|grid| {
                        let pts = run.meta.points;
                        let (pts_blurb, pts_price, pts_ok) = if pts >= POINTS_MAX {
                            (
                                format!("Atışına kalıcı +{pts} ekler."),
                                "Tamamlandı".to_string(),
                                false,
                            )
                        } else {
                            let price = POINTS_PRICES[pts as usize];
                            (
                                format!("Şimdi +{pts}, sonraki +{}.", pts + 1),
                                format!("{price} elmas"),
                                run.meta.gems >= price,
                            )
                        };
                        grid.spawn(upgrade_card(
                            fonts,
                            1,
                            "Zar Puanı",
                            &pts_blurb,
                            &pts_price,
                            pts,
                            POINTS_MAX,
                            pts_ok,
                            UiIntent::ShopBuy(0),
                        ));

                        let grd = run.meta.greed;
                        let (grd_blurb, grd_price, grd_ok) = if grd >= GREED_MAX {
                            (
                                format!("Her iblisten +{grd} ek elmas."),
                                "Tamamlandı".to_string(),
                                false,
                            )
                        } else {
                            let price = GREED_PRICES[grd as usize];
                            (
                                format!("Şimdi +{grd}, sonraki +{} elmas.", grd + 1),
                                format!("{price} elmas"),
                                run.meta.gems >= price,
                            )
                        };
                        grid.spawn(upgrade_card(
                            fonts,
                            2,
                            "Elmas Kesesi",
                            &grd_blurb,
                            &grd_price,
                            grd,
                            GREED_MAX,
                            grd_ok,
                            UiIntent::ShopBuy(1),
                        ));
                    });

                // Bölüm 2: Zar tasarımları
                panel.spawn(Node {
                    margin: UiRect::top(px(S1)),
                    ..default()
                })
                .with_children(|hdr| {
                    hdr.spawn(text(fonts, "ZAR TASARIMLARI", T_MICRO, ASH, true));
                });

                panel
                    .spawn(Node {
                        flex_direction: FlexDirection::Column,
                        row_gap: px(S2 - 2.0),
                        ..default()
                    })
                    .with_children(|list| {
                        for (index, skin) in SKINS.iter().enumerate() {
                            let owned = run.meta.owned & (1u32 << index) != 0;
                            let active = run.meta.active == index as u8;
                            let (price_text, price_color, style) = if active {
                                ("Etkin".to_string(), GEM, BtnStyle::Off)
                            } else if owned {
                                ("Ele al".to_string(), BONE, BtnStyle::Normal)
                            } else if run.meta.gems >= skin.price {
                                (format!("{} elmas", skin.price), GEM, BtnStyle::Gem)
                            } else {
                                (format!("{} elmas", skin.price), DIM, BtnStyle::Off)
                            };
                            list.spawn(item_row(
                                fonts,
                                index + 2,
                                skin.name,
                                skin.blurb,
                                &price_text,
                                price_color,
                                style,
                                UiIntent::ShopBuy(index as u8 + 2),
                            ));
                        }
                    });

                panel
                    .spawn(Node { margin: UiRect::top(px(S1)), ..default() })
                    .with_children(|row| {
                        row.spawn(styled_button(
                            fonts,
                            Some("Esc"),
                            "Kapat",
                            UiIntent::Close,
                            BtnStyle::Normal,
                            false,
                        ));
                    });
            });
    });
}

/// Ölüm ekranı: alt merkezde ağır taş kitabe, üstte karanlıkta kalan iblis görünür.
fn dead(commands: &mut Commands, root: Entity, fonts: &Fonts, run: &RunState) {
    commands.entity(root).with_children(|parent| {
        parent
            .spawn((
                BackgroundColor(OBSIDIAN),
                BorderColor::all(BLOOD),
                Node {
                    position_type: PositionType::Absolute,
                    bottom: px(32.0),
                    left: percent(50),
                    margin: UiRect::left(px(-340.0)),
                    width: px(680.0),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: px(S4),
                    padding: UiRect::axes(px(S8), px(S6)),
                    border: UiRect::top(px(3.0)),
                    ..default()
                },
            ))
            .with_children(|card| {
                card.spawn(display(fonts, "İniş bitti", T_HEAD + 18.0, BLOOD));
                card.spawn(prose(fonts, &run.line, BONE, true));

                // 3 sütunlu iniş özeti
                card.spawn((
                    BackgroundColor(CHIP_BG),
                    Node {
                        width: percent(100),
                        flex_direction: FlexDirection::Row,
                        justify_content: JustifyContent::SpaceAround,
                        padding: UiRect::axes(px(S4), px(S3)),
                        ..default()
                    },
                ))
                .with_children(|stats| {
                    stat_cell(stats, fonts, "AŞAMA", format!("{}", run.stage), BONE);
                    stat_cell(stats, fonts, "DEVRİLEN İBLİS", format!("{}", run.slain), GOLD);
                    stat_cell(
                        stats,
                        fonts,
                        "KAZANILAN ELMAS",
                        format!("+{}", run.run_gems),
                        GEM,
                    );
                    stat_cell(stats, fonts, "KASA", format!("{}", run.meta.gems), GEM);
                });

                card.spawn(Node {
                    flex_direction: FlexDirection::Row,
                    column_gap: px(S3),
                    margin: UiRect::top(px(S1)),
                    ..default()
                })
                .with_children(|row| {
                    row.spawn(styled_button(
                        fonts,
                        Some("Space"),
                        "Yeniden in",
                        UiIntent::Restart,
                        BtnStyle::Primary,
                        false,
                    ));
                    row.spawn(styled_button(
                        fonts,
                        Some("S"),
                        "Mağaza",
                        UiIntent::Shop,
                        BtnStyle::Gem,
                        false,
                    ));
                    row.spawn(styled_button(
                        fonts,
                        Some("Esc"),
                        "Menü",
                        UiIntent::ToMenu,
                        BtnStyle::Normal,
                        false,
                    ));
                });
            });
    });
}

/// Oyun arayüzü: üstte iki köşe plakası (iblis + oyuncu), altta kompakt düello tezgâhı.
fn play_hud(commands: &mut Commands, root: Entity, fonts: &Fonts, run: &RunState) {
    let foe = run.foe();
    let encounter = (run.encounter + 1).min(3);
    let enemy_bonus = run.enemy_bonus();
    let enemy_die_label = if enemy_bonus > 0 {
        format!("d{}+{enemy_bonus}", foe.sides)
    } else {
        format!("d{}", foe.sides)
    };
    let player_die_label = if run.meta.points > 0 {
        format!("d6+{}", run.meta.points)
    } else {
        "d6".to_string()
    };
    let (gem_min, gem_max) = run.gem_bounty_range();
    let gem_preview = if run.combat.blood_pact {
        format!("2× elmas ({gem_min}-{gem_max})")
    } else if gem_min == gem_max {
        format!("+{gem_min} elmas")
    } else {
        format!("+{gem_min}-{gem_max} elmas")
    };

    let (primary, intent) = match run.phase {
        Phase::Rolling => ("Atışı kes", UiIntent::CutRoll),
        Phase::Landed => ("Devam", UiIntent::Primary),
        Phase::StageCleared => ("Sonraki aşama", UiIntent::Primary),
        _ => ("Zar at", UiIntent::Primary),
    };

    let scores = faces(run, enemy_bonus);
    let player_won_round = run.combat.outcome == Some(Outcome::Player);
    let enemy_won_round = run.combat.outcome == Some(Outcome::Enemy);

    commands.entity(root).with_children(|parent| {
        // SOL ÜST: İblis künyesi
        let foe_edge = if run.combat.blood_pact { BLOOD } else { SCAB_BRIGHT };
        parent
            .spawn((
                BackgroundColor(VEIL),
                BorderColor::all(foe_edge),
                Node {
                    position_type: PositionType::Absolute,
                    top: px(S5),
                    left: px(S5),
                    min_width: px(290.0),
                    max_width: px(370.0),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(S1 + 2.0),
                    padding: UiRect::axes(px(S4), px(S3)),
                    border: UiRect::left(px(3.0)),
                    ..default()
                },
            ))
            .with_children(|plaque| {
                plaque
                    .spawn(Node {
                        flex_direction: FlexDirection::Row,
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        column_gap: px(S3),
                        ..default()
                    })
                    .with_children(|top| {
                        top.spawn(display(fonts, foe.name, T_HEAD - 2.0, BONE));
                        let chip_color = if run.combat.blood_pact { BLOOD } else { GOLD };
                        top.spawn((
                            BackgroundColor(CHIP_BG),
                            BorderColor::all(if run.combat.blood_pact { BLOOD } else { GOLD_DIM }),
                            Node {
                                padding: UiRect::axes(px(S2), px(2.0)),
                                border: UiRect::all(px(1.0)),
                                border_radius: BorderRadius::all(px(RADIUS)),
                                ..default()
                            },
                            children![text(fonts, enemy_die_label.clone(), T_SMALL, chip_color, true)],
                        ));
                    });
                plaque.spawn(text(fonts, foe.blurb, T_MICRO, ASH, false));
                plaque.spawn(hairline());
                plaque
                    .spawn(Node {
                        flex_direction: FlexDirection::Row,
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        ..default()
                    })
                    .with_children(|bot| {
                        bot.spawn(Node {
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            column_gap: px(S2),
                            ..default()
                        })
                        .with_children(|r| {
                            r.spawn(text(fonts, "Raunt", T_MICRO, DIM, false));
                            r.spawn(rounds(run.combat.enemy_rounds, BLOOD));
                        });
                        bot.spawn(text(
                            fonts,
                            gem_preview,
                            T_MICRO,
                            if run.combat.blood_pact { BLOOD } else { GEM },
                            true,
                        ));
                    });
            });

        // SAĞ ÜST: Oyuncu durumu
        parent
            .spawn((
                BackgroundColor(VEIL),
                BorderColor::all(GOLD_DIM),
                Node {
                    position_type: PositionType::Absolute,
                    top: px(S5),
                    right: px(S5),
                    min_width: px(290.0),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(S1 + 2.0),
                    padding: UiRect::axes(px(S4), px(S3)),
                    border: UiRect::right(px(3.0)),
                    ..default()
                },
            ))
            .with_children(|plaque| {
                // Can küreleri + aşama/karşılaşma
                plaque
                    .spawn(Node {
                        flex_direction: FlexDirection::Row,
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        column_gap: px(S4),
                        ..default()
                    })
                    .with_children(|top| {
                        top.spawn(hearts(run.health, run.max_health));
                        top.spawn(Node {
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            column_gap: px(S2),
                            ..default()
                        })
                        .with_children(|st| {
                            st.spawn(text(fonts, format!("Aşama {}", run.stage), T_SMALL, BONE, true));
                            st.spawn(marks(3, encounter, 8.0, false, ASH));
                        });
                    });

                // Altın, elmas ve seri
                plaque
                    .spawn(Node {
                        flex_direction: FlexDirection::Row,
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        column_gap: px(S3),
                        ..default()
                    })
                    .with_children(|mid| {
                        mid.spawn(text(fonts, format!("{} altın", run.gold), T_BODY, GOLD, true));
                        mid.spawn(text(fonts, format!("{} elmas", run.meta.gems), T_BODY, GEM, true));
                        if run.streak >= 2 {
                            mid.spawn((
                                BackgroundColor(GEM_FILL),
                                BorderColor::all(GEM_DIM),
                                Node {
                                    padding: UiRect::axes(px(S2 - 2.0), px(1.0)),
                                    border: UiRect::all(px(1.0)),
                                    border_radius: BorderRadius::all(px(RADIUS)),
                                    ..default()
                                },
                                children![text(
                                    fonts,
                                    format!("Seri {}", run.streak),
                                    T_MICRO,
                                    GEM,
                                    true,
                                )],
                            ));
                        }
                    });

                plaque.spawn(hairline());

                // Oyuncu zarı + raunt
                plaque
                    .spawn(Node {
                        flex_direction: FlexDirection::Row,
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        ..default()
                    })
                    .with_children(|bot| {
                        bot.spawn(text(fonts, format!("Zarın {player_die_label}"), T_MICRO, ASH, false));
                        bot.spawn(Node {
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            column_gap: px(S2),
                            ..default()
                        })
                        .with_children(|r| {
                            r.spawn(text(fonts, "Raunt", T_MICRO, DIM, false));
                            r.spawn(rounds(run.combat.player_rounds, GOLD));
                        });
                    });
            });

        // ALT: Kompakt düello tezgâhı (zarlar üstte açık kalır)
        parent
            .spawn((
                BackgroundColor(OBSIDIAN),
                BorderColor::all(if run.combat.blood_pact { BLOOD } else { SCAB }),
                Node {
                    position_type: PositionType::Absolute,
                    bottom: px(S4),
                    left: px(S5),
                    right: px(S5),
                    flex_direction: FlexDirection::Row,
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    column_gap: px(S4),
                    padding: UiRect::axes(px(S6), px(S3 + 2.0)),
                    border: UiRect::top(px(2.0)),
                    ..default()
                },
            ))
            .with_children(|band| {
                // Sol skor kutusu: Oyuncu (DÜZELTİLDİ: player_total gösterir!)
                band.spawn(Node {
                    width: px(185.0),
                    justify_content: JustifyContent::FlexStart,
                    ..default()
                })
                .with_children(|slot| {
                    if let Some((player_total, _, ref player_detail, _)) = scores {
                        score_card(
                            slot,
                            fonts,
                            "Sen",
                            player_total,
                            player_detail.clone(),
                            if player_won_round { GOLD } else { SCAB },
                            if player_won_round { GOLD } else { BONE },
                        );
                    } else {
                        idle_card(slot, fonts, "Sen", &player_die_label);
                    }
                });

                // Orta: anlatım, elmas dökümü ve eylem düğmeleri
                band.spawn(Node {
                    flex_grow: 1.0,
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: px(S2),
                    ..default()
                })
                .with_children(|mid| {
                    mid.spawn(prose(fonts, &run.line, BONE, true));

                    if let Some(drop) = run.last_gem_drop {
                        mid.spawn(gem_drop_ribbon(fonts, drop));
                    }

                    mid.spawn(Node {
                        flex_direction: FlexDirection::Row,
                        flex_wrap: FlexWrap::Wrap,
                        justify_content: JustifyContent::Center,
                        column_gap: px(S2 + 2.0),
                        row_gap: px(S2),
                        ..default()
                    })
                    .with_children(|row| {
                        row.spawn(styled_button(
                            fonts,
                            Some("Space"),
                            primary,
                            intent,
                            BtnStyle::Primary,
                            false,
                        ));

                        if run.can_toggle_blood_pact() {
                            let (pact_label, pact_style) = if run.combat.blood_pact {
                                ("Kan bahsi: açık", BtnStyle::Pact)
                            } else {
                                ("Kan bahsi", BtnStyle::Normal)
                            };
                            row.spawn(styled_button(
                                fonts,
                                Some("P"),
                                pact_label,
                                UiIntent::TogglePact,
                                pact_style,
                                false,
                            ));
                        }

                        if run.can_shatter_reroll() {
                            let cost = run.reroll_cost();
                            let can_pay = run.meta.gems >= cost;
                            row.spawn(styled_button(
                                fonts,
                                Some("K"),
                                format!("Elmas kır ({cost})"),
                                UiIntent::ShatterReroll,
                                if can_pay { BtnStyle::Gem } else { BtnStyle::Off },
                                false,
                            ));
                        }

                        if run.can_open_market() {
                            row.spawn(styled_button(
                                fonts,
                                Some("M"),
                                "Tüccar",
                                UiIntent::Market,
                                BtnStyle::Normal,
                                false,
                            ));
                        }
                    });
                });

                // Sağ skor kutusu: İblis
                band.spawn(Node {
                    width: px(185.0),
                    justify_content: JustifyContent::FlexEnd,
                    ..default()
                })
                .with_children(|slot| {
                    if let Some((_, enemy_total, _, ref enemy_detail)) = scores {
                        score_card(
                            slot,
                            fonts,
                            foe.name,
                            enemy_total,
                            enemy_detail.clone(),
                            if enemy_won_round { BLOOD } else { SCAB },
                            if enemy_won_round { BLOOD } else { BONE },
                        );
                    } else {
                        idle_card(slot, fonts, foe.name, &enemy_die_label);
                    }
                });
            });
    });
}

/// (oyuncu toplamı, iblis toplamı, oyuncu ayrıntısı, iblis ayrıntısı)
/// Düzeltme: Oyuncu büyük sayısı artık gerçek `run.combat.player_total` değerini gösterir.
fn faces(run: &RunState, enemy_bonus: i32) -> Option<(i32, i32, Option<String>, Option<String>)> {
    let player = run.combat.player_face?;
    let enemy = run.combat.enemy_face?;
    let player_detail = (run.meta.points > 0).then(|| format!("{player} + {}", run.meta.points));
    let enemy_detail = (enemy_bonus > 0).then(|| format!("{enemy} + {enemy_bonus}"));
    Some((
        run.combat.player_total,
        run.combat.enemy_total,
        player_detail,
        enemy_detail,
    ))
}

// ---------------------------------------------------------------- parçalar

type Kids<'a> = bevy::ecs::hierarchy::ChildSpawnerCommands<'a>;

fn hairline() -> impl Bundle {
    (
        BackgroundColor(HAIRLINE),
        Node {
            width: percent(100),
            height: px(1.0),
            ..default()
        },
    )
}

fn stat_cell(row: &mut Kids<'_>, fonts: &Fonts, label: &str, value: String, color: Color) {
    row.spawn(Node {
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        row_gap: px(2.0),
        ..default()
    })
    .with_children(|col| {
        col.spawn(text(fonts, label, T_MICRO - 1.0, ASH, false));
        col.spawn(display(fonts, value, T_HEAD, color));
    });
}

fn gem_drop_ribbon(fonts: &Fonts, drop: GemDrop) -> impl Bundle {
    let mut parts = vec![format!("Taban {}", drop.base + drop.variance)];
    if drop.overkill > 0 {
        parts.push(format!("Üstün +{}", drop.overkill));
    }
    if drop.streak_bonus > 0 {
        parts.push(format!("Seri +{}", drop.streak_bonus));
    }
    if drop.greed_bonus > 0 {
        parts.push(format!("Kese +{}", drop.greed_bonus));
    }
    if drop.pact_doubled {
        parts.push("Kan Bahsi ×2".to_string());
    }
    let summary = format!("+{} elmas ({})", drop.total, parts.join(", "));
    (
        BackgroundColor(GEM_FILL),
        BorderColor::all(GEM_DIM),
        Node {
            padding: UiRect::axes(px(S3), px(S1)),
            border: UiRect::all(px(1.0)),
            border_radius: BorderRadius::all(px(RADIUS)),
            ..default()
        },
        children![text(fonts, summary, T_MICRO, GEM, true)],
    )
}

fn score_card(
    slot: &mut Kids<'_>,
    fonts: &Fonts,
    who: &str,
    value: i32,
    detail: Option<String>,
    edge: Color,
    num_color: Color,
) {
    slot.spawn((
        BackgroundColor(CHIP_BG),
        BorderColor::all(edge),
        Node {
            min_width: px(140.0),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            padding: UiRect::axes(px(S3), px(S2)),
            border: UiRect::all(px(1.0)),
            border_radius: BorderRadius::all(px(RADIUS)),
            ..default()
        },
    ))
    .with_children(|col| {
        col.spawn(text(fonts, who, T_MICRO, ASH, false));
        col.spawn((
            Text::new(value.to_string()),
            font(&fonts.display, T_NUM),
            TextColor(num_color),
        ));
        if let Some(d) = detail {
            col.spawn(text(fonts, d, T_MICRO, ASH, false));
        }
    });
}

fn idle_card(slot: &mut Kids<'_>, fonts: &Fonts, who: &str, die_label: &str) {
    slot.spawn(Node {
        min_width: px(130.0),
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        row_gap: px(2.0),
        ..default()
    })
    .with_children(|col| {
        col.spawn(text(fonts, who, T_MICRO, DIM, false));
        col.spawn(text(fonts, die_label, T_SUB, ASH, true));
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
                    border_radius: BorderRadius::all(px(if round { size / 2.0 } else { 1.0 })),
                    ..default()
                },
                BackgroundColor(if full { on } else { CLEAR }),
                BorderColor::all(if full { on } else { DIM }),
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

fn rounds(won: u8, color: Color) -> impl Bundle {
    marks(ROUNDS_TO_WIN, won, 10.0, false, color)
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

fn keycap(regular: Handle<Font>, key: String, edge: Color) -> impl Bundle {
    (
        Node {
            padding: UiRect::axes(px(S2 - 2.0), px(1.0)),
            border: UiRect::all(px(1.0)),
            border_radius: BorderRadius::all(px(2.0)),
            ..default()
        },
        BorderColor::all(edge),
        children![(Text::new(key), font(&regular, T_MICRO), TextColor(ASH))],
    )
}

fn style_palette(style: BtnStyle) -> (Color, Color, Color) {
    match style {
        BtnStyle::Normal => (FILL, SCAB, BONE),
        BtnStyle::Primary => (HERO_FILL, BLOOD, BONE),
        BtnStyle::Gem => (GEM_FILL, GEM_DIM, GEM),
        BtnStyle::Pact => (PACT_FILL, BLOOD, BONE),
        BtnStyle::Off => (FILL_OFF, FILL_OFF, DIM),
    }
}

fn styled_button(
    fonts: &Fonts,
    key: Option<&str>,
    label: impl Into<String>,
    intent: UiIntent,
    style: BtnStyle,
    stretch: bool,
) -> impl Bundle {
    let label = label.into();
    let (fill, edge, text_c) = style_palette(style);
    let cap_edge = if style == BtnStyle::Gem { GEM_DIM } else { DIM };
    let caps: Vec<_> = key
        .map(|k| keycap(fonts.regular.clone(), k.to_string(), cap_edge))
        .into_iter()
        .collect();
    (
        Button,
        Click(intent),
        style,
        Hovered::default(),
        Node {
            min_width: px(if stretch { 0.0 } else if style == BtnStyle::Primary { 172.0 } else { 138.0 }),
            min_height: px(46.0),
            padding: UiRect::axes(px(S4), px(S2)),
            column_gap: px(S2 + 2.0),
            border: UiRect::all(px(1.0)),
            border_radius: BorderRadius::all(px(RADIUS)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BackgroundColor(fill),
        BorderColor::all(edge),
        Children::spawn((
            SpawnIter(caps.into_iter()),
            Spawn((
                Text::new(label),
                font(&fonts.bold, T_BODY),
                TextColor(text_c),
                TextLayout::no_wrap(),
            )),
        )),
        observe(on_click),
    )
}

fn compact_button(fonts: &Fonts, key: Option<&str>, label: &str, intent: UiIntent) -> impl Bundle {
    let caps: Vec<_> = key
        .map(|k| keycap(fonts.regular.clone(), k.to_string(), DIM))
        .into_iter()
        .collect();
    (
        Button,
        Click(intent),
        BtnStyle::Normal,
        Hovered::default(),
        Node {
            flex_grow: 1.0,
            min_height: px(40.0),
            padding: UiRect::axes(px(S3), px(S2)),
            column_gap: px(S2),
            border: UiRect::all(px(1.0)),
            border_radius: BorderRadius::all(px(RADIUS)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BackgroundColor(FILL),
        BorderColor::all(SCAB),
        Children::spawn((
            SpawnIter(caps.into_iter()),
            Spawn((
                Text::new(label.to_string()),
                font(&fonts.bold, T_SMALL),
                TextColor(ASH),
                TextLayout::no_wrap(),
            )),
        )),
        observe(on_click),
    )
}

fn upgrade_card(
    fonts: &Fonts,
    key_num: usize,
    name: &str,
    blurb: &str,
    price_text: &str,
    level: u8,
    max_level: u8,
    ok: bool,
    intent: UiIntent,
) -> impl Bundle {
    let style = if ok { BtnStyle::Gem } else { BtnStyle::Off };
    let (fill, edge, _) = style_palette(style);
    let name_c = if ok || level >= max_level { BONE } else { ASH };
    let price_c = if level >= max_level || ok { GEM } else { DIM };
    (
        Button,
        Click(intent),
        style,
        Hovered::default(),
        Node {
            flex_grow: 1.0,
            flex_basis: px(0.0),
            flex_direction: FlexDirection::Column,
            row_gap: px(S2),
            padding: UiRect::axes(px(S4), px(S3)),
            border: UiRect::all(px(1.0)),
            border_radius: BorderRadius::all(px(RADIUS)),
            ..default()
        },
        BackgroundColor(fill),
        BorderColor::all(edge),
        Children::spawn((
            Spawn((
                Node {
                    flex_direction: FlexDirection::Row,
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    ..default()
                },
                children![
                    (
                        Node {
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            column_gap: px(S2),
                            ..default()
                        },
                        children![
                            keycap(fonts.regular.clone(), key_num.to_string(), GEM_DIM),
                            (Text::new(name.to_string()), font(&fonts.bold, T_BODY), TextColor(name_c)),
                        ],
                    ),
                    marks(max_level, level, 9.0, false, GEM),
                ],
            )),
            Spawn((Text::new(blurb.to_string()), font(&fonts.regular, T_SMALL), TextColor(ASH))),
            Spawn((Text::new(price_text.to_string()), font(&fonts.bold, T_BODY), TextColor(price_c))),
        )),
        observe(on_click),
    )
}

fn item_row(
    fonts: &Fonts,
    index: usize,
    name: &str,
    blurb: &str,
    price_text: &str,
    price_c: Color,
    style: BtnStyle,
    intent: UiIntent,
) -> impl Bundle {
    let (fill, edge, _) = style_palette(style);
    let name_c = if style == BtnStyle::Off && price_c != GEM { ASH } else { BONE };
    (
        Button,
        Click(intent),
        style,
        Hovered::default(),
        Node {
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            column_gap: px(S4),
            padding: UiRect::axes(px(S4), px(S2 + 2.0)),
            border: UiRect::all(px(1.0)),
            border_radius: BorderRadius::all(px(RADIUS)),
            ..default()
        },
        BackgroundColor(fill),
        BorderColor::all(edge),
        Children::spawn((
            Spawn(keycap(fonts.regular.clone(), (index + 1).to_string(), DIM)),
            Spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    flex_grow: 1.0,
                    row_gap: px(1.0),
                    ..default()
                },
                children![
                    (Text::new(name.to_string()), font(&fonts.bold, T_BODY), TextColor(name_c)),
                    (Text::new(blurb.to_string()), font(&fonts.regular, T_MICRO), TextColor(ASH)),
                ],
            )),
            Spawn((
                Text::new(price_text.to_string()),
                font(&fonts.bold, T_BODY),
                TextColor(price_c),
                TextLayout::no_wrap(),
            )),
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

/// Düğme tarzına göre temiz imleç / dokunma geri bildirimi.
pub fn paint_buttons(
    mut buttons: Query<(&Hovered, Has<Pressed>, &BtnStyle, &mut BackgroundColor), With<Button>>,
) {
    for (hovered, pressed, style, mut color) in &mut buttons {
        let next = match style {
            BtnStyle::Off => FILL_OFF,
            BtnStyle::Normal => {
                if pressed {
                    FILL_DOWN
                } else if hovered.get() {
                    FILL_HOT
                } else {
                    FILL
                }
            }
            BtnStyle::Primary => {
                if pressed {
                    HERO_DOWN
                } else if hovered.get() {
                    HERO_HOT
                } else {
                    HERO_FILL
                }
            }
            BtnStyle::Gem => {
                if pressed {
                    GEM_DOWN
                } else if hovered.get() {
                    GEM_HOT
                } else {
                    GEM_FILL
                }
            }
            BtnStyle::Pact => {
                if pressed {
                    PACT_DOWN
                } else if hovered.get() {
                    PACT_HOT
                } else {
                    PACT_FILL
                }
            }
        };
        *color = next.into();
    }
}

const _: () = assert!(PAGES.len() as u8 == TUTORIAL_STEPS);
