//! Starling Economy Shop 0.8.0
//! Chest-menu UI prototype based on the public menu API used by Tom's Simple Storage.
//! This milestone replaces the custom widget/button screen with a real 6-row server menu.

use std::collections::HashMap;
use std::sync::Mutex;

use mod_api::{
    Command, Flow, Hooks, Host, Identifier, ItemStack, MenuClickedEvent, MenuClosedEvent,
    MenuReplace, PlayerLoggedInEvent, RegisterCommandsEvent, RunModCommandEvent, ServerHost, Text,
};

const MOD_ID: &str = "starling_economy_shop";
const MENU_TITLE: &str = "Economy Shop";

const fn coins(n: u64) -> u64 {
    n * 100
}

/// Every priced item: (id, buy price, sell price) in cents. A sell price of 0 means the shop does not buy it.
/// Sell prices start from EZShop 1.0 (diamond, iron ingot, dirt, gold ingot, coal, stone) and BasicShop's
/// categories. Buy prices are set so that nothing can be bought, smelted or crafted, and sold for a profit.
/// Edit or delete lines here: the Sell page, Sell All, /sellall, Top Sellers and the price list all follow this table.
const CATALOG: &[(&str, u64, u64)] = &[
    // Miner
    ("minecraft:cobblestone", coins(10), coins(1)),
    ("minecraft:stone", coins(12), coins(5)),
    ("minecraft:dirt", coins(3), coins(1)),
    ("minecraft:grass_block", coins(3), 0),
    ("minecraft:coal", coins(12), coins(5)),
    ("minecraft:coal_block", coins(108), coins(45)),
    ("minecraft:raw_copper", coins(10), coins(4)),
    ("minecraft:raw_copper_block", coins(90), coins(36)),
    ("minecraft:copper_ore", coins(16), 0),
    ("minecraft:copper_ingot", coins(20), coins(8)),
    ("minecraft:raw_iron", coins(20), coins(8)),
    ("minecraft:raw_iron_block", coins(180), coins(72)),
    ("minecraft:iron_ore", coins(20), 0),
    ("minecraft:deepslate_iron_ore", coins(20), 0),
    ("minecraft:iron_ingot", coins(25), coins(10)),
    ("minecraft:iron_block", coins(225), coins(90)),
    ("minecraft:iron_nugget", coins(3), 0),
    ("minecraft:raw_gold", coins(125), coins(10)),
    ("minecraft:raw_gold_block", coins(1125), coins(90)),
    ("minecraft:nether_gold_ore", coins(125), 0),
    ("minecraft:gold_ingot", coins(125), coins(50)),
    ("minecraft:gold_block", coins(1125), coins(450)),
    ("minecraft:gold_nugget", coins(8), 0),
    ("minecraft:redstone", coins(12), coins(5)),
    ("minecraft:redstone_block", coins(108), coins(45)),
    ("minecraft:redstone_torch", coins(18), coins(7)),
    ("minecraft:repeater", coins(35), coins(14)),
    ("minecraft:comparator", coins(45), coins(18)),
    ("minecraft:piston", coins(60), coins(24)),
    ("minecraft:sticky_piston", coins(80), coins(32)),
    ("minecraft:observer", coins(55), coins(22)),
    ("minecraft:dispenser", coins(50), coins(20)),
    ("minecraft:dropper", coins(45), coins(18)),
    ("minecraft:hopper", coins(100), 0),
    ("minecraft:target", coins(40), coins(16)),
    ("minecraft:lever", coins(8), coins(3)),
    ("minecraft:daylight_detector", coins(65), coins(26)),
    ("minecraft:redstone_lamp", coins(35), coins(14)),
    ("minecraft:tripwire_hook", coins(15), coins(6)),
    ("minecraft:stone_button", coins(5), coins(2)),
    ("minecraft:stone_pressure_plate", coins(12), coins(5)),
    ("minecraft:lightning_rod", coins(30), coins(12)),
    ("minecraft:rail", coins(15), coins(6)),
    ("minecraft:powered_rail", coins(35), coins(14)),
    ("minecraft:detector_rail", coins(25), coins(10)),
    ("minecraft:activator_rail", coins(25), coins(10)),
    ("minecraft:tnt", coins(45), coins(18)),
    ("minecraft:lapis_lazuli", coins(15), coins(6)),
    ("minecraft:lapis_block", coins(135), coins(54)),
    ("minecraft:diamond", coins(250), coins(100)),
    ("minecraft:diamond_block", coins(2250), coins(900)),
    ("minecraft:deepslate_diamond_ore", coins(250), 0),
    ("minecraft:emerald", coins(150), coins(60)),
    ("minecraft:emerald_block", coins(1350), coins(540)),
    ("minecraft:obsidian", coins(50), coins(20)),
    ("minecraft:quartz", coins(30), coins(12)),
    ("minecraft:amethyst_shard", coins(20), coins(8)),
    ("minecraft:ancient_debris", coins(1000), coins(400)),
    ("minecraft:netherite_scrap", coins(1000), 0),
    ("minecraft:netherite_ingot", coins(5000), 0),
    ("minecraft:netherite_block", coins(45000), 0),
    // Farmer
    ("minecraft:wheat_seeds", coins(2), coins(1)),
    ("minecraft:wheat", coins(5), coins(2)),
    ("minecraft:carrot", coins(5), coins(2)),
    ("minecraft:potato", coins(5), coins(2)),
    ("minecraft:beetroot_seeds", coins(2), coins(1)),
    ("minecraft:beetroot", coins(5), coins(2)),
    ("minecraft:sugar_cane", coins(4), coins(1)),
    ("minecraft:bamboo", coins(7), 450),
    ("minecraft:cactus", coins(4), coins(1)),
    ("minecraft:pumpkin", coins(8), coins(3)),
    ("minecraft:melon_slice", coins(2), coins(1)),
    ("minecraft:nether_wart", coins(10), coins(4)),
    ("minecraft:cocoa_beans", coins(6), coins(2)),
    ("minecraft:kelp", coins(2), coins(1)),
    ("minecraft:sweet_berries", coins(3), coins(1)),
    // Hunter
    ("minecraft:rotten_flesh", coins(2), coins(1)),
    ("minecraft:bone", coins(4), coins(2)),
    ("minecraft:bone_block", coins(36), coins(18)),
    ("minecraft:string", coins(4), coins(2)),
    ("minecraft:spider_eye", coins(6), coins(3)),
    ("minecraft:gunpowder", coins(8), coins(4)),
    ("minecraft:ender_pearl", coins(50), coins(20)),
    ("minecraft:slime_ball", coins(15), coins(6)),
    ("minecraft:slime_block", coins(135), coins(54)),
    ("minecraft:blaze_rod", coins(30), coins(12)),
    ("minecraft:ghast_tear", coins(100), coins(40)),
    ("minecraft:magma_cream", coins(25), coins(10)),
    ("minecraft:leather", coins(8), coins(3)),
    ("minecraft:feather", coins(4), coins(2)),
    ("minecraft:shulker_shell", coins(150), coins(60)),
    ("minecraft:phantom_membrane", coins(40), coins(16)),
    // Woodcutter
    ("minecraft:oak_log", coins(10), coins(4)),
    ("minecraft:birch_log", coins(10), coins(4)),
    ("minecraft:spruce_log", coins(10), coins(4)),
    ("minecraft:jungle_log", coins(10), coins(4)),
    ("minecraft:acacia_log", coins(10), coins(4)),
    ("minecraft:dark_oak_log", coins(10), coins(4)),
    ("minecraft:mangrove_log", coins(10), coins(4)),
    ("minecraft:cherry_log", coins(10), coins(4)),
    ("minecraft:oak_sapling", coins(5), coins(2)),
    ("minecraft:birch_sapling", coins(5), coins(2)),
    ("minecraft:spruce_sapling", coins(5), coins(2)),
    ("minecraft:jungle_sapling", coins(5), coins(2)),
    ("minecraft:acacia_sapling", coins(5), coins(2)),
    ("minecraft:dark_oak_sapling", coins(5), coins(2)),
    // Fisher
    ("minecraft:cod", coins(15), coins(6)),
    ("minecraft:salmon", coins(20), coins(8)),
    ("minecraft:pufferfish", coins(50), coins(20)),
    ("minecraft:tropical_fish", coins(60), coins(25)),
    ("minecraft:ink_sac", coins(10), coins(4)),
    ("minecraft:glow_ink_sac", coins(25), coins(10)),
    // Adventurer
    ("minecraft:heart_of_the_sea", coins(2500), coins(1000)),
    ("minecraft:saddle", coins(300), coins(120)),
    ("minecraft:name_tag", coins(150), coins(60)),
    ("minecraft:iron_horse_armor", coins(200), coins(80)),
    ("minecraft:golden_horse_armor", coins(250), coins(100)),
    ("minecraft:diamond_horse_armor", coins(500), coins(200)),
    ("minecraft:sponge", coins(800), coins(320)),
    ("minecraft:echo_shard", coins(800), coins(300)),
    ("minecraft:music_disc_13", coins(1000), coins(400)),
    ("minecraft:music_disc_cat", coins(1000), coins(400)),
    // Big-ticket items that are bought but never sold back
    ("minecraft:golden_apple", coins(200), 0),
    ("minecraft:golden_carrot", coins(50), 0),
    ("minecraft:trident", coins(5000), 0),
    ("minecraft:mace", coins(8000), 0),
    ("minecraft:ender_chest", coins(1500), 0),
    ("minecraft:shulker_box", coins(1800), 0),
    ("minecraft:anvil", coins(300), 0),
    ("minecraft:hopper", coins(100), 0),
    ("minecraft:experience_bottle", coins(300), 0),
    ("minecraft:ender_eye", coins(120), 0),
];

/// Items that can only be bought a limited number of times per player. Counts reset when the server restarts.
const LIMITS: &[(&str, u64)] = &[
    ("minecraft:heart_of_the_sea", 1),
    ("minecraft:music_disc_13", 1),
    ("minecraft:music_disc_cat", 1),
    ("minecraft:echo_shard", 4),
    ("minecraft:ancient_debris", 8),
    ("minecraft:shulker_shell", 8),
    ("minecraft:netherite_scrap", 8),
    ("minecraft:netherite_ingot", 2),
    ("minecraft:ghast_tear", 16),
    ("minecraft:sponge", 16),
];

/// Price of any item that is not in CATALOG and is not a tool or armour piece, in cents.
const DEFAULT_BUY_CENTS: u64 = 99;
/// Number of item slots on one page of a category or the price list.
const PAGE_SIZE: usize = 28;

/// What a player starts with.
const START_BALANCE_CENTS: u64 = coins(1000);

/// Dynamic selling: every unit sold lowers that item's sell price, and the drop fades over time.
/// SATURATION_UNITS is how many units of one item bring its price to half; the drop halves every
/// RECOVERY_HALF_LIFE_SECS of real time. Set DYNAMIC_PRICING to false for fixed prices.
const DYNAMIC_PRICING: bool = true;
const SATURATION_UNITS: f64 = 4096.0;
const RECOVERY_HALF_LIFE_SECS: f64 = 1800.0;

/// Daily reward: DAILY_BASE_CENTS plus DAILY_STREAK_BONUS_CENTS for each extra day in a row (up to DAILY_MAX_STREAK).
const DAILY_COOLDOWN_SECS: u64 = 24 * 3600;
const DAILY_STREAK_WINDOW_SECS: u64 = 48 * 3600;
const DAILY_BASE_CENTS: u64 = coins(50);
const DAILY_STREAK_BONUS_CENTS: u64 = coins(10);
const DAILY_MAX_STREAK: u32 = 10;

/// Daily deals: DEAL_COUNT items from the Farmer to Adventurer part of CATALOG cost DEAL_DISCOUNT_PERCENT less for one UTC day.
const DEAL_COUNT: usize = 3;
const DEAL_DISCOUNT_PERCENT: u64 = 25;

/// Purchases at or above this total need a second click to confirm.
const CONFIRM_ABOVE_CENTS: u64 = coins(1000);
/// Most items one player can keep in Favourites (one page).
const FAVOURITES_LIMIT: usize = 28;

/// Each UTC day one catalogue category sells for this much more.
const FEATURED_BONUS_PERCENT: u64 = 25;
/// Bonus for finishing the daily contract, as a percentage of the base value of the items asked for.
const CONTRACT_BONUS_PERCENT: u64 = 25;
/// Tell players about the daily reward, the featured category and the contract when they join.
const WELCOME_MESSAGE: bool = true;

const CATEGORY_NAMES: [&str; 6] = ["Miner", "Farmer", "Hunter", "Woodcutter", "Fisher", "Adventurer"];

/// Daily missions: every UTC day MISSION_SLOTS missions are picked from a pool of seven. Rewards are fixed cash amounts,
/// so they cannot be farmed by trading more. Finishing all of them pays MISSION_BONUS_CENTS on top.
const MISSION_SLOTS: usize = 3;
const MISSION_BONUS_CENTS: u64 = coins(50);

