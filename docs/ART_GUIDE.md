# Art guide: swap the placeholders

Every picture the game draws is a PNG under `assets/`. Replace a file with your own art **using the same
name** and the game picks it up on the next build. If a file is missing the game draws a plain stand-in
instead, so you can swap art one piece at a time. Square PNGs of **256x256 or 512x512** are ideal (any shape
works: the game keeps the PNG's proportions). Use transparent backgrounds.

The jiggle (squash, stretch, tilt, idle bob) is applied by the game to the flat PNG, so you do not need to
draw any animation frames.

| File | Size | Notes |
|---|---|---|
| `sprites/santa_sled.png` | 512x256 | Santa in the sleigh, **facing right** |
| `sprites/moon_buddy.png` | 256x256 | the helper orb that follows the sleigh |
| `sprites/boss.png` | 512x512 | the banker boss, **facing left** (name is in `src/brand.rs`) |
| `sprites/child.png` | 256x256 | the kid in the window |
| `sprites/moonpay_badge.png` | 256x256 | the logo that pops up above the kid after a delivery |
| `sprites/gift.png` | 256x256 | the falling crypto gift |
| `sprites/house_a.png` `house_b.png` `house_c.png` | 512x512 | house body and roof (it is stretched to each house's random size, so keep it simple). The brick chimney is drawn by the game so gifts land exactly |
| `sprites/chimney_marker.png` | 256x256 | **white** ring or arrow; the game tints it gold when a drop will land |
| `sprites/drone.png` | 256x256 | the small fee drone |
| `pickups/*.png` | 256x256 | fan, beam, homing, buddy, shield, heart |
| `projectiles/*.png` | 256x256 | candy, snowball, ornament, moonbeam, buddy_shot (yours); fee_coin, form, bill, overdraft (the banker's) |
| `projectiles/fee_bar.png` | 128x512 | the tall bar the boss rains down; it blocks your shots (stretched to each bar's height, so keep it simple) |
| `backgrounds/sky.png` | 1280x720 | optional, no placeholder: replaces the built-in night sky |
| `backgrounds/hills.png` `skyline.png` | about 1024x256 | optional, tile sideways, so make left and right edges match |
| `ui/menu_bg.png` | 1280x720 | optional: replaces the whole menu scene |
| `ui/logo.png` | about 1024x512 | optional: replaces the text title on the menu |

Rename the game or the boss in `src/brand.rs` (and the `<title>` in `web/index.html`).
