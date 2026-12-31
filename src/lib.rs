use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use mod_api::{
    self, Command, CommandArgumentValue, CommandInvocation, Hooks, Identifier,
    ItemKey, ItemStack, PlayerLoggedInEvent, RegisterCommandsEvent, ServerHost, Text,
};

const START_BALANCE_CENTS: u64 = 100_000; // 1,000 coins
const VIP_PASS_PRICE_CENTS: u64 = 500_000; // 5,000 coins, permanent
const VIP_BUY_DISCOUNT_PERCENT: u64 = 10;
const VIP_SELL_BONUS_PERCENT: u64 = 10;
const BANK_INTEREST_PERCENT: u64 = 2;
const BANK_PERIOD_SECS: u64 = 86_400;
const DAILY_BASE_CENTS: u64 = 5_000; // 50 coins
const DAILY_STREAK_BONUS_CENTS: u64 = 500; // 5 coins per streak day, capped at 7 days
const MOD_DATA_DIR: &str = "starling_economy_shop";
const PLAYER_FILE: &str = "players.tsv";
const PRICE_FILE: &str = "prices.tsv";
const LIST_PAGE_SIZE: usize = 12;

#[derive(Clone, Copy)]
struct CatalogEntry {
    category: &'static str,
    id: &'static str,
    buy: u64,
    sell: u64,
}

