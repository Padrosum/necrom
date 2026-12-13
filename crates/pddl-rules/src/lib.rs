//! Padros' Demonic Dice Land kuralları.
//!
//! Saf, motor bağımsız ve test edilmiş. Görüntü ve ses bu kasaya girmez.
//! Kaynak tasarım [pdiceland](https://github.com/Padrosum/pdiceland) düellosudur;
//! ölü dal olan 1,5× çarpanı burada gerçekten tetiklenecek biçimde yeniden kuruldu.

mod rng;

pub use rng::{DieRng, Pcg32};

pub const ROUNDS_TO_WIN: u8 = 2;
pub const ENCOUNTERS_PER_STAGE: u8 = 3;
pub const STARTING_HEALTH: u8 = 3;
pub const MAX_HEALTH_CAP: u8 = 6;
pub const PLAYER_SIDES: u32 = 6;
pub const TUTORIAL_STEPS: u8 = 5;
/// Zar puanı seviyesi: her seviye atış toplamına +1 ekler.
pub const POINTS_MAX: u8 = 3;
/// Zar puanı seviye fiyatları: mevcut seviye indeksine göre bir sonrakinin bedeli.
pub const POINTS_PRICES: [i32; POINTS_MAX as usize] = [40, 120, 300];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EnemyId {
    Imp,
    Shade,
    Wraith,
    Hellhound,
    Demon,
    Archdemon,
    Witch,
    Ghoul,
    Albasti,
    Karakoncolos,
    BlindNun,
    SpiderMother,
}

impl EnemyId {
    pub const ALL: [EnemyId; 12] = [
        EnemyId::Imp,
        EnemyId::Shade,
        EnemyId::Witch,
        EnemyId::Wraith,
        EnemyId::Ghoul,
        EnemyId::Hellhound,
        EnemyId::Albasti,
        EnemyId::Karakoncolos,
        EnemyId::Demon,
        EnemyId::BlindNun,
        EnemyId::SpiderMother,
        EnemyId::Archdemon,
    ];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Enemy {
    pub id: EnemyId,
    pub name: &'static str,
    pub blurb: &'static str,
    pub sides: u32,
    pub bonus: i32,
    pub bounty: i32,
    /// Yenildiğinde düşen elmas: ana menü mağazasının kalıcı parası.
    pub gems: i32,
}

impl Enemy {
    pub fn bonus_at(self, stage: u32) -> i32 {
        self.bonus + stage_dice_bonus(stage)
    }