/// Files inside the world's mod data folder (<world>/horizon-mod-data/starling_economy_shop/).
const WALLET_FILE: &str = "wallets.txt";
const STATS_FILE: &str = "stats.txt";
const HISTORY_FILE: &str = "history.txt";
const DAILY_FILE: &str = "daily.txt";
const FAVOURITES_FILE: &str = "favourites.txt";
const PLAYERSTATS_FILE: &str = "playerstats.txt";
const CONTRACTS_FILE: &str = "contracts.txt";
const MISSIONS_FILE: &str = "missions.txt";
/// Newest transactions kept per player.
const HISTORY_LIMIT: usize = 20;

/// Message templates (EZShop's config.yml messages). %amount% becomes a money amount.
const MSG_SELL_SUCCESS: &str = "[Shop] You have sold your items for %amount%.";
const MSG_INVALID_ITEMS: &str = "[Shop] No sellable items found.";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Home,
    Buy,
    Sell,
    Balance,
    Prices,
    Categories,
    Blocks,
    Ores,
    Food,
    Tools,
    Combat,
    Misc,
    Redstone,
    Farmer,
    Hunter,
    Woodcutter,
    Fisher,
    Adventurer,
    TopSellers,
    History,
    Favourites,
    Deals,
    Stats,
    Missions,
    Quantity,
}

struct Session {
    window: i32,
    page: Page,
    page_index: usize,
    sell_slots: HashMap<usize, u32>,
    pending_item: Option<(&'static str, &'static str)>,
    return_page: Option<(Page, usize)>,
}

#[derive(Default)]
pub struct Mod {
    sessions: Mutex<HashMap<u128, Session>>,
    // In-memory wallet for this development milestone. Persistent world saving is a later step.
    balances: Mutex<HashMap<u128, u64>>,
    // Sales statistics for the Top Sellers page: catalogue index -> (units sold, cents paid out).
    stats: Mutex<HashMap<usize, (u64, u64)>>,
    // Purchases of limited items: (player, item id) -> units bought since the server started.
    purchased: Mutex<HashMap<(u128, String), u64>>,
    // Recent transactions per player, oldest first.
    history: Mutex<HashMap<u128, Vec<String>>>,
    // True once the saved wallets, stats and history have been read from the world.
    loaded: Mutex<bool>,
    // Recent sales per catalogue item for dynamic prices: index -> (units, unix time of last update).
    recent: Mutex<HashMap<usize, (f64, u64)>>,
    // Daily reward: player -> (unix time of last claim, current streak).
    daily: Mutex<HashMap<u128, (u64, u32)>>,
    // Favourite item ids per player.
    favourites: Mutex<HashMap<u128, Vec<String>>>,
    // A big purchase waiting for its confirming click: player -> (item id, quantity).
    armed: Mutex<HashMap<u128, (String, u64)>>,
    // Lifetime totals per player for the My Stats page.
    pstats: Mutex<HashMap<u128, PlayerStats>>,
    // Daily contract progress: player -> (UTC day number, units sold, reward paid).
    contracts: Mutex<HashMap<u128, (u64, u64, bool)>>,
    // Daily mission progress per player.
    missions: Mutex<HashMap<u128, MissionState>>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum MissionKind {
    SellUnits,
    EarnCents,
    Variety,
    CategoryUnits(usize),
    ClaimDaily,
    DealBuy,
    SellAll,
}

#[derive(Clone, Copy)]
struct Mission {
    kind: MissionKind,
    target: u64,
    reward: u64,
}

/// One player's mission progress for one UTC day. `done` means finished and paid.
#[derive(Clone, Copy, Default)]
struct MissionState {
    day: u64,
    progress: [u64; MISSION_SLOTS],
    done: [bool; MISSION_SLOTS],
    bonus_paid: bool,
    variety_mask: u128,
}

/// Something a player did that missions can count.
#[derive(Clone, Copy)]
enum Activity {
    Sold { index: usize, units: u64, cents: u64 },
    Bought { deal: bool },
    Claimed,
    UsedSellAll,
}

/// The missions for one UTC day. The same for every player.
fn missions_today(now: u64) -> Vec<Mission> {
    let day = now / 86_400;
    // A different category from the featured one, so one category is not rewarded twice.
    let category = ((day + 3) % 6) as usize;
    let pool = [
        Mission { kind: MissionKind::SellUnits, target: 120, reward: coins(40) },
        Mission { kind: MissionKind::EarnCents, target: coins(400), reward: coins(50) },
        Mission { kind: MissionKind::Variety, target: 6, reward: coins(60) },
        Mission { kind: MissionKind::CategoryUnits(category), target: 48, reward: coins(50) },
        Mission { kind: MissionKind::ClaimDaily, target: 1, reward: coins(20) },
        Mission { kind: MissionKind::DealBuy, target: 1, reward: coins(25) },
        Mission { kind: MissionKind::SellAll, target: 1, reward: coins(15) },
    ];
    let hash = day.wrapping_mul(0x9E37_79B9_7F4A_7C15).wrapping_add(11).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    let start = ((hash >> 13) % 7) as usize;
    let step = 1 + ((hash >> 29) % 3) as usize;
    // 7 is prime and step is 1 to 3, so these positions are always different.
    (0..MISSION_SLOTS).map(|n| pool[(start + n * step) % 7]).collect()
}

/// Counts one activity toward the missions. Returns the missions finished by it, whether the all-missions bonus
/// was just earned, and whether any progress changed. It pays nothing: the caller does.
fn apply_activity(state: &mut MissionState, missions: &[Mission], activity: Activity) -> (Vec<usize>, bool, bool) {
    let mut finished: Vec<usize> = Vec::new();
    let mut changed = false;
    for (slot, mission) in missions.iter().enumerate().take(MISSION_SLOTS) {
        if state.done[slot] { continue; }
        let before = state.progress[slot];
        let after = match (mission.kind, activity) {
            (MissionKind::SellUnits, Activity::Sold { units, .. }) => before.saturating_add(units),
            (MissionKind::EarnCents, Activity::Sold { cents, .. }) => before.saturating_add(cents),
            (MissionKind::Variety, Activity::Sold { index, .. }) => {
                if index < 128 {
                    state.variety_mask |= 1u128 << index;
                }
                u64::from(state.variety_mask.count_ones())
            }
            (MissionKind::CategoryUnits(category), Activity::Sold { index, units, .. }) if category_of(index) == category => {
                before.saturating_add(units)
            }
            (MissionKind::ClaimDaily, Activity::Claimed) => 1,
            (MissionKind::DealBuy, Activity::Bought { deal: true }) => before.saturating_add(1),
            (MissionKind::SellAll, Activity::UsedSellAll) => before.saturating_add(1),
            _ => before,
        };
        if after != before {
            changed = true;
            state.progress[slot] = after;
        }
        if after >= mission.target {
            state.done[slot] = true;
            finished.push(slot);
        }
    }
    let bonus = !state.bonus_paid && missions.len() >= MISSION_SLOTS && state.done.iter().all(|done| *done);
    if bonus {
        state.bonus_paid = true;
    }
    (finished, bonus, changed)
}

fn mission_title(mission: &Mission) -> String {
    match mission.kind {
        MissionKind::SellUnits => format!("Sell {} items", mission.target),
        MissionKind::EarnCents => format!("Earn {} from sales", money(mission.target)),
        MissionKind::Variety => format!("Sell {} different items", mission.target),
        MissionKind::CategoryUnits(category) => format!("Sell {} {} items", mission.target, CATEGORY_NAMES[category.min(5)]),
        MissionKind::ClaimDaily => "Claim your daily reward".to_string(),
        MissionKind::DealBuy => "Buy an item from Daily Deals".to_string(),
        MissionKind::SellAll => "Use Sell All or Quick Sell".to_string(),
    }
}

fn mission_progress_text(mission: &Mission, progress: u64) -> String {
    match mission.kind {
        MissionKind::EarnCents => format!("{} / {}", money(progress.min(mission.target)), money(mission.target)),
        _ => format!("{} / {}", progress.min(mission.target), mission.target),
    }
}

fn mission_icon(kind: MissionKind) -> &'static str {
    match kind {
        MissionKind::SellUnits => "minecraft:hopper",
        MissionKind::EarnCents => "minecraft:emerald",
        MissionKind::Variety => "minecraft:ender_chest",
        MissionKind::CategoryUnits(category) => {
            ["minecraft:iron_pickaxe", "minecraft:wheat", "minecraft:bone", "minecraft:oak_log", "minecraft:cod", "minecraft:saddle"][category.min(5)]
        }
        MissionKind::ClaimDaily => "minecraft:gold_nugget",
        MissionKind::DealBuy => "minecraft:name_tag",
        MissionKind::SellAll => "minecraft:barrel",
    }
}

#[derive(Clone, Copy, Default)]
struct PlayerStats {
    sold_cents: u64,
    spent_cents: u64,
    sold_units: u64,
    bought_units: u64,
    rewards_cents: u64,
    best_sale_cents: u64,
}

/// First catalogue index of each category (Miner, Farmer, Hunter, Woodcutter, Fisher, Adventurer), then the end.
fn category_bounds() -> [usize; 7] {
    let at = |id: &str| CATALOG.iter().position(|entry| entry.0 == id).unwrap_or(0);
    [
        0,
        at("minecraft:wheat_seeds"),
        at("minecraft:rotten_flesh"),
        at("minecraft:oak_log"),
        at("minecraft:cod"),
        at("minecraft:heart_of_the_sea"),
        CATALOG.len(),
    ]
}

fn category_of(index: usize) -> usize {
    let bounds = category_bounds();
    (1..6).filter(|category| index >= bounds[*category]).count().min(5)
}

/// The category that sells for a bonus on this UTC day.
fn featured_today(now: u64) -> usize {
    ((now / 86_400) % 6) as usize
}

/// A sell price with today's featured-category bonus added.
fn boosted_base(index: usize, base: u64, now: u64) -> u64 {
    if category_of(index) == featured_today(now) {
        base.saturating_mul(100 + FEATURED_BONUS_PERCENT) / 100
    } else {
        base
    }
}

/// Today's contract: (catalogue index, units to sell, bonus in cents). Items come from Farmer to Fisher.
fn contract_today(now: u64) -> Option<(usize, u64, u64)> {
    let bounds = category_bounds();
    let (first, last) = (bounds[1], bounds[5]);
    if last <= first { return None; }
    let span = (last - first) as u64;
    let day = now / 86_400;
    let hash = day.wrapping_mul(0x9E37_79B9_7F4A_7C15).wrapping_add(7).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    let index = first + ((hash >> 11) % span) as usize;
    let sell = CATALOG[index].2;
    if sell == 0 { return None; }
    let target = if sell < coins(5) { 64 } else if sell < coins(20) { 32 } else if sell < coins(60) { 16 } else { 4 };
    Some((index, target, sell.saturating_mul(target).saturating_mul(CONTRACT_BONUS_PERCENT) / 100))
}

fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .unwrap_or(0)
}

/// Money for selling `units` of an item whose base price is `base` cents, when `recent` units were sold lately.
/// With dynamic pricing the unit price falls as base * S / (S + sold); this is the sum over the units sold.
fn proceeds_cents(base: u64, recent: f64, units: u64) -> u64 {
    let fixed = base.saturating_mul(units);
    if !DYNAMIC_PRICING { return fixed; }
    let total = base as f64 * SATURATION_UNITS * ((SATURATION_UNITS + recent + units as f64) / (SATURATION_UNITS + recent)).ln();
    (total.round().max(0.0) as u64).min(fixed)
}

fn unit_price_cents(base: u64, recent: f64) -> u64 {
    if !DYNAMIC_PRICING { return base; }
    ((base as f64 * SATURATION_UNITS) / (SATURATION_UNITS + recent)).round() as u64
}

fn modifier_percent(recent: f64) -> u64 {
    ((SATURATION_UNITS / (SATURATION_UNITS + recent)) * 100.0).round() as u64
}

/// Catalogue indices of today's deals.
fn deal_ids(now: u64) -> Vec<&'static str> {
    let first = CATALOG.iter().position(|entry| entry.0 == "minecraft:wheat_seeds");
    let last = CATALOG.iter().position(|entry| entry.0 == "minecraft:music_disc_cat");
    let (Some(first), Some(last)) = (first, last) else { return Vec::new(); };
    if last < first + DEAL_COUNT { return Vec::new(); }
    let span = (last - first + 1) as u64;
    let day = now / 86_400;
    let mut picks: Vec<usize> = Vec::new();
    let mut step = 0u64;
    while picks.len() < DEAL_COUNT && step < 1000 {
        let hash = day.wrapping_mul(2_654_435_761).wrapping_add(step.wrapping_mul(40_503)).wrapping_mul(2_246_822_519);
        let index = first + ((hash >> 7) % span) as usize;
        if !picks.contains(&index) {
            picks.push(index);
        }
        step += 1;
    }
    picks.into_iter().map(|index| CATALOG[index].0).collect()
}

fn is_deal_today(id: &str) -> bool {
    deal_ids(now_secs()).iter().any(|deal| *deal == id)
}

/// What the item costs to buy right now, in cents (today's deal discount included).
fn current_buy_cents(id: &str) -> u64 {
    let base = buy_price_cents(id);
    if is_deal_today(id) {
        base.saturating_mul(100 - DEAL_DISCOUNT_PERCENT) / 100
    } else {
        base
    }
}

