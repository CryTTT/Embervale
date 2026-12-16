# Minecraft 1.8 PvP mechanics and separate AAA presentation plan

Research date: 2026-12-16. Combat reference: Minecraft Java Edition 1.8.9. The target is its combat behavior, not its pixel textures, block world, HUD, or character art. Embervale can keep its current medieval presentation and raise model, material, lighting, and animation quality independently.

## Reference checked

The local launcher has `%APPDATA%\.minecraft\versions\1.8.9\1.8.9.jar`. Its SHA-1 is `3870888a6c3d349d3771a3e9d16c9bf5e076b908`, matching the hash declared in the local 1.8.9 version manifest. The launcher JAR is bytecode, so the combat and jump methods were cross-checked against the decompiled MCP 1.8.9 sources linked below.

The most useful source is `EntityPlayer.attackTargetEntityWithCurrentItem`: it adds one knockback level when sprinting, applies the 1.5 critical multiplier on a valid falling hit, applies the sprint push (including its small vertical component), slows the attacker, and cancels sprint after a successful hit. Critical and sprint checks are separate in this 1.8.9 method, so the 1.8 behavior must not be replaced with later combat rules that make sprint knockback suppress criticals. `EntityPlayer.jump` and `EntityLivingBase.jump` set jump motion and exhaustion but do not emit a player jump sound. The 1.8.9 `PlayerControllerMP.attackEntity` path sends the attack and calls combat resolution; a swing animation by itself is not a strong sound cue.

## Current mechanics comparison

| PvP element | Minecraft Java 1.8.9 reference | Embervale before this pass | Action/status |
|---|---|---|---|
| Attack cadence | No 1.9-style attack-strength cooldown; clicks can request attacks as fast as the player can send them. A target's damage resistance still limits damage. | No weapon cooldown gate; hit checks are not blocked by the arm animation. Combat is resolved by the game simulation. | Close match. Preserve click cadence; do not add a 1.9 attack meter. |
| Reach and player box | Default melee reach is 3 blocks. The player collision/selection dimensions are 0.6 wide by 1.8 high. | Reach was 3.0, but the ray target was expanded by 0.1 on every face, making shoulders and heads easier to hit than the vanilla box. | Fixed here: use the actual 0.6 × 1.8 box with no extra border. Keep the 3.0-block eye-ray limit. |
| Hit immunity | 10 ticks (0.5 s) of hurt resistance; a stronger hit during the window deals only the excess over the prior hit. | 0.5 s damage window with stored last-hit damage and excess-only damage. | Close match; confirm edge behavior against player-versus-player server cases. |
| Critical hits | A qualifying falling hit gets 1.5× base damage. The 1.8.9 player attack method evaluates critical and sprint knockback independently. | Falling state produces a 1.5× integer damage increase; sprint and critical can coexist. | Close match. Keep the 1.8.9 rule; do not copy 1.9+ sprint/critical priority. Environmental exclusions still need coverage if water, ladders, potions, or mounts enter a mode. |
| Sprint hit | Adds the sprint knockback level, including +0.5 horizontal and +0.1 vertical motion in vanilla tick units; attacker horizontal motion is multiplied by 0.6 and sprint is cancelled. | The Classic profile includes these impulses and attacker drag; hit resolution cancels sprint and has a one-tick re-arm delay. | Classic is now the default for new settings and dedicated servers. “Low lift” remains an explicit non-vanilla alternative. Recheck sprint re-arming and jump-sprint movement against 1.8.9 packet/tick behavior. |
| Sword block | Right-click sword blocking exists in 1.8 and reduces incoming damage; shields do not exist in this version. | Sword guard is implemented; no shield item is part of the duel kit. | Close at the broad mechanic level; verify directional and airborne knockback reduction separately. |
| Fishing rod input | Each use either retracts the active hook or spawns one; `ItemFishingRod` has no separate item cooldown. | A 0.65-second rod-only gate delayed recasting after a reel. | Removed the extra gate. Repeated clicks can alternate cast/retract immediately. |
| Fishing rod contact | Bobber contacts do not deal normal weapon damage but can interrupt and create a small push. | Rod contact is non-damaging and interrupts once. | Similar shape; tune its impulse from a same-version comparison rather than assuming a modern rod. |
| Arrow hit visual | A successful hit increments the victim's embedded-arrow count, then removes the projectile entity. | The bolt was discarded on contact and its hit position was approximated; its visible form was a rod and two spheres. | Use a modeled wood shaft, steel point, feather fletching and nock. Keep the arrow at the swept impact point in victim-local coordinates for 10 seconds. Hide arrows embedded in the local player in first-person, show them in third-person, and keep opponent arrows visible. |
| Bow flight | Draw time changes launch velocity; a fully drawn arrow is materially faster and can critically hit. | Draw-to-velocity curve is nonlinear, with swept collision and custom damage. | Partial match; arrow damage, spread, gravity, and impact speed still need measurement. |
| Health and recovery | Standard player health is 20 HP; natural healing depends on food/saturation. | Duel health is 100 points, with periodic recovery, to lengthen matches. | Intentional minigame balance override, not 1.8 parity. Keep it clearly separate from reach, damage immunity, sprinting, and knockback tuning. |
| Attack/jump sounds | Player jump method is silent. Air swings are not given a large dedicated whoosh by the 1.8.9 attack path; clear contact sounds carry the hit. | User supplied a jump cue and sword swing cue; the prior sound build was not the executable currently running. | Jump cue is not emitted. Swing gain is now 0.004 of the event mix (80% lower than the previous 0.02 setting); contact effects remain separate. |