    pub fn label(self, stage: u32) -> String {
        let extra = self.bonus_at(stage);
        if extra > 0 {
            format!("d{}+{extra}", self.sides)
        } else {
            format!("d{}", self.sides)
        }
    }
}

const ENEMIES: [Enemy; 12] = [
    Enemy {
        id: EnemyId::Imp,
        name: "Küçük İmp",
        blurb: "Karanlığın en alt hizmetkârı.",
        sides: 6,
        bonus: 0,
        bounty: 100,
        gems: 1,
    },
    Enemy {
        id: EnemyId::Shade,
        name: "Gölge İblis",
        blurb: "Yaklaşan bir sessizlik.",
        sides: 6,
        bonus: 1,
        bounty: 150,
        gems: 2,
    },
    Enemy {
        id: EnemyId::Wraith,
        name: "Hortlak",
        blurb: "Ölüler diyarının bekçisi.",
        sides: 8,
        bonus: 0,
        bounty: 200,
        gems: 2,
    },
    Enemy {
        id: EnemyId::Hellhound,
        name: "Cehennem Tazısı",
        blurb: "Alev soluyan avcı.",
        sides: 8,
        bonus: 1,
        bounty: 250,
        gems: 3,
    },
    Enemy {
        id: EnemyId::Demon,
        name: "İblis",
        blurb: "Karanlık efendinin elçisi.",
        sides: 10,
        bonus: 1,
        bounty: 350,
        gems: 4,
    },
    Enemy {
        id: EnemyId::Archdemon,
        name: "Başiblis",
        blurb: "Harabenin efendisi.",
        sides: 12,
        bonus: 2,
        bounty: 500,
        gems: 5,
    },
    Enemy {
        id: EnemyId::Witch,
        name: "Cadı",
        blurb: "Kafatası asasıyla seni gösteriyor.",
        sides: 6,
        bonus: 1,
        bounty: 160,
        gems: 2,
    },
    Enemy {
        id: EnemyId::Ghoul,
        name: "Gulyabani",
        blurb: "Mezar kazar, kemik kemirir.",
        sides: 8,
        bonus: 0,
        bounty: 210,
        gems: 2,
    },
    Enemy {
        id: EnemyId::Albasti,
        name: "Albastı",
        blurb: "Kızıl saçlı, uzun parmaklı.",
        sides: 8,
        bonus: 1,
        bounty: 260,
        gems: 3,
    },
    Enemy {
        id: EnemyId::Karakoncolos,
        name: "Karakoncolos",
        blurb: "Zemheride kapını çalar.",
        sides: 10,
        bonus: 0,
        bounty: 300,
        gems: 3,
    },
    Enemy {
        id: EnemyId::BlindNun,
        name: "Kör Rahibe",
        blurb: "Gözleri dikili, yine de görür.",
        sides: 10,
        bonus: 2,
        bounty: 380,
        gems: 4,
    },
    Enemy {
        id: EnemyId::SpiderMother,
        name: "Örümcek Ana",
        blurb: "Ağında altı göz parlar.",
        sides: 12,
        bonus: 1,
        bounty: 430,
        gems: 4,
    },
];

pub fn enemy(id: EnemyId) -> Enemy {
    ENEMIES.into_iter().find(|e| e.id == id).expect("bilinen iblis")
}

const POOLS: [[EnemyId; 3]; 8] = [
    [EnemyId::Imp, EnemyId::Shade, EnemyId::Witch],
    [EnemyId::Witch, EnemyId::Shade, EnemyId::Wraith],
    [EnemyId::Wraith, EnemyId::Ghoul, EnemyId::Hellhound],
    [EnemyId::Ghoul, EnemyId::Albasti, EnemyId::Hellhound],
    [EnemyId::Albasti, EnemyId::Karakoncolos, EnemyId::Demon],
    [EnemyId::Karakoncolos, EnemyId::BlindNun, EnemyId::Demon],
    [EnemyId::BlindNun, EnemyId::Demon, EnemyId::SpiderMother],
    [EnemyId::Demon, EnemyId::SpiderMother, EnemyId::Archdemon],
];

pub fn stage_enemies(stage: u32) -> [EnemyId; 3] {
    let stage = stage.max(1);
    let pool_index = (stage as usize - 1).min(POOLS.len() - 1);
    let tier = (stage as usize - 1) / POOLS.len();
    let mut row = POOLS[pool_index];
    if tier == 0 {
        return row;
    }
    for id in &mut row {
        if tier >= 2 {
            *id = EnemyId::Archdemon;
        } else if matches!(id, EnemyId::Imp | EnemyId::Shade | EnemyId::Witch) {
            *id = EnemyId::Wraith;
        }
    }
    row
}

pub fn stage_dice_bonus(stage: u32) -> i32 {
    ((stage.max(1) - 1) / 2) as i32
}

pub fn stage_clear_gold(stage: u32) -> i32 {
    50 * stage.max(1) as i32
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ItemId {
    Blood,
    Elixir,
    Heart,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Item {
    pub id: ItemId,
    pub name: &'static str,
    pub blurb: &'static str,
    pub base_price: i32,
}

pub const ITEMS: [Item; 3] = [
    Item {
        id: ItemId::Blood,
        name: "Kan İksiri",
        blurb: "1 can doldurur.",
        base_price: 80,
    },
    Item {
        id: ItemId::Elixir,
        name: "Kara İksir",
        blurb: "Canı tamamen doldurur.",
        base_price: 150,
    },
    Item {
        id: ItemId::Heart,
        name: "Yürek Taşı",
        blurb: "Azami can +1 ve 1 can. Tavan 6.",
        base_price: 250,
    },
];

pub fn item_price(item: Item, stage: u32) -> i32 {
    let stage = stage.max(1);
    let factor = 100 + 15 * (stage as i32 - 1);
    (item.base_price * factor + 50) / 100
}

/// Zar tasarımları: yalnız görünüm, kurallara dokunmaz. 0. sıradaki Kemik
/// daima sahiptir ve oyuncunun d6'sı bu anahtarlarla çizilir.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Skin {
    pub key: &'static str,
    pub name: &'static str,
    pub blurb: &'static str,
    pub price: i32,
}

pub const SKINS: [Skin; 5] = [
    Skin {
        key: "d6",
        name: "Kemik Zar",
        blurb: "Sunaktan kopan eski alışkanlık.",
        price: 0,
    },
    Skin {
        key: "d6-kan",
        name: "Kan Zar",
        blurb: "Gözleri kurumamış gibi ışır.",
        price: 80,
    },
    Skin {
        key: "d6-obsidyen",
        name: "Obsidyen Zar",
        blurb: "Cehennem camından dövülmüş.",
        price: 200,
    },
    Skin {
        key: "d6-jade",
        name: "Yeşim Zar",
        blurb: "Zemheride bile sıcak durur.",
        price: 350,
    },
    Skin {
        key: "d6-kral",
        name: "Kral Zarı",
        blurb: "İblislerin altın korkusu.",
        price: 550,
    },
];

/// İnişler arası kalıcı ilerleme: elmas, zar puanı, sahip olunan ve ele
/// alınan zar tasarımı. `owned` SKINS bit maskesi, `active` SKINS indeksi.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Meta {
    pub gems: i32,
    pub points: u8,
    pub owned: u32,
    pub active: u8,
}

impl Meta {
    /// Kemik zar daima sahip olunan tek tasarım.
    pub fn starter() -> Self {
        Self {
            gems: 0,
            points: 0,
            owned: 1,
            active: 0,
        }
    }