/// Finds a shop item (with its display name) by id in any category.
fn find_entry(id: &str) -> Option<(&'static str, &'static str)> {
    [
        Page::Blocks, Page::Ores, Page::Food, Page::Tools, Page::Combat, Page::Misc, Page::Redstone,
        Page::Farmer, Page::Hunter, Page::Woodcutter, Page::Fisher, Page::Adventurer,
    ]
    .into_iter()
    .find_map(|page| category_entries(page).0.into_iter().find(|entry| entry.0 == id))
}

enum DataFile {
    Text(String),
    Missing,
    Unavailable,
}

// All access to the world data folder goes through these two functions.
fn read_data(host: &dyn ServerHost, name: &str) -> DataFile {
    let Ok(path) = mod_api::ConfigPath::new(name) else { return DataFile::Unavailable; };
    match host.world_data_files().read(&path) {
        Ok(bytes) => DataFile::Text(String::from_utf8_lossy(&bytes).into_owned()),
        Err(error) => {
            if format!("{error:?}").contains("NotFound") { DataFile::Missing } else { DataFile::Unavailable }
        }
    }
}

fn write_data(host: &dyn ServerHost, name: &str, text: &str) -> bool {
    let Ok(path) = mod_api::ConfigPath::new(name) else { return false; };
    host.world_data_files().write(&path, text.as_bytes()).is_ok()
}

fn msg(template: &str, cents: u64) -> String {
    template.replace("%amount%", &money(cents))
}

fn catalog_entry(id: &str) -> Option<&'static (&'static str, u64, u64)> {
    CATALOG.iter().find(|entry| entry.0 == id)
}

/// Price of tools, weapons and armour by material. Smeltable metal gear is priced above its nugget value.
fn tier_buy_cents(id: &str) -> u64 {
    let name = id.rsplit(':').next().unwrap_or(id);
    let gear = ["_pickaxe", "_axe", "_shovel", "_hoe", "_sword", "_helmet", "_chestplate", "_leggings", "_boots"]
        .iter()
        .any(|suffix| name.ends_with(*suffix));
    if gear {
        if name.starts_with("netherite_") { return coins(600); }
        if name.starts_with("diamond_") { return coins(800); }
        if name.starts_with("golden_") { return coins(300); }
        if name.starts_with("iron_") { return coins(80); }
        if name.starts_with("stone_") { return coins(15); }
        if name.starts_with("wooden_") { return coins(10); }
        if name.starts_with("leather_") { return coins(40); }
    }
    DEFAULT_BUY_CENTS
}

fn buy_price_cents(id: &str) -> u64 {
    match catalog_entry(id) {
        Some(entry) => entry.1,
        None => tier_buy_cents(id),
    }
}

fn limit_for(id: &str) -> Option<u64> {
    LIMITS.iter().find(|entry| entry.0 == id).map(|entry| entry.1)
}

fn is_category(page: Page) -> bool {
    matches!(
        page,
        Page::Blocks | Page::Ores | Page::Food | Page::Tools | Page::Combat | Page::Misc | Page::Redstone
            | Page::Farmer | Page::Hunter | Page::Woodcutter | Page::Fisher | Page::Adventurer
    )
}

fn page_total(page: Page) -> usize {
    if page == Page::Prices { CATALOG.len() } else { category_entries(page).0.len() }
}

/// Resolves every sellable catalogue item to its registry key once, so a menu or a Sell All does not repeat it per stack.
fn price_table(host: &dyn Host) -> Vec<(usize, mod_api::ItemKey, u64)> {
    CATALOG
        .iter()
        .enumerate()
        .filter_map(|(index, entry)| {
            if entry.2 == 0 { return None; }
            let key = host.item_key(&Identifier::parse(entry.0).ok()?)?;
            Some((index, key, entry.2))
        })
        .collect()
}

fn lookup(table: &[(usize, mod_api::ItemKey, u64)], item: mod_api::ItemKey) -> Option<(usize, u64)> {
    table.iter().find(|entry| entry.1 == item).map(|entry| (entry.0, entry.2))
}

/// A plain item with no custom name, so it stacks with the same item found in the world.
fn plain_item(host: &dyn Host, id: &str) -> Option<ItemStack> {
    let key = host.item_key(&Identifier::parse(id).ok()?)?;
    ItemStack::new(key, 1)
}