const CATALOG: &[CatalogEntry] = &[
    CatalogEntry { category: "Mining", id: "minecraft:cobblestone", buy: 1000, sell: 100 },
    CatalogEntry { category: "Mining", id: "minecraft:stone", buy: 1200, sell: 500 },
    CatalogEntry { category: "Mining", id: "minecraft:dirt", buy: 300, sell: 100 },
    CatalogEntry { category: "Mining", id: "minecraft:grass_block", buy: 300, sell: 0 },
    CatalogEntry { category: "Mining", id: "minecraft:coal", buy: 1200, sell: 500 },
    CatalogEntry { category: "Mining", id: "minecraft:coal_block", buy: 10800, sell: 4500 },
    CatalogEntry { category: "Mining", id: "minecraft:raw_copper", buy: 1000, sell: 400 },
    CatalogEntry { category: "Mining", id: "minecraft:raw_copper_block", buy: 9000, sell: 3600 },
    CatalogEntry { category: "Mining", id: "minecraft:copper_ore", buy: 1600, sell: 0 },
    CatalogEntry { category: "Mining", id: "minecraft:copper_ingot", buy: 2000, sell: 800 },
    CatalogEntry { category: "Mining", id: "minecraft:raw_iron", buy: 2000, sell: 800 },
    CatalogEntry { category: "Mining", id: "minecraft:raw_iron_block", buy: 18000, sell: 7200 },
    CatalogEntry { category: "Mining", id: "minecraft:iron_ore", buy: 2000, sell: 0 },
    CatalogEntry { category: "Mining", id: "minecraft:deepslate_iron_ore", buy: 2000, sell: 0 },
    CatalogEntry { category: "Mining", id: "minecraft:iron_ingot", buy: 2500, sell: 1000 },
    CatalogEntry { category: "Mining", id: "minecraft:iron_block", buy: 22500, sell: 9000 },
    CatalogEntry { category: "Mining", id: "minecraft:iron_nugget", buy: 300, sell: 0 },
    CatalogEntry { category: "Mining", id: "minecraft:raw_gold", buy: 12500, sell: 1000 },
    CatalogEntry { category: "Mining", id: "minecraft:raw_gold_block", buy: 112500, sell: 9000 },
    CatalogEntry { category: "Mining", id: "minecraft:nether_gold_ore", buy: 12500, sell: 0 },
    CatalogEntry { category: "Mining", id: "minecraft:gold_ingot", buy: 12500, sell: 5000 },
    CatalogEntry { category: "Mining", id: "minecraft:gold_block", buy: 112500, sell: 45000 },
    CatalogEntry { category: "Mining", id: "minecraft:gold_nugget", buy: 800, sell: 0 },
    CatalogEntry { category: "Mining", id: "minecraft:redstone", buy: 1200, sell: 500 },
    CatalogEntry { category: "Mining", id: "minecraft:redstone_block", buy: 10800, sell: 4500 },
    CatalogEntry { category: "Mining", id: "minecraft:redstone_torch", buy: 1800, sell: 700 },
    CatalogEntry { category: "Mining", id: "minecraft:repeater", buy: 3500, sell: 1400 },
    CatalogEntry { category: "Mining", id: "minecraft:comparator", buy: 4500, sell: 1800 },
    CatalogEntry { category: "Mining", id: "minecraft:piston", buy: 6000, sell: 2400 },
    CatalogEntry { category: "Mining", id: "minecraft:sticky_piston", buy: 8000, sell: 3200 },
    CatalogEntry { category: "Mining", id: "minecraft:observer", buy: 5500, sell: 2200 },
    CatalogEntry { category: "Mining", id: "minecraft:dispenser", buy: 5000, sell: 2000 },
    CatalogEntry { category: "Mining", id: "minecraft:dropper", buy: 4500, sell: 1800 },
    CatalogEntry { category: "Mining", id: "minecraft:hopper", buy: 10000, sell: 0 },
    CatalogEntry { category: "Mining", id: "minecraft:target", buy: 4000, sell: 1600 },
    CatalogEntry { category: "Mining", id: "minecraft:lever", buy: 800, sell: 300 },
    CatalogEntry { category: "Mining", id: "minecraft:daylight_detector", buy: 6500, sell: 2600 },
    CatalogEntry { category: "Mining", id: "minecraft:redstone_lamp", buy: 3500, sell: 1400 },
    CatalogEntry { category: "Mining", id: "minecraft:tripwire_hook", buy: 1500, sell: 600 },
    CatalogEntry { category: "Mining", id: "minecraft:stone_button", buy: 500, sell: 200 },
    CatalogEntry { category: "Mining", id: "minecraft:stone_pressure_plate", buy: 1200, sell: 500 },
    CatalogEntry { category: "Mining", id: "minecraft:lightning_rod", buy: 3000, sell: 1200 },
    CatalogEntry { category: "Mining", id: "minecraft:sculk_sensor", buy: 35000, sell: 10000 },
    CatalogEntry { category: "Mining", id: "minecraft:calibrated_sculk_sensor", buy: 120000, sell: 35000 },
    CatalogEntry { category: "Mining", id: "minecraft:crafter", buy: 90000, sell: 27000 },
    CatalogEntry { category: "Mining", id: "minecraft:copper_bulb", buy: 18000, sell: 5400 },
    CatalogEntry { category: "Mining", id: "minecraft:trapped_chest", buy: 12000, sell: 3600 },
    CatalogEntry { category: "Mining", id: "minecraft:note_block", buy: 9000, sell: 2700 },
    CatalogEntry { category: "Mining", id: "minecraft:rail", buy: 1500, sell: 600 },
    CatalogEntry { category: "Mining", id: "minecraft:powered_rail", buy: 3500, sell: 1400 },
    CatalogEntry { category: "Mining", id: "minecraft:detector_rail", buy: 2500, sell: 1000 },
    CatalogEntry { category: "Mining", id: "minecraft:activator_rail", buy: 2500, sell: 1000 },
    CatalogEntry { category: "Mining", id: "minecraft:tnt", buy: 4500, sell: 1800 },
    CatalogEntry { category: "Mining", id: "minecraft:lapis_lazuli", buy: 1500, sell: 600 },
    CatalogEntry { category: "Mining", id: "minecraft:lapis_block", buy: 13500, sell: 5400 },
    CatalogEntry { category: "Mining", id: "minecraft:diamond", buy: 25000, sell: 10000 },
    CatalogEntry { category: "Mining", id: "minecraft:diamond_block", buy: 225000, sell: 90000 },
    CatalogEntry { category: "Mining", id: "minecraft:deepslate_diamond_ore", buy: 25000, sell: 0 },
    CatalogEntry { category: "Mining", id: "minecraft:emerald", buy: 15000, sell: 6000 },
    CatalogEntry { category: "Mining", id: "minecraft:emerald_block", buy: 135000, sell: 54000 },
    CatalogEntry { category: "Mining", id: "minecraft:obsidian", buy: 5000, sell: 2000 },
    CatalogEntry { category: "Mining", id: "minecraft:quartz", buy: 3000, sell: 1200 },
    CatalogEntry { category: "Mining", id: "minecraft:amethyst_shard", buy: 2000, sell: 800 },
    CatalogEntry { category: "Mining", id: "minecraft:ancient_debris", buy: 100000, sell: 40000 },
    CatalogEntry { category: "Mining", id: "minecraft:netherite_scrap", buy: 100000, sell: 0 },
    CatalogEntry { category: "Mining", id: "minecraft:netherite_ingot", buy: 500000, sell: 0 },
    CatalogEntry { category: "Mining", id: "minecraft:netherite_block", buy: 4500000, sell: 0 },
    CatalogEntry { category: "Mining", id: "minecraft:copper_block", buy: 18000, sell: 7200 },
    CatalogEntry { category: "Mining", id: "minecraft:prismarine_shard", buy: 2500, sell: 1000 },
    CatalogEntry { category: "Mining", id: "minecraft:prismarine_crystals", buy: 3500, sell: 1400 },
    CatalogEntry { category: "Mining", id: "minecraft:amethyst_block", buy: 18000, sell: 7200 },
    CatalogEntry { category: "Mining", id: "minecraft:crying_obsidian", buy: 10000, sell: 4000 },
    CatalogEntry { category: "Mining", id: "minecraft:tuff", buy: 800, sell: 300 },
    CatalogEntry { category: "Mining", id: "minecraft:calcite", buy: 1200, sell: 500 },
    CatalogEntry { category: "Mining", id: "minecraft:dripstone_block", buy: 1000, sell: 400 },
    CatalogEntry { category: "Mining", id: "minecraft:pointed_dripstone", buy: 800, sell: 300 },
    CatalogEntry { category: "Mining", id: "minecraft:deepslate_copper_ore", buy: 1800, sell: 700 },
    CatalogEntry { category: "Mining", id: "minecraft:gold_ore", buy: 12500, sell: 5000 },
    CatalogEntry { category: "Mining", id: "minecraft:deepslate_gold_ore", buy: 13000, sell: 5200 },
    CatalogEntry { category: "Mining", id: "minecraft:lapis_ore", buy: 1800, sell: 700 },
    CatalogEntry { category: "Mining", id: "minecraft:deepslate_lapis_ore", buy: 2000, sell: 800 },
    CatalogEntry { category: "Mining", id: "minecraft:redstone_ore", buy: 1500, sell: 600 },
    CatalogEntry { category: "Mining", id: "minecraft:deepslate_redstone_ore", buy: 1800, sell: 700 },
    CatalogEntry { category: "Mining", id: "minecraft:emerald_ore", buy: 15000, sell: 6000 },
    CatalogEntry { category: "Mining", id: "minecraft:deepslate_emerald_ore", buy: 16000, sell: 6400 },
    CatalogEntry { category: "Mining", id: "minecraft:nether_quartz_ore", buy: 3500, sell: 1400 },
    CatalogEntry { category: "Mining", id: "minecraft:glowstone_dust", buy: 1800, sell: 700 },
    CatalogEntry { category: "Mining", id: "minecraft:glowstone", buy: 7200, sell: 2800 },
    CatalogEntry { category: "Mining", id: "minecraft:soul_sand", buy: 1200, sell: 500 },
    CatalogEntry { category: "Mining", id: "minecraft:soul_soil", buy: 1200, sell: 500 },
    CatalogEntry { category: "Mining", id: "minecraft:basalt", buy: 800, sell: 300 },
    CatalogEntry { category: "Mining", id: "minecraft:blackstone", buy: 800, sell: 300 },
    CatalogEntry { category: "Mining", id: "minecraft:netherrack", buy: 300, sell: 100 },
    CatalogEntry { category: "Mining", id: "minecraft:end_stone", buy: 1500, sell: 600 },
    CatalogEntry { category: "Mining", id: "minecraft:purpur_block", buy: 2000, sell: 800 },
    CatalogEntry { category: "Mining", id: "minecraft:shroomlight", buy: 4000, sell: 1600 },
    CatalogEntry { category: "Farming", id: "minecraft:wheat_seeds", buy: 200, sell: 100 },
    CatalogEntry { category: "Farming", id: "minecraft:wheat", buy: 500, sell: 200 },
    CatalogEntry { category: "Farming", id: "minecraft:carrot", buy: 500, sell: 200 },
    CatalogEntry { category: "Farming", id: "minecraft:potato", buy: 500, sell: 200 },
    CatalogEntry { category: "Farming", id: "minecraft:beetroot_seeds", buy: 200, sell: 100 },
    CatalogEntry { category: "Farming", id: "minecraft:beetroot", buy: 500, sell: 200 },
    CatalogEntry { category: "Farming", id: "minecraft:sugar_cane", buy: 400, sell: 100 },
    CatalogEntry { category: "Farming", id: "minecraft:bamboo", buy: 700, sell: 450 },
    CatalogEntry { category: "Farming", id: "minecraft:cactus", buy: 400, sell: 100 },
    CatalogEntry { category: "Farming", id: "minecraft:pumpkin", buy: 800, sell: 300 },
    CatalogEntry { category: "Farming", id: "minecraft:melon_slice", buy: 200, sell: 100 },
    CatalogEntry { category: "Farming", id: "minecraft:nether_wart", buy: 1000, sell: 400 },
    CatalogEntry { category: "Farming", id: "minecraft:cocoa_beans", buy: 600, sell: 200 },
    CatalogEntry { category: "Farming", id: "minecraft:kelp", buy: 200, sell: 100 },
    CatalogEntry { category: "Farming", id: "minecraft:sweet_berries", buy: 300, sell: 100 },
    CatalogEntry { category: "Farming", id: "minecraft:melon_seeds", buy: 300, sell: 100 },
    CatalogEntry { category: "Farming", id: "minecraft:pumpkin_seeds", buy: 300, sell: 100 },
    CatalogEntry { category: "Farming", id: "minecraft:glow_berries", buy: 500, sell: 200 },
    CatalogEntry { category: "Farming", id: "minecraft:hay_block", buy: 4500, sell: 1800 },
    CatalogEntry { category: "Farming", id: "minecraft:bee_nest", buy: 10000, sell: 4000 },
    CatalogEntry { category: "Farming", id: "minecraft:honeycomb", buy: 1500, sell: 600 },
    CatalogEntry { category: "Farming", id: "minecraft:sea_pickle", buy: 800, sell: 300 },
    CatalogEntry { category: "Farming", id: "minecraft:mangrove_propagule", buy: 800, sell: 300 },
    CatalogEntry { category: "Farming", id: "minecraft:torchflower_seeds", buy: 2500, sell: 1000 },
    CatalogEntry { category: "Farming", id: "minecraft:pitcher_pod", buy: 2500, sell: 1000 },
    CatalogEntry { category: "Farming", id: "minecraft:pink_petals", buy: 600, sell: 200 },
    CatalogEntry { category: "Farming", id: "minecraft:hanging_roots", buy: 500, sell: 200 },
    CatalogEntry { category: "Farming", id: "minecraft:big_dripleaf", buy: 1800, sell: 700 },
    CatalogEntry { category: "Farming", id: "minecraft:small_dripleaf", buy: 800, sell: 300 },
    CatalogEntry { category: "Farming", id: "minecraft:spore_blossom", buy: 3500, sell: 1400 },
    CatalogEntry { category: "Farming", id: "minecraft:lily_pad", buy: 800, sell: 300 },
    CatalogEntry { category: "Farming", id: "minecraft:vine", buy: 500, sell: 200 },
    CatalogEntry { category: "Farming", id: "minecraft:brown_mushroom", buy: 500, sell: 200 },
    CatalogEntry { category: "Farming", id: "minecraft:red_mushroom", buy: 500, sell: 200 },
    CatalogEntry { category: "Farming", id: "minecraft:warped_fungus", buy: 800, sell: 300 },
    CatalogEntry { category: "Farming", id: "minecraft:crimson_fungus", buy: 800, sell: 300 },
    CatalogEntry { category: "Hunting", id: "minecraft:rotten_flesh", buy: 200, sell: 100 },
    CatalogEntry { category: "Hunting", id: "minecraft:bone", buy: 400, sell: 200 },
    CatalogEntry { category: "Hunting", id: "minecraft:bone_block", buy: 3600, sell: 1800 },
    CatalogEntry { category: "Hunting", id: "minecraft:string", buy: 400, sell: 200 },
    CatalogEntry { category: "Hunting", id: "minecraft:spider_eye", buy: 600, sell: 300 },
    CatalogEntry { category: "Hunting", id: "minecraft:gunpowder", buy: 800, sell: 400 },
    CatalogEntry { category: "Hunting", id: "minecraft:ender_pearl", buy: 5000, sell: 2000 },
    CatalogEntry { category: "Hunting", id: "minecraft:slime_ball", buy: 1500, sell: 600 },
    CatalogEntry { category: "Hunting", id: "minecraft:slime_block", buy: 13500, sell: 5400 },
    CatalogEntry { category: "Hunting", id: "minecraft:blaze_rod", buy: 3000, sell: 1200 },
    CatalogEntry { category: "Hunting", id: "minecraft:ghast_tear", buy: 10000, sell: 4000 },
    CatalogEntry { category: "Hunting", id: "minecraft:magma_cream", buy: 2500, sell: 1000 },
    CatalogEntry { category: "Hunting", id: "minecraft:leather", buy: 800, sell: 300 },
    CatalogEntry { category: "Hunting", id: "minecraft:feather", buy: 400, sell: 200 },
    CatalogEntry { category: "Hunting", id: "minecraft:shulker_shell", buy: 15000, sell: 6000 },
    CatalogEntry { category: "Hunting", id: "minecraft:phantom_membrane", buy: 4000, sell: 1600 },
    CatalogEntry { category: "Hunting", id: "minecraft:rabbit_foot", buy: 3500, sell: 1400 },
    CatalogEntry { category: "Hunting", id: "minecraft:blaze_powder", buy: 2000, sell: 800 },
    CatalogEntry { category: "Hunting", id: "minecraft:nautilus_shell", buy: 25000, sell: 10000 },
    CatalogEntry { category: "Hunting", id: "minecraft:wither_skeleton_skull", buy: 120000, sell: 45000 },
    CatalogEntry { category: "Hunting", id: "minecraft:skeleton_skull", buy: 25000, sell: 9000 },
    CatalogEntry { category: "Hunting", id: "minecraft:creeper_head", buy: 30000, sell: 11000 },
    CatalogEntry { category: "Hunting", id: "minecraft:piglin_head", buy: 35000, sell: 13000 },
    CatalogEntry { category: "Hunting", id: "minecraft:dragon_head", buy: 250000, sell: 90000 },
    CatalogEntry { category: "Hunting", id: "minecraft:rabbit_hide", buy: 800, sell: 300 },
    CatalogEntry { category: "Hunting", id: "minecraft:armadillo_scute", buy: 3500, sell: 1400 },
    CatalogEntry { category: "Hunting", id: "minecraft:breeze_rod", buy: 9000, sell: 3500 },
    CatalogEntry { category: "Hunting", id: "minecraft:ominous_trial_key", buy: 50000, sell: 18000 },
    CatalogEntry { category: "Hunting", id: "minecraft:trial_key", buy: 15000, sell: 5500 },
    CatalogEntry { category: "Hunting", id: "minecraft:ominous_bottle", buy: 12000, sell: 4500 },
    CatalogEntry { category: "Woodcutting", id: "minecraft:oak_log", buy: 1000, sell: 400 },
    CatalogEntry { category: "Woodcutting", id: "minecraft:birch_log", buy: 1000, sell: 400 },
    CatalogEntry { category: "Woodcutting", id: "minecraft:spruce_log", buy: 1000, sell: 400 },
    CatalogEntry { category: "Woodcutting", id: "minecraft:jungle_log", buy: 1000, sell: 400 },
    CatalogEntry { category: "Woodcutting", id: "minecraft:acacia_log", buy: 1000, sell: 400 },
    CatalogEntry { category: "Woodcutting", id: "minecraft:dark_oak_log", buy: 1000, sell: 400 },
    CatalogEntry { category: "Woodcutting", id: "minecraft:mangrove_log", buy: 1000, sell: 400 },
    CatalogEntry { category: "Woodcutting", id: "minecraft:cherry_log", buy: 1000, sell: 400 },
    CatalogEntry { category: "Woodcutting", id: "minecraft:oak_sapling", buy: 500, sell: 200 },
    CatalogEntry { category: "Woodcutting", id: "minecraft:birch_sapling", buy: 500, sell: 200 },
    CatalogEntry { category: "Woodcutting", id: "minecraft:spruce_sapling", buy: 500, sell: 200 },
    CatalogEntry { category: "Woodcutting", id: "minecraft:jungle_sapling", buy: 500, sell: 200 },
    CatalogEntry { category: "Woodcutting", id: "minecraft:acacia_sapling", buy: 500, sell: 200 },
    CatalogEntry { category: "Woodcutting", id: "minecraft:dark_oak_sapling", buy: 500, sell: 200 },
    CatalogEntry { category: "Woodcutting", id: "minecraft:oak_leaves", buy: 300, sell: 100 },
    CatalogEntry { category: "Woodcutting", id: "minecraft:spruce_leaves", buy: 300, sell: 100 },
    CatalogEntry { category: "Woodcutting", id: "minecraft:azalea", buy: 800, sell: 300 },
    CatalogEntry { category: "Woodcutting", id: "minecraft:flowering_azalea", buy: 1200, sell: 500 },
    CatalogEntry { category: "Woodcutting", id: "minecraft:stick", buy: 200, sell: 100 },
    CatalogEntry { category: "Woodcutting", id: "minecraft:cherry_sapling", buy: 700, sell: 300 },
    CatalogEntry { category: "Woodcutting", id: "minecraft:azalea_leaves", buy: 500, sell: 200 },
    CatalogEntry { category: "Woodcutting", id: "minecraft:flowering_azalea_leaves", buy: 700, sell: 300 },
    CatalogEntry { category: "Woodcutting", id: "minecraft:mangrove_roots", buy: 600, sell: 200 },
    CatalogEntry { category: "Woodcutting", id: "minecraft:muddy_mangrove_roots", buy: 800, sell: 300 },
    CatalogEntry { category: "Woodcutting", id: "minecraft:bamboo_block", buy: 4500, sell: 1800 },
    CatalogEntry { category: "Woodcutting", id: "minecraft:stripped_oak_log", buy: 1200, sell: 500 },
    CatalogEntry { category: "Woodcutting", id: "minecraft:stripped_spruce_log", buy: 1200, sell: 500 },
    CatalogEntry { category: "Woodcutting", id: "minecraft:stripped_birch_log", buy: 1200, sell: 500 },
    CatalogEntry { category: "Woodcutting", id: "minecraft:stripped_jungle_log", buy: 1200, sell: 500 },
    CatalogEntry { category: "Woodcutting", id: "minecraft:stripped_acacia_log", buy: 1200, sell: 500 },
    CatalogEntry { category: "Woodcutting", id: "minecraft:stripped_dark_oak_log", buy: 1200, sell: 500 },
    CatalogEntry { category: "Woodcutting", id: "minecraft:stripped_mangrove_log", buy: 1200, sell: 500 },
    CatalogEntry { category: "Woodcutting", id: "minecraft:stripped_cherry_log", buy: 1200, sell: 500 },
    CatalogEntry { category: "Fishing", id: "minecraft:cod", buy: 1500, sell: 600 },
    CatalogEntry { category: "Fishing", id: "minecraft:salmon", buy: 2000, sell: 800 },
    CatalogEntry { category: "Fishing", id: "minecraft:pufferfish", buy: 5000, sell: 2000 },
    CatalogEntry { category: "Fishing", id: "minecraft:tropical_fish", buy: 6000, sell: 2500 },
    CatalogEntry { category: "Fishing", id: "minecraft:ink_sac", buy: 1000, sell: 400 },
    CatalogEntry { category: "Fishing", id: "minecraft:glow_ink_sac", buy: 2500, sell: 1000 },
    CatalogEntry { category: "Fishing", id: "minecraft:turtle_scute", buy: 10000, sell: 4000 },
    CatalogEntry { category: "Fishing", id: "minecraft:potion", buy: 6000, sell: 2000 },
    CatalogEntry { category: "Fishing", id: "minecraft:angler_pottery_sherd", buy: 15000, sell: 5500 },
    CatalogEntry { category: "Fishing", id: "minecraft:snort_pottery_sherd", buy: 15000, sell: 5500 },
    CatalogEntry { category: "Fishing", id: "minecraft:shelter_pottery_sherd", buy: 15000, sell: 5500 },
    CatalogEntry { category: "Fishing", id: "minecraft:blade_pottery_sherd", buy: 15000, sell: 5500 },
    CatalogEntry { category: "Fishing", id: "minecraft:heart_pottery_sherd", buy: 15000, sell: 5500 },
    CatalogEntry { category: "Fishing", id: "minecraft:heartoftherose_pottery_sherd", buy: 15000, sell: 5500 },
    CatalogEntry { category: "Fishing", id: "minecraft:flow_pottery_sherd", buy: 15000, sell: 5500 },
    CatalogEntry { category: "Fishing", id: "minecraft:guster_pottery_sherd", buy: 15000, sell: 5500 },
    CatalogEntry { category: "Adventure", id: "minecraft:heart_of_the_sea", buy: 250000, sell: 100000 },
    CatalogEntry { category: "Adventure", id: "minecraft:saddle", buy: 30000, sell: 12000 },
    CatalogEntry { category: "Adventure", id: "minecraft:name_tag", buy: 15000, sell: 6000 },
    CatalogEntry { category: "Adventure", id: "minecraft:iron_horse_armor", buy: 20000, sell: 8000 },
    CatalogEntry { category: "Adventure", id: "minecraft:golden_horse_armor", buy: 25000, sell: 10000 },
    CatalogEntry { category: "Adventure", id: "minecraft:diamond_horse_armor", buy: 50000, sell: 20000 },
    CatalogEntry { category: "Adventure", id: "minecraft:sponge", buy: 80000, sell: 32000 },
    CatalogEntry { category: "Adventure", id: "minecraft:echo_shard", buy: 80000, sell: 30000 },
    CatalogEntry { category: "Adventure", id: "minecraft:music_disc_13", buy: 100000, sell: 40000 },
    CatalogEntry { category: "Adventure", id: "minecraft:music_disc_cat", buy: 100000, sell: 40000 },
    CatalogEntry { category: "Adventure", id: "minecraft:elytra", buy: 500000, sell: 0 },
    CatalogEntry { category: "Adventure", id: "minecraft:totem_of_undying", buy: 250000, sell: 100000 },
    CatalogEntry { category: "Adventure", id: "minecraft:dragon_breath", buy: 50000, sell: 20000 },
    CatalogEntry { category: "Adventure", id: "minecraft:music_disc_blocks", buy: 110000, sell: 42000 },
    CatalogEntry { category: "Adventure", id: "minecraft:music_disc_chirp", buy: 110000, sell: 42000 },
    CatalogEntry { category: "Adventure", id: "minecraft:music_disc_far", buy: 110000, sell: 42000 },
    CatalogEntry { category: "Adventure", id: "minecraft:music_disc_mall", buy: 110000, sell: 42000 },
    CatalogEntry { category: "Adventure", id: "minecraft:music_disc_mellohi", buy: 110000, sell: 42000 },
    CatalogEntry { category: "Adventure", id: "minecraft:music_disc_stal", buy: 110000, sell: 42000 },
    CatalogEntry { category: "Adventure", id: "minecraft:music_disc_strad", buy: 110000, sell: 42000 },
    CatalogEntry { category: "Adventure", id: "minecraft:music_disc_ward", buy: 110000, sell: 42000 },
    CatalogEntry { category: "Adventure", id: "minecraft:music_disc_11", buy: 110000, sell: 42000 },
    CatalogEntry { category: "Adventure", id: "minecraft:music_disc_wait", buy: 110000, sell: 42000 },
    CatalogEntry { category: "Adventure", id: "minecraft:music_disc_otherside", buy: 150000, sell: 55000 },
    CatalogEntry { category: "Adventure", id: "minecraft:music_disc_5", buy: 180000, sell: 65000 },
    CatalogEntry { category: "Adventure", id: "minecraft:music_disc_pigstep", buy: 220000, sell: 80000 },
    CatalogEntry { category: "Adventure", id: "minecraft:music_disc_relic", buy: 180000, sell: 65000 },
    CatalogEntry { category: "Adventure", id: "minecraft:music_disc_creator", buy: 180000, sell: 65000 },
    CatalogEntry { category: "Adventure", id: "minecraft:music_disc_creator_music_box", buy: 180000, sell: 65000 },
    CatalogEntry { category: "Adventure", id: "minecraft:music_disc_precipice", buy: 180000, sell: 65000 },
    CatalogEntry { category: "Adventure", id: "minecraft:goat_horn", buy: 25000, sell: 9000 },
    CatalogEntry { category: "Adventure", id: "minecraft:recovery_compass", buy: 50000, sell: 18000 },
    CatalogEntry { category: "Adventure", id: "minecraft:sniffer_egg", buy: 60000, sell: 22000 },
    CatalogEntry { category: "Food", id: "minecraft:apple", buy: 800, sell: 300 },
    CatalogEntry { category: "Food", id: "minecraft:baked_potato", buy: 1000, sell: 400 },
    CatalogEntry { category: "Food", id: "minecraft:beetroot_soup", buy: 1600, sell: 600 },
    CatalogEntry { category: "Food", id: "minecraft:rabbit_stew", buy: 2800, sell: 1100 },
    CatalogEntry { category: "Food", id: "minecraft:dried_kelp", buy: 400, sell: 100 },
    CatalogEntry { category: "Food", id: "minecraft:enchanted_golden_apple", buy: 500000, sell: 0 },
    CatalogEntry { category: "Food", id: "minecraft:bread", buy: 1000, sell: 400 },
    CatalogEntry { category: "Food", id: "minecraft:poisonous_potato", buy: 800, sell: 200 },
    CatalogEntry { category: "Food", id: "minecraft:mushroom_stew", buy: 1800, sell: 700 },
    CatalogEntry { category: "Food", id: "minecraft:suspicious_stew", buy: 3500, sell: 1200 },
    CatalogEntry { category: "Food", id: "minecraft:beef", buy: 1200, sell: 500 },
    CatalogEntry { category: "Food", id: "minecraft:cooked_beef", buy: 2000, sell: 800 },
    CatalogEntry { category: "Food", id: "minecraft:porkchop", buy: 1200, sell: 500 },
    CatalogEntry { category: "Food", id: "minecraft:cooked_porkchop", buy: 2000, sell: 800 },
    CatalogEntry { category: "Food", id: "minecraft:chicken", buy: 1000, sell: 400 },
    CatalogEntry { category: "Food", id: "minecraft:cooked_chicken", buy: 1600, sell: 600 },
    CatalogEntry { category: "Food", id: "minecraft:mutton", buy: 1000, sell: 400 },
    CatalogEntry { category: "Food", id: "minecraft:cooked_mutton", buy: 1800, sell: 700 },
    CatalogEntry { category: "Food", id: "minecraft:rabbit", buy: 1200, sell: 500 },
    CatalogEntry { category: "Food", id: "minecraft:cooked_rabbit", buy: 2000, sell: 800 },
    CatalogEntry { category: "Food", id: "minecraft:cooked_cod", buy: 1800, sell: 700 },
    CatalogEntry { category: "Food", id: "minecraft:cooked_salmon", buy: 2200, sell: 900 },
    CatalogEntry { category: "Food", id: "minecraft:chorus_fruit", buy: 1500, sell: 600 },
    CatalogEntry { category: "Food", id: "minecraft:cookie", buy: 500, sell: 200 },
    CatalogEntry { category: "Food", id: "minecraft:cake", buy: 4500, sell: 1800 },
    CatalogEntry { category: "Food", id: "minecraft:pumpkin_pie", buy: 1800, sell: 700 },
    CatalogEntry { category: "Food", id: "minecraft:honey_bottle", buy: 2500, sell: 1000 },
    CatalogEntry { category: "Food", id: "minecraft:melon", buy: 1800, sell: 700 },
    CatalogEntry { category: "Premium", id: "minecraft:golden_apple", buy: 20000, sell: 0 },
    CatalogEntry { category: "Premium", id: "minecraft:golden_carrot", buy: 5000, sell: 0 },
    CatalogEntry { category: "Premium", id: "minecraft:trident", buy: 500000, sell: 0 },
    CatalogEntry { category: "Premium", id: "minecraft:mace", buy: 800000, sell: 0 },
    CatalogEntry { category: "Premium", id: "minecraft:ender_chest", buy: 150000, sell: 0 },
    CatalogEntry { category: "Premium", id: "minecraft:shulker_box", buy: 180000, sell: 0 },
    CatalogEntry { category: "Premium", id: "minecraft:anvil", buy: 30000, sell: 0 },
    CatalogEntry { category: "Premium", id: "minecraft:experience_bottle", buy: 30000, sell: 0 },
    CatalogEntry { category: "Premium", id: "minecraft:ender_eye", buy: 12000, sell: 0 },
    CatalogEntry { category: "Enchanting", id: "minecraft:book", buy: 1200, sell: 300 },
    CatalogEntry { category: "Enchanting", id: "minecraft:bookshelf", buy: 4500, sell: 1200 },
    CatalogEntry { category: "Enchanting", id: "minecraft:enchanting_table", buy: 18000, sell: 4500 },
    CatalogEntry { category: "Enchanting", id: "minecraft:grindstone", buy: 3500, sell: 800 },
    CatalogEntry { category: "Mob Eggs", id: "minecraft:zombie_spawn_egg", buy: 18000, sell: 0 },
    CatalogEntry { category: "Mob Eggs", id: "minecraft:skeleton_spawn_egg", buy: 20000, sell: 0 },
    CatalogEntry { category: "Mob Eggs", id: "minecraft:creeper_spawn_egg", buy: 25000, sell: 0 },
    CatalogEntry { category: "Mob Eggs", id: "minecraft:spider_spawn_egg", buy: 16000, sell: 0 },
    CatalogEntry { category: "Mob Eggs", id: "minecraft:cave_spider_spawn_egg", buy: 22000, sell: 0 },
    CatalogEntry { category: "Mob Eggs", id: "minecraft:witch_spawn_egg", buy: 30000, sell: 0 },
    CatalogEntry { category: "Mob Eggs", id: "minecraft:slime_spawn_egg", buy: 18000, sell: 0 },
    CatalogEntry { category: "Mob Eggs", id: "minecraft:enderman_spawn_egg", buy: 40000, sell: 0 },
    CatalogEntry { category: "Mob Eggs", id: "minecraft:drowned_spawn_egg", buy: 19000, sell: 0 },
    CatalogEntry { category: "Mob Eggs", id: "minecraft:husk_spawn_egg", buy: 18000, sell: 0 },
    CatalogEntry { category: "Mob Eggs", id: "minecraft:stray_spawn_egg", buy: 21000, sell: 0 },
    CatalogEntry { category: "Mob Eggs", id: "minecraft:phantom_spawn_egg", buy: 28000, sell: 0 },
    CatalogEntry { category: "Mob Eggs", id: "minecraft:silverfish_spawn_egg", buy: 16000, sell: 0 },
    CatalogEntry { category: "Mob Eggs", id: "minecraft:endermite_spawn_egg", buy: 22000, sell: 0 },
    CatalogEntry { category: "Mob Eggs", id: "minecraft:blaze_spawn_egg", buy: 50000, sell: 0 },
    CatalogEntry { category: "Mob Eggs", id: "minecraft:wither_skeleton_spawn_egg", buy: 55000, sell: 0 },
    CatalogEntry { category: "Mob Eggs", id: "minecraft:guardian_spawn_egg", buy: 45000, sell: 0 },
    CatalogEntry { category: "Mob Eggs", id: "minecraft:evoker_spawn_egg", buy: 65000, sell: 0 },
    CatalogEntry { category: "Mob Eggs", id: "minecraft:vindicator_spawn_egg", buy: 35000, sell: 0 },
    CatalogEntry { category: "Mob Eggs", id: "minecraft:pillager_spawn_egg", buy: 30000, sell: 0 },
    CatalogEntry { category: "Mob Eggs", id: "minecraft:ravager_spawn_egg", buy: 90000, sell: 0 },
    CatalogEntry { category: "Mob Eggs", id: "minecraft:bogged_spawn_egg", buy: 26000, sell: 0 },
    CatalogEntry { category: "Mob Eggs", id: "minecraft:breeze_spawn_egg", buy: 50000, sell: 0 },
    CatalogEntry { category: "Mob Eggs", id: "minecraft:spawner", buy: 2500000, sell: 0 },
];


