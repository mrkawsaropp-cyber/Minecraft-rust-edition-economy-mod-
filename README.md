# Starling Economy Shop 4.1.0 — Starling 0.9.4 source package

Target: Starling 0.9.4 / Minecraft Java 26.3 / Sunrise commit `814d486a73389a36d02a4e5b1e04e43edd13a439`.

This project uses Starling 0.9.4's **Sunrise native mod API**. The 0.9.4 native format is `.smod` with `sunrise-mod.toml`; the old `.hmod` / `horizon-mod.toml` package layout from 0.9.2 and earlier is not the current native format.

## Included in this 0.9.4 rewrite

- 309 built-in catalogue entries carried forward from Economy Shop 3.3.1, including mining, farming, hunting, woodcutting, fishing, adventure, food, premium, enchanting and mob-egg categories.
- Player wallet with 1,000 starting coins, item purchasing, item sales and `/sellall`.
- Spawner / hostile mob spawn egg section (`/spawners`, or `/shop list "Mob Eggs"`). The catalogue includes zombie, skeleton, creeper, evoker and other naturally spawning hostile mobs.
- Permanent VIP pass for 5,000 coins; 10% purchase discount and 10% sell bonus.
- Persistent bank with deposit, withdrawal and 2% compound interest per completed 24-hour period.
- Daily reward with a streak bonus and an extra VIP reward.
- Operator-only item administration: add/update item prices and categories, disable items, set wallet balances, set bank balances and grant VIP.
- `/enderchest` opens the player's native Ender Chest, which the game saves normally.
- Economy data is saved inside the open world's `starling_economy_shop/` folder and therefore follows world backups.

## Commands

- `/shop` — help
- `/shop categories`
- `/shop list "Mining" [page]`
- `/shop price minecraft:diamond`
- `/shop buy minecraft:diamond 4`
- `/shop sell minecraft:diamond 4`
- `/sellall`
- `/spawners`
- `/money`
- `/bank`, `/bank deposit 100`, `/bank withdraw 25`, `/bank interest`
- `/vip`, `/vip buy`
- `/daily`
- `/enderchest`
- `/eco admin setprice minecraft:diamond 250 100 "Mining"`
- `/eco admin additem minecraft:spawner 25000 0 "Mob Eggs"`
- `/eco admin removeitem minecraft:diamond`
- `/eco admin setbalance <player> 1000`
- `/eco admin setbank <player> 500`
- `/eco admin grantvip <player>`

Admin prices are entered in whole coins. The internal price table stores hundredths of a coin. Price changes and custom entries are saved per world.

## Install / compile in Starling 0.9.4

Before installing, disable/remove older Starling Economy Shop builds so two versions with the same mod ID do not conflict. Back up the world first; older economy save files are not guaranteed to migrate automatically.

1. Copy the `.smod` file to your device.
2. In Starling, open **Mods → Installed → Add from source → Local `.smod` file**.
3. Select this package and review the native-code warning.
4. Start Starling's native build for the mod. The APK must provide the matching 0.9.4 SDK pinned in `sunrise-mod.toml`.

## Compatibility notes

- The 0.9.4 SDK's native Ender Chest API exposes the player's ordinary **27-slot** Ender Chest. This source opens that native chest; it does not pretend to provide a separate persistent 54-slot virtual chest.
- The older custom chest shop GUI and its click/close event handlers were built on the previous Horizon menu API and have not been carried into this source rewrite. The shop interface in this version is command-driven.
- The 3.3.1 mission board, VIP mission board, contracts, favourites, market trend history and shop-rank XP are retained in `legacy/` for reference, but are not active in the new 0.9.4 implementation.
- This is a **source package** for the APK to compile. It has not been compiled or runtime-tested here because Rust/Cargo is not installed in this environment. Archive layout and manifest were prepared against the files you supplied, but a successful native build is not yet verified.

Before testing, back up your world. Do not use an unverified native mod in your only save.

4.1.1: rebuilt for Starling 0.9.4 (pin 94256510). Code is unchanged from 4.1.0.
