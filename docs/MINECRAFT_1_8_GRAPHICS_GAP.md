# Minecraft Java 1.8 graphics comparison

Research date: 2026-12-16. Scope: vanilla Java Edition 1.8.x appearance and rendering features, compared with the current Embervale renderer. Minecraft 1.8 is a reference target, not a modern AAA lighting target; preserving its readable block shapes, pixel texture language, and clean combat silhouettes matters more than adding realism everywhere.

## What defines the 1.8 look

| Area | Java 1.8 reference | Embervale today | Gap and priority |
|---|---|---|---|
| World geometry | A voxel world built from aligned block cells. Most surfaces read as square, axis-aligned faces; plants and special blocks use simpler cutout or custom models. | Creative uses a continuous valley height mesh; duel scenery and props use custom meshes. | **P0:** The largest mismatch. Build a separate block-world/arena presentation for the Minecraft-inspired modes; keep the open valley as its own mode. |
| Block and item models | 1.8 added resource-pack block-state and model selection, including custom block and item geometry. This is still a small, discrete model language around blocks, not organic terrain sculpting. | Detailed weapon, prop, tree, and terrain meshes, with custom shading. | **P0:** Define a compact voxel model set for combat arenas, construction blocks, and held items. Include rotations and state variants. |
| Texture scale and pattern | The classic style uses small pixel-art textures, commonly 16×16 for blocks/items, with a limited palette, hard pixel clusters, and sparse highlights. Resource packs may replace textures and models. | Higher-resolution grass, rock, wood, and character textures; mipmaps and linear filtering are set for world surfaces. | **P0:** Introduce a consistent pixel-art atlas and pixel-preserving sampling for the Minecraft-style mode. Keep distant mip levels to avoid shimmer. |
| Surface shading | Fast/Fancy graphics and Smooth Lighting control how block faces and corners read. Smooth lighting blends brightness across adjacent block faces and adds corner darkening/AO; lighting stays simple and mostly monochrome in vanilla. | Custom GLSL shading adds material variation, specular highlights, normal-based lighting, color variation, and shadow-map shading. | **P0:** Add per-face directional shading plus neighborhood-based corner occlusion for voxel meshes. Reduce glossy/specular response on the reference mode. |
| Shadows | Entity shadows are simple ground marks; in 1.8.1 pre-release 4 they became a separate video setting. They are not modern dynamic contact shadows. | Embervale has projected sunlight/shadow-map passes and soft actor shadows. | **P1:** Keep cast shadows for depth, but use crisp, low-detail shadows and light contact marks in the 1.8-style mode. Avoid large soft shadow gradients. |
| Sky, clouds, and distance | The familiar sky gradient, sun/moon/stars, broad flat cloud sheets, and fog-colored distance fade are part of the classic presentation. Cloud visibility and render distance are settings. | Embervale uses an image panorama with a custom gradient/cloud shader, plus haze and a large rendered valley. | **P1:** Replace the photo-like panorama in the reference mode with a clean gradient sky, simple sun/moon/stars, flat drifting clouds, and fog matched to the horizon. |
| Player characters | Player models are six cuboid body parts with pixel skin maps. 1.8 added separate left/right limb textures and overlay layers for head, body, arms, and legs; it also added Alex's narrower arms. | Embervale uses rigged or low-poly medieval characters with anatomical proportions, layered equipment, and custom materials. | **P0:** Provide a voxel character option with cube limbs, skin atlas layers, clear armor silhouettes, and separate wide/slim arms. |
| First-person view | The held item and block are rendered as a close, screen-space model with a short swing/bob. The visible arm uses the skin's sleeve overlay. | Embervale has a full 3D weapon/hand pose system and a realistic animated sword. | **P1:** Add an optional flat pixel-textured held-item model and short, readable view-space attack arc for Minecraft-inspired playlists. Keep current presentation for the medieval mode. |
| Combat feedback | Critical-hit particles and other small, high-contrast particles make hits readable. In 1.8 the `crit` particle was added; the later `damageIndicator` particle came after 1.8, so it should not be copied into an exact 1.8 preset. | Embervale has custom contact sparks, trails, hit poses, and impact effects. | **P0:** Use a small number of crisp pixel particles at the hit point, with distinct critical and normal-hit colors/shapes. Avoid long trails that obscure aim. |
| HUD and menus | Pixel-art hotbar, item icons, hearts, hunger/experience bars, crosshair, and block selection frame are designed on a compact texture grid. | Embervale uses custom dark fantasy panels and high-resolution icons. | **P1:** Add a Minecraft-inspired HUD theme for the matching mode: compact hotbar, pixel icons, thin crosshair, clear health, and minimal screen coverage. |
| Rendering/performance details | 1.8 added a VBO setting, threaded chunk rendering, expanded render distance up to 32 chunks on supported 64-bit setups, and a new cave-culling path. These are mostly performance/visibility features rather than style. | Embervale uses batched meshes, frustum visibility checks, and custom terrain meshes; it does not currently render a chunked block world. | **P2:** If a voxel world is implemented, mesh it by chunk, skip hidden faces, update dirty chunks incrementally, and cull unseen chunks. VBO itself should not be treated as a visual target. |

## Recommended decision list

1. Decide whether Minecraft-like graphics are a dedicated playlist/theme or a full replacement. A dedicated mode best reconciles the requested 1.8 look with the existing medieval AAA direction.
2. Prototype one small arena with aligned block geometry, a compact pixel atlas, a cube-based player, the classic sky, and the themed HUD.
3. Match combat readability next: discrete swing pose, sparse normal-hit particles, stronger critical particles, and clear damage feedback.
4. Tune lighting and fog against an actual 1.8 reference screenshot at the same FOV and resolution. Keep shadow maps and material reflections out of this preset unless they remain visually unobtrusive.
5. Compare screenshots side-by-side before expanding to the lobby or creative world.

## Sources

- [Minecraft Wiki: Bountiful Update / Java Edition 1.8](https://minecraft.wiki/w/Bountiful_Update) — custom block models, VBO setting, removal of anisotropic filtering, render-distance increase, and grass graphics change.
- [Minecraft Wiki: Graphics settings](https://minecraft.wiki/w/Graphics_settings) — Fast/Fancy, Smooth Lighting, and entity-shadow settings/history.
- [Minecraft Wiki: Resource packs](https://minecraft.wiki/w/Resource_packs) — 1.8 block-model support and resource-pack model customization.
- [Minecraft Wiki: Light](https://minecraft.wiki/w/Light_source) — monochrome classic lighting, entity shadows, and smooth-lighting/AO behavior.
- [Minecraft Wiki: Skin](https://minecraft.wiki/w/Skin) — 1.8 independent limb textures, all-body overlay layers, and Alex model.
- [Minecraft Wiki: Texture filtering](https://minecraft.wiki/w/Texture_filtering) — mipmapping/filtering history and 1.8 video-setting context.
- [Minecraft Wiki: Clouds](https://minecraft.wiki/w/Clouds) — Java cloud presentation and fog fade.
- [Minecraft Wiki: Particles](https://minecraft.wiki/w/Particles_%28Java_Edition%29) — particle history, including `crit` in 1.8 and later damage-indicator particles.
- [Minecraft Wiki: HUD](https://minecraft.wiki/w/HUD) — held-item/view-bobbing animation and HUD behavior.
- [Minecraft Wiki: Java Edition 1.8 development versions](https://minecraft.wiki/w/Java_Edition_1.8/Development_versions) — threaded chunk rendering and 1.8 development changes.