#[derive(Clone, Debug)]
struct PriceEntry {
    id: String,
    category: String,
    buy: u64,
    sell: u64,
    enabled: bool,
}

#[derive(Clone, Copy, Debug)]
struct PlayerData {
    wallet: u64,
    bank: u64,
    vip: bool,
    interest_stamp: u64,
    daily_day: u64,
    daily_streak: u64,
}

impl PlayerData {
    fn fresh(now: u64) -> Self {
        Self {
            wallet: START_BALANCE_CENTS,
            bank: 0,
            vip: false,
            interest_stamp: now,
            daily_day: 0,
            daily_streak: 0,
        }
    }
}

#[derive(Default)]
struct Mod;

fn fail(message: impl Into<String>) -> Box<Text> {
    Text::literal(message.into()).into()
}

fn feedback(host: &mut dyn ServerHost, message: impl Into<String>) -> Result<(), Box<Text>> {
    host.commands()
        .feedback(Text::literal(message.into()), false)
        .map_err(|_| fail("Economy Shop: could not send command feedback."))
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn money(cents: u64) -> String {
    format!("{}.{:02}", cents / 100, cents % 100)
}

fn coins_to_cents(coins: u64) -> u64 {
    coins.saturating_mul(100)
}

fn world_data_dir(host: &dyn ServerHost) -> Result<PathBuf, Box<Text>> {
    let mut path = host
        .world_dir()
        .ok_or_else(|| fail("Economy Shop needs an open world to save data."))?;
    path.push(MOD_DATA_DIR);
    fs::create_dir_all(&path)
        .map_err(|e| fail(format!("Economy Shop cannot create its world data folder: {e}")))?;
    Ok(path)
}

fn atomic_write(path: &Path, contents: &str) -> io::Result<()> {
    let mut tmp = path.to_path_buf();
    tmp.set_extension("tmp");
    fs::write(&tmp, contents)?;
    fs::rename(tmp, path)
}

fn read_player(dir: &Path, uuid: u128) -> Result<PlayerData, Box<Text>> {
    let path = dir.join(PLAYER_FILE);
    let contents = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            return Ok(PlayerData::fresh(now_secs()));
        }
        Err(e) => return Err(fail(format!("Economy Shop could not read player data: {e}"))),
    };
    for line in contents.lines() {
        let mut p = line.split('\t');
        let Some(id) = p.next() else { continue };
        if u128::from_str_radix(id, 16).ok() != Some(uuid) {
            continue;
        }
        let parse = |s: Option<&str>| s.and_then(|v| v.parse::<u64>().ok()).unwrap_or(0);
        return Ok(PlayerData {
            wallet: parse(p.next()),
            bank: parse(p.next()),
            vip: p.next().map(|v| v == "1").unwrap_or(false),
            interest_stamp: parse(p.next()),
            daily_day: parse(p.next()),
            daily_streak: parse(p.next()),
        });
    }
    Ok(PlayerData::fresh(now_secs()))
}