/// "minecraft:iron_ingot" becomes "Iron Ingot".
fn pretty(id: &str) -> String {
    id.rsplit(':')
        .next()
        .unwrap_or(id)
        .split('_')
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn with_lore(mut stack: ItemStack, lines: &[String]) -> ItemStack {
    let mut patch = mod_api::Compound::new();
    patch.insert(
        "minecraft:lore".into(),
        mod_api::Tag::List(lines.iter().map(|line| mod_api::Tag::String(line.as_str().into())).collect()),
    );
    let _ = stack.apply_components(&patch);
    stack
}

fn money(cents: u64) -> String {
    format!("${}.{:02}", cents / 100, cents % 100)
}

fn say(host: &mut dyn ServerHost, uuid: u128, line: String) {
    if let Some(player) = host.player(uuid) {
        let _ = player.tell(host, Text::literal(line));
    }
}

fn make_item(host: &dyn Host, id: &str, title: &str, lore: &[&str]) -> Option<ItemStack> {
    let key = host.item_key(&Identifier::parse(id).ok()?)?;
    let mut stack = ItemStack::new(key, 1)?;
    let mut patch = mod_api::Compound::new();
    patch.insert("minecraft:custom_name".into(), mod_api::Tag::String(title.into()));
    if !lore.is_empty() {
        patch.insert(
            "minecraft:lore".into(),
            mod_api::Tag::List(lore.iter().map(|line| mod_api::Tag::String((*line).into())).collect()),
        );
    }
    let _ = stack.apply_components(&patch);
    Some(stack)
}

fn put(host: &dyn Host, slots: &mut [Option<ItemStack>], slot: usize, id: &str, title: &str, lore: &[&str]) {
    if slot < slots.len() {
        slots[slot] = make_item(host, id, title, lore);
    }
}

fn page_items(host: &dyn Host, page: Page, page_index: usize, balance_cents: u64, top: &[(usize, u64, u64)], history: &[String], dynamic: &[(&'static str, &'static str)], mine: &PlayerStats) -> Vec<Option<ItemStack>> {
    let mut slots = vec![None; 54];
    let filler = make_item(host, "minecraft:gray_stained_glass_pane", " ", &[]);
    for slot in 45..54 { slots[slot] = filler.clone(); }

    match page {
        Page::Home => {
            put(host, &mut slots, 20, "minecraft:emerald", "Buy Items", &["Browse items available from the shop"]);
            put(host, &mut slots, 22, "minecraft:chest", "Sell Items", &["Sell items directly to the shop"]);
            put(host, &mut slots, 24, "minecraft:gold_ingot", "Balance", &["View your wallet"]);
            put(host, &mut slots, 31, "minecraft:book", "Item Prices", &["See what the shop buys and sells for"]);
            put(host, &mut slots, 40, "minecraft:compass", "Categories", &["Browse shop categories"]);
            put(host, &mut slots, 13, "minecraft:hopper", "Quick Sell", &["Sell everything the shop buys", "from your inventory right now"]);
            put(host, &mut slots, 29, "minecraft:nether_star", "Top Sellers", &["The most sold items so far"]);
            put(host, &mut slots, 33, "minecraft:name_tag", "Help", &["/shop /money /sellall /daily", "/deals /favourites /topsellers", "/history /mystats /contract /missions", "/shophelp"]);
            let special_line = format!("Featured today: {} (+{}% sell price)", CATEGORY_NAMES[featured_today(now_secs())], FEATURED_BONUS_PERCENT);
            put(host, &mut slots, 4, "minecraft:suspicious_stew", "Market Special", &[&special_line, "Changes every day (UTC)"]);
            put(host, &mut slots, 36, "minecraft:book", "My Stats", &["Your totals: sales, spending, rewards"]);
            put(host, &mut slots, 2, "minecraft:writable_book", "Daily Missions", &["Three tasks a day that pay cash"]);
            put(host, &mut slots, 11, "minecraft:gold_nugget", "Daily Reward", &["Claim once every 24 hours", "Playing on consecutive days pays more"]);
            put(host, &mut slots, 38, "minecraft:golden_apple", "Favourites", &["Your saved items for quick buying"]);
            put(host, &mut slots, 42, "minecraft:emerald", "Daily Deals", &["Three items at a discount today"]);
            put(host, &mut slots, 15, "minecraft:clock", "Transaction History", &["Your recent purchases and sales"]);
        }
        Page::Buy => {
            for (slot, id, name) in [
                (10usize, "minecraft:diamond", "Diamond"),
                (12, "minecraft:iron_ingot", "Iron Ingot"),
                (14, "minecraft:gold_ingot", "Gold Ingot"),
                (16, "minecraft:bread", "Bread"),
            ] {
                let price_line = format!("Price: {} each", money(current_buy_cents(id)));
                put(host, &mut slots, slot, id, name, &[&price_line, "Total = price x quantity"]);
            }
            put(host, &mut slots, 49, "minecraft:arrow", "Back", &["Return to shop"]);
        }
        Page::Sell => {
            put(host, &mut slots, 49, "minecraft:arrow", "Back", &["Return to shop"]);
            put(host, &mut slots, 53, "minecraft:emerald_block", "Sell All", &["Sell all supported items"]);
        }
        Page::Quantity => {
            put(host, &mut slots, 10, "minecraft:paper", "Buy 1", &["Purchase 1 item"]);
            put(host, &mut slots, 12, "minecraft:paper", "Buy 4", &["Purchase 4 items"]);
            put(host, &mut slots, 14, "minecraft:paper", "Buy 8", &["Purchase 8 items"]);
            put(host, &mut slots, 16, "minecraft:paper", "Buy 16", &["Purchase 16 items"]);
            put(host, &mut slots, 29, "minecraft:paper", "Buy 32", &["Purchase 32 items"]);
            put(host, &mut slots, 33, "minecraft:paper", "Buy 64", &["Purchase 64 items"]);
            put(host, &mut slots, 49, "minecraft:arrow", "Back", &["Return to item list"]);
        }
        Page::Balance => {
            let balance_text = format!("Current balance: {}", money(balance_cents));
            put(host, &mut slots, 22, "minecraft:gold_block", "Wallet", &[&balance_text, "Your current shop balance"]);
            put(host, &mut slots, 49, "minecraft:arrow", "Back", &["Return to shop"]);
        }
        Page::Prices => {
            let visible: Vec<usize> = (10usize..44).filter(|s| s % 9 != 0 && s % 9 != 8).collect();
            let start = page_index.saturating_mul(visible.len());
            for (slot, entry) in visible.iter().zip(CATALOG.iter().skip(start).take(visible.len())) {
                let title = pretty(entry.0);
                let buy_line = format!("Buy price: {} each", money(entry.1));
                let sell_line = if entry.2 > 0 {
                    format!("Sell price: {} each", money(entry.2))
                } else {
                    "Not bought by the shop".to_string()
                };
                put(host, &mut slots, *slot, entry.0, &title, &[&buy_line, &sell_line]);
            }
            put(host, &mut slots, 49, "minecraft:arrow", "Back", &["Return to shop"]);
            if page_index > 0 {
                put(host, &mut slots, 45, "minecraft:paper", "Previous Page", &["Go to previous page"]);
            }
            if start + visible.len() < CATALOG.len() {
                put(host, &mut slots, 53, "minecraft:map", "Next Page", &["More items"]);
            }
        }
        Page::Missions => {
            put(host, &mut slots, 49, "minecraft:arrow", "Back", &["Return to shop"]);
        }
        Page::Stats => {
            let sold_line = money(mine.sold_cents);
            let spent_line = money(mine.spent_cents);
            let rewards_line = money(mine.rewards_cents);
            let best_line = money(mine.best_sale_cents);
            let income = mine.sold_cents.saturating_add(mine.rewards_cents);
            let net_line = if income >= mine.spent_cents {
                format!("+{}", money(income - mine.spent_cents))
            } else {
                format!("-{}", money(mine.spent_cents - income))
            };
            let sold_units = format!("{} items", mine.sold_units);
            let bought_units = format!("{} items", mine.bought_units);
            put(host, &mut slots, 20, "minecraft:emerald", "Earned from Sales", &[&sold_line, &sold_units]);
            put(host, &mut slots, 22, "minecraft:gold_ingot", "Spent in the Shop", &[&spent_line, &bought_units]);
            put(host, &mut slots, 24, "minecraft:gold_nugget", "Rewards Collected", &[&rewards_line, "Daily rewards and contracts"]);
            put(host, &mut slots, 31, "minecraft:diamond", "Best Single Sale", &[&best_line]);
            put(host, &mut slots, 40, "minecraft:paper", "Net Result", &[&net_line, "Sales + rewards - spending"]);
            put(host, &mut slots, 49, "minecraft:arrow", "Back", &["Return to shop"]);
        }
        Page::Favourites => {
            let visible: Vec<usize> = (10usize..44).filter(|s| s % 9 != 0 && s % 9 != 8).collect();
            if dynamic.is_empty() {
                put(host, &mut slots, 22, "minecraft:barrier", "No favourites yet", &["Open an item's quantity page", "and tap Add to Favourites."]);
            }
            for (slot, entry) in visible.iter().zip(dynamic.iter()) {
                let price_line = format!("Price: {} each", money(current_buy_cents(entry.0)));
                put(host, &mut slots, *slot, entry.0, entry.1, &[&price_line, "Click to choose a quantity"]);
            }
            put(host, &mut slots, 49, "minecraft:arrow", "Back", &["Return to shop"]);
        }
        Page::Deals => {
            if dynamic.is_empty() {
                put(host, &mut slots, 22, "minecraft:barrier", "No deals today", &["Check back tomorrow."]);
            }
            for (slot, entry) in [20usize, 22, 24].iter().zip(dynamic.iter()) {
                let today_line = format!("Today: {} each ({}% off)", money(current_buy_cents(entry.0)), DEAL_DISCOUNT_PERCENT);
                let normal_line = format!("Normal price: {}", money(buy_price_cents(entry.0)));
                put(host, &mut slots, *slot, entry.0, entry.1, &[&today_line, &normal_line, "New deals every day (UTC)"]);
            }
            put(host, &mut slots, 49, "minecraft:arrow", "Back", &["Return to shop"]);
        }
        Page::History => {
            let history_slots = [10usize, 11, 12, 13, 14, 15, 16, 19, 20, 21, 22, 23, 24, 25];
            if history.is_empty() {
                put(host, &mut slots, 22, "minecraft:barrier", "No transactions yet", &["Buy or sell something", "and it will show here."]);
            }
            for (slot, line) in history_slots.iter().zip(history.iter()) {
                put(host, &mut slots, *slot, "minecraft:paper", line, &["Most recent first"]);
            }
            put(host, &mut slots, 49, "minecraft:arrow", "Back", &["Return to shop"]);
        }
        Page::TopSellers => {
            let top_slots = [10usize, 11, 12, 13, 14, 19, 20, 21, 22, 23];
            if top.is_empty() {
                put(host, &mut slots, 22, "minecraft:barrier", "No sales recorded", &["Nobody has sold anything yet", "since the server started."]);
            }
            for (rank, (slot, sale)) in top_slots.iter().zip(top.iter()).enumerate() {
                let entry = &CATALOG[sale.0];
                let title = format!("#{} {}", rank + 1, pretty(entry.0));
                let units_line = format!("Units sold: {}", sale.1);
                let paid_line = format!("Total paid out: {}", money(sale.2));
                let price_line = format!("Unit price: {}", money(entry.2));
                put(host, &mut slots, *slot, entry.0, &title, &[&units_line, &paid_line, &price_line]);
            }
            put(host, &mut slots, 49, "minecraft:arrow", "Back", &["Return to shop"]);
        }
        Page::Categories => {
            for (slot, id, name, lore) in [
                (10usize, "minecraft:bricks", "Blocks", "Browse building blocks"),
                (11, "minecraft:raw_iron", "Ores", "Browse ores and minerals"),
                (12, "minecraft:bread", "Food", "Browse food"),
                (13, "minecraft:iron_pickaxe", "Tools", "Browse tools"),
                (14, "minecraft:iron_sword", "Combat", "Browse combat items"),
                (15, "minecraft:ender_pearl", "Misc", "Browse miscellaneous items"),
                (16, "minecraft:wheat", "Farmer", "Crops and farming items"),
                (19, "minecraft:rotten_flesh", "Hunter", "Mob loot and drops"),
                (20, "minecraft:oak_log", "Woodcutter", "Logs and saplings"),
                (21, "minecraft:fishing_rod", "Fisher", "Fish and fishing items"),
                (22, "minecraft:saddle", "Adventurer", "Rare finds and treasure"),
                (23, "minecraft:redstone", "Redstone", "Redstone components and automation"),
            ] {
                put(host, &mut slots, slot, id, name, &[lore]);
            }
            put(host, &mut slots, 49, "minecraft:arrow", "Back", &["Return to shop"]);
        }
        Page::Blocks | Page::Ores | Page::Food | Page::Tools | Page::Combat | Page::Misc
        | Page::Redstone | Page::Farmer | Page::Hunter | Page::Woodcutter | Page::Fisher | Page::Adventurer => {
            let (entries, _) = category_entries(page);
            let visible: Vec<usize> = (10usize..44).filter(|s| s % 9 != 0 && s % 9 != 8).collect();
            let start = page_index.saturating_mul(visible.len());
            for (slot, (id, name)) in visible.iter().zip(entries.iter().skip(start).take(visible.len())) {
                let price_line = format!("Price: {} each", money(current_buy_cents(id)));
                put(host, &mut slots, *slot, id, name, &[&price_line, "Total = price x quantity"]);
            }
            put(host, &mut slots, 49, "minecraft:arrow", "Back", &["Return to categories"]);
            if page_index > 0 {
                put(host, &mut slots, 45, "minecraft:paper", "Previous Page", &["Go to previous page"]);
            }
            if start + visible.len() < entries.len() {
                put(host, &mut slots, 53, "minecraft:map", "Next Page", &["More items"]);
            }
        }
    }
    slots
}

fn category_entries(page: Page) -> (Vec<(&'static str, &'static str)>, ()) {
    let entries = match page {
        Page::Blocks => vec![
            ("minecraft:stone", "Stone"), ("minecraft:cobblestone", "Cobblestone"),
            ("minecraft:deepslate", "Deepslate"), ("minecraft:cobbled_deepslate", "Cobbled Deepslate"),
            ("minecraft:granite", "Granite"), ("minecraft:diorite", "Diorite"),
            ("minecraft:andesite", "Andesite"), ("minecraft:oak_planks", "Oak Planks"),
            ("minecraft:spruce_planks", "Spruce Planks"), ("minecraft:birch_planks", "Birch Planks"),
            ("minecraft:jungle_planks", "Jungle Planks"), ("minecraft:acacia_planks", "Acacia Planks"),
            ("minecraft:dark_oak_planks", "Dark Oak Planks"), ("minecraft:mangrove_planks", "Mangrove Planks"),
            ("minecraft:cherry_planks", "Cherry Planks"), ("minecraft:bamboo_planks", "Bamboo Planks"),
            ("minecraft:glass", "Glass"), ("minecraft:bricks", "Bricks"),
            ("minecraft:stone_bricks", "Stone Bricks"), ("minecraft:moss_block", "Moss Block"),
            ("minecraft:dirt", "Dirt"), ("minecraft:grass_block", "Grass Block"),
            ("minecraft:sand", "Sand"), ("minecraft:gravel", "Gravel"),
            ("minecraft:oak_log", "Oak Log"), ("minecraft:glass_pane", "Glass Pane"),
            ("minecraft:obsidian", "Obsidian"), ("minecraft:terracotta", "Terracotta"),
        ],
        Page::Ores => vec![
            ("minecraft:coal", "Coal"), ("minecraft:raw_iron", "Raw Iron"),
            ("minecraft:raw_gold", "Raw Gold"), ("minecraft:raw_copper", "Raw Copper"),
            ("minecraft:iron_ingot", "Iron Ingot"), ("minecraft:gold_ingot", "Gold Ingot"),
            ("minecraft:copper_ingot", "Copper Ingot"), ("minecraft:diamond", "Diamond"),
            ("minecraft:emerald", "Emerald"), ("minecraft:lapis_lazuli", "Lapis Lazuli"),
            ("minecraft:redstone", "Redstone"), ("minecraft:quartz", "Nether Quartz"),
            ("minecraft:amethyst_shard", "Amethyst Shard"), ("minecraft:netherite_scrap", "Netherite Scrap"),
            ("minecraft:netherite_ingot", "Netherite Ingot"), ("minecraft:ancient_debris", "Ancient Debris"),
            ("minecraft:coal_block", "Coal Block"), ("minecraft:iron_block", "Iron Block"),
            ("minecraft:gold_block", "Gold Block"), ("minecraft:diamond_block", "Diamond Block"),
            ("minecraft:nether_gold_ore", "Nether Gold Ore"), ("minecraft:copper_ore", "Copper Ore"),
            ("minecraft:deepslate_iron_ore", "Deepslate Iron Ore"), ("minecraft:deepslate_diamond_ore", "Deepslate Diamond Ore"),
            ("minecraft:gold_nugget", "Gold Nugget"), ("minecraft:iron_nugget", "Iron Nugget"),
            ("minecraft:netherite_block", "Netherite Block"), ("minecraft:emerald_block", "Emerald Block"),
        ],
        Page::Food => vec![
            ("minecraft:bread", "Bread"), ("minecraft:apple", "Apple"),
            ("minecraft:golden_apple", "Golden Apple"), ("minecraft:carrot", "Carrot"),
            ("minecraft:potato", "Potato"), ("minecraft:baked_potato", "Baked Potato"),
            ("minecraft:beetroot", "Beetroot"), ("minecraft:beetroot_soup", "Beetroot Soup"),
            ("minecraft:cooked_beef", "Cooked Beef"), ("minecraft:beef", "Raw Beef"),
            ("minecraft:cooked_porkchop", "Cooked Porkchop"), ("minecraft:porkchop", "Raw Porkchop"),
            ("minecraft:cooked_chicken", "Cooked Chicken"), ("minecraft:chicken", "Raw Chicken"),
            ("minecraft:cooked_mutton", "Cooked Mutton"), ("minecraft:mutton", "Raw Mutton"),
            ("minecraft:cooked_cod", "Cooked Cod"), ("minecraft:cooked_salmon", "Cooked Salmon"),
            ("minecraft:pumpkin_pie", "Pumpkin Pie"), ("minecraft:cookie", "Cookie"),
            ("minecraft:melon_slice", "Melon Slice"), ("minecraft:sweet_berries", "Sweet Berries"),
            ("minecraft:glow_berries", "Glow Berries"), ("minecraft:dried_kelp", "Dried Kelp"),
            ("minecraft:cooked_rabbit", "Cooked Rabbit"), ("minecraft:rabbit_stew", "Rabbit Stew"),
            ("minecraft:golden_carrot", "Golden Carrot"), ("minecraft:pumpkin", "Pumpkin"),
        ],
        Page::Tools => vec![
            ("minecraft:wooden_pickaxe", "Wooden Pickaxe"), ("minecraft:stone_pickaxe", "Stone Pickaxe"),
            ("minecraft:iron_pickaxe", "Iron Pickaxe"), ("minecraft:golden_pickaxe", "Golden Pickaxe"),
            ("minecraft:diamond_pickaxe", "Diamond Pickaxe"), ("minecraft:netherite_pickaxe", "Netherite Pickaxe"),
            ("minecraft:iron_axe", "Iron Axe"), ("minecraft:diamond_axe", "Diamond Axe"),
            ("minecraft:iron_shovel", "Iron Shovel"), ("minecraft:diamond_shovel", "Diamond Shovel"),
            ("minecraft:iron_hoe", "Iron Hoe"), ("minecraft:diamond_hoe", "Diamond Hoe"),
            ("minecraft:shears", "Shears"), ("minecraft:fishing_rod", "Fishing Rod"),
            ("minecraft:flint_and_steel", "Flint and Steel"), ("minecraft:compass", "Compass"),
            ("minecraft:clock", "Clock"), ("minecraft:lead", "Lead"),
            ("minecraft:brush", "Brush"), ("minecraft:spyglass", "Spyglass"),
            ("minecraft:stone_axe", "Stone Axe"), ("minecraft:stone_hoe", "Stone Hoe"),
            ("minecraft:golden_axe", "Golden Axe"), ("minecraft:wooden_shovel", "Wooden Shovel"),
            ("minecraft:stone_shovel", "Stone Shovel"), ("minecraft:golden_shovel", "Golden Shovel"),
            ("minecraft:netherite_axe", "Netherite Axe"), ("minecraft:netherite_shovel", "Netherite Shovel"),
        ],
        Page::Combat => vec![
            ("minecraft:wooden_sword", "Wooden Sword"), ("minecraft:stone_sword", "Stone Sword"),
            ("minecraft:iron_sword", "Iron Sword"), ("minecraft:golden_sword", "Golden Sword"),
            ("minecraft:diamond_sword", "Diamond Sword"), ("minecraft:netherite_sword", "Netherite Sword"),
            ("minecraft:shield", "Shield"), ("minecraft:bow", "Bow"),
            ("minecraft:crossbow", "Crossbow"), ("minecraft:arrow", "Arrow"),
            ("minecraft:spectral_arrow", "Spectral Arrow"), ("minecraft:trident", "Trident"),
            ("minecraft:wind_charge", "Wind Charge"), ("minecraft:mace", "Mace"),
            ("minecraft:leather_helmet", "Leather Helmet"), ("minecraft:iron_helmet", "Iron Helmet"),
            ("minecraft:diamond_helmet", "Diamond Helmet"), ("minecraft:iron_chestplate", "Iron Chestplate"),
            ("minecraft:iron_leggings", "Iron Leggings"), ("minecraft:iron_boots", "Iron Boots"),
        ],
        Page::Misc => vec![
            ("minecraft:ender_pearl", "Ender Pearl"), ("minecraft:ender_eye", "Eye of Ender"),
            ("minecraft:torch", "Torch"), ("minecraft:lantern", "Lantern"),
            ("minecraft:bucket", "Bucket"), ("minecraft:water_bucket", "Water Bucket"),
            ("minecraft:lava_bucket", "Lava Bucket"), ("minecraft:chest", "Chest"),
            ("minecraft:ender_chest", "Ender Chest"), ("minecraft:shulker_box", "Shulker Box"),
            ("minecraft:hopper", "Hopper"), ("minecraft:crafting_table", "Crafting Table"),
            ("minecraft:furnace", "Furnace"), ("minecraft:anvil", "Anvil"),
            ("minecraft:book", "Book"), ("minecraft:paper", "Paper"),
            ("minecraft:name_tag", "Name Tag"), ("minecraft:saddle", "Saddle"),
            ("minecraft:firework_rocket", "Firework Rocket"), ("minecraft:experience_bottle", "Bottle o' Enchanting"),
            ("minecraft:slime_ball", "Slimeball"), ("minecraft:gunpowder", "Gunpowder"),
            ("minecraft:string", "String"), ("minecraft:bone", "Bone"),
            ("minecraft:leather", "Leather"), ("minecraft:feather", "Feather"),
            ("minecraft:flint", "Flint"), ("minecraft:clay_ball", "Clay Ball"),
        ],
        Page::Redstone => vec![
            ("minecraft:redstone", "Redstone Dust"), ("minecraft:redstone_block", "Redstone Block"),
            ("minecraft:redstone_torch", "Redstone Torch"), ("minecraft:repeater", "Repeater"),
            ("minecraft:comparator", "Comparator"), ("minecraft:piston", "Piston"),
            ("minecraft:sticky_piston", "Sticky Piston"), ("minecraft:observer", "Observer"),
            ("minecraft:dispenser", "Dispenser"), ("minecraft:dropper", "Dropper"),
            ("minecraft:hopper", "Hopper"), ("minecraft:target", "Target Block"),
            ("minecraft:lever", "Lever"), ("minecraft:daylight_detector", "Daylight Detector"),
            ("minecraft:redstone_lamp", "Redstone Lamp"), ("minecraft:tripwire_hook", "Tripwire Hook"),
            ("minecraft:stone_button", "Stone Button"), ("minecraft:stone_pressure_plate", "Stone Pressure Plate"),
            ("minecraft:lightning_rod", "Lightning Rod"), ("minecraft:rail", "Rail"),
            ("minecraft:powered_rail", "Powered Rail"), ("minecraft:detector_rail", "Detector Rail"),
            ("minecraft:activator_rail", "Activator Rail"), ("minecraft:tnt", "TNT"),
        ],
        Page::Farmer => vec![
            ("minecraft:wheat_seeds", "Wheat Seeds"), ("minecraft:wheat", "Wheat"),
            ("minecraft:carrot", "Carrot"), ("minecraft:potato", "Potato"),
            ("minecraft:beetroot_seeds", "Beetroot Seeds"), ("minecraft:beetroot", "Beetroot"),
            ("minecraft:sugar_cane", "Sugar Cane"), ("minecraft:bamboo", "Bamboo"),
            ("minecraft:cactus", "Cactus"), ("minecraft:pumpkin", "Pumpkin"),
            ("minecraft:melon_slice", "Melon Slice"), ("minecraft:nether_wart", "Nether Wart"),
            ("minecraft:cocoa_beans", "Cocoa Beans"), ("minecraft:kelp", "Kelp"),
            ("minecraft:sweet_berries", "Sweet Berries"),
        ],
        Page::Hunter => vec![
            ("minecraft:rotten_flesh", "Rotten Flesh"), ("minecraft:bone", "Bone"),
            ("minecraft:bone_block", "Bone Block"), ("minecraft:string", "String"),
            ("minecraft:spider_eye", "Spider Eye"), ("minecraft:gunpowder", "Gunpowder"),
            ("minecraft:ender_pearl", "Ender Pearl"), ("minecraft:slime_ball", "Slimeball"),
            ("minecraft:slime_block", "Slime Block"), ("minecraft:blaze_rod", "Blaze Rod"),
            ("minecraft:ghast_tear", "Ghast Tear"), ("minecraft:magma_cream", "Magma Cream"),
            ("minecraft:leather", "Leather"), ("minecraft:feather", "Feather"),
            ("minecraft:shulker_shell", "Shulker Shell"), ("minecraft:phantom_membrane", "Phantom Membrane"),
        ],
        Page::Woodcutter => vec![
            ("minecraft:oak_log", "Oak Log"), ("minecraft:birch_log", "Birch Log"),
            ("minecraft:spruce_log", "Spruce Log"), ("minecraft:jungle_log", "Jungle Log"),
            ("minecraft:acacia_log", "Acacia Log"), ("minecraft:dark_oak_log", "Dark Oak Log"),
            ("minecraft:mangrove_log", "Mangrove Log"), ("minecraft:cherry_log", "Cherry Log"),
            ("minecraft:oak_sapling", "Oak Sapling"), ("minecraft:birch_sapling", "Birch Sapling"),
            ("minecraft:spruce_sapling", "Spruce Sapling"), ("minecraft:jungle_sapling", "Jungle Sapling"),
            ("minecraft:acacia_sapling", "Acacia Sapling"), ("minecraft:dark_oak_sapling", "Dark Oak Sapling"),
        ],
        Page::Fisher => vec![
            ("minecraft:cod", "Cod"), ("minecraft:salmon", "Salmon"),
            ("minecraft:pufferfish", "Pufferfish"), ("minecraft:tropical_fish", "Tropical Fish"),
            ("minecraft:ink_sac", "Ink Sac"), ("minecraft:glow_ink_sac", "Glow Ink Sac"),
        ],
        Page::Adventurer => vec![
            ("minecraft:heart_of_the_sea", "Heart of the Sea"), ("minecraft:saddle", "Saddle"),
            ("minecraft:name_tag", "Name Tag"), ("minecraft:iron_horse_armor", "Iron Horse Armor"),
            ("minecraft:golden_horse_armor", "Golden Horse Armor"), ("minecraft:diamond_horse_armor", "Diamond Horse Armor"),
            ("minecraft:sponge", "Sponge"), ("minecraft:echo_shard", "Echo Shard"),
            ("minecraft:music_disc_13", "Music Disc 13"), ("minecraft:music_disc_cat", "Music Disc Cat"),
        ],
        _ => Vec::new(),
    };
    (entries, ())
}

impl Mod {
    fn open(&self, host: &mut dyn ServerHost, uuid: u128, page: Page) {
        self.open_page(host, uuid, page, 0);
    }

    fn open_page(&self, host: &mut dyn ServerHost, uuid: u128, page: Page, page_index: usize) {
        let balance_cents = self.balance_cents(uuid);
        let top = if page == Page::TopSellers { self.top_sellers() } else { Vec::new() };
        let history = if page == Page::History { self.history_of(uuid) } else { Vec::new() };
        let dynamic = if page == Page::Favourites || page == Page::Deals { self.entries_of(page, uuid) } else { Vec::new() };
        let mine = self.stats_of(uuid);
        let mut items = page_items(host, page, page_index, balance_cents, &top, &history, &dynamic, &mine);
        if page == Page::Home {
            let (contract_icon, contract_lines) = self.contract_lines(uuid);
            let refs: Vec<&str> = contract_lines.iter().map(|line| line.as_str()).collect();
            put(host, &mut items, 6, contract_icon, "Daily Contract", &refs);
        }
        if page == Page::Missions {
            let now = now_secs();
            let missions = missions_today(now);
            let state = self.mission_state(uuid, now / 86_400);
            for (n, (menu_slot, mission)) in [20usize, 22, 24].iter().zip(missions.iter()).enumerate() {
                let title = mission_title(mission);
                let reward_line = format!("Reward: {}", money(mission.reward));
                let progress_line = if state.done[n] {
                    "Completed!".to_string()
                } else {
                    format!("Progress: {}", mission_progress_text(mission, state.progress[n]))
                };
                put(host, &mut items, *menu_slot, mission_icon(mission.kind), &title, &[&reward_line, &progress_line]);
            }
            let finished = state.done.iter().filter(|done| **done).count();
            let bonus_line = format!("Bonus: {}", money(MISSION_BONUS_CENTS));
            let status_line = if state.bonus_paid { "Completed!".to_string() } else { format!("Missions done: {}/{}", finished, MISSION_SLOTS) };
            put(host, &mut items, 40, "minecraft:nether_star", "All Missions Bonus", &[&bonus_line, &status_line]);
        }
        let mut sell_slots = HashMap::new();
        if page == Page::Sell {
            let table = price_table(&*host);
            let now = now_secs();
            let mut local: HashMap<usize, f64> = HashMap::new();
            let mut total_cents = 0u64;
            if let Some(player) = host.player(uuid) {
                if let Some(inventory) = player.inventory_slots(&*host) {
                    for (menu_slot, (inventory_slot, stack)) in inventory.into_iter().filter(|(slot, _)| *slot <= 35).enumerate().take(45) {
                        // Show the real inventory stack, with its price added as lore.
                        let count = u64::from(stack.count());
                        let lines: Vec<String> = match lookup(&table, stack.item()) {
                            Some((index, base)) => {
                                let price = boosted_base(index, base, now);
                                let recent = *local.entry(index).or_insert_with(|| self.recent_units(index, now));
                                let value = proceeds_cents(price, recent, count);
                                local.insert(index, recent + count as f64);
                                total_cents = total_cents.saturating_add(value);
                                let mut lines = vec![
                                    format!("Sells for {} each", money(unit_price_cents(price, recent))),
                                    format!("Stack value: {}", money(value)),
                                ];
                                if DYNAMIC_PRICING && recent >= 1.0 {
                                    lines.push(format!("Price modifier: {}%", modifier_percent(recent)));
                                }
                                if category_of(index) == featured_today(now) {
                                    lines.push(format!("Featured today: +{}%", FEATURED_BONUS_PERCENT));
                                }
                                lines.push("Click to sell this stack".to_string());
                                lines
                            }
                            None => vec!["Not sold in this shop".to_string()],
                        };
                        items[menu_slot] = Some(with_lore(stack, &lines));
                        sell_slots.insert(menu_slot, inventory_slot);
                    }
                }
            }
            // Keep the bottom row as navigation controls.
            put(host, &mut items, 49, "minecraft:arrow", "Back", &["Return to shop"]);
            let total_line = if total_cents == 0 {
                "No sellable items found".to_string()
            } else {
                format!("You will receive: {}", money(total_cents))
            };
            put(host, &mut items, 53, "minecraft:emerald_block", "Sell All", &["Sell all supported items", &total_line]);
            for (slot, category, icon) in [
                (46usize, 0usize, "minecraft:iron_pickaxe"),
                (47, 1, "minecraft:wheat"),
                (48, 2, "minecraft:bone"),
                (50, 3, "minecraft:oak_log"),
                (51, 4, "minecraft:cod"),
                (52, 5, "minecraft:saddle"),
            ] {
                let title = format!("Sell {}", CATEGORY_NAMES[category]);
                let note = if category == featured_today(now) {
                    format!("Featured today: +{}% sell price", FEATURED_BONUS_PERCENT)
                } else {
                    "Sell only this category's items".to_string()
                };
                put(host, &mut items, slot, icon, &title, &[&note]);
            }
        }
        let (pending_item, return_page) = self.sessions.lock().unwrap_or_else(|e| e.into_inner())
            .get(&uuid).map(|session| (session.pending_item, session.return_page)).unwrap_or((None, None));
        if page == Page::Quantity {
            if let Some((id, name)) = pending_item {
                let deal_note = if is_deal_today(id) { " (deal)" } else { "" };
                let price_line = format!("Price: {} each{}", money(current_buy_cents(id)), deal_note);
                let balance_line = format!("Your balance: {}", money(balance_cents));
                put(host, &mut items, 22, id, name, &[&price_line, &balance_line]);
                let favourite_title = if self.is_favourite(uuid, id) { "Remove from Favourites" } else { "Add to Favourites" };
                put(host, &mut items, 31, "minecraft:golden_apple", favourite_title, &["Quick access from the home page"]);
                let affordable = (balance_cents / current_buy_cents(id).max(1)).min(64);
                let max_line = format!("Buy {} (all you can afford, up to 64)", affordable);
                put(host, &mut items, 40, "minecraft:gold_ingot", "Buy Max", &[&max_line]);
            }
        }
        match host.open_menu(uuid, 6, Text::literal(MENU_TITLE), items, MenuReplace::CloseFirst) {
            Ok(Some(window)) => {
                self.sessions.lock().unwrap_or_else(|e| e.into_inner()).insert(uuid, Session { window, page, page_index, sell_slots, pending_item, return_page });
            }
            Ok(None) => {}
            Err(error) => eprintln!("[starling_economy_shop] open_menu failed: {error:?}"),
        }
    }

    fn balance_cents(&self, uuid: u128) -> u64 {
        *self.balances.lock().unwrap_or_else(|e| e.into_inner()).entry(uuid).or_insert(START_BALANCE_CENTS)
    }

    fn buy_quantity(&self, host: &mut dyn ServerHost, uuid: u128, item_id: &str, display: &str, quantity: u64) {
        let mut quantity = quantity;
        if let Some(limit) = limit_for(item_id) {
            let already = self.purchased.lock().unwrap_or_else(|e| e.into_inner())
                .get(&(uuid, item_id.to_string())).copied().unwrap_or(0);
            let remaining = limit.saturating_sub(already);
            if remaining == 0 {
                say(host, uuid, format!("[Shop] Limit reached: you can't buy more {} until the server restarts.", display));
                return;
            }
            quantity = quantity.min(remaining);
        }
        let price_cents = current_buy_cents(item_id);
        let total = price_cents.saturating_mul(quantity);
        let have = self.balance_cents(uuid);
        if have < total {
            say(host, uuid, format!("Not enough money: {} x{} costs {}, you have {}.", display, quantity, money(total), money(have)));
            return;
        }
        let Some(player) = host.player(uuid) else { return; };
        let Some(stack) = plain_item(host, item_id) else { return; };
        let mut bought = 0u64;
        // Insert one item at a time; charge only for items accepted by the inventory.
        for _ in 0..quantity {
            if player.give_stack(host, stack.clone()).is_ok() { bought += 1; } else { break; }
        }
        if bought > 0 {
            let mut balances = self.balances.lock().unwrap_or_else(|e| e.into_inner());
            let balance = balances.entry(uuid).or_insert(START_BALANCE_CENTS);
            *balance = balance.saturating_sub(price_cents.saturating_mul(bought));
            let left = *balance;
            drop(balances);
            if limit_for(item_id).is_some() {
                *self.purchased.lock().unwrap_or_else(|e| e.into_inner()).entry((uuid, item_id.to_string())).or_insert(0) += bought;
            }
            say(host, uuid, format!("[Shop] You bought {}x {} for {}. Balance: {}.", bought, display, money(price_cents.saturating_mul(bought)), money(left)));
            self.log(uuid, format!("Bought {}x {} for {}", bought, display, money(price_cents.saturating_mul(bought))));
            self.note_purchase(uuid, bought, price_cents.saturating_mul(bought));
            self.mission_event(host, uuid, Activity::Bought { deal: is_deal_today(item_id) });
            self.save_all(&*host);
        }
        let return_to = self.sessions.lock().unwrap_or_else(|e| e.into_inner())
            .get(&uuid).and_then(|session| session.return_page);
        if let Some((page, page_index)) = return_to { self.open_page(host, uuid, page, page_index); }
    }

    fn buy_target(&self, uuid: u128, page: Page, page_index: usize, slot: usize) -> Option<(&'static str, &'static str)> {
        if page == Page::Buy {
            return match slot {
                10 => Some(("minecraft:diamond", "Diamond")),
                12 => Some(("minecraft:iron_ingot", "Iron Ingot")),
                14 => Some(("minecraft:gold_ingot", "Gold Ingot")),
                16 => Some(("minecraft:bread", "Bread")),
                _ => None,
            };
        }
        let entries = self.entries_of(page, uuid);
        let slots: Vec<usize> = if page == Page::Deals {
            vec![20, 22, 24]
        } else {
            (10usize..44).filter(|s| s % 9 != 0 && s % 9 != 8).collect()
        };
        let index = slots.iter().position(|s| *s == slot)?;
        entries.get(page_index.saturating_mul(slots.len()) + index).copied()
    }

    /// Reads the saved wallets, stats and history once, before anything changes them.
    fn ensure_loaded(&self, host: &dyn ServerHost) {
        if *self.loaded.lock().unwrap_or_else(|e| e.into_inner()) { return; }
        let wallets = read_data(host, WALLET_FILE);
        let stats = read_data(host, STATS_FILE);
        let history = read_data(host, HISTORY_FILE);
        let daily = read_data(host, DAILY_FILE);
        let favourites = read_data(host, FAVOURITES_FILE);
        let pstats = read_data(host, PLAYERSTATS_FILE);
        let contracts = read_data(host, CONTRACTS_FILE);
        let missions = read_data(host, MISSIONS_FILE);
        // If a file exists but cannot be read, try again later instead of overwriting it.
        if matches!(wallets, DataFile::Unavailable) || matches!(stats, DataFile::Unavailable) || matches!(history, DataFile::Unavailable)
            || matches!(daily, DataFile::Unavailable) || matches!(favourites, DataFile::Unavailable)
            || matches!(pstats, DataFile::Unavailable) || matches!(contracts, DataFile::Unavailable)
            || matches!(missions, DataFile::Unavailable) {
            return;
        }
        if let DataFile::Text(text) = wallets {
            let mut balances = self.balances.lock().unwrap_or_else(|e| e.into_inner());
            for line in text.lines() {
                let mut parts = line.split_whitespace();
                let (Some(id), Some(cents)) = (parts.next(), parts.next()) else { continue; };
                let (Ok(uuid), Ok(cents)) = (u128::from_str_radix(id, 16), cents.parse::<u64>()) else { continue; };
                balances.insert(uuid, cents);
            }
        }
        if let DataFile::Text(text) = stats {
            let mut table = self.stats.lock().unwrap_or_else(|e| e.into_inner());
            for line in text.lines() {
                let mut parts = line.split_whitespace();
                let (Some(index), Some(units), Some(cents)) = (parts.next(), parts.next(), parts.next()) else { continue; };
                let (Ok(index), Ok(units), Ok(cents)) = (index.parse::<usize>(), units.parse::<u64>(), cents.parse::<u64>()) else { continue; };
                if index < CATALOG.len() {
                    table.insert(index, (units, cents));
                }
            }
        }
        if let DataFile::Text(text) = history {
            let mut table = self.history.lock().unwrap_or_else(|e| e.into_inner());
            for line in text.lines() {
                let Some((id, entry)) = line.split_once(' ') else { continue; };
                let Ok(uuid) = u128::from_str_radix(id, 16) else { continue; };
                table.entry(uuid).or_default().push(entry.to_string());
            }
        }
        if let DataFile::Text(text) = daily {
            let mut table = self.daily.lock().unwrap_or_else(|e| e.into_inner());
            for line in text.lines() {
                let mut parts = line.split_whitespace();
                let (Some(id), Some(last), Some(streak)) = (parts.next(), parts.next(), parts.next()) else { continue; };
                let (Ok(uuid), Ok(last), Ok(streak)) = (u128::from_str_radix(id, 16), last.parse::<u64>(), streak.parse::<u32>()) else { continue; };
                table.insert(uuid, (last, streak));
            }
        }
        if let DataFile::Text(text) = favourites {
            let mut table = self.favourites.lock().unwrap_or_else(|e| e.into_inner());
            for line in text.lines() {
                let Some((id, list)) = line.split_once(' ') else { continue; };
                let Ok(uuid) = u128::from_str_radix(id, 16) else { continue; };
                let ids: Vec<String> = list.split(',').filter(|saved| !saved.is_empty()).map(|saved| saved.to_string()).collect();
                table.insert(uuid, ids);
            }
        }
        if let DataFile::Text(text) = pstats {
            let mut table = self.pstats.lock().unwrap_or_else(|e| e.into_inner());
            for line in text.lines() {
                let numbers: Vec<&str> = line.split_whitespace().collect();
                if numbers.len() != 7 { continue; }
                let Ok(uuid) = u128::from_str_radix(numbers[0], 16) else { continue; };
                let values: Vec<u64> = numbers[1..].iter().filter_map(|number| number.parse::<u64>().ok()).collect();
                if values.len() != 6 { continue; }
                table.insert(uuid, PlayerStats {
                    sold_cents: values[0],
                    spent_cents: values[1],
                    sold_units: values[2],
                    bought_units: values[3],
                    rewards_cents: values[4],
                    best_sale_cents: values[5],
                });
            }
        }
        if let DataFile::Text(text) = contracts {
            let mut table = self.contracts.lock().unwrap_or_else(|e| e.into_inner());
            for line in text.lines() {
                let mut parts = line.split_whitespace();
                let (Some(id), Some(day), Some(units), Some(paid)) = (parts.next(), parts.next(), parts.next(), parts.next()) else { continue; };
                let (Ok(uuid), Ok(day), Ok(units)) = (u128::from_str_radix(id, 16), day.parse::<u64>(), units.parse::<u64>()) else { continue; };
                table.insert(uuid, (day, units, paid == "1"));
            }
        }
        if let DataFile::Text(text) = missions {
            let mut table = self.missions.lock().unwrap_or_else(|e| e.into_inner());
            for line in text.lines() {
                let parts: Vec<&str> = line.split_whitespace().collect();
                if parts.len() != 7 { continue; }
                let Ok(uuid) = u128::from_str_radix(parts[0], 16) else { continue; };
                let (Ok(day), Ok(p0), Ok(p1), Ok(p2), Ok(flags), Ok(mask)) = (
                    parts[1].parse::<u64>(), parts[2].parse::<u64>(), parts[3].parse::<u64>(), parts[4].parse::<u64>(),
                    parts[5].parse::<u8>(), u128::from_str_radix(parts[6], 16),
                ) else { continue; };
                table.insert(uuid, MissionState {
                    day,
                    progress: [p0, p1, p2],
                    done: [flags & 1 != 0, flags & 2 != 0, flags & 4 != 0],
                    bonus_paid: flags & 8 != 0,
                    variety_mask: mask,
                });
            }
        }
        *self.loaded.lock().unwrap_or_else(|e| e.into_inner()) = true;
    }

    /// Writes wallets, stats and history to the world's mod data folder.
    fn save_all(&self, host: &dyn ServerHost) {
        if !*self.loaded.lock().unwrap_or_else(|e| e.into_inner()) { return; }
        let mut wallets = String::new();
        {
            let balances = self.balances.lock().unwrap_or_else(|e| e.into_inner());
            let mut rows: Vec<(u128, u64)> = balances.iter().map(|(uuid, cents)| (*uuid, *cents)).collect();
            rows.sort();
            for (uuid, cents) in rows {
                wallets.push_str(&format!("{:x} {}\n", uuid, cents));
            }
        }
        let mut stats = String::new();
        {
            let table = self.stats.lock().unwrap_or_else(|e| e.into_inner());
            let mut rows: Vec<(usize, u64, u64)> = table.iter().map(|(index, value)| (*index, value.0, value.1)).collect();
            rows.sort();
            for (index, units, cents) in rows {
                stats.push_str(&format!("{} {} {}\n", index, units, cents));
            }
        }
        let mut history = String::new();
        {
            let table = self.history.lock().unwrap_or_else(|e| e.into_inner());
            let mut players: Vec<&u128> = table.keys().collect();
            players.sort();
            for uuid in players {
                for entry in &table[uuid] {
                    history.push_str(&format!("{:x} {}\n", uuid, entry));
                }
            }
        }
        let mut daily = String::new();
        {
            let table = self.daily.lock().unwrap_or_else(|e| e.into_inner());
            let mut rows: Vec<(u128, u64, u32)> = table.iter().map(|(uuid, value)| (*uuid, value.0, value.1)).collect();
            rows.sort();
            for (uuid, last, streak) in rows {
                daily.push_str(&format!("{:x} {} {}\n", uuid, last, streak));
            }
        }
        let mut favourites = String::new();
        {
            let table = self.favourites.lock().unwrap_or_else(|e| e.into_inner());
            let mut players: Vec<&u128> = table.keys().collect();
            players.sort();
            for uuid in players {
                favourites.push_str(&format!("{:x} {}\n", uuid, table[uuid].join(",")));
            }
        }
        let mut pstats = String::new();
        {
            let table = self.pstats.lock().unwrap_or_else(|e| e.into_inner());
            let mut players: Vec<&u128> = table.keys().collect();
            players.sort();
            for uuid in players {
                let entry = table[uuid];
                pstats.push_str(&format!(
                    "{:x} {} {} {} {} {} {}\n",
                    uuid, entry.sold_cents, entry.spent_cents, entry.sold_units, entry.bought_units, entry.rewards_cents, entry.best_sale_cents
                ));
            }
        }
        let mut contracts = String::new();
        {
            let table = self.contracts.lock().unwrap_or_else(|e| e.into_inner());
            let mut rows: Vec<(u128, u64, u64, bool)> = table.iter().map(|(uuid, value)| (*uuid, value.0, value.1, value.2)).collect();
            rows.sort();
            for (uuid, day, units, paid) in rows {
                contracts.push_str(&format!("{:x} {} {} {}\n", uuid, day, units, if paid { 1 } else { 0 }));
            }
        }
        let mut missions = String::new();
        {
            let table = self.missions.lock().unwrap_or_else(|e| e.into_inner());
            let mut players: Vec<&u128> = table.keys().collect();
            players.sort();
            for uuid in players {
                let entry = table[uuid];
                let flags = (entry.done[0] as u8) | ((entry.done[1] as u8) << 1) | ((entry.done[2] as u8) << 2) | ((entry.bonus_paid as u8) << 3);
                missions.push_str(&format!(
                    "{:x} {} {} {} {} {} {:x}\n",
                    uuid, entry.day, entry.progress[0], entry.progress[1], entry.progress[2], flags, entry.variety_mask
                ));
            }
        }
        let ok = write_data(host, WALLET_FILE, &wallets)
            & write_data(host, STATS_FILE, &stats)
            & write_data(host, HISTORY_FILE, &history)
            & write_data(host, DAILY_FILE, &daily)
            & write_data(host, FAVOURITES_FILE, &favourites)
            & write_data(host, PLAYERSTATS_FILE, &pstats)
            & write_data(host, CONTRACTS_FILE, &contracts)
            & write_data(host, MISSIONS_FILE, &missions);
        if !ok {
            eprintln!("[starling_economy_shop] could not save the shop data");
        }
    }

    fn log(&self, uuid: u128, line: String) {
        let mut table = self.history.lock().unwrap_or_else(|e| e.into_inner());
        let list = table.entry(uuid).or_default();
        list.push(line);
        if list.len() > HISTORY_LIMIT {
            let extra = list.len() - HISTORY_LIMIT;
            list.drain(0..extra);
        }
    }

    /// The player's transactions, newest first.
    fn history_of(&self, uuid: u128) -> Vec<String> {
        let table = self.history.lock().unwrap_or_else(|e| e.into_inner());
        table.get(&uuid).map(|list| list.iter().rev().cloned().collect()).unwrap_or_default()
    }

    /// Items shown on a page that picks items: a category, the favourites or today's deals.
    fn entries_of(&self, page: Page, uuid: u128) -> Vec<(&'static str, &'static str)> {
        match page {
            Page::Favourites => {
                let ids = self.favourites.lock().unwrap_or_else(|e| e.into_inner()).get(&uuid).cloned().unwrap_or_default();
                ids.iter().filter_map(|id| find_entry(id)).collect()
            }
            Page::Deals => deal_ids(now_secs()).into_iter().filter_map(find_entry).collect(),
            _ => category_entries(page).0,
        }
    }

    /// Units of an item sold lately, faded by the time since they were sold.
    fn recent_units(&self, index: usize, now: u64) -> f64 {
        if !DYNAMIC_PRICING { return 0.0; }
        let table = self.recent.lock().unwrap_or_else(|e| e.into_inner());
        match table.get(&index) {
            Some((units, stamp)) => {
                let age = now.saturating_sub(*stamp) as f64;
                units * 0.5f64.powf(age / RECOVERY_HALF_LIFE_SECS)
            }
            None => 0.0,
        }
    }

    fn add_recent(&self, index: usize, units: u64, now: u64) {
        if !DYNAMIC_PRICING { return; }
        let current = self.recent_units(index, now);
        self.recent.lock().unwrap_or_else(|e| e.into_inner()).insert(index, (current + units as f64, now));
    }

    fn is_favourite(&self, uuid: u128, id: &str) -> bool {
        self.favourites.lock().unwrap_or_else(|e| e.into_inner())
            .get(&uuid).map(|list| list.iter().any(|saved| saved.as_str() == id)).unwrap_or(false)
    }

    /// Adds or removes a favourite. Returns true if the item is a favourite afterwards.
    fn toggle_favourite(&self, uuid: u128, id: &str) -> bool {
        let mut table = self.favourites.lock().unwrap_or_else(|e| e.into_inner());
        let list = table.entry(uuid).or_default();
        if let Some(position) = list.iter().position(|saved| saved.as_str() == id) {
            list.remove(position);
            false
        } else if list.len() < FAVOURITES_LIMIT {
            list.push(id.to_string());
            true
        } else {
            false
        }
    }

    fn claim_daily(&self, host: &mut dyn ServerHost, uuid: u128, reopen: bool) {
        let now = now_secs();
        let (last, streak) = self.daily.lock().unwrap_or_else(|e| e.into_inner()).get(&uuid).copied().unwrap_or((0, 0));
        let ready_at = last.saturating_add(DAILY_COOLDOWN_SECS);
        if last != 0 && now < ready_at {
            let left = ready_at.saturating_sub(now);
            say(host, uuid, format!("[Shop] Daily reward ready in {}h {}m.", left / 3600, (left % 3600) / 60));
        } else {
            let kept = last != 0 && now <= last.saturating_add(DAILY_STREAK_WINDOW_SECS);
            let new_streak = if kept { (streak + 1).min(DAILY_MAX_STREAK) } else { 1 };
            let reward = DAILY_BASE_CENTS.saturating_add(DAILY_STREAK_BONUS_CENTS.saturating_mul(u64::from(new_streak - 1)));
            self.daily.lock().unwrap_or_else(|e| e.into_inner()).insert(uuid, (now, new_streak));
            let mut balances = self.balances.lock().unwrap_or_else(|e| e.into_inner());
            let balance = balances.entry(uuid).or_insert(START_BALANCE_CENTS);
            *balance = balance.saturating_add(reward);
            let total = *balance;
            drop(balances);
            say(host, uuid, format!("[Shop] Daily reward: {} (streak {}). Balance: {}.", money(reward), new_streak, money(total)));
            self.log(uuid, format!("Daily reward {} (streak {})", money(reward), new_streak));
            self.note_reward(uuid, reward);
            self.mission_event(host, uuid, Activity::Claimed);
            self.save_all(&*host);
        }
        if reopen {
            self.open(host, uuid, Page::Home);
        }
    }

    fn stats_of(&self, uuid: u128) -> PlayerStats {
        self.pstats.lock().unwrap_or_else(|e| e.into_inner()).get(&uuid).copied().unwrap_or_default()
    }

    fn note_sale(&self, uuid: u128, units: u64, cents: u64) {
        let mut table = self.pstats.lock().unwrap_or_else(|e| e.into_inner());
        let entry = table.entry(uuid).or_default();
        entry.sold_cents = entry.sold_cents.saturating_add(cents);
        entry.sold_units = entry.sold_units.saturating_add(units);
        entry.best_sale_cents = entry.best_sale_cents.max(cents);
    }

    fn note_purchase(&self, uuid: u128, units: u64, cents: u64) {
        let mut table = self.pstats.lock().unwrap_or_else(|e| e.into_inner());
        let entry = table.entry(uuid).or_default();
        entry.spent_cents = entry.spent_cents.saturating_add(cents);
        entry.bought_units = entry.bought_units.saturating_add(units);
    }

    fn note_reward(&self, uuid: u128, cents: u64) {
        let mut table = self.pstats.lock().unwrap_or_else(|e| e.into_inner());
        let entry = table.entry(uuid).or_default();
        entry.rewards_cents = entry.rewards_cents.saturating_add(cents);
    }

    /// Icon and text lines for the Daily Contract button.
    fn contract_lines(&self, uuid: u128) -> (&'static str, Vec<String>) {
        let now = now_secs();
        let Some((index, target, reward)) = contract_today(now) else {
            return ("minecraft:writable_book", vec!["No contract today".to_string()]);
        };
        let (day, units, paid) = self.contracts.lock().unwrap_or_else(|e| e.into_inner()).get(&uuid).copied().unwrap_or((0, 0, false));
        let (units, paid) = if day == now / 86_400 { (units, paid) } else { (0, false) };
        let mut lines = vec![
            format!("Sell {}x {}", target, pretty(CATALOG[index].0)),
            format!("Bonus: {}", money(reward)),
        ];
        lines.push(if paid { "Completed today!".to_string() } else { format!("Progress: {}/{}", units.min(target), target) });
        (CATALOG[index].0, lines)
    }

    fn contract_status(&self, host: &mut dyn ServerHost, uuid: u128) {
        let (_, lines) = self.contract_lines(uuid);
        for line in lines {
            say(host, uuid, format!("[Shop] Daily contract: {}", line));
        }
    }

    /// Counts units sold toward today's contract and pays the bonus once it is complete.
    fn contract_progress(&self, host: &mut dyn ServerHost, uuid: u128, index: usize, units: u64) {
        let now = now_secs();
        let Some((target_index, target, reward)) = contract_today(now) else { return; };
        if index != target_index { return; }
        let day = now / 86_400;
        let mut completed = false;
        {
            let mut table = self.contracts.lock().unwrap_or_else(|e| e.into_inner());
            let entry = table.entry(uuid).or_insert((day, 0, false));
            if entry.0 != day {
                *entry = (day, 0, false);
            }
            if !entry.2 {
                entry.1 = entry.1.saturating_add(units);
                if entry.1 >= target {
                    entry.2 = true;
                    completed = true;
                }
            }
        }
        if completed {
            let mut balances = self.balances.lock().unwrap_or_else(|e| e.into_inner());
            let balance = balances.entry(uuid).or_insert(START_BALANCE_CENTS);
            *balance = balance.saturating_add(reward);
            let total = *balance;
            drop(balances);
            self.note_reward(uuid, reward);
            say(host, uuid, format!("[Shop] Contract complete! Bonus {}. Balance: {}.", money(reward), money(total)));
            self.log(uuid, format!("Contract bonus {}", money(reward)));
        }
        self.save_all(&*host);
    }

    fn welcome(&self, host: &mut dyn ServerHost, uuid: u128) {
        self.ensure_loaded(&*host);
        let now = now_secs();
        say(host, uuid, "[Shop] Welcome! Open the shop with /shop. /shophelp lists the commands.".to_string());
        let last = self.daily.lock().unwrap_or_else(|e| e.into_inner()).get(&uuid).map(|entry| entry.0).unwrap_or(0);
        if last == 0 || now >= last.saturating_add(DAILY_COOLDOWN_SECS) {
            say(host, uuid, "[Shop] Your daily reward is ready: /daily".to_string());
        }
        say(host, uuid, format!("[Shop] Market special today: {} items sell for +{}%.", CATEGORY_NAMES[featured_today(now)], FEATURED_BONUS_PERCENT));
        say(host, uuid, "[Shop] Daily missions are ready: /missions".to_string());
        self.contract_status(host, uuid);
    }

    /// The player's mission progress for the given UTC day (empty if their saved progress is from another day).
    fn mission_state(&self, uuid: u128, day: u64) -> MissionState {
        let state = self.missions.lock().unwrap_or_else(|e| e.into_inner()).get(&uuid).copied().unwrap_or_default();
        if state.day == day { state } else { MissionState { day, ..MissionState::default() } }
    }

    /// Counts what the player just did toward today's missions and pays any that finish.
    fn mission_event(&self, host: &mut dyn ServerHost, uuid: u128, activity: Activity) {
        let now = now_secs();
        let day = now / 86_400;
        let missions = missions_today(now);
        let (finished, bonus, changed) = {
            let mut table = self.missions.lock().unwrap_or_else(|e| e.into_inner());
            let state = table.entry(uuid).or_default();
            if state.day != day {
                *state = MissionState { day, ..MissionState::default() };
            }
            apply_activity(state, &missions, activity)
        };
        let mut reward = 0u64;
        for slot in &finished {
            reward = reward.saturating_add(missions[*slot].reward);
            say(host, uuid, format!("[Shop] Mission complete: {}! +{}", mission_title(&missions[*slot]), money(missions[*slot].reward)));
        }
        if bonus {
            reward = reward.saturating_add(MISSION_BONUS_CENTS);
            say(host, uuid, format!("[Shop] All missions complete! Bonus +{}", money(MISSION_BONUS_CENTS)));
        }
        if reward > 0 {
            let mut balances = self.balances.lock().unwrap_or_else(|e| e.into_inner());
            let balance = balances.entry(uuid).or_insert(START_BALANCE_CENTS);
            *balance = balance.saturating_add(reward);
            let total = *balance;
            drop(balances);
            self.note_reward(uuid, reward);
            self.log(uuid, format!("Missions paid {}", money(reward)));
            say(host, uuid, format!("[Shop] Balance: {}.", money(total)));
        }
        if changed || bonus {
            self.save_all(&*host);
        }
    }

    fn record_sale(&self, index: usize, units: u64, cents: u64) {
        let mut stats = self.stats.lock().unwrap_or_else(|e| e.into_inner());
        let entry = stats.entry(index).or_insert((0, 0));
        entry.0 = entry.0.saturating_add(units);
        entry.1 = entry.1.saturating_add(cents);
    }

    /// Best ten items by money paid out: (catalogue index, units sold, cents paid).
    fn top_sellers(&self) -> Vec<(usize, u64, u64)> {
        let stats = self.stats.lock().unwrap_or_else(|e| e.into_inner());
        let mut list: Vec<(usize, u64, u64)> = stats.iter().map(|(index, value)| (*index, value.0, value.1)).collect();
        list.sort_by(|a, b| b.2.cmp(&a.2).then(a.0.cmp(&b.0)));
        list.truncate(10);
        list
    }

    fn sell_all(&self, host: &mut dyn ServerHost, uuid: u128, reopen: Option<Page>, only: Option<usize>) {
        let Some(player) = host.player(uuid) else { return; };
        let Some(inventory) = player.inventory_slots(&*host) else { return; };
        let table = price_table(&*host);
        let now = now_secs();
        let mut earned = 0u64;
        let mut sales: Vec<(usize, u64, u64)> = Vec::new();
        for (slot, stack) in inventory {
            if slot <= 35 {
                if let Some((index, price)) = lookup(&table, stack.item()) {
                    if let Some(category) = only {
                        if category_of(index) != category { continue; }
                    }
                    let price = boosted_base(index, price, now);
                    let units = u64::from(stack.count());
                    let credit = proceeds_cents(price, self.recent_units(index, now), units);
                    if player.set_inventory_slot(host, slot, None).is_ok() {
                        self.add_recent(index, units, now);
                        earned = earned.saturating_add(credit);
                        sales.push((index, units, credit));
                    }
                }
            }
        }
        let stacks = sales.len();
        let contract_hits: Vec<(usize, u64)> = sales.iter().map(|sale| (sale.0, sale.1)).collect();
        let mission_sales = sales.clone();
        for (index, units, credit) in sales {
            self.record_sale(index, units, credit);
            self.note_sale(uuid, units, credit);
        }
        if earned > 0 {
            let mut balances = self.balances.lock().unwrap_or_else(|e| e.into_inner());
            let balance = balances.entry(uuid).or_insert(START_BALANCE_CENTS);
            *balance = balance.saturating_add(earned);
            let left = *balance;
            drop(balances);
            say(host, uuid, format!("{} Balance: {}.", msg(MSG_SELL_SUCCESS, earned), money(left)));
            self.log(uuid, format!("Sold {} stacks for {}", stacks, money(earned)));
            self.save_all(&*host);
            for (index, units) in contract_hits {
                self.contract_progress(host, uuid, index, units);
            }
            for sale in mission_sales {
                self.mission_event(host, uuid, Activity::Sold { index: sale.0, units: sale.1, cents: sale.2 });
            }
            self.mission_event(host, uuid, Activity::UsedSellAll);
        } else {
            say(host, uuid, MSG_INVALID_ITEMS.to_string());
        }
        if let Some(next) = reopen {
            self.open(host, uuid, next);
        }
    }

    fn clicked(&self, host: &mut dyn ServerHost, event: &MenuClickedEvent) {
        let (page, page_index, sell_inventory_slot) = {
            let sessions = self.sessions.lock().unwrap_or_else(|e| e.into_inner());
            let Some(session) = sessions.get(&event.uuid) else { return; };
            if session.window != event.window { return; }
            (session.page, session.page_index, session.sell_slots.get(&(event.slot.max(0) as usize)).copied())
        };
        if event.slot < 0 { return; }
        self.ensure_loaded(&*host);
        let slot = event.slot as usize;
        // EZShop-style Sell All button. Unsupported inventory items remain untouched.
        if page == Page::Sell && slot == 53 {
            self.sell_all(host, event.uuid, Some(Page::Sell), None);
            return;
        }
        // Quick Sell button on the home page.
        if page == Page::Home && slot == 13 {
            self.sell_all(host, event.uuid, Some(Page::Home), None);
            return;
        }
        // Sell-by-category buttons on the Sell page.
        if page == Page::Sell && matches!(slot, 46 | 47 | 48 | 50 | 51 | 52) {
            let category = match slot { 46 => 0, 47 => 1, 48 => 2, 50 => 3, 51 => 4, _ => 5 };
            self.sell_all(host, event.uuid, Some(Page::Sell), Some(category));
            return;
        }
        // Daily contract button on the home page.
        if page == Page::Home && slot == 6 {
            self.contract_status(host, event.uuid);
            return;
        }
        // Daily reward button on the home page.
        if page == Page::Home && slot == 11 {
            self.claim_daily(host, event.uuid, true);
            return;
        }
        // Back button on the Sell page (it used to be swallowed by the sell branch below).
        if page == Page::Sell && slot == 49 {
            self.open(host, event.uuid, Page::Home);
            return;
        }
        // Clicking a displayed sellable stack sells only that stack at its configured price.
        if page == Page::Sell {
            if let (Some(inv_slot), Some(player)) = (sell_inventory_slot, host.player(event.uuid)) {
                if let Some(inventory) = player.inventory_slots(&*host) {
                    if let Some((_, stack)) = inventory.into_iter().find(|(idx, _)| *idx == inv_slot) {
                        if inv_slot <= 35 {
                        let table = price_table(&*host);
                        if let Some((index, price)) = lookup(&table, stack.item()) {
                            let units = u64::from(stack.count());
                            let now = now_secs();
                            let price = boosted_base(index, price, now);
                            let credit = proceeds_cents(price, self.recent_units(index, now), units);
                            if player.set_inventory_slot(host, inv_slot, None).is_ok() {
                                self.add_recent(index, units, now);
                                self.record_sale(index, units, credit);
                                self.note_sale(event.uuid, units, credit);
                                let mut balances = self.balances.lock().unwrap_or_else(|e| e.into_inner());
                                let balance = balances.entry(event.uuid).or_insert(START_BALANCE_CENTS);
                                *balance = balance.saturating_add(credit);
                                let left = *balance;
                                drop(balances);
                                say(host, event.uuid, format!("{} Balance: {}.", msg(MSG_SELL_SUCCESS, credit), money(left)));
                                self.log(event.uuid, format!("Sold {}x {} for {}", units, pretty(CATALOG[index].0), money(credit)));
                                self.save_all(&*host);
                                self.contract_progress(host, event.uuid, index, units);
                                self.mission_event(host, event.uuid, Activity::Sold { index, units, cents: credit });
                                self.open(host, event.uuid, Page::Sell);
                            }
                        } else {
                            say(host, event.uuid, MSG_INVALID_ITEMS.to_string());
                        }
                        }
                    }
                }
            }
            return;
        }
        // Selecting an item opens a dedicated quantity menu.
        if let Some((item_id, display)) = self.buy_target(event.uuid, page, page_index, slot) {
            if let Some(session) = self.sessions.lock().unwrap_or_else(|e| e.into_inner()).get_mut(&event.uuid) {
                session.pending_item = Some((item_id, display));
                session.return_page = Some((page, page_index));
            }
            self.open(host, event.uuid, Page::Quantity);
            return;
        }
        if page == Page::Quantity {
            let pending = self.sessions.lock().unwrap_or_else(|e| e.into_inner()).get(&event.uuid).and_then(|s| s.pending_item);
            if slot == 31 {
                if let Some((id, name)) = pending {
                    let now_favourite = self.toggle_favourite(event.uuid, id);
                    let line = if now_favourite {
                        format!("[Shop] {} added to your favourites.", name)
                    } else if self.is_favourite(event.uuid, id) {
                        "[Shop] Could not change your favourites.".to_string()
                    } else {
                        format!("[Shop] {} removed from your favourites, or your list of {} is full.", name, FAVOURITES_LIMIT)
                    };
                    say(host, event.uuid, line);
                    self.save_all(&*host);
                    self.open(host, event.uuid, Page::Quantity);
                }
                return;
            }
            let mut quantity: u64 = match slot { 10 => 1, 12 => 4, 14 => 8, 16 => 16, 29 => 32, 33 => 64, _ => 0 };
            if slot == 40 {
                if let Some((id, _)) = pending {
                    let price = current_buy_cents(id).max(1);
                    quantity = (self.balance_cents(event.uuid) / price).min(64);
                    if quantity == 0 {
                        say(host, event.uuid, "[Shop] You can't afford even one of these.".to_string());
                        return;
                    }
                }
            }
            if quantity > 0 {
                if let Some((id, name)) = pending {
                    let total = current_buy_cents(id).saturating_mul(quantity);
                    if total >= CONFIRM_ABOVE_CENTS {
                        let key = (id.to_string(), quantity);
                        let mut armed = self.armed.lock().unwrap_or_else(|e| e.into_inner());
                        if armed.get(&event.uuid) != Some(&key) {
                            armed.insert(event.uuid, key);
                            drop(armed);
                            say(host, event.uuid, format!("[Shop] Click again to confirm: {}x {} for {}.", quantity, name, money(total)));
                            return;
                        }
                        armed.remove(&event.uuid);
                    }
                    self.buy_quantity(host, event.uuid, id, name, quantity);
                }
                return;
            }
            if slot == 49 {
                let return_to = self.sessions.lock().unwrap_or_else(|e| e.into_inner()).get(&event.uuid).and_then(|s| s.return_page);
                if let Some((return_page, return_index)) = return_to { self.open_page(host, event.uuid, return_page, return_index); }
                else { self.open(host, event.uuid, Page::Buy); }
                return;
            }
        }
        if is_category(page) || page == Page::Prices {
            if slot == 53 && page_index.saturating_add(1).saturating_mul(PAGE_SIZE) < page_total(page) {
                self.open_page(host, event.uuid, page, page_index.saturating_add(1));
                return;
            }
            if slot == 45 && page_index > 0 {
                self.open_page(host, event.uuid, page, page_index - 1);
                return;
            }
        }
        let next = match (page, slot) {
            (Page::Home, 20) => Some(Page::Buy),
            (Page::Home, 22) => Some(Page::Sell),
            (Page::Home, 24) => Some(Page::Balance),
            (Page::Home, 15) => Some(Page::History),
            (Page::Home, 29) => Some(Page::TopSellers),
            (Page::Home, 2) => Some(Page::Missions),
            (Page::Home, 36) => Some(Page::Stats),
            (Page::Home, 38) => Some(Page::Favourites),
            (Page::Home, 42) => Some(Page::Deals),
            (Page::Home, 31) => Some(Page::Prices),
            (Page::Home, 40) => Some(Page::Categories),
            (Page::Buy | Page::Sell | Page::Balance | Page::Prices | Page::Quantity | Page::TopSellers | Page::History | Page::Favourites | Page::Deals | Page::Stats | Page::Missions, 49) => Some(Page::Home),
            (Page::Categories, 10) => Some(Page::Blocks),
            (Page::Categories, 11) => Some(Page::Ores),
            (Page::Categories, 12) => Some(Page::Food),
            (Page::Categories, 13) => Some(Page::Tools),
            (Page::Categories, 14) => Some(Page::Combat),
            (Page::Categories, 15) => Some(Page::Misc),
            (Page::Categories, 16) => Some(Page::Farmer),
            (Page::Categories, 19) => Some(Page::Hunter),
            (Page::Categories, 20) => Some(Page::Woodcutter),
            (Page::Categories, 21) => Some(Page::Fisher),
            (Page::Categories, 22) => Some(Page::Adventurer),
            (Page::Categories, 23) => Some(Page::Redstone),
            (Page::Categories, 49) => Some(Page::Home),
            (category, 49) if is_category(category) => Some(Page::Categories),
            _ => None,
        };
        if let Some(next_page) = next { self.open(host, event.uuid, next_page); }
    }
}

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn player_logged_in(&self, host: &mut dyn ServerHost, event: &mut PlayerLoggedInEvent<'_>) {
        if WELCOME_MESSAGE {
            self.welcome(host, event.player);
        }
    }

    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        event.commands.extend([
            Command::new("shop"),
            Command::new("shopgui"),
            Command::new("money"),
            Command::new("sellall"),
            Command::new("topsellers"),
            Command::new("shophelp"),
            Command::new("history"),
            Command::new("daily"),
            Command::new("deals"),
            Command::new("favourites"),
            Command::new("mystats"),
            Command::new("contract"),
            Command::new("missions"),
        ]);
    }

    fn run_mod_command(&self, host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> Flow {
        let Some(first) = event.command.literals.first().map(String::as_str) else { return Flow::Continue; };
        if !["shop", "shopgui", "money", "sellall", "topsellers", "shophelp", "history", "daily", "deals", "favourites", "mystats", "contract", "missions"].contains(&first) { return Flow::Continue; }
        let mod_api::CommandSource::Player { player, .. } = event.source else { return Flow::Cancel; };
        let uuid = player.uuid();
        self.ensure_loaded(&*host);
        if first == "sellall" {
            self.sell_all(host, uuid, None, None);
            return Flow::Cancel;
        }
        if first == "money" {
            let cents = self.balance_cents(uuid);
            say(host, uuid, format!("Balance: {}", money(cents)));
            return Flow::Cancel;
        }
        if first == "missions" {
            self.open(host, uuid, Page::Missions);
            return Flow::Cancel;
        }
        if first == "mystats" {
            self.open(host, uuid, Page::Stats);
            return Flow::Cancel;
        }
        if first == "contract" {
            self.contract_status(host, uuid);
            return Flow::Cancel;
        }
        if first == "daily" {
            self.claim_daily(host, uuid, false);
            return Flow::Cancel;
        }
        if first == "deals" {
            self.open(host, uuid, Page::Deals);
            return Flow::Cancel;
        }
        if first == "favourites" {
            self.open(host, uuid, Page::Favourites);
            return Flow::Cancel;
        }
        if first == "history" {
            self.open(host, uuid, Page::History);
            return Flow::Cancel;
        }
        if first == "topsellers" {
            self.open(host, uuid, Page::TopSellers);
            return Flow::Cancel;
        }
        if first == "shophelp" {
            for line in [
                "[Shop] /shop or /shopgui - open the shop",
                "[Shop] /money - show your balance",
                "[Shop] /sellall - sell everything the shop buys",
                "[Shop] /topsellers - the most sold items",
                "[Shop] /history - your recent purchases and sales",
                "[Shop] /daily - claim your daily reward",
                "[Shop] /deals - today's discounted items",
                "[Shop] /favourites - your saved items",
                "[Shop] /mystats - your totals",
                "[Shop] /contract - today's contract",
                "[Shop] /missions - today's three missions",
            ] {
                say(host, uuid, line.to_string());
            }
            return Flow::Cancel;
        }
        self.open(host, uuid, Page::Home);
        Flow::Cancel
    }

    fn menu_clicked(&self, host: &mut dyn ServerHost, event: &mut MenuClickedEvent) {
        self.clicked(host, event);
    }

    fn menu_closed(&self, _host: &mut dyn ServerHost, event: &mut MenuClosedEvent) {
        let mut sessions = self.sessions.lock().unwrap_or_else(|e| e.into_inner());
        if sessions.get(&event.uuid).is_some_and(|session| session.window == event.window) {
            sessions.remove(&event.uuid);
        }
    }
}