## Changes made from this comparison

1. Removed the extra 0.1 expansion from melee target selection and kept vanilla's 3-block eye-ray limit. This directly addresses the oversized-feeling reach.
2. Changed the default launch profile to `Classic 1.8` for new settings and `--server` runs. Existing saved settings are preserved; use the “Classic 1.8” selector if a profile still says “Low lift.”
3. Made the sword miss/swing sound very faint at 0.004 gain and removed the player jump sound event, following the local 1.8.9 jump path.
4. Kept the classic sprint vertical impulse and sprint-critical coexistence because both are present in the 1.8.9 source path. Removing those to make hits flatter would be less faithful.
5. Removed the rod-only recast delay, retained the arrow at its swept player impact point, and made that arrow follow the victim's body transform. Replaced the rod-and-sphere arrow placeholder with separate shaft, head, fletching and nock meshes. The network protocol version is bumped for the added arrow state.

## Next PvP work, in order

1. Match movement acceleration, ground/air friction, sprint re-entry, and sprint-jump impulse at 20 ticks per second. Keep render interpolation separate from the authoritative combat step.
2. Compare damage, armor/guard reduction, hurt resistance, critical timing, and knockback trajectories with instrumented 1.8.9 player duels. Record position and velocity per tick so changes are numerical, not visual guesses.
3. Tune rod interrupt and bow draw/flight/damage against the local 1.8.9 reference. Keep server-side hit confirmation and swept projectile collision.
4. Add a practice readout for eye-ray distance, sprint state, critical state, and hit-resistance age. It will make reach and combo failures explainable.
5. Preserve custom 100-point match endurance only as a separate balance choice; never use it to hide a reach, cadence, knockback, or hitbox mismatch.

## Separate AAA presentation direction

The following is a visual and animation roadmap, not a request to copy Minecraft's graphics. Keep Embervale's medieval art direction and increase its finish in distinct passes:

- Improve the two or three hero models with clearer anatomy, layered armor/leather/cloth, higher-quality roughness and normal response, and strong silhouettes at duel distance.
- Replace generic cycle playback with blended idle, acceleration, stop, turn, sprint, jump, land, guard, and hit-recovery poses. Add foot planting and prevent sliding during turns.
- Add varied sword attack arcs with readable anticipation, contact, and recovery. Keep the combat hit check on the existing input/tick so animation polish cannot change reach or timing.
- Make hit reactions follow the actual knockback vector, with short contact recoil, stable recovery, and restrained impact sparks that do not obscure aim.
- Improve environment material variation, contact shadows, baked detail, and lighting continuity; maintain clear character separation and a stable horizon in first- and third-person views.
- Compare before/after captures at the same camera, lighting, and movement path. A higher visual bar is the goal; matching the production scale or asset budget of *Black Myth: Wukong* is not a realistic near-term claim.

## Sources

- [MCP 1.8.9 `EntityPlayer.java`](https://github.com/Marcelektro/MavenMCP-1.8.9/blob/master/src/main/java/net/minecraft/entity/player/EntityPlayer.java) — attack, critical, sprint knockback, and player jump methods.
- [MCP 1.8.9 `ItemFishingRod.java`](https://mc-packet-reference.netlify.app/1.8.9/source/net/minecraft/item/itemfishingrod/) — immediate hook spawn/retraction branches, without an item-level cooldown.
- [MCP 1.8.9 `EntityArrow.java`](https://mc-packet-reference.netlify.app/1.8.9/source/net/minecraft/entity/projectile/entityarrow/) — increments the victim's embedded-arrow count on a successful entity hit.
- [MCP 1.8.9 `EntityLivingBase.java`](https://github.com/Marcelektro/MavenMCP-1.8.9/blob/master/src/main/java/net/minecraft/entity/EntityLivingBase.java) — base jump motion and damage resistance.
- [MCP 1.8.9 `PlayerControllerMP.java`](https://github.com/Marcelektro/MavenMCP-1.8.9/blob/master/src/main/java/net/minecraft/client/multiplayer/PlayerControllerMP.java) — client attack dispatch.
- [Minecraft: 1.8 PvP damage breakdown](https://rocco.dev/blog/minecraft-pvp-damage/) — 1.8 damage, critical, arrow, and 10-tick immunity details.
- [Minecraft 1.8.9 PvP FAQ](https://artemispvp.com/faq/pvp-1-8-9.html) — no cooldown, 3-block reach, sword blocking, and sprint reset summary.
- [Minecraft Wiki: interaction range](https://minecraft.wiki/w/Interaction_range) — default entity attack range context.