fn write_player(dir: &Path, uuid: u128, data: PlayerData) -> Result<(), Box<Text>> {
    let path = dir.join(PLAYER_FILE);
    let old = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(e) if e.kind() == io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(fail(format!("Economy Shop could not read player data before saving: {e}"))),
    };
    let key = format!("{uuid:x}");
    let mut out = String::new();
    for line in old.lines() {
        if line.split('\t').next() != Some(key.as_str()) && !line.trim().is_empty() {
            out.push_str(line);
            out.push('\n');
        }
    }
    out.push_str(&format!(
        "{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
        key,
        data.wallet,
        data.bank,
        if data.vip { 1 } else { 0 },
        data.interest_stamp,
        data.daily_day,
        data.daily_streak,
    ));
    atomic_write(&path, &out)
        .map_err(|e| fail(format!("Economy Shop could not save player data: {e}")))
}

fn read_prices(dir: &Path) -> Result<HashMap<String, PriceEntry>, Box<Text>> {
    let path = dir.join(PRICE_FILE);
    let contents = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(fail(format!("Economy Shop could not read the price list: {e}"))),
    };
    let mut entries = HashMap::new();
    for line in contents.lines() {
        let p: Vec<&str> = line.split('\t').collect();
        if p.len() < 5 { continue; }
        let (Ok(buy), Ok(sell)) = (p[1].parse::<u64>(), p[2].parse::<u64>()) else { continue; };
        entries.insert(p[0].to_owned(), PriceEntry {
            id: p[0].to_owned(), buy, sell, category: p[3].to_owned(), enabled: p[4] == "1",
        });
    }
    Ok(entries)
}

