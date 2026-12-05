# Starling Economy Shop 1.0.0

Native Starling/Horizon mod: a chest-menu shop with a saved wallet. Open it with `/shop` or `/shopgui`.
Built from the 0.2.x shop, using EZShop 1.0 (sell prices, Sell All, messages), BasicShop 1.3.3
(categories, Quick Sell, Top Sellers, prices) and UltimateShop 5.2.1 (purchase limits, price list) as references.

**This package has not been compiled by its author.** Compile it with Starling and report any error.
The saving code uses the world data file calls (`world_data_files()`, `ConfigPath::new`, `read`, `write`) in two small
functions, `read_data` and `write_data`, because their exact signatures are not documented; if Compile fails, look there
first. 0.4.0 is the same shop without saving; 0.5.0 adds saving and history only; 0.6.0 and 0.7.0 are the same shop
without the features listed under their versions below.

## Commands
- `/shop`, `/shopgui` - open the shop
- `/money` - show your balance
- `/sellall` - sell everything the shop buys, without opening a menu
- `/daily` - claim your daily reward
- `/contract` - today's contract and your progress
- `/missions` - today's three missions
- `/mystats` - your lifetime totals
- `/deals` - today's discounted items
- `/favourites` - your saved items
- `/topsellers` - the most sold items
- `/history` - your 20 most recent purchases and sales
- `/shophelp` - list the commands

## Shop pages
- **Buy Items / Categories** - 11 categories: Blocks, Ores, Food, Tools, Combat, Misc, Farmer, Hunter, Woodcutter,
  Fisher and Adventurer. Pick an item, then a quantity (1, 4, 8, 16, 32, 64, or Buy Max).
- **Sell Items** - your main inventory with each stack's price, stack value and a live Sell All total.
- **Quick Sell** (home page) - sells everything the shop buys in one click.
- **Item Prices** - the whole price list, buy and sell price side by side, 28 items per page.
- **Top Sellers**, **Transaction History**, **Balance**.
- **Daily Reward** (home page) and **Daily Deals**, **Favourites** - see below.

## New in 0.8.0: Daily Missions
Every UTC day three missions are picked from seven, the same for everyone. Open them from the home page (writable book)
or with `/missions`. Each pays a fixed cash reward the moment it finishes, and finishing all three pays another $50.
That is $110 to $210 a day. Progress is saved, and it resets when the UTC day changes.

| Mission | Goal | Reward |
|---|---|---|
| Sell items | sell 120 items | $40 |
| Earn from sales | earn $400 from sales | $50 |
| Variety | sell 6 different items | $60 |
| Category | sell 48 items of one category (never the featured one) | $50 |
| Daily reward | claim your daily reward | $20 |
| Deal hunter | buy one item from Daily Deals | $25 |
| Sell All | use Sell All, a category button or Quick Sell | $15 |

Rewards are fixed amounts, not a percentage, so trading more cannot make more. Sales count from the Sell page, Sell All,
the category buttons, Quick Sell and `/sellall`. The mission rules are plain functions (`missions_today`,
`apply_activity`) that do not touch the game, and they were tested outside the game.

## New in 0.7.0
- **Sell by category.** The Sell page has six buttons along the bottom (Miner, Farmer, Hunter, Woodcutter, Fisher,
  Adventurer) that sell only that category's items.
- **Featured market bonus.** Each UTC day one category sells for 25% more, cycling through the six. Shown on the home page
  (Market Special), in the Sell page lore and on the category's button.
- **Daily contract.** Each day one Farmer-to-Fisher item is asked for (4 to 64 units). Sell that many through the shop and
  get a bonus of 25% of their base value, once per day. The home page button shows progress; `/contract` prints it.
- **My Stats.** Lifetime money earned from sales, money spent, items sold and bought, rewards collected, best single
  sale and net result. `/mystats` or the home page book.
- **Welcome message.** When you join: a hello, whether your daily reward is ready, the featured category and the contract.
  Set `WELCOME_MESSAGE` to `false` to turn it off.