    pub fn active_skin(&self) -> &'static str {
        SKINS
            .get(self.active as usize)
            .map(|s| s.key)
            .unwrap_or(SKINS[0].key)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Payout {
    pub base: i32,
    pub total: i32,
    /// 1000 = 1×, 1500 = 1,5×, 2000 = 2×.
    pub milli: u32,
    pub reason: &'static str,
}

/// Galibiyet altını, düelloyu bitiren atışa göre.
///
/// Ezici (2×): senin toplamın, rakibin toplamının en az iki katı.
/// Sert (1,5×): doğal 6 ile kazandın ama ezici değildi (rakip 4 veya 5).
/// Özgün pdiceland dalı `player >= enemy.sides && enemy <= 2` hiç çalışmıyordu:
/// o koşul her zaman 2× koluna düşüyordu.
pub fn victory_payout(base: i32, player_face: u32, player_total: i32, enemy_total: i32) -> Payout {
    if enemy_total > 0 && player_total >= enemy_total * 2 {
        return Payout {
            base,
            total: base * 2,
            milli: 2000,
            reason: "Ezici üstünlük (2×)",
        };
    }
    if player_face == PLAYER_SIDES && player_total > enemy_total {
        return Payout {
            base,
            total: (base * 3 + 1) / 2,
            milli: 1500,
            reason: "Sert atış (1,5×)",
        };
    }
    Payout {
        base,
        total: base,
        milli: 1000,
        reason: "Temiz galibiyet",
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Player,
    Enemy,
    Tie,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Menu,
    Tutorial,
    AwaitRoll,
    Rolling,
    Landed,
    StageCleared,
    Market,
    Shop,
    Dead,
}

/// `Landed` iken Space'in ne yapacağı.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AfterRoll {
    None,
    Tie,
    NextRound,
    Victory,
    Defeat,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Combat {
    pub round_index: u8,
    pub player_rounds: u8,
    pub enemy_rounds: u8,
    pub player_face: Option<u32>,
    pub enemy_face: Option<u32>,
    pub player_total: i32,
    pub enemy_total: i32,
    pub outcome: Option<Outcome>,
    pub over: bool,
    pub player_won: bool,
}

impl Combat {
    fn fresh() -> Self {
        Self {
            round_index: 1,
            player_rounds: 0,
            enemy_rounds: 0,
            player_face: None,
            enemy_face: None,
            player_total: 0,
            enemy_total: 0,
            outcome: None,
            over: false,
            player_won: false,
        }
    }

    fn clear_faces(&mut self) {
        self.player_face = None;
        self.enemy_face = None;
        self.player_total = 0;
        self.enemy_total = 0;
        self.outcome = None;
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Run {
    pub phase: Phase,
    pub health: u8,
    pub max_health: u8,
    pub gold: i32,
    pub stage: u32,
    pub encounter: u8,
    pub combat: Combat,
    pub line: String,
    pub market_line: String,
    pub shop_line: String,
    pub tutorial_step: u8,
    tutorial_to_menu: bool,
    market_return: Phase,
    pub after_roll: AfterRoll,
    pub revision: u64,
    /// Elmas, zar puanı ve zar tasarımı değişince artar; kayıt bunu izler.
    pub meta_revision: u64,
    pub meta: Meta,
    rng: Pcg32,
}

impl Run {
    pub fn new(seed: u64) -> Self {
        Self {
            phase: Phase::Menu,
            health: STARTING_HEALTH,
            max_health: STARTING_HEALTH,
            gold: 0,
            stage: 1,
            encounter: 0,
            combat: Combat::fresh(),
            line: "Lanetli sunağa hoş geldin.".into(),
            market_line: String::new(),
            shop_line: String::new(),
            tutorial_step: 0,
            tutorial_to_menu: false,
            market_return: Phase::Menu,
            after_roll: AfterRoll::None,
            revision: 1,
            meta_revision: 1,
            meta: Meta::starter(),
            rng: Pcg32::new(seed),
        }
    }

    pub fn foe(&self) -> Enemy {
        let ids = stage_enemies(self.stage);
        let index = (self.encounter as usize).min(ENCOUNTERS_PER_STAGE as usize - 1);
        enemy(ids[index])
    }

    pub fn in_descent(&self) -> bool {
        !matches!(
            self.phase,
            Phase::Menu | Phase::Tutorial | Phase::Shop | Phase::Dead
        )
    }

    fn touch(&mut self) {
        self.revision = self.revision.wrapping_add(1);
    }

    pub fn new_game(&mut self) {
        self.tutorial_step = 0;
        self.tutorial_to_menu = false;
        self.phase = Phase::Tutorial;
        self.line = "Harabe seni bekliyor.".into();
        self.touch();
    }

    pub fn open_help(&mut self) {
        self.tutorial_step = 0;
        self.tutorial_to_menu = true;
        self.phase = Phase::Tutorial;
        self.line = "Nasıl oynanır.".into();
        self.touch();
    }

    pub fn advance_tutorial(&mut self) {
        if self.phase != Phase::Tutorial {
            return;
        }
        if self.tutorial_step + 1 >= TUTORIAL_STEPS {
            self.finish_tutorial();
            return;
        }
        self.tutorial_step += 1;
        self.touch();
    }

    pub fn skip_tutorial(&mut self) {
        if self.phase != Phase::Tutorial {
            return;
        }
        self.finish_tutorial();
    }

    fn finish_tutorial(&mut self) {
        if self.tutorial_to_menu {
            self.phase = Phase::Menu;
            self.line = "Lanetli sunağa hoş geldin.".into();
            self.touch();
        } else {
            self.begin_descent();
        }
    }

    fn begin_descent(&mut self) {
        self.health = STARTING_HEALTH;
        self.max_health = STARTING_HEALTH;
        self.gold = 0;
        self.stage = 1;
        self.encounter = 0;
        self.combat = Combat::fresh();
        self.after_roll = AfterRoll::None;
        self.market_line.clear();
        let foe = self.foe();
        self.line = format!("{} yolunu kesiyor.", foe.name);
        self.phase = Phase::AwaitRoll;
        self.touch();
    }

    pub fn to_menu(&mut self) {
        self.phase = Phase::Menu;
        self.combat = Combat::fresh();
        self.after_roll = AfterRoll::None;
        self.line = "Lanetli sunağa hoş geldin.".into();
        self.market_line.clear();
        self.touch();
    }

    /// Space / Enter. Zar dönüyorsa görüntü katmanı atlamayı kendisi yönetir.
    pub fn primary(&mut self) {
        match self.phase {
            Phase::Menu => self.new_game(),
            Phase::Tutorial => self.advance_tutorial(),
            Phase::AwaitRoll => self.roll(),
            Phase::Landed => self.acknowledge_roll(),
            Phase::StageCleared => self.advance_stage(),
            Phase::Dead => self.to_menu(),
            Phase::Rolling | Phase::Market | Phase::Shop => {}
        }
    }

    pub fn roll(&mut self) {
        if self.phase != Phase::AwaitRoll {
            return;
        }
        let foe = self.foe();
        let player_face = self.rng.face(PLAYER_SIDES);
        let enemy_face = self.rng.face(foe.sides);
        self.apply_roll(player_face, enemy_face);
    }

    pub fn apply_roll(&mut self, player_face: u32, enemy_face: u32) {
        if self.phase != Phase::AwaitRoll {
            return;
        }
        let foe = self.foe();
        let player_face = player_face.clamp(1, PLAYER_SIDES);
        let enemy_face = enemy_face.clamp(1, foe.sides);
        let bonus = foe.bonus_at(self.stage);
        let player_total = player_face as i32 + self.meta.points as i32;
        let enemy_total = enemy_face as i32 + bonus;
        let outcome = if player_total > enemy_total {
            Outcome::Player
        } else if enemy_total > player_total {
            Outcome::Enemy
        } else {
            Outcome::Tie
        };

        let mut player_rounds = self.combat.player_rounds;
        let mut enemy_rounds = self.combat.enemy_rounds;
        if outcome == Outcome::Player {
            player_rounds += 1;
        } else if outcome == Outcome::Enemy {
            enemy_rounds += 1;
        }
        let over = player_rounds >= ROUNDS_TO_WIN || enemy_rounds >= ROUNDS_TO_WIN;
        self.combat.player_face = Some(player_face);
        self.combat.enemy_face = Some(enemy_face);
        self.combat.player_total = player_total;
        self.combat.enemy_total = enemy_total;
        self.combat.outcome = Some(outcome);
        self.combat.player_rounds = player_rounds;
        self.combat.enemy_rounds = enemy_rounds;
        self.combat.over = over;
        self.combat.player_won = over && player_rounds >= ROUNDS_TO_WIN;
        self.after_roll = AfterRoll::None;
        self.line = "Zarlar dönüyor…".into();
        self.phase = Phase::Rolling;
        self.touch();
    }

    /// Zarın oturduğu an. Altın ve can burada işler.
    pub fn reveal(&mut self) {
        if self.phase != Phase::Rolling {
            return;
        }
        let foe = self.foe();
        let outcome = self.combat.outcome.unwrap_or(Outcome::Tie);
        let player_total = self.combat.player_total;
        let enemy_total = self.combat.enemy_total;
        match outcome {
            Outcome::Tie => {
                self.after_roll = AfterRoll::Tie;
                self.line = format!("Berabere. {player_total} = {enemy_total}. Yeniden at.");
                self.phase = Phase::Landed;
            }
            Outcome::Player | Outcome::Enemy if self.combat.over && self.combat.player_won => {
                let payout = victory_payout(
                    foe.bounty,
                    self.combat.player_face.unwrap_or(1),
                    player_total,
                    enemy_total,
                );
                self.gold += payout.total;
                self.meta.gems += foe.gems;
                self.meta_revision += 1;
                self.after_roll = AfterRoll::Victory;
                self.line = format!(
                    "{} düştü. +{} altın, +{} elmas ({}).",
                    foe.name, payout.total, foe.gems, payout.reason
                );
                self.phase = Phase::Landed;
            }
            Outcome::Player | Outcome::Enemy if self.combat.over => {
                self.health = self.health.saturating_sub(1);
                if self.health == 0 {
                    self.after_roll = AfterRoll::None;
                    self.line = format!("{player_total} < {enemy_total}. {} seni bitirdi.", foe.name);
                    self.phase = Phase::Dead;
                } else {
                    self.after_roll = AfterRoll::Defeat;
                    self.line = format!(
                        "{enemy_total} > {player_total}. {} seni yendi. −1 can. Kalan: {}.",
                        foe.name, self.health
                    );
                    self.phase = Phase::Landed;
                }
            }
            Outcome::Player => {
                self.after_roll = AfterRoll::NextRound;
                self.line = format!("Raundu aldın. {player_total} > {enemy_total}.");
                self.phase = Phase::Landed;
            }
            Outcome::Enemy => {
                self.after_roll = AfterRoll::NextRound;
                self.line = format!("Raundu verdi. {enemy_total} > {player_total}.");
                self.phase = Phase::Landed;
            }
        }
        self.touch();
    }

    fn acknowledge_roll(&mut self) {
        if self.phase != Phase::Landed {
            return;
        }
        match self.after_roll {
            AfterRoll::Tie => {
                self.combat.clear_faces();
                self.line = "Berabere. Yeniden at.".into();
                self.phase = Phase::AwaitRoll;
            }
            AfterRoll::NextRound => {
                self.combat.clear_faces();
                self.combat.round_index = self.combat.round_index.saturating_add(1);
                self.line = "Sonraki raunt. Zarları at.".into();
                self.phase = Phase::AwaitRoll;
            }
            AfterRoll::Victory | AfterRoll::Defeat => self.walk_on(),
            AfterRoll::None => {}
        }
        self.touch();
    }

    /// Düello bitti. Karşılaşma tükenir: kaybetmek aynı iblise kilitlenmez, can yer.
    fn walk_on(&mut self) {
        self.encounter += 1;
        if self.encounter >= ENCOUNTERS_PER_STAGE {
            let bonus = stage_clear_gold(self.stage);
            self.gold += bonus;
            self.line = format!("Aşama {} temizlendi. +{bonus} altın.", self.stage);
            self.phase = Phase::StageCleared;
        } else {
            self.combat = Combat::fresh();
            let foe = self.foe();
            self.line = format!("Sıradaki: {}.", foe.name);
            self.phase = Phase::AwaitRoll;
        }
        self.touch();
    }

    fn advance_stage(&mut self) {
        if self.phase != Phase::StageCleared {
            return;
        }
        self.stage += 1;
        self.encounter = 0;
        self.combat = Combat::fresh();
        let foe = self.foe();
        self.line = format!("Aşama {}. {} bekliyor.", self.stage, foe.name);
        self.phase = Phase::AwaitRoll;
        self.touch();
    }

    pub fn can_open_market(&self) -> bool {
        matches!(
            self.phase,
            Phase::AwaitRoll | Phase::Landed | Phase::StageCleared
        )
    }

    pub fn open_market(&mut self) {
        if !self.can_open_market() {
            return;
        }
        self.market_return = self.phase;
        self.market_line = "Altınını harca. Ayakta kal.".into();
        self.phase = Phase::Market;
        self.touch();
    }

    pub fn close_market(&mut self) {
        if self.phase != Phase::Market {
            return;
        }
        self.phase = self.market_return;
        self.touch();
    }

    pub fn buy(&mut self, index: usize) {
        if self.phase != Phase::Market {
            return;
        }
        let Some(item) = ITEMS.get(index).copied() else {
            return;
        };
        let price = item_price(item, self.stage);
        if self.gold < price {
            self.market_line = format!("Altın yetmiyor. {price} gerek.");
            self.touch();
            return;
        }
        match item.id {
            ItemId::Blood | ItemId::Elixir if self.health >= self.max_health => {
                self.market_line = "Canın zaten dolu.".into();
                self.touch();
                return;
            }
            ItemId::Heart if self.max_health >= MAX_HEALTH_CAP => {
                self.market_line = "Azami can sınırına ulaştın.".into();
                self.touch();
                return;
            }
            _ => {}
        }
        self.gold -= price;
        match item.id {
            ItemId::Blood => self.health = (self.health + 1).min(self.max_health),
            ItemId::Elixir => self.health = self.max_health,
            ItemId::Heart => {
                self.max_health += 1;
                self.health += 1;
            }
        }
        self.market_line = format!("{} alındı. −{price} altın.", item.name);
        self.touch();
    }

    pub fn open_shop(&mut self) {
        if self.phase != Phase::Menu {
            return;
        }
        self.shop_line = "Elmasını harca. Karanlıkta kalıcı şeyler.".into();
        self.phase = Phase::Shop;
        self.touch();
    }

    pub fn close_shop(&mut self) {
        if self.phase != Phase::Shop {
            return;
        }
        self.phase = Phase::Menu;
        self.line = "Lanetli sunağa hoş geldin.".into();
        self.touch();
    }

    /// Mağaza satırı: 0 zar puanı, 1'den itibaren zar tasarımları.
    pub fn buy_shop(&mut self, index: usize) {
        if self.phase != Phase::Shop {
            return;
        }
        if index == 0 {
            self.buy_points();
        } else {
            self.buy_skin(index - 1);
        }
    }

    fn buy_points(&mut self) {
        if self.meta.points >= POINTS_MAX {
            self.shop_line = format!("Zar puanı {}. seviyede tamam.", self.meta.points);
            self.touch();
            return;
        }
        let price = POINTS_PRICES[self.meta.points as usize];
        if self.meta.gems < price {
            self.shop_line = format!("Elmas yetmiyor. {price} gerek.");
            self.touch();
            return;
        }
        self.meta.gems -= price;
        self.meta.points += 1;
        self.meta_revision += 1;
        self.shop_line = format!(
            "Zar puanı {}. seviye. Atışına +{} eklendi. −{price} elmas.",
            self.meta.points, self.meta.points
        );
        self.touch();
    }

    fn buy_skin(&mut self, index: usize) {
        let Some(skin) = SKINS.get(index) else {
            return;
        };
        let bit = 1u32 << index;
        if self.meta.owned & bit == 0 {
            if self.meta.gems < skin.price {
                self.shop_line = format!("Elmas yetmiyor. {} gerek.", skin.price);
                self.touch();
                return;
            }
            self.meta.gems -= skin.price;
            self.meta.owned |= bit;
            self.meta.active = index as u8;
            self.meta_revision += 1;
            self.shop_line = format!("{} alındı, ele alındı. −{} elmas.", skin.name, skin.price);
        } else if self.meta.active != index as u8 {
            self.meta.active = index as u8;
            self.meta_revision += 1;
            self.shop_line = format!("{} ele alındı.", skin.name);
        } else {
            self.shop_line = format!("{} zaten elinde.", skin.name);
        }
        self.touch();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scripted(faces: &[(u32, u32)]) -> Run {
        let mut run = Run::new(1);
        run.begin_descent();
        for (p, e) in faces {
            assert_eq!(run.phase, Phase::AwaitRoll);
            run.apply_roll(*p, *e);
            run.reveal();
            if run.phase == Phase::Landed {
                run.acknowledge_roll();
            }
        }
        run
    }

    #[test]
    fn best_of_three_needs_two_round_wins() {
        let run = scripted(&[(6, 1), (1, 6), (6, 2)]);
        assert_eq!(run.encounter, 1);
        assert_eq!(run.foe().id, EnemyId::Shade);
        assert_eq!(run.phase, Phase::AwaitRoll);
        assert_eq!(run.gold, 200);
        assert_eq!(run.health, 3);
    }

    #[test]
    fn tie_does_not_spend_a_round() {
        let mut run = Run::new(1);
        run.begin_descent();
        run.apply_roll(4, 4);
        run.reveal();
        assert_eq!(run.combat.outcome, Some(Outcome::Tie));
        assert_eq!(run.combat.player_rounds, 0);
        assert_eq!(run.phase, Phase::Landed);
        run.acknowledge_roll();
        assert_eq!(run.phase, Phase::AwaitRoll);
        assert_eq!(run.combat.round_index, 1);
        assert!(run.combat.player_face.is_none());
    }

    #[test]
    fn dominance_and_natural_six() {
        let crush = victory_payout(100, 6, 6, 3);
        assert_eq!(crush.total, 200);
        assert_eq!(crush.milli, 2000);
        let hard = victory_payout(100, 6, 6, 4);
        assert_eq!(hard.total, 150);
        assert_eq!(hard.milli, 1500);
        let plain = victory_payout(100, 5, 5, 4);
        assert_eq!(plain.total, 100);
        let odd = victory_payout(150, 6, 6, 5);
        assert_eq!(odd.total, 225);
    }

    #[test]
    fn loss_costs_a_heart_and_still_advances() {
        let run = scripted(&[(1, 6), (2, 6)]);
        assert_eq!(run.health, 2);
        assert_eq!(run.encounter, 1);
        assert_eq!(run.foe().id, EnemyId::Shade);
        assert_eq!(run.phase, Phase::AwaitRoll);
        assert_eq!(run.gold, 0);
    }

    #[test]
    fn surviving_a_lost_last_encounter_clears_the_stage() {
        let mut run = Run::new(1);
        run.begin_descent();
        let fights = [
            [(5, 4), (5, 4)],
            [(5, 3), (5, 3)],
            [(1, 6), (1, 6)],
        ];
        for pair in fights {
            for (p, e) in pair {
                assert_eq!(run.phase, Phase::AwaitRoll, "{}", run.line);
                run.apply_roll(p, e);
                run.reveal();
                if run.phase == Phase::Landed {
                    run.acknowledge_roll();
                }
            }
        }
        assert_eq!(run.health, 2);
        assert_eq!(run.phase, Phase::StageCleared);
        assert_eq!(run.gold, 100 + 150 + 50);
        run.primary();
        assert_eq!(run.stage, 2);
        assert_eq!(run.encounter, 0);
        assert_eq!(run.foe().id, EnemyId::Witch);
    }

    #[test]
    fn death_on_the_finishing_roll() {
        let mut run = Run::new(1);
        run.begin_descent();
        run.health = 1;
        run.apply_roll(1, 6);
        run.reveal();
        run.acknowledge_roll();
        run.apply_roll(1, 6);
        run.reveal();
        assert_eq!(run.health, 0);
        assert_eq!(run.phase, Phase::Dead);
    }

    #[test]
    fn shade_bonus_is_added_after_the_face() {
        let mut run = Run::new(1);
        run.begin_descent();
        run.encounter = 1;
        run.combat = Combat::fresh();
        run.phase = Phase::AwaitRoll;
        assert_eq!(run.foe().id, EnemyId::Shade);
        run.apply_roll(4, 3);
        assert_eq!(run.combat.enemy_face, Some(3));
        assert_eq!(run.combat.enemy_total, 4);
        assert_eq!(run.combat.outcome, Some(Outcome::Tie));
    }

    #[test]
    fn every_enemy_appears_and_has_a_table_die() {
        for id in EnemyId::ALL {
            assert!(POOLS.iter().flatten().any(|e| *e == id), "{id:?} hiçbir aşamada yok");
            assert!(matches!(enemy(id).sides, 6 | 8 | 10 | 12));
        }
    }

    #[test]
    fn stage_rows_escalate() {
        assert_eq!(
            stage_enemies(1),
            [EnemyId::Imp, EnemyId::Shade, EnemyId::Witch]
        );
        assert_eq!(stage_dice_bonus(1), 0);
        assert_eq!(stage_dice_bonus(3), 1);
        assert_eq!(
            stage_enemies(8),
            [EnemyId::Demon, EnemyId::SpiderMother, EnemyId::Archdemon]
        );
        assert_eq!(
            stage_enemies(9),
            [EnemyId::Demon, EnemyId::SpiderMother, EnemyId::Archdemon]
        );
        assert_eq!(
            stage_enemies(17),
            [EnemyId::Archdemon, EnemyId::Archdemon, EnemyId::Archdemon]
        );
    }

    #[test]
    fn market_prices_heals_and_caps() {
        assert_eq!(item_price(ITEMS[0], 1), 80);
        assert_eq!(item_price(ITEMS[0], 2), 92);
        assert_eq!(item_price(ITEMS[2], 2), 288);
        let mut run = Run::new(1);
        run.begin_descent();
        run.gold = 1000;
        run.health = 2;
        run.open_market();
        run.buy(0);
        assert_eq!(run.health, 3);
        assert_eq!(run.gold, 920);
        run.buy(0);
        assert_eq!(run.health, 3);
        assert!(run.market_line.contains("dolu"));
        run.health = 1;
        run.buy(1);
        assert_eq!(run.health, 3);
        run.buy(2);
        assert_eq!(run.max_health, 4);
        assert_eq!(run.health, 4);
        run.max_health = 6;
        run.health = 6;
        let gold = run.gold;
        run.buy(2);
        assert_eq!(run.gold, gold);
        assert!(run.market_line.contains("sınır"));
        run.close_market();
        assert_eq!(run.phase, Phase::AwaitRoll);
    }

    #[test]
    fn poor_and_closed_market_do_not_spend() {
        let mut run = Run::new(1);
        run.begin_descent();
        run.gold = 10;
        run.health = 1;
        run.open_market();
        run.buy(0);
        assert_eq!(run.gold, 10);
        assert_eq!(run.health, 1);
        run.close_market();
        run.buy(0);
        assert_eq!(run.phase, Phase::AwaitRoll);
    }

    #[test]
    fn tutorial_skip_starts_a_fresh_descent() {
        let mut run = Run::new(1);
        run.gold = 99;
        run.new_game();
        run.skip_tutorial();
        assert_eq!(run.phase, Phase::AwaitRoll);
        assert_eq!(run.gold, 0);
        assert_eq!(run.health, 3);
        assert_eq!(run.foe().id, EnemyId::Imp);
    }

    #[test]
    fn help_returns_to_the_menu() {
        let mut run = Run::new(1);
        run.open_help();
        for _ in 0..TUTORIAL_STEPS {
            run.advance_tutorial();
        }
        assert_eq!(run.phase, Phase::Menu);
    }

    #[test]
    fn rng_faces_stay_inside_the_die() {
        let mut rng = Pcg32::new(0xD1CE);
        let mut seen = [0u32; 7];
        for _ in 0..6000 {
            let face = rng.face(6);
            assert!((1..=6).contains(&face));
            seen[face as usize] += 1;
        }
        assert!(seen[1..=6].iter().all(|n| *n > 700));
        assert_eq!(Pcg32::new(7).face(12), Pcg32::new(7).face(12));
    }

    #[test]
    fn gems_flow_from_defeated_foes_and_survive_the_menu() {
        let mut run = Run::new(1);
        run.begin_descent();
        // Raunt kazancı elmas vermez; elmas düello sonunda düşer.
        run.apply_roll(6, 1);
        run.reveal();
        assert_eq!(run.meta.gems, 0);
        run.acknowledge_roll();
        run.apply_roll(6, 2);
        run.reveal();
        assert_eq!(run.meta.gems, 1);
        assert!(run.line.contains("+1 elmas"));
        run.acknowledge_roll();
        // Gölge İblis iki rauntla yenilir: 2 elmas.
        run.apply_roll(6, 1);
        run.reveal();
        run.acknowledge_roll();
        run.apply_roll(6, 2);
        run.reveal();
        run.acknowledge_roll();
        assert_eq!(run.meta.gems, 3);
        // Kayıp elmas getirmez; canı bitiren kayıp inişi bitirir.
        run.health = 1;
        run.apply_roll(1, 6);
        run.reveal();
        run.acknowledge_roll();
        run.apply_roll(1, 6);
        run.reveal();
        assert_eq!(run.phase, Phase::Dead);
        assert_eq!(run.meta.gems, 3);
        run.to_menu();
        assert_eq!(run.meta.gems, 3);
        // Yeni iniş kalıcı paraya dokunmaz.
        run.new_game();
        run.skip_tutorial();
        assert_eq!(run.meta.gems, 3);
        assert_eq!(run.gold, 0);
    }

    #[test]
    fn every_enemy_pays_a_gem_bounty() {
        for id in EnemyId::ALL {
            let foe = enemy(id);
            assert!((1..=5).contains(&foe.gems), "{id:?} elmas ödülü makul değil");
        }
        let order: Vec<i32> = EnemyId::ALL.iter().map(|id| enemy(*id).gems).collect();
        let mut sorted = order.clone();
        sorted.sort_unstable();
        assert_eq!(order, sorted, "elmas ödülü aşama sırasıyla artmalı");
    }

    #[test]
    fn points_bonus_is_added_after_the_face() {
        let mut run = Run::new(1);
        run.meta.points = 2;
        run.begin_descent();
        run.apply_roll(3, 4);
        assert_eq!(run.combat.player_total, 5);
        assert_eq!(run.combat.enemy_total, 4);
        assert_eq!(run.combat.outcome, Some(Outcome::Player));
    }

    #[test]
    fn shop_sells_points_then_skins() {
        let mut run = Run::new(1);
        run.meta.gems = 1000;
        run.open_shop();
        // Zar puanı üç seviye: 40, 120, 300.
        run.buy_shop(0);
        assert_eq!(run.meta.points, 1);
        assert_eq!(run.meta.gems, 960);
        run.buy_shop(0);
        run.buy_shop(0);
        assert_eq!(run.meta.points, 3);
        assert_eq!(run.meta.gems, 540);
        run.buy_shop(0);
        assert!(run.shop_line.contains("tamam"));
        assert_eq!(run.meta.gems, 540);
        // Kan Zar 80 elmas; alınınca ele alınır.
        run.buy_shop(2);
        assert_eq!(run.meta.gems, 460);
        assert_eq!(run.meta.active_skin(), "d6-kan");
        // Sahip olunan satır yeniden ele alma olur, para harcamaz.
        run.buy_shop(1);
        assert_eq!(run.meta.gems, 460);
        assert_eq!(run.meta.active_skin(), "d6");
        // Pahalı satır parayı yanmaz.
        run.meta.gems = 10;
        run.buy_shop(3);
        assert_eq!(run.meta.gems, 10);
        assert!(run.shop_line.contains("yetmiyor"));
        // Mağaza yalnız menüden açılır, kapanışı menüye döner.
        run.close_shop();
        assert_eq!(run.phase, Phase::Menu);
        run.buy_shop(0);
        assert_eq!(run.meta.points, 3);
    }

    #[test]
    fn shop_ignores_outside_the_counter() {
        let mut run = Run::new(1);
        run.open_shop();
        run.close_shop();
        run.buy_shop(0);
        assert_eq!(run.meta.points, 0);
        run.open_shop();
        // İblis düellosu mağazayı açmaz.
        run.phase = Phase::AwaitRoll;
        let revision = run.revision;
        run.open_shop();
        assert_eq!(run.phase, Phase::AwaitRoll);
        assert_eq!(run.revision, revision);
    }

    #[test]
    fn starter_meta_keeps_the_bone_die() {
        let meta = Meta::starter();
        assert_eq!(meta.active_skin(), "d6");
        assert!(meta.owned & 1 == 1);
        assert_eq!(SKINS[0].price, 0);
    }
}