fn write_price(dir: &Path, entry: &PriceEntry) -> Result<(), Box<Text>> {
    let path = dir.join(PRICE_FILE);
    let old = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(e) if e.kind() == io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(fail(format!("Economy Shop could not read the price list: {e}"))),
    };
    let mut out = String::new();
    for line in old.lines() {
        if line.split('\t').next() != Some(entry.id.as_str()) && !line.trim().is_empty() {
            out.push_str(line);
            out.push('\n');
        }
    }
    let category = entry.category.replace('\t', " ").replace('\n', " ").replace('\r', " " );
    out.push_str(&format!(
        "{}\t{}\t{}\t{}\t{}\n",
        entry.id, entry.buy, entry.sell, category, if entry.enabled { 1 } else { 0 }
    ));
    atomic_write(&path, &out)
        .map_err(|e| fail(format!("Economy Shop could not save the price list: {e}")))
}

fn price_for(id: &str, overrides: &HashMap<String, PriceEntry>) -> Option<PriceEntry> {
    if let Some(entry) = overrides.get(id) {
        return entry.enabled.then(|| entry.clone());
    }
    CATALOG.iter().find(|e| e.id == id).map(|e| PriceEntry {
        id: e.id.to_owned(), category: e.category.to_owned(), buy: e.buy, sell: e.sell, enabled: true,
    })
}