## New in 0.6.0
- **Dynamic sell prices.** Every unit you sell lowers that item's price for everyone, and the drop fades with real time
  (half gone after 30 minutes). One stack costs under 1%. A full inventory of one item sells for about 80% of the base
  price. The Sell page shows "Price modifier". A fresh single item still pays exactly the listed price.
  Set `DYNAMIC_PRICING` to `false` for fixed prices.
- **Daily reward.** $50, plus $10 for each extra day in a row, up to a 10-day streak. One claim per 24 hours; the streak
  survives 48 hours between claims. Uses real time.
- **Daily deals.** Three items from Farmer, Hunter, Woodcutter, Fisher and Adventurer cost 25% less for one UTC day.
- **Favourites.** On any item's quantity page, tap Add to Favourites. Up to 28 per player, on the Favourites page.
- **Buy Max.** Buys as many as you can afford, up to 64.
- **Confirmation.** A purchase of $1,000 or more needs a second click on the same button.
All of these are saved except dynamic price memory and purchase limits.

## Saved data
Wallets, Top Sellers stats, each player's history, daily reward streaks, favourites, stats, contract and mission progress are saved after every change in
`<world>/horizon-mod-data/starling_economy_shop/`: `wallets.txt`, `stats.txt`, `history.txt`, `daily.txt` and
`favourites.txt`, `playerstats.txt`, `contracts.txt` and `missions.txt`. They go with the world when it is copied or backed up. To reset one, delete its file while the world is
closed. Purchase limits and dynamic price memory reset when the server restarts. If a file exists but cannot be read, the
shop keeps trying and does not overwrite it. If saving fails, the log says "could not save the shop data".

## Settings in `src/lib.rs`
Constants near the top: `CATALOG` (every item's buy and sell price, `coins(10)` is $10.00), `LIMITS`, `START_BALANCE_CENTS`,
`DYNAMIC_PRICING`, `SATURATION_UNITS`, `RECOVERY_HALF_LIFE_SECS`, the `DAILY_*` rewards, `DEAL_COUNT`,
`DEAL_DISCOUNT_PERCENT`, `FEATURED_BONUS_PERCENT`, `CONTRACT_BONUS_PERCENT`, `MISSION_BONUS_CENTS`, the pool inside `missions_today`, `WELCOME_MESSAGE`, `CONFIRM_ABOVE_CENTS` and `MSG_SELL_SUCCESS` / `MSG_INVALID_ITEMS` (`%amount%` becomes the money).

## Prices
Sell prices start from EZShop 1.0 (diamond 100, iron ingot 10, gold ingot 50, coal 5, stone 5, dirt 1) and BasicShop.
Buy prices are set so nothing can be bought, smelted or crafted, and sold for a profit, even with a daily deal, the
featured bonus and a contract bonus all applying at once.
Items not in `CATALOG` cost $0.99, or a tier price for tools and armour (see `tier_buy_cents`).

## Not included
- **`/pay` and admin commands.** They need number and player command arguments; the docs show `<targets:players>` but do
  not name the number kind or how to read it.
- **Price config files, search, Money Staff and Hoe tools.** These need config hooks or block-click hooks whose exact
  signatures are not documented here.


## 0.8.2 update
- Added a dedicated Redstone category with dust, blocks, torches, repeaters, comparators, pistons, observers, dispensers, droppers, hoppers, rails, TNT and related components.
- Bamboo price is now 7.00 coins to buy and 4.50 coins to sell.
- The shop's existing price list reflects the new catalogue prices.

## Admin price editing status
The uploaded 0.8.0 project does not expose a documented operator-level query or item-registry enumeration/editing interface in its bundled source. I have not added a fake admin screen or claimed that live item creation/price editing works. The admin-only in-game editor still needs the exact Starling 0.9.0 command/permission and registry APIs confirmed from its SDK.


## 1.0.0 release
This is the 1.0.0 release packaging of the 0.8.2 feature set. It retains the Redstone category and Bamboo prices (buy 7.00, sell 4.50). No new admin item editor is included: operator permission checks and live item-registry editing APIs have not been verified for the bundled Starling SDK. Do not expect `/shopadmin` to work.

**Build status:** source package only; Rust compilation and in-game behavior have not been verified in this environment. Use Starling's local native build.
