# Embervale sound effects

These effects replace the former procedural placeholders. The game embeds them in the executable at build time and plays them through the spatial audio mixer.

All files are mono, 44.1 kHz, 16-bit PCM WAV. The supplied exports were downmixed, trimmed, given a short end fade, normalized to a consistent peak, and capped to short gameplay lengths so repeated combat sounds do not linger.

| Cue | Asset | In-game use | Supplied file |
|---:|---|---|---|
| 0 | `ui_click.wav` | Menu and inventory click | Menu and inventory.wav |
| 1 | `sword_swing.wav` | Sword swing | Sword swing.wav |
| 2 | `sword_hit.wav` | Sword hit | Sword hit.wav |
| 3 | `bow_release.wav` | Bow release | Bow release.wav |
| 4 | `jump.wav` | Jump | Jump.wav |
| 5 | `victory.wav` | Match victory | Victory.wav |
| 6 | `defeat.wav` | Match defeat | Defeat.wav |
| 7 | `player_hit.wav` | Player takes a hit | Player takes a hit.wav |
| 8 | `guard_parry.wav` | Guard or parry | Guard or parry.wav |
| 9 | `clash_spark.wav` | Brief clash accent | Clash spark.wav |
| 10 | `critical_hit.wav` | Critical sword hit | Critical sword hit.wav |
| 11 | `arrow_impact.wav` | Arrow impact | Arrow impact.wav |
| 12 | `footstep.wav` | Footstep | Footstep.wav |
| 13 | `landing.wav` | Landing | Landing.wav |
| 14 | `place_stone.wav` | Stone block placed | Stone block placed.wav |
| 15 | `place_wood.wav` | Wooden block placed | Wooden block placed.wav |
| 16 | `place_rope.wav` | Rope or soft block placed | Rope or soft block.wav |
| 17 | `remove_block.wav` | Block removed | Block removed.wav |

The mixer rotates four slight playback-pitch variations per cue to reduce repetition.