fn all_prices(overrides: &HashMap<String, PriceEntry>) -> Vec<PriceEntry> {
    let mut rows: HashMap<String, PriceEntry> = CATALOG.iter().map(|e| (e.id.to_owned(), PriceEntry {
        id: e.id.to_owned(), category: e.category.to_owned(), buy: e.buy, sell: e.sell, enabled: true,
    })).collect();
    for (id, entry) in overrides {
        if entry.enabled { rows.insert(id.clone(), entry.clone()); } else { rows.remove(id); }
    }
    let mut out: Vec<_> = rows.into_values().collect();
    out.sort_by(|a, b| a.category.cmp(&b.category).then_with(|| a.id.cmp(&b.id)));
    out
}

fn argument_string(inv: &CommandInvocation, name: &str) -> Option<String> {
    match inv.argument(name)? {
        CommandArgumentValue::String(value) => Some(value.clone()),
        _ => None,
    }
}

fn argument_u64(inv: &CommandInvocation, name: &str) -> Option<u64> {
    match inv.argument(name)? {
        CommandArgumentValue::Long(value) if *value >= 0 => Some(*value as u64),
        CommandArgumentValue::Integer(value) if *value >= 0 => Some(*value as u64),
        _ => None,
    }
}

fn require_player(inv: &CommandInvocation) -> Result<mod_api::PlayerRef, Box<Text>> {
    inv.player().ok_or_else(|| fail("This command must be run by a player."))
}

fn apply_interest(data: &mut PlayerData, now: u64) -> u64 {
    if data.interest_stamp == 0 {
        data.interest_stamp = now;
        return 0;
    }
    let periods = now.saturating_sub(data.interest_stamp) / BANK_PERIOD_SECS;
    let periods = periods.min(3650);
    let mut earned = 0u64;
    for _ in 0..periods {
        let interest = data.bank.saturating_mul(BANK_INTEREST_PERCENT) / 100;
        data.bank = data.bank.saturating_add(interest);
        earned = earned.saturating_add(interest);
    }
    data.interest_stamp = data.interest_stamp.saturating_add(periods * BANK_PERIOD_SECS);
    earned
}

fn category_lines(overrides: &HashMap<String, PriceEntry>) -> String {
    let mut names: Vec<String> = all_prices(overrides).into_iter().map(|p| p.category).collect();
    names.sort();
    names.dedup();
    names.join(", ")
}

fn list_shop(
    host: &mut dyn ServerHost,
    category: Option<String>,
    page: usize,
) -> Result<i32, Box<Text>> {
    let dir = world_data_dir(host)?;
    let overrides = read_prices(&dir)?;
    let Some(category) = category else {
        feedback(host, format!("Categories: {}\nUse /shop list \"Category\" [page].", category_lines(&overrides)))?;
        return Ok(1);
    };
    let all = all_prices(&overrides);
    let rows: Vec<_> = all.into_iter().filter(|p| p.category.eq_ignore_ascii_case(category.trim())).collect();
    if rows.is_empty() {
        feedback(host, format!("No shop items found in category '{}'. Use /shop categories.", category))?;
        return Ok(0);
    }
    let max_pages = rows.len().div_ceil(LIST_PAGE_SIZE);
    if page > max_pages {
        feedback(host, format!("That page does not exist. {} page(s) available.", max_pages))?;
        return Ok(0);
    }
    let start = (page - 1) * LIST_PAGE_SIZE;
    let mut lines = vec![format!("{} — page {}/{}", category, page, max_pages)];
    for p in rows.iter().skip(start).take(LIST_PAGE_SIZE) {
        lines.push(format!("{} | buy {} | sell {}", p.id, money(p.buy), money(p.sell)));
    }
    feedback(host, lines.join("\n"))?;
    Ok(1)
}

fn item_price_index(
    host: &dyn ServerHost,
    overrides: &HashMap<String, PriceEntry>,
) -> HashMap<ItemKey, PriceEntry> {
    let mut index = HashMap::new();
    for entry in all_prices(overrides) {
        let Ok(identifier) = Identifier::parse(&entry.id) else { continue; };
        if let Some(key) = host.item_key(&identifier) {
            index.insert(key, entry);
        }
    }
    index
}

fn sell_from_inventory(
    host: &mut dyn ServerHost,
    player: mod_api::PlayerRef,
    wanted_id: Option<&str>,
    wanted_count: Option<u32>,
) -> Result<(u64, u64), Box<Text>> {
    let dir = world_data_dir(host)?;
    let overrides = read_prices(&dir)?;
    let price_index = item_price_index(host, &overrides);
    let mut data = read_player(&dir, player.uuid())?;
    let original_slots = player.with_inventory(host, |view| {
        view.iter()
            .take_while(|(slot, _)| *slot < 36)
            .filter_map(|(slot, stack)| stack.project().map(|owned| (slot, owned)))
            .collect::<Vec<_>>()
    }).ok_or_else(|| fail("Could not read your inventory."))?;

    let mut remaining = wanted_count.unwrap_or(u32::MAX);
    let mut sold = 0u64;
    let mut revenue = 0u64;
    let mut restored: Vec<(u32, ItemStack)> = Vec::new();

    for (slot, original) in original_slots {
        if remaining == 0 { break; }
        let Some(price) = price_index.get(&original.item()) else { continue; };
        if wanted_id.is_some_and(|wanted| wanted != price.id) { continue; }
        if price.sell == 0 { continue; }
        let take = (original.count() as u64).min(remaining as u64) as u32;
        if take == 0 { continue; }
        let left = original.count() - take;
        let replacement = if left == 0 {
            None
        } else {
            let mut stack = original.clone();
            stack.set_count(left).map_err(|e| fail(format!("Could not split stack: {e:?}")))?;
            Some(stack)
        };
        if player.set_inventory_slot(host, slot, replacement).is_err() { continue; }
        restored.push((slot, original));
        sold = sold.saturating_add(take as u64);
        let mut unit = price.sell;
        if data.vip { unit = unit.saturating_mul(100 + VIP_SELL_BONUS_PERCENT) / 100; }
        revenue = revenue.saturating_add(unit.saturating_mul(take as u64));
        remaining = remaining.saturating_sub(take);
    }

    if sold == 0 {
        return Ok((0, 0));
    }
    data.wallet = data.wallet.saturating_add(revenue);
    if let Err(error) = write_player(&dir, player.uuid(), data) {
        for (slot, stack) in restored { let _ = player.set_inventory_slot(host, slot, Some(stack)); }
        return Err(error);
    }
    Ok((sold, revenue))
}

fn register_shop_commands(event: &mut RegisterCommandsEvent<'_>) {
    event.commands.push(Command::new("shop").executes(|host, _, _| {
        feedback(host, "Economy Shop: /shop categories, /shop list <category> [page], /shop price <item>, /shop buy <item> <amount>, /shop sell <item> <amount>, /sellall")?;
        Ok(1)
    }));
    event.commands.push(Command::new("shop categories").executes(|host, _, _| {
        let dir = world_data_dir(host)?;
        let prices = read_prices(&dir)?;
        feedback(host, format!("Shop categories: {}", category_lines(&prices)))?;
        Ok(1)
    }));
    event.commands.push(Command::new("shop list [category:string] [page:integer(1,100)]").executes(|host, _, inv| {
        let category = argument_string(inv, "category");
        let page = match inv.argument("page") { Some(CommandArgumentValue::Integer(n)) if *n > 0 => *n as usize, _ => 1 };
        list_shop(host, category, page)
    }));
    event.commands.push(Command::new("shop price <item:id>").executes(|host, _, inv| {
        let id = argument_string(inv, "item").ok_or_else(|| fail("Missing item id."))?;
        let dir = world_data_dir(host)?;
        let prices = read_prices(&dir)?;
        let entry = price_for(&id, &prices).ok_or_else(|| fail("That item is not in the shop."))?;
        let player = require_player(inv)?;
        let data = read_player(&dir, player.uuid())?;
        let buy = if data.vip { entry.buy.saturating_mul(100 - VIP_BUY_DISCOUNT_PERCENT) / 100 } else { entry.buy };
        feedback(host, format!("{} [{}] — buy {}, sell {}{}", id, entry.category, money(buy), money(entry.sell), if data.vip { " (VIP rates applied to your buy price)" } else { "" }))?;
        Ok(1)
    }));
    event.commands.push(Command::new("shop buy <item:id> <amount:integer(1,64)>").executes(|host, _, inv| {
        let player = require_player(inv)?;
        let id = argument_string(inv, "item").ok_or_else(|| fail("Missing item id."))?;
        let amount = match inv.argument("amount") { Some(CommandArgumentValue::Integer(n)) if *n > 0 => *n as u32, _ => return Err(fail("Amount must be 1–64.")) };
        let dir = world_data_dir(host)?;
        let overrides = read_prices(&dir)?;
        let price = price_for(&id, &overrides).ok_or_else(|| fail("That item is not sold here."))?;
        let mut data = read_player(&dir, player.uuid())?;
        let unit = if data.vip { price.buy.saturating_mul(100 - VIP_BUY_DISCOUNT_PERCENT) / 100 } else { price.buy };
        let key = Identifier::parse(&id).map_err(|_| fail("Invalid item identifier."))?;
        let item = host.item_key(&key).ok_or_else(|| fail("That item does not exist in this game version."))?;
        let stack = ItemStack::new(item, amount).ok_or_else(|| fail("Invalid item amount."))?;
        let total = unit.saturating_mul(amount as u64);
        if data.wallet < total { return Err(fail(format!("Not enough money. Cost: {}. Wallet: {}.", money(total), money(data.wallet)))); }
        data.wallet -= total;
        write_player(&dir, player.uuid(), data)?;
        match player.give_stack(host, stack) {
            Ok(None) => {
                feedback(host, format!("Bought {} x {} for {}. Wallet: {}.", amount, id, money(total), money(data.wallet)))?;
                Ok(1)
            }
            Ok(Some(rest)) => {
                let accepted = amount.saturating_sub(rest.count());
                let charged = unit.saturating_mul(accepted as u64);
                data.wallet = data.wallet.saturating_add(total.saturating_sub(charged));
                write_player(&dir, player.uuid(), data)?;
                if accepted == 0 { return Err(fail("Your inventory is full; nothing was purchased.")); }
                feedback(host, format!("Bought {} x {} for {}. Some items could not fit; payment was refunded for them.", accepted, id, money(charged)))?;
                Ok(1)
            }
            Err(error) => {
                data.wallet = data.wallet.saturating_add(total);
                write_player(&dir, player.uuid(), data)?;
                Err(fail(format!("Purchase cancelled; payment refunded ({error:?}).")))
            }
        }
    }));
    event.commands.push(Command::new("shop sell <item:id> <amount:integer(1,64)>").executes(|host, _, inv| {
        let player = require_player(inv)?;
        let id = argument_string(inv, "item").ok_or_else(|| fail("Missing item id."))?;
        let amount = match inv.argument("amount") { Some(CommandArgumentValue::Integer(n)) if *n > 0 => *n as u32, _ => return Err(fail("Amount must be 1–64.")) };
        let (sold, revenue) = sell_from_inventory(host, player, Some(&id), Some(amount))?;
        if sold == 0 { return Err(fail("You do not have any sellable items of that type.")); }
        let dir = world_data_dir(host)?;
        let data = read_player(&dir, player.uuid())?;
        feedback(host, format!("Sold {} x {} for {}. Wallet: {}.", sold, id, money(revenue), money(data.wallet)))?;
        Ok(1)
    }));
    event.commands.push(Command::new("sellall").executes(|host, _, inv| {
        let player = require_player(inv)?;
        let (sold, revenue) = sell_from_inventory(host, player, None, None)?;
        if sold == 0 { return Err(fail("No sellable items were found in your main inventory.")); }
        let dir = world_data_dir(host)?;
        let data = read_player(&dir, player.uuid())?;
        feedback(host, format!("Sold {} items for {}. Wallet: {}.", sold, money(revenue), money(data.wallet)))?;
        Ok(1)
    }));
    event.commands.push(Command::new("spawners").executes(|host, _, _| {
        list_shop(host, Some("Mob Eggs".to_owned()), 1)
    }));
    event.commands.push(Command::new("money").executes(|host, _, inv| {
        let player = require_player(inv)?;
        let dir = world_data_dir(host)?;
        let data = read_player(&dir, player.uuid())?;
        write_player(&dir, player.uuid(), data)?;
        feedback(host, format!("Wallet: {} coins | Bank: {} coins | VIP: {}", money(data.wallet), money(data.bank), if data.vip { "ACTIVE" } else { "No" }))?;
        Ok(1)
    }));
    event.commands.push(Command::new("bank").executes(|host, _, inv| {
        let player = require_player(inv)?;
        let dir = world_data_dir(host)?;
        let mut data = read_player(&dir, player.uuid())?;
        let mut projected = data;
        let pending = apply_interest(&mut projected, now_secs());
        feedback(host, format!("BANK — Wallet: {} | Savings: {} | Rate: {}% every 24 hours | Interest ready: {}.\nCommands: /bank deposit <coins>, /bank withdraw <coins>, /bank interest", money(data.wallet), money(data.bank), BANK_INTEREST_PERCENT, money(pending)))?;
        // Preserve the initial timestamp for first-use records without claiming interest.
        if data.interest_stamp == 0 { data.interest_stamp = now_secs(); write_player(&dir, player.uuid(), data)?; }
        Ok(1)
    }));
    event.commands.push(Command::new("bank deposit <coins:long(1,)>").executes(|host, _, inv| {
        let player = require_player(inv)?;
        let amount = argument_u64(inv, "coins").ok_or_else(|| fail("Enter a positive whole-coin amount."))?;
        let dir = world_data_dir(host)?;
        let mut data = read_player(&dir, player.uuid())?;
        let interest = apply_interest(&mut data, now_secs());
        let cents = coins_to_cents(amount);
        if data.wallet < cents { return Err(fail(format!("Not enough wallet money. Wallet: {}.", money(data.wallet)))); }
        data.wallet -= cents;
        data.bank = data.bank.saturating_add(cents);
        write_player(&dir, player.uuid(), data)?;
        feedback(host, format!("Deposited {} coins. Savings: {}. New interest credited: {}.", amount, money(data.bank), money(interest)))?;
        Ok(1)
    }));
    event.commands.push(Command::new("bank withdraw <coins:long(1,)>").executes(|host, _, inv| {
        let player = require_player(inv)?;
        let amount = argument_u64(inv, "coins").ok_or_else(|| fail("Enter a positive whole-coin amount."))?;
        let dir = world_data_dir(host)?;
        let mut data = read_player(&dir, player.uuid())?;
        let interest = apply_interest(&mut data, now_secs());
        let cents = coins_to_cents(amount);
        if data.bank < cents { return Err(fail(format!("Not enough savings. Bank: {}.", money(data.bank)))); }
        data.bank -= cents;
        data.wallet = data.wallet.saturating_add(cents);
        write_player(&dir, player.uuid(), data)?;
        feedback(host, format!("Withdrew {} coins. Savings: {}. Interest credited: {}.", amount, money(data.bank), money(interest)))?;
        Ok(1)
    }));
    event.commands.push(Command::new("bank interest").executes(|host, _, inv| {
        let player = require_player(inv)?;
        let dir = world_data_dir(host)?;
        let mut data = read_player(&dir, player.uuid())?;
        let earned = apply_interest(&mut data, now_secs());
        write_player(&dir, player.uuid(), data)?;
        if earned == 0 {
            feedback(host, format!("No interest is ready yet. Interest is {}% per completed 24-hour period.", BANK_INTEREST_PERCENT))?;
        } else {
            feedback(host, format!("Interest claimed: {}. New savings balance: {}.", money(earned), money(data.bank)))?;
        }
        Ok(1)
    }));
    event.commands.push(Command::new("vip").executes(|host, _, inv| {
        let player = require_player(inv)?;
        let dir = world_data_dir(host)?;
        let data = read_player(&dir, player.uuid())?;
        feedback(host, if data.vip {
            "VIP ACTIVE — permanent. Benefits: 10% lower shop buy prices and 10% extra income when selling."
        } else {
            "VIP is not active. /vip buy costs 5,000 coins and gives permanent 10% shop discounts + 10% sell bonus."
        })?;
        Ok(1)
    }));
    event.commands.push(Command::new("vip buy").executes(|host, _, inv| {
        let player = require_player(inv)?;
        let dir = world_data_dir(host)?;
        let mut data = read_player(&dir, player.uuid())?;
        if data.vip { return Err(fail("You already own permanent VIP.")); }
        if data.wallet < VIP_PASS_PRICE_CENTS { return Err(fail(format!("VIP costs 5,000 coins. Wallet: {}.", money(data.wallet)))); }
        data.wallet -= VIP_PASS_PRICE_CENTS;
        data.vip = true;
        write_player(&dir, player.uuid(), data)?;
        feedback(host, format!("VIP activated permanently! Wallet: {}. You now receive 10% buy discounts and 10% sell bonuses.", money(data.wallet)))?;
        Ok(1)
    }));
    event.commands.push(Command::new("daily").executes(|host, _, inv| {
        let player = require_player(inv)?;
        let dir = world_data_dir(host)?;
        let mut data = read_player(&dir, player.uuid())?;
        let day = now_secs() / BANK_PERIOD_SECS;
        if data.daily_day == day { return Err(fail("You have already claimed today's reward.")); }
        data.daily_streak = if data.daily_day + 1 == day { data.daily_streak.saturating_add(1).min(7) } else { 1 };
        let mut reward = DAILY_BASE_CENTS.saturating_add(DAILY_STREAK_BONUS_CENTS.saturating_mul(data.daily_streak));
        if data.vip { reward = reward.saturating_mul(150) / 100; }
        data.wallet = data.wallet.saturating_add(reward);
        data.daily_day = day;
        write_player(&dir, player.uuid(), data)?;
        feedback(host, format!("Daily reward claimed: {} coins. Streak: {} day(s). Wallet: {}.", money(reward), data.daily_streak, money(data.wallet)))?;
        Ok(1)
    }));
    event.commands.push(Command::new("enderchest").executes(|host, _, inv| {
        let player = require_player(inv)?;
        match player.open_ender_chest(host, Text::literal("Economy Ender Chest")) {
            Ok(true) => Ok(1),
            Ok(false) => Err(fail("The Ender Chest could not be opened.")),
            Err(error) => Err(fail(format!("Ender Chest failed: {error:?}"))),
        }
    }));

    event.commands.push(Command::op("eco admin setprice <item:id> <buy:long(0,)> <sell:long(0,)> <category:string>", 2).executes(|host, _, inv| {
        let id = argument_string(inv, "item").ok_or_else(|| fail("Missing item id."))?;
        let buy = argument_u64(inv, "buy").ok_or_else(|| fail("Invalid buy price."))?;
        let sell = argument_u64(inv, "sell").ok_or_else(|| fail("Invalid sell price."))?;
        let category = argument_string(inv, "category").ok_or_else(|| fail("Missing category."))?;
        let ident = Identifier::parse(&id).map_err(|_| fail("Invalid item identifier."))?;
        if host.item_key(&ident).is_none() { return Err(fail("That item does not exist in this Minecraft build.")); }
        let dir = world_data_dir(host)?;
        write_price(&dir, &PriceEntry { id: id.clone(), buy: coins_to_cents(buy), sell: coins_to_cents(sell), category: category.clone(), enabled: true })?;
        feedback(host, format!("Saved shop entry: {} — buy {} coins, sell {} coins, category '{}'.", id, buy, sell, category))?;
        Ok(1)
    }));
    event.commands.push(Command::op("eco admin additem <item:id> <buy:long(0,)> <sell:long(0,)> <category:string>", 2).executes(|host, _, inv| {
        let id = argument_string(inv, "item").ok_or_else(|| fail("Missing item id."))?;
        let buy = argument_u64(inv, "buy").ok_or_else(|| fail("Invalid buy price."))?;
        let sell = argument_u64(inv, "sell").ok_or_else(|| fail("Invalid sell price."))?;
        let category = argument_string(inv, "category").ok_or_else(|| fail("Missing category."))?;
        let ident = Identifier::parse(&id).map_err(|_| fail("Invalid item identifier."))?;
        if host.item_key(&ident).is_none() { return Err(fail("That item does not exist in this Minecraft build.")); }
        let dir = world_data_dir(host)?;
        write_price(&dir, &PriceEntry { id: id.clone(), buy: coins_to_cents(buy), sell: coins_to_cents(sell), category: category.clone(), enabled: true })?;
        feedback(host, format!("Added/updated {} in category '{}'.", id, category))?;
        Ok(1)
    }));
    event.commands.push(Command::op("eco admin removeitem <item:id>", 2).executes(|host, _, inv| {
        let id = argument_string(inv, "item").ok_or_else(|| fail("Missing item id."))?;
        let dir = world_data_dir(host)?;
        write_price(&dir, &PriceEntry { id: id.clone(), buy: 0, sell: 0, category: String::new(), enabled: false })?;
        feedback(host, format!("Removed {} from the shop catalogue.", id))?;
        Ok(1)
    }));
    event.commands.push(Command::op("eco admin setbalance <target:player> <coins:long(0,)>", 2).executes(|host, _, inv| {
        let target = match inv.argument("target") { Some(CommandArgumentValue::Player(p)) => *p, _ => return Err(fail("Select an online player.")) };
        let amount = argument_u64(inv, "coins").ok_or_else(|| fail("Invalid balance."))?;
        let dir = world_data_dir(host)?;
        let mut data = read_player(&dir, target.uuid())?;
        data.wallet = coins_to_cents(amount);
        write_player(&dir, target.uuid(), data)?;
        feedback(host, format!("Set {}'s wallet to {} coins.", target.uuid(), amount))?;
        Ok(1)
    }));
    event.commands.push(Command::op("eco admin grantvip <target:player>", 2).executes(|host, _, inv| {
        let target = match inv.argument("target") { Some(CommandArgumentValue::Player(p)) => *p, _ => return Err(fail("Select an online player.")) };
        let dir = world_data_dir(host)?;
        let mut data = read_player(&dir, target.uuid())?;
        data.vip = true;
        write_player(&dir, target.uuid(), data)?;
        feedback(host, format!("Granted permanent VIP to player {}.", target.uuid()))?;
        let _ = target.tell(host, Text::literal("You have been granted permanent VIP: 10% buy discount and 10% sell bonus."));
        Ok(1)
    }));
    event.commands.push(Command::op("eco admin setbank <target:player> <coins:long(0,)>", 2).executes(|host, _, inv| {
        let target = match inv.argument("target") { Some(CommandArgumentValue::Player(p)) => *p, _ => return Err(fail("Select an online player.")) };
        let amount = argument_u64(inv, "coins").ok_or_else(|| fail("Invalid bank balance."))?;
        let dir = world_data_dir(host)?;
        let mut data = read_player(&dir, target.uuid())?;
        data.bank = coins_to_cents(amount);
        data.interest_stamp = now_secs();
        write_player(&dir, target.uuid(), data)?;
        feedback(host, format!("Set player {}'s bank savings to {} coins.", target.uuid(), amount))?;
        Ok(1)
    }));
}

#[mod_api::sunrise_mod]
impl Hooks for Mod {
    fn player_logged_in(&self, host: &mut dyn ServerHost, event: &mut PlayerLoggedInEvent<'_>) {
        if let Some(player) = host.player(event.player) {
            if let Ok(dir) = world_data_dir(host) {
                if let Ok(data) = read_player(&dir, player.uuid()) {
                    let _ = write_player(&dir, player.uuid(), data);
                    let _ = player.tell(host, Text::literal("Welcome! Economy Shop 4.1.0: /shop, /money, /bank, /vip, /daily. Use /shop categories to browse."));
                }
            }
        }
    }

    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        register_shop_commands(event);
    }
}
