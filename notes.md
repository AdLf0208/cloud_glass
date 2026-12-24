# Cloud Glass — port notes

Ported from **Cloud Glass 1.1.0** (`Mrbysco/CloudGlass`, branch `main`, commit
`cdfe025f71d382527dad6bd8051d5a9bd4a350cc`, `gradle.properties:17`) for
Minecraft Java 26.3 on Horizon **c9d474d** / horizon-mixins **d9c83d7**. The
ATM10 pack row is `cloudglass, Cloud Glass, 1.1.0` (same version).

**Licence: MIT** (`LICENSE`, `Copyright (c) 2024 Mrbysco`;
`neoforge.mods.toml` says `license="MIT"`). Local-only until the maintainer
approves publishing (ARCHITECTURE.md §8).

> **Current package (2026-11-21):** the port is one flat SDK `.hmod` at
> `ports/cloudglass/cloudglass.hmod`, version **0.2.2**, API `native-1/0a875da/e59da90`,
> **59,244 B**, SHA-256 `bc86c31e…6f06`. It has a **launcher-built in-game leg** at the pin
> (`PASS` + `EXIT:0`, control `EXIT:1`) including the client eye overlay as a **screenshot
> differential**; see *Slice 3 — the client eye overlay*. The `.hnmod` container below is
> retired (Horizon's mod-API merge); its tree is kept under
> `../_shared/evidence/cloudglass/retired-hnmod-0.1.0/`. The migration record —
> file map, the hook mapping, the trap list and the supersede text for PR #907 — is
> below.

Status: **slices 1–3 implemented and verified in-game.** Cloud Glass is a mostly content
mod: sixteen semi-transparent, no-collision decorative blocks, their two shaped recipe
families, loot, lang, one creative tab, and one client behaviour — the eye tint upstream
draws while the player's eye is inside a block. There is no block entity and no gameplay
hook. The ladder is green (10 runtime tests, 0 warnings) and the fail-capable in-game leg
passes on a launcher-built game at `0a875da` with its control leg failing without the
package.

Note on the tier: the row is **class `content`, tier `data`**, and the eye tint is its one
**client half** — a renderer/overlay, not a new game mechanic. The blocks stay carried
content; the only code is the overlay glue and the pure colour model.

## Scope

Upstream 1.1.0 registers **sixteen blocks**, one per vanilla dye colour
(`CloudRegistry.java:14-46`). The dispatch's "blocks/panes" was an assumption:
the repository has **no panes** — no pane block, blockstate, model, recipe or
lang key exists in 1.1.0. The README calls the mod "16 semi-opaque,
no-collision decorative blocks". The port therefore ships the sixteen blocks
and nothing else. Details and file:line evidence are in
[`FINDINGS.md`](FINDINGS.md).

| # | id | MapColor |
|---|---|---|
| 1 | `cloudglass:white_cloud_glass` | 8 (SNOW) |
| 2 | `cloudglass:orange_cloud_glass` | 15 |
| 3 | `cloudglass:magenta_cloud_glass` | 16 |
| 4 | `cloudglass:light_blue_cloud_glass` | 17 |
| 5 | `cloudglass:yellow_cloud_glass` | 18 |
| 6 | `cloudglass:lime_cloud_glass` | 19 |
| 7 | `cloudglass:pink_cloud_glass` | 20 |
| 8 | `cloudglass:gray_cloud_glass` | 21 |
| 9 | `cloudglass:light_gray_cloud_glass` | 22 |
| 10 | `cloudglass:cyan_cloud_glass` | 23 |
| 11 | `cloudglass:purple_cloud_glass` | 24 |
| 12 | `cloudglass:blue_cloud_glass` | 25 |
| 13 | `cloudglass:brown_cloud_glass` | 26 |
| 14 | `cloudglass:green_cloud_glass` | 27 |
| 15 | `cloudglass:red_cloud_glass` | 28 |
| 16 | `cloudglass:black_cloud_glass` | 29 |

## Behaviour

Each colour has:

- a `CloudGlassBlock` (`CloudGlassBlock.java:14-45`): `TransparentBlock` with
  `noCollission()`, `noOcclusion()`, `isValidSpawn(false)`,
  `isRedstoneConductor(false)`, `isSuffocating(false)`, `isViewBlocking(false)`,
  `strength(0.3F)`, `sound(SoundType.GLASS)` and `mapColor(dye)`
  (`CloudRegistry.java:31-45`); not waterloggable (`canPlaceLiquid`/
  `placeLiquid` return false);
- a self-drop loot table (`CloudLootProvider.java:29-34`);
- the shaped wool recipe ` W `/`WGW`/` W ` → 4 blocks, and (except white) the
  dye recipe `CCC`/`CDC`/`CCC` → 8 blocks (`CloudRecipeProvider.java:32-78`);
- a `cube_all` blockstate and translucent model (`CloudBlockstateProvider.java:24-31`),
  the block model as its item model (`CloudItemModelProvider.java:23-36`), and
  the `block.cloudglass.<name>` lang key (`CloudLanguageProvider.java:20-38`);
- membership of the one creative tab (`CloudRegistry.java:48-58`).

## Content adaptations to 26.3

All recorded because the pin does not read the 1.21.1 shapes blindly:

1. **Item model definitions.** 1.21.1 generated only `models/item/*`; 26.3
   needs `assets/cloudglass/items/*.json`. Each points at its block model,
   exactly as the upstream item model's parent did.
2. **Translucency.** 1.21's `render_type: "minecraft:translucent"`
   (`CloudBlockstateProvider.java:27`) became 26.3's
   `{"sprite": ..., "force_translucent": true}` on the `cube_all` texture
   reference, exactly as vanilla `minecraft:glass` does.
3. **Recipes** are rewritten to the 26.3 `"#tag"`/string ingredient and
   `{id, count}` result shape. The 1.21 `{"tag":...}` object form is not
   parsed by the pin's `Ingredient::parse`.
4. **Loot tables** put `{"type":"minecraft:survives_explosion"}` on the pool;
   the 1.21 `conditions` array is not read by the 26.3 loot loader.
5. **Convention tags.** 26.3 ships no `c:` tags. The recipes name
   `c:glass_blocks/colorless` and `c:dyes/<colour>`; the port supplies those,
   plus the aggregate `c:dyes` and the `c:glass_blocks`/`c:glass_blocks/tinted`
   sets NeoForge also had. The cloud glass blocks themselves are **not** added
   to a tag, because upstream's datagen has no tag provider.
6. **Creative tab.** One `cloudglass` tab with the sixteen items replaces
   upstream's insertion before the spawn-egg tab (Horizon content mods cannot
   insert into vanilla tabs).
7. **Template.** The blocks are declared on `minecraft:cobweb`. It is the only
   26.3 vanilla block with a single state, an empty collision table,
   `can_occlude: false`, a `MODEL` render shape and an item, i.e. the only one
   that can carry a walk-through translucent cube. Its `WebBlock` slowdown is
   keyed on the literal block name `"minecraft:cobweb"` in the pin
   (`motion.rs:1763`, `entities.rs:462`, `game.rs:5611`), so a `cloudglass:*`
   block is not slowed — proved in the e2e with a vanilla cobweb differential.
8. **Unused textures.** The upstream `textures/block/transparent/*.png` set is
   referenced by no model, blockstate, recipe or Java code in 1.1.0 and is not
   carried; the sixteen used textures are copied byte for byte.

## Runtime

There is no gameplay logic and no hook. `mixins/cloudglass/runtime.rs` is a
**test-only** model (the whole module is `#[cfg(test)]`, so the injected copy
is empty in a normal game build and adds no dead code): it pins the sixteen
colour names, their vanilla `DyeColor` map colours, the block-id shape and the
template choice. **6 tests**, the same count the content generator reads.

The native bundle exists only to run those tests at the pin; the deliverable is
the `.hmod`. There is no `[[injection]]`.

## Verification

### Runtime (standalone crate)

| Check | Command | Result |
|---|---|---|
| fmt | `cargo fmt --all -- --check` | exit 0 |
| clippy | `cargo clippy --all-targets --locked --offline -- -D warnings` | exit 0, **0 warnings** |
| tests | `cargo test --locked --offline` | exit 0, **6 passed**, 0 failed |

TDD red/green: the six registry tests were written against an empty
`COLOURS` table and failed 6/6 (`left: 0, right: 16/15`); the table and its
lookups were then implemented and the suite went 6/6 green.

### Staged pin (`stage → check → test → build → ctl`)

`HORIZON_MIXINS=…/horizon-mixins python3 tools/horizon.py <step> --horizon
…/horizon` with `CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=2`, one step at a time.

| Step | Result |
|---|---|
| stage | exit 0, `stage_changed: true`, revision `c9d474dd…`, 270 s |
| check | `cargo_exit: 0`, **0 warnings**, 20 min |
| test | `cargo_exit: 0`, **6 passed; 0 failed; 531 filtered out**, **0 warnings** (`target/horizon-test.log`, filter `game::cloudglass::tests`) |
| build | `cargo_exit: 0`, **0 warnings**, 66 min, `target/horizon-cargo/fast/horizon-client` (81,601,376 B) |
| ctl | exit 0, 255 s, `target/horizon-cargo/fast/horizon-ctl` |

### Content

| Check | Command | Result |
|---|---|---|
| build | `cargo-horizon-mod build` (from `content/`) | exit 0 |
| check | `cargo-horizon-mod check cloudglass.hmod` | exit 0, `cloudglass 1.1.0 (mod, API 0.2, both)`, **45,467 bytes**, SHA-256 `3039469827865115055543476d1a2abe89cddcd7aea903d6d7193227bf0a8ab6`, unsigned, **155 files**, "no code: content only" |

Delivered `.hmod`: [`content/cloudglass.hmod`](content/cloudglass.hmod),
**45,467 bytes**, SHA-256
`3039469827865115055543476d1a2abe89cddcd7aea903d6d7193227bf0a8ab6`
(verified on the delivered file with `sha256sum`).

### In-game e2e (`tools/e2e.sh`, offscreen renderer, The End)

| Run | Result |
|---|---|
| default | exit 0: 16/16 states bind; 16/16 items give; the tab lists 16; four sampled blocks drop themselves; the wool + glass and white + dye recipes craft while both stick controls stay empty; walking through cloud glass matches air (8.37 vs 8.37 blocks in 2 s) while vanilla glass stops at 1.20 and vanilla cobweb slows to 2.09; three block items place; unknown ids are refused (`/tmp/opencode/cloudglass-e2e-default.log`) |
| counterfactual (`COUNTERFACTUAL=1`) | exit 0: vanilla glass drops nothing without silk and no Cloud Glass item, vanilla white wool drops itself and no Cloud Glass item, and vanilla glass blocks the walk at 1.20 (`/tmp/opencode/cloudglass-e2e-counterfactual.log`) |
| negative (`COUNTERFACTUAL=1 NEGATIVE=1`) | exit 1, as required: the false claim that vanilla glass drops a Cloud Glass block did not hold (`cloudglass glass=0`) (`/tmp/opencode/cloudglass-e2e-negative.log`) |

State/drop table (default run):

| set | colours | state bind | drop |
|---|---|---|---|
| cloud glass | 16 | 16/16 (one state each) | plain pickaxe: 1 of itself |

The movement differential is the fail-capable core: the same 2 s walk from
`(0.5, 80, 10.5)` through a 3×3 block wall gives **8.37** blocks through air,
**8.37** through cloud glass, **1.20** through vanilla glass (stopped) and
**2.09** through vanilla cobweb (slowed, the control that proves the
displayed block is not inheriting WebBlock's `entityInside`).

## Gaps and deviations

1. **No panes.** Upstream 1.1.0 has no pane block, blockstate, model, recipe
   or lang key; the dispatch's "blocks/panes" was an assumption. The port
   ships the sixteen blocks the README and registry define.
2. **Template facts.** `minecraft:cobweb` is the only 26.3 block with a single
   state, an empty collision table, `can_occlude: false`, a `MODEL` render
   shape and an item. Two template facts differ from upstream's
   `noOcclusion()`: `dampening` is 1 and `skylight_down` is false (vanilla
   glass is 0/true), so cloud glass slightly attenuates skylight; and
   `push` is `POPPED`, so pistons pop it rather than push it. The `WebBlock`
   class is present but its slowdown is keyed on the literal block name
   `"minecraft:cobweb"` at the pin, so a `cloudglass:*` block is not slowed —
   proved by the e2e's cobweb differential.
3. **Screen tint blocked.** Upstream 1.1.0 (`ClientTick.java:24-43`) draws a
   client GUI overlay (`0x80` + the dye's texture diffuse colour) when the
   player's eye is inside a cloud glass block. The pin (`c9d474d`) has no
   `gui_layer_pre`/`gui_layer_post` hook and no `draw_quad` helper, so the
   content port cannot implement it. Issue shape: a client GUI-layer render
   hook with a coloured quad and a block-at-eye read.
4. **Beacon beam tint not reproducible from content.** Upstream implements
   `BeaconBeamBlock.getColor()`; the pin derives beam colours from the
   `minecraft:*_stained_glass` name and the vanilla dye list, and a content
   block cannot override `getColor()`. Cosmetic only.
5. **Note-block instrument.** Upstream sets `NoteBlockInstrument.HAT`; the
   content block schema has no instrument field, so the note-block pitch
   differs. Cosmetic/audio only.
6. **Content `c:` tags are registry-invisible to commands.** The recipes
   resolve `#c:glass_blocks/colorless` and `#c:dyes/<colour>` (crafted in the
   e2e), but `/execute if block|items` validates its tag argument against the
   game registry's vanilla tags only and refuses `c:glass_blocks/colorless`
   (`Unknown block tag`). The e2e records that pin limitation instead of
   pretending a command proves the tags.
7. **Map colour not visually checked.** The declarations carry the vanilla
   `DyeColor` map colours, but the headless run did not open a map.
8. **Unused upstream textures.** The `textures/block/transparent/*.png` set
   (alpha 102) is unreferenced in 1.1.0 and is not shipped; the sixteen used
   textures are byte-for-byte copies.
9. **Loot table shape.** 1.21's `conditions` array became 26.3's pool
   `condition`; the drop is upstream's `dropSelf` (`survives_explosion`).
   Proven by mining four sampled colours with a plain pickaxe.
10. **Recipe book index.** The pin's `RecipeIndex` reads
    `data/minecraft/recipe` only, so `/recipe give` does not list mod recipes;
    the crafting table is the evidence (both shapes craft, both controls stay
    empty).

## Files

```
Cargo.toml, Cargo.lock, compatibility.json, LICENSE, rust-toolchain.toml,
.gitignore, README.md
mixins/cloudglass/horizon-mixin.toml   1 module, 0 injections
mixins/cloudglass/runtime.rs           test-only colour registry, 6 tests
content/horizon-mod.toml               API 0.2, registries, both
content/cloudglass.hmod                delivered 45,467-byte content mod
content/assets/cloudglass/             16 blockstates, 16 block models,
                                      16 26.3 item definitions, 16 textures,
                                      3 lang files
content/data/cloudglass/horizon/       16 block declarations, 1 creative tab
content/data/cloudglass/loot_table/    16 self-drop tables
content/data/cloudglass/recipe/        31 recipes
content/data/c/tags/                   23 convention tag files
tools/gen_content.py                   reproduces the content from upstream
tools/craft_check.py                   the wool/glass and white/dye table checks
tools/e2e.sh                           default/counterfactual/negative runs
tools/horizon.py                       stage/check/test/build/ctl ladder
notes.md, FINDINGS.md (upstream analysis)
```

## Skills used

- Superpowers: `test-driven-development` (the six registry tests were red
  against an empty table, then green), `systematic-debugging` (the
  `execute if items/block` tag-parser limitation was traced to the registry
  tag check in `horizon-command/src/item.rs`, and the movement differential
  was measured before it was asserted), and `verification-before-completion`
  (every claim re-run and logged).
- Beautiful Rust: `ports/_shared/skills/BeautifulRust/skills/rust-best-practices/SKILL.md`;
  `cargo fmt`, `cargo clippy --all-targets --locked --offline -- -D warnings`,
  `cargo test --locked --offline` clean; no `allow`/`expect` needed.

## Re-pin to Horizon `1d63e0a` and artifact rebuild (2026-11-09)

Mode A migration: the port pinned `83ad384f` and shipped only the `.hmod`; the
`.hnmod` half is new. The stamped hook catalog is byte-identical between the two
pins, so every injection, module and binding is unchanged; only the pin identity
moved.

| | Before | After |
|---|---|---|
| Horizon | `83ad384f48d0742746d518737511882680aab5b7` | **`1d63e0a5a37a7a708eb0b32b49bf0dfeb28ed8a9`** |
| horizon-mixins | `e8cd0aa38cffef49cb2e088ef716baa107148c02` | **`5a64af938ec86b00d53d16a408aabc0038fb3e57`** |
| `game.rs` SHA-256 | `996432b9f7f9461fa69c90ff798daf6b89fe3795f379d7c6f401916633296463` | `64813cf4db0b9c3983d42908609bb633b9fbbc705f0c890396f940a6c7cef80f` |

### Ladder (through `ports/tools/build-slot.sh`, `CARGO_INCREMENTAL=0`)

| Step | Result |
|---|---|
| `cargo fmt` + `--check` | exit 0 |
| `cargo clippy --all-targets -- -D warnings` | exit 0, **0 warnings** |
| `cargo test --locked --offline` | **7 passed**, 0 failed |
| `horizon.py stage` | exit 0 at `1d63e0a` |
| `horizon.py check` | `cargo_exit: 0`, **0 warnings** (53 s) |
| `horizon.py test` | **7 passed**, 1240 filtered |
| `horizon.py build` (fast) | `cargo_exit: 0` (574 s) |

### Delivered artifacts (reproducible)

| File | Size | SHA-256 | Entries |
|---|---:|---|---:|
| `content/cloudglass.hmod` | 45,467 B | `3039469827865115055543476d1a2abe89cddcd7aea903d6d7193227bf0a8ab6` | 155 |
| `cloudglass.hnmod` | 5,108 B | `4231e4936578d51c8aa30ef059efb71a1554c2d0ad276e31d04ebad622541226` | 5 |

The `.hmod` is built and checked by the pin's own `cargo-horizon-mod`
(`no code: content only`); the `.hnmod` is `tools/package.py`'s deterministic
archive. A second `tools/package.sh` run reproduced both hashes.

### In-game e2e (fast build, shared `horizon-ctl`)

`e2e.log` shows every content phase passing (16/16 states bound, 16 items,
creative tab, drops, recipes, tags, walking through cloud glass vs vanilla glass,
placement) and `e2e-negative.log` failing by design (`COUNTERFACTUAL=1
NEGATIVE=1` asserts a false drop claim). **Open — blocked on an engine behaviour:** the last phase (the HUD eye tint,
`gui_layer_pre`) does not move the screenshot's mean colour at this pin
(`orange distance` 201.8 off / 194.7 tinted, needs > 30).

Root cause, measured (2026-11-09, `target/last-game.log` from the diagnostic
build): the hook **does** fire — all twelve vanilla layers arrive
(`minecraft:crosshair` … `minecraft:chat`) — but
`game.native_camera()` returns `None` inside `gui_layer_pre` at `1d63e0a`, so
`on_gui_layer_pre` returns before it can read the block. The pin's own doc
comment on `native_camera` says "The most recently extracted world frame's
camera, if one exists. During GUI rendering this is the current frame"
(`game/native_hooks.rs:11064-11067`); at this pin the HUD pass runs with the
frame camera cleared, so the documented contract does not hold. The diagnostic
build logged, for every layer:

```
[cloudglass] hud layer 'minecraft:crosshair' #0 camera None block None
… #1 'minecraft:hotbar' … #11 'minecraft:chat' — all camera None
```

That is a named-hook/helper gap, not a port defect: the tint needs the eye
position (or the eye block) inside a GUI hook. Issue shape: *"`native_camera`
must be the current frame's camera during `gui_layer_pre`/`gui_layer_post`, or a
`native_eye_block()` helper for HUD layers"*. Until it lands the overlay is
inert at this pin; the blocks, items, recipes, drops, collision and craft
behaviour all pass in-game. The delivered `.hnmod` is the clean source (the
diagnostic was removed afterwards; the only difference from the tested build is
the removed `log::info!` lines).

Skills: superpowers/using-superpowers,verification-before-completion,systematic-debugging; BeautifulRust/rust-best-practices

> **2026-11-10 (after this record).** A parallel campaign session converged this
> port to the registry's one-file rule by embedding the carried content in the
> `.hnmod` (`mixins/<id>/embedded_content.rs` + `mixins/<id>/data/<id>-content.hmod`).
> The `.hnmod` size/SHA-256 above is therefore from this job's split build and is
> **superseded** by that port's own later record; the pin migration, the ladder
> results and the e2e findings in this section describe the code that was tested
> here and remain the basis for the harness fixes listed.

## Port version `0.1.0` (2026-11-10, registry §1.7)

The artifacts and the registry entry carried the **original** mod's version
(`1.1.0`) while the port is partial. The upstream reviewer's rule
(`AGENT_PLAYBOOK.md` §1.7) is that `[[versions]]` carries the **port's** version,
so entry, file and release agree. This slice changes version strings only — no
behaviour, no content, no pin.

| Where | Before | After |
|---|---|---|
| `content/horizon-mod.toml` (`version`) | `1.1.0` | **`0.1.0`** |
| `mixins/cloudglass/horizon-mixin.toml` (`[mod] version`) | `1.1.0` | **`0.1.0`** |
| `tools/gen_content.py` (its `horizon-mod.toml` template) | `1.1.0` | **`0.1.0`** |
| `horizon-native.json` inside the `.hnmod` | `1.1.0` | **`0.1.0`** (from `[mod] version`) |

`tools/package.sh` gained one fix on the way: it now builds the `.hmod` **first**
and refreshes `mixins/cloudglass/data/cloudglass-content.hmod` from it before
running `tools/package.py`. The old order packaged the `.hnmod` first, and since
`package.py` refuses an embedded copy that differs from the built one, a version
bump would have either failed or shipped the previous content.

`Cargo.toml`/`Cargo.lock` keep their crate version `1.1.0` deliberately: that is
the standalone test crate, it is neither read by `tools/package*.py` nor shipped
in either artifact, and rewriting it would force a lockfile edit for no gain in
the entry. Everything the registry, the launcher and the release see is `0.1.0`.

### Delivered artifacts (reproducible, two `tools/package.sh` runs)

> **Superseded 2026-11-12 (review repairs):** these bytes predate the licence
> stamping. The delivered artifacts are the content `.hmod` **46,889 B**
> `1d727def…6fe5b` (157 entries) and the bundle **25,598 B** `3a3cc414…4953`
> (9 entries); see *Verification after the repairs* for the current proof.

| File | Size | SHA-256 | Entries |
|---|---:|---|---:|
| `content/cloudglass.hmod` | 45,467 B | `a1f23df87bc7d3d5040bd1f4bff596b3b2160bc1c1b62eb0582378b887d34a2c` | 155 |
| `cloudglass.hnmod` | 22,948 B | `c2f31cb3627c0cd604355924f01cfc3cd040aa301725ec9ad2778c1d2fe0392e` | 7 |

- `cmp content/cloudglass.hmod mixins/cloudglass/data/cloudglass-content.hmod` →
  byte-identical (the embedded copy is the built content mod).
- `cargo horizon-mod check cloudglass.hnmod --kind native-mod` → exit 0,
  `cloudglass 0.1.0 (native-mod, format native-1/1d63e0a5…/5a64af93…, for 26.3)`.
- `cargo horizon-mod check content/cloudglass.hmod` → exit 0,
  `cloudglass 0.1.0 (mod, API 0.2, both)`, "no code: content only".

### e2e re-run (required, not cosmetic)

`tools/e2e.sh` in `EMBEDDED=1` mode `cmp`s the `.horizon-cache` file the bundle
writes against `content/cloudglass.hmod`, and the bundle compiles that file into
the game (`native_data!`). A new `.hmod` therefore invalidates both the assertion
and the binary, so the leg was re-run through
`build-slot.sh e2e` (which rebuilds first): **PASS + EXIT:0**, the written file is
45,467 B and identical to `content/cloudglass.hmod`, and the no-embedded-file
control still has no cloud glass id. `check-e2e-logs.py cloudglass --strict` →
exit 0 (3/3 logs). No assertion was weakened; the HUD-tint engine gap stays as
recorded above (measured 194.8 vs off 201.8).

### Registry entry

`ports/_shared/horizon-mods/publish/cloudglass/registry.toml` `[[versions]]`:
`version = "0.1.0"`, `published = "2026-11-10"`, `file = "cloudglass.hnmod"`,
`sha256 = "3a3cc414…7074953"` (refreshed 2026-11-12 after the licence stamping;
it was `c2f31cb3…2fe0392e` before). The published tree was refreshed with that
artifact, `content/cloudglass.hmod`, `content/horizon-mod.toml`,
`mixins/cloudglass/horizon-mixin.toml`, `mixins/cloudglass/data/cloudglass-content.hmod`
and the changed tools; the prose, README and icon are unchanged.
`upstream_ready.py cloudglass` → exit 0 (`READY`).

## Review repairs (PR #618, 2026-11-11) — review items and what changed


Each item below is quoted from `ports/_shared/horizon-mods/reviews/pr-*-cloudglass.md` (the review is the specification), with what this repair did about it.

- **Reviewer:** attribution/description
  **Repair:** Rewritten: absolute upstream link, Mrbysco credited, the caveat finished, and the internal dispatch commentary replaced with player-visible limitations.
- **Reviewer:** licence notice
  **Repair:** Both archives now carry `Copyright (c) 2024 Mrbysco` and the MIT text.
- **Reviewer:** [P?] the eye overlay is inert and the harness passed anyway
  **Repair:** Disclosed as a limitation in the entry and the README: the tint is **not drawn** at this pin (`mixins/cloudglass/support.rs` returns without drawing when `native_camera()` is absent) and the harness reports it as a measured gap, not a pass. The harness leg *is* renderer-capable (`--offscreen` + `ctl screenshot`) and it fails if either a vanilla-glass eye or a wrong block tints the frame; the fresh run measured **cloud glass 194.9 vs off 202.1 vs vanilla glass 197.1** orange distance, i.e. no tint from either. The page claims exactly that and nothing more.
- **Reviewer:** registry artifact delivery
  **Repair:** **Staging (orchestrator, not ours)**: the artifact is not in registry release/staging as `<sha256>.<ext>`; the orchestrator answers it with `horizon-mods#686` (no write access to the registry's releases). Every repackaged artifact below has a fresh sha256 for that re-push, and the author release must be re-uploaded from the port repository.

### Verification after the repairs (2026-11-12)

Every step in a `ports/tools/build-slot.sh` lease with `CARGO_INCREMENTAL=0`.
`tools/package.sh` now runs `tools/stamp_license.py` before the build, so a
rebuild cannot produce a `.hmod` without the MIT notices (before this repair the
stamping was a manual step; the tree's `content/` did not carry the files). The
port's `tools/horizon.py` also gained the pin's paths as defaults
(`../_shared/pins/horizon-1d63e0a`, `../_shared/pins/horizon-mixins-5a64af9`);
the old `../horizon-mixins` default does not exist in this campaign tree.

| Check | Result |
|---|---|
| `tools/package.sh` twice (`--step package`) | both runs: content `cloudglass.hmod` **46,889 B** `1d727def…6fe5b`, 157 files, and `cloudglass.hnmod` **25,598 B** `3a3cc414…4953`, 9 entries; `cmp` identical on both artifacts |
| embedded copy | `cmp content/cloudglass.hmod mixins/cloudglass/data/cloudglass-content.hmod` → identical |
| notices in **both** archives | outer `.hnmod`: `mixins/cloudglass/LICENSE` (1,114 B, `Copyright (c) 2024 Mrbysco`) + `LICENSE-NOTICE.md` (802 B); embedded `.hmod`: `data/cloudglass/license/{license,notice}.txt` |
| `registry.toml` | `file = "cloudglass.hnmod"` exists beside it; `sha256 = 3a3cc414…4953` = `sha256sum` of that file |
| runtime | `cargo test --locked --offline` **7 passed**, 0 failed; clippy `-D warnings` clean; `cargo fmt --all --check` clean |
| ladder | `stage` → `check` → `test` → `build`, `cargo_exit 0` each, **0 warnings**; embedded tests `game::cloudglass::tests` **7 passed**, 1240 filtered out |
| e2e, default (renderer leg) | `e2e-repair.log`: **`PASS` + `EXIT:0`** — 16/16 states bind, 16 items, the tab, four self-drops, the two recipes with stick controls, the tags, walking equal to air vs vanilla glass stopping the player, placements, unknown ids, and the tint phase: **off 202.1, cloud glass 194.9, vanilla glass 197.1** orange distance → `GAP (engine)` printed, PASS line carries the gap wording |
| e2e, fail-capable | `e2e-repair-selftest.log`: **`FAIL` + `EXIT:1`** — `white cloud glass dropped 1, expected nothing`; `e2e-repair-negative.log`: **`FAIL` + `EXIT:1`** — the false vanilla-glass claim does not hold |
| e2e, embedded bundle (fresh) | `e2e-repair-embedded.log`: **`PASS` + `EXIT:0`** with no `--dev-mod`; the cache file is **46,889 B** and identical to `content/cloudglass.hmod`; the no-embedded-file control has no cloud glass id; same measured tint gap (194.9 / 202.0 / 197.0) |
| log audit | `check-e2e-logs.py cloudglass --strict` exit 0, **8/8** logs ok |
| skills gate | `check-skills.py --notes ports/cloudglass` → `SKILLS GATE: PASS` |
| upstream gate | `upstream_ready.py cloudglass` → `READY`, exit 0 |

**What the entry may claim about the overlay, and what it may not.** The
renderer leg proves the blocks, items, drops, recipes, tags, walking behaviour
and placements; for the overlay it proves only that standing inside cloud glass
does **not** tint the frame at this pin (and that vanilla glass does not either,
so the measurement is not block-specific). `support.rs:32-34` shows why: the
helper returns before drawing when `native_camera()` is absent in the HUD pass.
The entry and README say exactly that and call it a limitation; no text in the
port, the entry or the README claims a working tint.

Skills: superpowers/using-superpowers,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Migration to the SDK format (2026-11-18, SDK `0b14f8a`)

*Format migration only: the behaviour, the carried content and the rules are unchanged.
This port was PR **#907**, closed on 2026-11-18 by the format purge (`.hnmod` retired);
this is its resubmission as a new version, **0.2.0**.*

**Why.** Horizon's mod-API merge (#16941, launcher ≥ 0.2.70) retired `.hnmod`; the registry
closed every `.hnmod` submission with *"republish this as a native `.hmod` with the SDK from
the next Nightly"*. The new unit is **one flat `.hmod`**: content, native code, or both. For
this port that is a simplification — the retired bundle existed only to embed the content
package (the AE2 pattern) and to run the test-only runtime at the pin; the flat package
carries `assets/` and `data/` inside itself and the runtime lives in `src/`.

- **Pins:** Horizon / SDK **`0b14f8acfd97fa2c750e42795249dcc981178ca4`** (nightly
  2026-11-18, package format **6**, content API **0.2**), horizon-mixins
  **`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`**. The SDK is fetched into `.horizon/sdk/`
  by `cargo horizon-mod` and never packed; `SHA256SUMS` was already verified in-tree
  (`ports/_shared/sdk/0b14f8a/`), and this port's copy is the same signed slice.
- **Version:** **0.2.0** (the retired bundle was 0.1.0; a resubmission is always a new
  version).
- **Class + tier unchanged: class `content`, tier `data`** (`atm10-sources.csv`; the
  ledger row already says `content,data`). The sixteen blocks are carried-over content;
  the only code is the colour-registry model, and the client overlay is still the one
  missing half (see "Gaps after the migration"). No machine/deep feature is added.
- **Approach from `docs/modpacks.md`:** §"4. Carry-over: data and assets" is the whole job —
  `assets/` + `data/` are copied byte for byte — and §"5. Code: one agent per mod" covers
  the small `src/` crate that keeps the carried model testable.

### Checklist — files created, files deleted

| Created | What it holds |
|---|---|
| `horizon-mod.toml` | the only manifest: `id = "cloudglass"`, `version = "0.2.0"`, `api = "0.2"`, `side = "both"`, `capabilities`, and `[native]` with the exact three pins |
| `Cargo.toml` | one crate (`mod-cloudglass`); the only dependency is `horizon-mod-api` from `.horizon/sdk/` |
| `src/lib.rs` | `pub mod runtime;` and the one `#[mod_api::horizon_mod] impl Hooks` — **empty**, because the mod has no game moment to answer |
| `src/runtime.rs` | the old `runtime.rs`, **byte-identical** (`cp`, then `cmp`; SHA-256 `3458a54d64a186c9e81521a9ef70dbb9895b3c7112fa3df5ff5a73edb6fc5331`, 283 lines) |
| `assets/cloudglass/**`, `data/**` | the retired content package's own tree, moved to the package root: 156 files, byte-identical (aggregate SHA-256 `f5f4ddcf…`) |
| `.gitignore` | `/target`, `/.horizon`, `/Cargo.lock` |
| `cloudglass.hmod` | the delivered package, port root |

| Deleted | Why | Where it went |
|---|---|---|
| `mixins/cloudglass/` (`horizon-mixin.toml`, `runtime.rs`, `support.rs`, `gui_layer.rs`, `embedded_content.rs`, `data/cloudglass-content.hmod`) | the plan/injection schema, per-hook helpers and the embedded copy are not part of any SDK package | `runtime.rs` → `src/`; the gui helper → a recorded gap (the surface changed, see the hook table); the embedded copy → nothing (the package carries `assets/` + `data/`) |
| `content/` (`horizon-mod.toml`, `cloudglass.hmod`, `assets/`, `data/`, `target/`) | a second package; the flat package carries content itself | `assets/` + `data/` at the root; the old manifest and artifact to evidence |
| `cloudglass.hnmod` | the retired container | evidence (`retired-hnmod-0.1.0/`) |
| `compatibility.json` | the pin is `[native]` in `horizon-mod.toml` | evidence |
| `rust-toolchain.toml` (1.95.0) | "not part of any new package"; the launcher builds against the SDK's own toolchain | evidence |
| `tools/horizon.py`, `tools/package.py`, `tools/package.sh` | the staged/mixin build and `.hnmod` packaging are gone | evidence |
| `Cargo.lock` | written by `cargo test`; packing it changes the artifact (trap 5) | not kept; `/Cargo.lock` is gitignored |
| `tools/__pycache__/` | stale bytecode | deleted |

Kept on purpose: `tools/e2e.sh` (the in-game oracle; its two `EMBEDDED=1` legs are
retired, `--dev-mod` now names the package), `tools/craft_check.py`, `tools/gen_content.py`
(repointed at the package root; it no longer writes the manifest), `tools/stamp_license.py`
(repointed at `data/cloudglass/license/`), `notes.md`, `FINDINGS.md`, `VALIDATION.md`,
`README.md` (rewritten for the flat layout), `LICENSE`, `LICENSE-NOTICE.md`,
`REPIN-AUDIT.md` (history).

### Package file map (164 entries)

| Path | Entries | Role |
|---|---:|---|
| `horizon-mod.toml` | 1 | the manifest and the only identity |
| `Cargo.toml` | 1 | the crate; `horizon-mod-api` path dependency only |
| `src/lib.rs` | 1 | the one `impl Hooks` (empty) + `pub mod runtime;` |
| `src/runtime.rs` | 1 | the carried pure model (byte-identical) |
| `assets/cloudglass/**` | 16 blockstates + 16 block models + 16 item definitions + 16 textures + 3 lang = 67 | the carried resource pack |
| `data/cloudglass/**` | 16 block declarations + 1 creative tab + 16 loot tables + 31 recipes + 2 licence notices = 66 | the carried data pack |
| `data/c/tags/**` | 23 | the convention tags the recipes need |
| `LICENSE`, `LICENSE-NOTICE.md`, `README.md` | 3 | the MIT text, provenance, and the shipping readme |
| `uses.json` | 1 | generated: `capability:registries`, `macro:horizon_mod`, `part:block`, `trait:Hooks` — **no `hook:` entry**, i.e. the package really answers no moment |

`check --json` reports `kind: "native-mod"`, `capabilities: []`, `side: null` (the
manifest's `side = "both"` is still required; the native report does not echo it).

### Runtime carry (the campaign rule)

`src/runtime.rs` is the retired `mixins/cloudglass/runtime.rs`, copied before that file was
moved to evidence: `cmp` clean, SHA-256
`3458a54d64a186c9e81521a9ef70dbb9895b3c7112fa3df5ff5a73edb6fc5331`, 283 lines, and the copy
inside the delivered `.hmod` hashes to the same value. Its **7 tests ran green before any
SDK glue existed** (`src/lib.rs` was `pub mod runtime;` alone: `unit-before-glue.log`), then
again with the `impl Hooks` in place (`unit.log`). Nothing in the module changed.

The module is test-only in its lower half (`#[cfg(test)] mod tests`), so the package's
non-test code is only `DIFFUSE` + `tint_for`; `pub mod runtime;` keeps them reachable, which
is why `cargo clippy --all-targets -- -D warnings` reports no `dead_code` (imfast trap 8).

### Helper → hook table

| Retired | SDK (0.2) | Where |
|---|---|---|
| `[[module]] runtime` (`runtime.rs`) | no plan section: `pub mod runtime;` | `src/lib.rs` |
| `[[module]] state` (`support.rs`) — the eye-overlay glue | **not implemented; recorded gap** | see "Gaps after the migration" |
| `[[injection]] gui-layer-pre` (`gui_layer.rs`, `gui_layer_pre` HEAD) | no method: the SDK's `Hooks::gui_layer_pre` would be the mapping, but this slice ships no client hook | gap: the surface exists, the proof needs a launcher-built game |
| `[[injection]] embedded-content` (`content_root` HEAD, AE2 pattern) | **deleted** — the flat package carries `assets/` and `data/` itself | — |
| `horizon-mixin.toml` `[[module]]`/`[[injection]]` | `horizon-mod.toml` + one `impl Hooks` | `horizon-mod.toml`, `src/lib.rs` |

There is no `Part` to attach: the sixteen blocks have no code half. The empty `impl Hooks`
is deliberate and measured (`cargo horizon-mod build`/`check` accept it) — a native package
whose behaviour is all content does not need an invented moment.

### Content carry (proof it is mechanical)

The retired `content/cloudglass.hmod` (46,889 B, 157 entries) and the new package were
compared entry by entry: **156 `assets/` + `data/` files on both sides, no file only in one,
no differing byte** (aggregate SHA-256 `f5f4ddcf…`). The licence notices already rode at
`data/cloudglass/license/{license,notice}.txt` and still do; `LICENSE`/`LICENSE-NOTICE.md`
also sit at the package root now, because the publish tree is not the package.

### Build and check (verbatim, in a build slot)

`build-slot.sh` speaks the old staged tool, so each command runs **directly in the port**
with `BUILD_LOCAL=1`, `CARGO_INCREMENTAL=0` and no `--target-dir`:

```sh
BUILD_LOCAL=1 ports/tools/build-slot.sh run --job sdk-cg --port ports/cloudglass --step test \
    -- bash -c 'cd ports/cloudglass && CARGO_INCREMENTAL=0 cargo test --offline'
# → test result: ok. 7 passed; 0 failed

BUILD_LOCAL=1 ports/tools/build-slot.sh run --job sdk-cg --port ports/cloudglass --step lint \
    -- bash -c 'cd ports/cloudglass && CARGO_INCREMENTAL=0 cargo clippy --all-targets --offline -- -D warnings
        && cargo fmt --check'
# → Finished `dev` profile … (0 warnings); CLIPPY_EXIT:0 FMT_EXIT:0

BUILD_LOCAL=1 ports/tools/build-slot.sh run --job sdk-cg --port ports/cloudglass --step build \
    -- bash -c 'cd ports/cloudglass && rm -f Cargo.lock && CARGO_INCREMENTAL=0 cargo horizon-mod build'
# → SDK 0b14f8a (build 0b14f8acfd97fa2c750e42795249dcc981178ca4) in ./.horizon/sdk
# → Built ./target/horizon-mod/cloudglass.hmod

BUILD_LOCAL=1 ports/tools/build-slot.sh run --job sdk-cg --port ports/cloudglass --step check \
    -- bash -c 'cd ports/cloudglass && cargo horizon-mod check cloudglass.hmod
        && cargo horizon-mod fits cloudglass.hmod --build nightly'
# → cloudglass 0.2.0 (native-mod, format native-1/0b14f8ac…/e59da909…, for 26.3)
# → 54752 bytes, SHA-256 4a8b9fb7…, unsigned    CHECK_EXIT:0
# → Cloud Glass: / 0b14f8a  made for               FITS_EXIT:0
```

### Traps (measured here; the next port should read these first)

1. **`build-slot.sh` does not `cd` into the port.** `--port` is a label and the cache-link
   target; a bare `cargo` from the campaign root fails with "could not find `Cargo.toml`".
   Every command is `bash -c 'cd ports/<id> && …'`.
2. **Do not declare `rust-version`.** The scaffold declares none; a `rust-version = "1.99"`
   makes cargo refuse the box's older stable. The SDK's 1.99.1 is what the launcher builds
   with, not a floor for the port crate. (Pre-empted, not hit.)
3. **A leftover old path refuses the package** (`unexpected package path: mixins/…`). The
   project root may hold only package paths, so `mixins/` and the `.hnmod` were moved to
   evidence **before** the first build. (Pre-empted, not hit.)
4. **`Cargo.lock` is packed and changes the artifact — measured.** With the 8,835 B lock:
   **57,092 B**, 165 entries, SHA-256 `88c1db7b…`; without: **54,752 B**, 164 entries,
   SHA-256 `4a8b9fb7…` (+2,340 B compressed). `cargo test`/`clippy` write the lock, so
   `rm -f Cargo.lock` immediately before the delivery build, and `/Cargo.lock` is ignored.
5. **`cargo horizon-mod check` with no file checks wasm**, not the package
   (`can't find crate for 'core' … wasm32-unknown-unknown`). Always `check <file.hmod>`.
   (Pre-empted, not hit.)
6. **`cargo fmt --all` formats the fetched SDK** (it is a path dependency). Use
   `cargo fmt --check`, never "fix" `.horizon/sdk/`. (Pre-empted, not hit.)
7. **An empty `impl Hooks` is valid.** For a package whose behaviour is all content, do not
   invent a hook to look native: the macro, `build` and `check` all accept
   `#[mod_api::horizon_mod] impl mod_api::Hooks for Mod {}`, and `uses.json` then contains no
   `hook:` entry. This is the honest record.
8. **The pins are 40 hex, and the mixins pin is not the old campaign pin** (`e59da909…`, not
   `5a64af93…`); a short hash reads as "native requires game and exact revisions" without
   saying which one is short.
9. **`check <file> --uses` printed only the report on this tool build.** The list is the
   package's own `uses.json` (`unzip -p cloudglass.hmod uses.json`), so read that rather
   than concluding `--uses` is broken.
10. **`build-slot.sh` deletes `stage/modded` per lease, but the port tree is not affected**;
    the SDK build writes `target/horizon-mod/`. Copy the artifact to the port root — a
    package that exists only in `target/` is not delivered.
11. **The e2e needs a launcher-built game.** `horizon-launcher native-build <port>` is not
    installed on this box and there is no game build at `0b14f8a` (the shared binaries are
    at `1d63e0a5`/`41f822b6`). The script is updated to `--dev-mod cloudglass.hmod` and has
    a STATUS header; the run is the next slice's first job.

## Migration verification (SDK `0b14f8a`)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

| Check | Command | Result |
|---|---|---|
| Runtime tests before glue | `cargo test --offline` with only `pub mod runtime;` | **7 passed**, 0 failed (`evidence/cloudglass/sdk-0b14f8a/unit-before-glue.log`) |
| Runtime tests with glue | `cargo test --offline` | **7 passed**, 0 failed (`unit.log`) |
| Lints | `cargo clippy --all-targets --offline -- -D warnings` | `CLIPPY_EXIT:0`, 0 warnings (`clippy.log`) |
| Formatting | `cargo fmt --check` | `FMT_EXIT:0` (`fmt.log`) |
| Package | `cargo horizon-mod build` (no `Cargo.lock`) | `target/horizon-mod/cloudglass.hmod`, EXIT 0 (`build.log`) |
| Reproducible | second build, `cmp` | byte-identical, same sha256 (`build-second.log`, `sha256-build1.txt`, `sha256-build2.txt`) |
| Registry check | `cargo horizon-mod check cloudglass.hmod` | `cloudglass 0.2.0 (native-mod, format native-1/0b14f8ac…/e59da909…, for 26.3)`, **54,752 B**, SHA-256 `4a8b9fb7617faacad05ce489793d47a321a528fd2290cc7549671837b40bc497`, **CHECK_EXIT:0** (`check.log`, `check-json.log`) |
| Fits the pinned build | `cargo horizon-mod fits cloudglass.hmod --build nightly` | `0b14f8a  made for`, **FITS_EXIT:0** (`fits.log`) |
| `runtime.rs` untouched | `unzip -p cloudglass.hmod src/runtime.rs \| sha256sum` | `3458a54d…5331` = the retired file, byte for byte (`runtime-carry.log`) |
| Content untouched | 156 `assets/`+`data/` entries vs the retired content package | same set, no differing byte (`package-entries.log`; aggregate `f5f4ddcf…`) |
| Lock trap | build with and without `Cargo.lock` | 57,092 B / `88c1db7b…` vs 54,752 B / `4a8b9fb7…` (`lock-trap.log`) |
| Skills line | `python3 ports/tools/check-skills.py --notes ports/cloudglass` | `SKILLS GATE: PASS` |

### Not re-run in this migration

- **The in-game e2e.** No `horizon-launcher` and no game build at `0b14f8a`; the last
  verified run is the retired bundle's (`evidence/cloudglass/e2e-*.log`, three legs, the
  movement differential and the counterfactual/negative controls). What changed is the
  *transport* of the same content (one flat package instead of a `.hnmod` + embedded
  `.hmod`), not the blocks, recipes, loot or tags, which are byte-identical. The first
  launcher-capable box runs `tools/e2e.sh` with `GAME=<launcher build>` and records it.
- **The staged ladder** (`stage`/`check`/`test`/`build` through `tools/horizon.py`) — those
  tools are retired with the format.

### Gaps after the migration

1. **The client eye overlay is still missing — and the SDK has moved the surface.**
   Upstream `ClientTick.java:24-43` fills the frame with the dye's diffuse colour at alpha
   `0x80` while the eye is inside a cloud-glass block. At `1d63e0a` the retired injection
   *did* fire but `native_camera()` returned `None` in the HUD pass (measured, see the
   2026-11-09 record above), so the overlay was inert. At `0b14f8a` the surface is
   different and explicitly documented: `Hooks::gui_layer_pre(host, event)` with
   `event.layer`, `event.draw: &mut dyn DrawContext` (`fill`, `size`), and
   `ClientViewHost::camera()` whose doc says *"During GUI rendering this is the current
   frame, including bob/spin and FOV"*; a block read is `LevelsHost::level_block(level,
   pos)` and the colour is already in `runtime::tint_for`. What this slice lacks is a
   **launcher-built game at the pin** to prove the screenshot differential, and a decision
   on the client-level handle at the HUD moment (`level_block` is `WorldOnly`). So it is
   recorded, not faked: the next slice implements the overlay and proves it with
   `tools/e2e.sh`'s tint phase (which fails if vanilla glass tints and records a GAP
   otherwise). Issue shape is now a *port* task, not an engine gap.
   *(2026-11-20: the launcher-built game at `0b14f8a` now exists and the tint phase runs against
   it — it measures no tint (cloud glass 181.5–198.3 vs off 195.6–196.0), exactly as recorded.
   The overlay is still the next slice's work, and the harness that will prove it is in place.)*
   **(Closed 2026-11-21 — see *Slice 3 — the client eye overlay*. The overlay is implemented on
   `gui_layer_pre` and the tint phase is a hard screenshot differential: cloud glass at the eye
   moves the frame's mean from orange distance 221.8 to 154.8, vanilla glass does not, and a block
   at the feet alone does not.)**
2. **Beacon beam tint** — a content block cannot override the beam colour (the pin derives
   it from the `minecraft:*_stained_glass` name). Cosmetic only; unchanged from 0.1.0.
3. **Note-block instrument** — the content block schema has no instrument field; the pitch
   differs. Cosmetic/audio only.
4. **`c:` tags are registry-invisible to commands** — recipes resolve
   `#c:glass_blocks/colorless` / `#c:dyes/<colour>` (crafted in the e2e), but
   `/execute if block|items` validates its tag argument against the vanilla registry only.
   Pin limitation, recorded.
5. **Map colour not visually checked** — the declarations carry the vanilla `DyeColor` map
   colours; no map was opened in a run.
6. **No `title`-style creative-tab insertion** — one `cloudglass` tab, as in 0.1.0.
7. **The template facts** (`minecraft:cobweb`: `dampening` 1, `skylight_down` false, pistons
   pop it) are unchanged from 0.1.0; the `WebBlock` slowdown is name-keyed, so cloud glass
   is not slowed (proved in the 0.1.0 e2e's cobweb differential).

## Slice 2 — the in-game leg at SDK `0b14f8a` (2026-11-20)

**The slice, quoted from this file.** Trap 11 of the migration record says:

> 11. **The e2e needs a launcher-built game.** `horizon-launcher native-build <port>` is not
>     installed on this box and there is no game build at `0b14f8a` (the shared binaries are
>     at `1d63e0a5`/`41f822b6`). The script is updated to `--dev-mod cloudglass.hmod` and has
>     a STATUS header; **the run is the next slice's first job.**

and gap 1 names what the run must decide:

> 1. **The client eye overlay is still missing — and the SDK has moved the surface.** … What this
>    slice lacks is a **launcher-built game at the pin** to prove the screenshot differential …
>    So it is recorded, not faked: the next slice implements the overlay and proves it with
>    `tools/e2e.sh`'s tint phase.

**Chosen slice: the run.** The smallest complete behaviour the notes call for is the one they
name first — a real launcher-built game at `0b14f8a` carrying this package, with the whole
content leg (16 states, items, tab, drops, recipes, tags, the no-collision walk, placement) and
a differential that can fail. The client eye overlay (gap 1) is **left for slice 3**: it needs
the launcher-built game this slice produces, and the brief's scope is the run plus whatever
defect it exposes.

**Plan.**

1. Ladder first, unchanged: `rm -f Cargo.lock`; `cargo test --offline`; `cargo clippy
   --all-targets --offline -- -D warnings`; `cargo fmt --check`; `cargo horizon-mod build` twice
   with `cmp`; `cargo horizon-mod check cloudglass.hmod`; `cargo horizon-mod fits … --build
   0b14f8a`; `verify-sdk-package.py cloudglass` 1/1.
2. `ports/tools/launcher-game.sh build cloudglass --port ports/cloudglass` — the launcher builds
   the game at the pin with the package compiled in, exports it, and exports the **control**
   (the same Nightly without the package).
3. Run `tools/e2e.sh` through the wrapper in the four modes: default, `COUNTERFACTUAL=1`,
   `COUNTERFACTUAL=1 NEGATIVE=1` (must fail) and `SELFTEST=1` (must fail), plus the **control
   leg** (`GAME=$CONTROL_GAME`) which must fail at `EXIT:1` because no `cloudglass:*` id exists.
4. Fix whatever the run exposes in the port; a defect gets a fail-capable assertion that would
   fail if the defect came back.
5. Strengthen the regression net the run makes possible: place **all sixteen** variants and read
   each state back (name *and* the single-state property list), instead of the three sampled
   today.
6. Version **0.2.1** (one patch above the published 0.2.0); rebuild, re-check, re-run; record
   bytes + SHA-256 and the `ctl` transcript.

**Skills:** `brainstorming` (choosing the slice: the run, not the overlay), `writing-plans`
(this plan), `test-driven-development` (any new assertion written to fail first),
`systematic-debugging` (a red leg), `verification-before-completion` (every claim re-run);
Beautiful Rust `rust-best-practices` for any `runtime.rs` change.

### Result — the leg is green, and it found two stale assumptions

**Version 0.2.1** (one patch above the published 0.2.0). The package is
**55,220 bytes**, SHA-256
`af0a220fda3d19b06fe3803d56cacdd84d0140f50687bf8084476dd5f8effc5c`, 164 entries,
`cloudglass 0.2.1 (native-mod, format native-1/0b14f8ac…/e59da909…, for 26.3)`.
Two consecutive `cargo horizon-mod build` runs are `cmp`-identical.

**What the first run found** (`evidence/cloudglass-e2e/found-defect/`): the e2e stopped at
`FAIL: the pin no longer refuses the content block tag; extend this phase with a positive command
check`, `EXIT:1`. The phase had been written at `1d63e0a` against a pin whose `/execute if
block|items` validated its tag argument against the vanilla registry only; at `0b14f8a` the command
resolves the content `c:` tags, so the *assertion* was stale, not the package. It is now a positive
and a negative check for both tag families (below).

**What the second run found:** `FAIL: cannot select cyan cloud glass`. Creative-mode placement does
not consume the item, so nine colours filled the nine hotbar slots and the tenth `give` landed in
the main inventory, where `select` does not look. The loop now clears the inventory before each
colour. Both are harness assumptions, not port defects; no upstream defect was found in this slice.

**A third harness assumption removed:** the launcher-built game already carries the package in
`horizon-native-mods/cloudglass/`, so passing `--dev-mod` as well loads the same id from two paths.
The script now passes `--dev-mod` only when the game does not carry the package (`DEV_MOD=1` forces
it), and `CONTROL=1` never does.

**`src/runtime.rs` moved by one test.** The migration record's "byte-identical `3458a54d…`" describes
the 2026-11-18 carry; this slice adds `the_carried_recipes_match_the_colour_registry`, so the file is
now SHA-256 `28785f9d8de0…` (164 entries, packed copy identical). Nothing in the carried model changed.

### Coverage — every family the jar carries (parity rule, 2026-11-20)

| Family (upstream) | Status | In-game evidence (phase / assertion) |
|---|---|---|
| 16 blocks, one state each | **tested** | *state bind*: 16/16 `setblock` + `ctl block` equal the bare id, and no `[` appears |
| neighbour interaction / connection states | **tested** (not applicable: one state, no connection property) | *neighbour stability*: alone → neighbour added (both read back) → neighbour removed, all equal the bare id; a `[...]` would fail |
| 16 block items | **tested** | *items*: 16/16 `/give` + `ctl inventory`; *placement*: 16/16 placed and read back |
| creative tab | **tested** | *tab*: the built `creative-inventory.json` lists all 16 |
| 16 loot tables (`dropSelf`) | **tested** | *drops*: all 16 mined with a plain pickaxe drop exactly 1 of themselves; `SELFTEST=1` inverts it and fails |
| 31 recipes (16 wool + glass → 4, 15 white + dye → 8) | **tested** | *recipes*: every one crafted in a table, output id **and** count asserted, grid empty after taking, output in the inventory; two stick controls stay empty; `RECIPE_SELFTEST=1` proves the count check can fail |
| `c:glass_blocks/*`, `c:dyes/*` tags | **tested** | *tags*: `#c:glass_blocks/colorless` matches glass and not a cloud glass block; `#c:dyes/light_blue` matches the dye and not red |
| no collision / no slowdown | **tested** | *walk*: cloud glass 8.59 vs air 8.59 blocks in 2 s, vanilla glass 1.20, cobweb 2.09 |
| client eye tint (`ClientTick.java:24-43`) | **tested** | *tint* (screenshot differential): cloud glass **at the eye** moves the frame's central 40 % from orange distance **221.8** (off) to **154.8**; vanilla glass at the eye stays **222.3**; a cloud glass block at the **feet** alone stays **242.6**, so the overlay reads the eye and not the feet. `TINT_SELFTEST=1` inverts the feet assertion and fails (`EXIT:1`) |
| beacon beam tint, note-block instrument | **not ported** (content schema has no field) | recorded in *Gaps* 2–3 |
| panes | **not ported** (upstream 1.1.0 has none) | recorded in *Gaps* 1 of the 0.1.0 record |

### Runs (all through `build-slot.sh`/`launcher-game.sh`, logs in `evidence/cloudglass-e2e/`)

| Run | Result | Log |
|---|---|---|
| default (`launcher-game.sh run cloudglass`) | **PASS + EXIT:0** — the full PASS line above | `e2e-launcher.log` |
| `COUNTERFACTUAL=1` | **PASS + EXIT:0** — vanilla glass drops nothing without silk, white wool drops itself, neither drops a Cloud Glass item; vanilla glass blocks the walk | `e2e-counterfactual.log` |
| `COUNTERFACTUAL=1 NEGATIVE=1` | **FAIL + EXIT:1**, as required — the false claim (vanilla glass drops cloud glass) does not hold | `e2e-negative.log` |
| `SELFTEST=1` | **FAIL + EXIT:1**, as required — `white cloud glass dropped 1, expected nothing` | `e2e-selftest.log` |
| `RECIPE_SELFTEST=1` | **PASS + EXIT:0** — the deliberately wrong expected count is rejected, so the output-count assertion is fail-capable, and the rest of the leg stays green | `e2e-recipe-selftest.log` |
| control (`CONTROL=1 GAME=$CONTROL_GAME`, same Nightly without the package) | **FAIL + EXIT:1**, as required — `x=0 reads 'minecraft:air', expected cloudglass:white_cloud_glass` | `e2e-control.log` |

`python3 ports/tools/check-e2e-logs.py cloudglass-e2e --strict` → **exit 0, 6/6 logs**
(`PASS` logs at `EXIT:0`, `FAIL` logs at `EXIT:1`).

### Ladder (0.2.1)

| Check | Result |
|---|---|
| `cargo test --offline` | **8 passed**, 0 failed (`evidence/cloudglass/sdk-test.log`) |
| `cargo clippy --all-targets --offline -- -D warnings` | `CLIPPY_EXIT:0`, 0 warnings |
| `cargo fmt --check` | `FMT_EXIT:0` |
| `cargo horizon-mod build` ×2 | exit 0, `cmp` identical, 55,220 B |
| `cargo horizon-mod check cloudglass.hmod` | `CHECK_EXIT:0`, 0.2.1, 55,220 B, SHA-256 `af0a220f…c5c` |
| `cargo horizon-mod fits cloudglass.hmod --build 0b14f8a` | `FITS_EXIT:0`, `0b14f8a  made for` |
| `verify-sdk-package.py cloudglass` | **1/1** |
| `check-skills.py --notes ports/cloudglass` | PASS |

**The new unit test is fail-capable.** `the_carried_recipes_match_the_colour_registry` compares the
31 carried recipe files against the model: with `red_cloud_glass.json` moved aside it failed
(`RED_EXIT:101`, "the carried recipe set moved"); the file was restored and `cmp`-verified identical
afterwards.

### Registry consequence

The mod is already merged, so this ships as a **new version of the existing entry**: keep the
published `[[versions]]` record for 0.2.0 and **add** 0.2.1 beside it (never replace the list). The
artifact to attach is `cloudglass.hmod`, **55,220 B**, SHA-256
`af0a220fda3d19b06fe3803d56cacdd84d0140f50687bf8084476dd5f8effc5c`.

Skills: superpowers/brainstorming,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

### Changelog for the resubmission

> Supersedes **#907**, closed because Horizon retired `.hnmod` (#17992). Changes: one flat
> SDK package with `api = "0.2"` and `[native]` pinned to `0b14f8a` / `e59da90`; the
> sixteen blocks, their models, textures, lang, loot, recipes, tags and licence notices now
> ship inside the package's own `assets/` and `data/` instead of a second embedded `.hmod`
> written from a `content_root` injection, so that injection and its `.horizon-cache` write
> are gone; `src/lib.rs` is the single `impl Hooks` (empty — this mod's behaviour is its
> content, and the client eye tint remains the recorded gap); `src/runtime.rs` and its 7
> tests are byte-identical to the retired bundle's. Version **0.2.0**.

## Slice 3 — the client eye overlay (2026-11-21, SDK `0a875da`)

**The slice, quoted from this file (gap 1, "Gaps after the migration").**

> 1. **The client eye overlay is still missing — and the SDK has moved the surface.** …
>    At `0b14f8a` the surface is different and explicitly documented: `Hooks::gui_layer_pre(host,
>    event)` with `event.layer`, `event.draw: &mut dyn DrawContext` (`fill`, `size`), and
>    `ClientViewHost::camera()` … a block read is `LevelsHost::level_block(level, pos)` and the
>    colour is already in `runtime::tint_for`. … So it is recorded, not faked: the next slice
>    implements the overlay and proves it with `tools/e2e.sh`'s tint phase.

**Why it fits the tier.** The row is `content`/`data`; the overlay is that tier's **client
half**, not a new mechanic: it is the render its blocks imply (`RegisterGuiLayersEvent`,
upstream `ClientTick.java:24-43`), one hook, no block entity, menu, AI, dimension or worldgen.
Nothing about the mod's tier changes; the sixteen blocks stay carried content.

**What upstream does, read from the repository at `cdfe025f`.** `ClientTick.onRegisterLayers`
does `event.registerAbove(VanillaGuiLayers.CAMERA_OVERLAYS, "cloudglass:screen_tint", …)`; the
layer returns unless a client player and level exist, takes
`BlockPos.containing(mc.player.getEyePosition())`, and if that block `instanceof CloudGlassBlock`
fills the whole GUI with `(0x80 << 24) | block.getTintRgb()`.

**Plan.**

1. The rule as unit tests: the overlay's ARGB is the dye diffuse colour at alpha `0x80`, and the
   eye block is the block containing the eye (`BlockPos.containing` floors each coordinate).
2. The in-game rule first, as a hard screenshot differential: cloud glass **only at the eye**
   tints; vanilla glass at the eye does not; cloud glass **only at the feet** does not (the
   block is read at the eye, not at the player); `TINT_SELFTEST=1` inverts the feet claim and
   must fail.
3. The red proof against the previous package (0.2.1, no hook).
4. The glue: `support::on_gui_layer_pre`, drawing beneath the first HUD layer — the crosshair
   in first person (upstream draws above the camera overlays and below the crosshair), the
   hotbar in the other camera modes, where vanilla draws no crosshair.
5. Re-pin to the working pin, bump, ladder, two identical builds, both `fits` runs, in-game legs.

**Red, quoted verbatim.**

- Unit (before `overlay_argb`/`block_at` existed) — `evidence/cloudglass/slice3/unit-red.log`:
  `error[E0432]: unresolved imports `super::block_at`, `super::overlay_argb`` …
  `error: could not compile `mod-cloudglass` (lib test) due to 1 previous error` (`exit 101`).
- In game, the **new** tint phase against the **previous 0.2.1 package** on its `0b14f8a` game —
  `evidence/cloudglass-e2e/e2e-red-previous-package.log`:
  `FAIL: cloud glass at the eye did not tint the frame (eye=233.0, off=222.3, needs > 30 closer
  to 0xF9801D)` + `EXIT:1`. The first attempt at this run measured nothing because `ctl wait`'s
  JSON leaked into the captured mean (`mean off: {"ok":true,"ticks":4417}`); the helper now
  silences every `ctl` call, and that broken-red log was replaced, not kept as proof.

**Implementation.**

| File | Role |
|---|---|
| `src/runtime.rs` | `OVERLAY_ALPHA` (0x80), `overlay_argb` (alpha + `tint_for`), `block_at` (`BlockPos.containing`); two new tests, **10 total** |
| `src/support.rs` | `on_gui_layer_pre`: the layer choice, `local_player` → `entity_eye_position` → `player.level` → `level.block` → `overlay_argb` → `draw.fill` |
| `src/lib.rs` | the one `impl Hooks` now answers `gui_layer_pre` (`Flow::Continue`), delegating to `support` |

The eye is read through **`EntityRef::eye_position`** (`Entity.getEyePosition`), not through
`ClientViewHost::camera()`: the camera is detached in third person while upstream keys on the
player's eye in every mode, and this avoids the `0b14f8a`-era doubt about the camera during the
HUD pass entirely.

**Re-pin and SDK.** `[native]` moved `0b14f8a` → **`0a875da91dbb0fdcb7ba8c42c11341aa229af51a`**
(mixins unchanged `e59da909…`), version **0.2.2**. Repinning does **not** refresh `.horizon/sdk`
(trap): `.horizon/sdk` was deleted before the first build and `cargo horizon-mod build` fetched
and printed `SDK 0a875da (build 0a875da91…51a) in ./.horizon/sdk`.

**Ladder** (all in `ports/tools/build-slot.sh` leases, `CARGO_INCREMENTAL=0`, `BUILD_LOCAL=1`
because this port has no staged tree for the runner to `cd` into):

| Check | Result | Evidence |
|---|---|---|
| `cargo test --offline` | **10 passed**, 0 failed | `evidence/cloudglass/sdk-test.log` |
| `cargo clippy --all-targets --offline -- -D warnings` | `CLIPPY_EXIT:0`, 0 warnings | `sdk-clippy.log` |
| `cargo fmt --check` | `FMT_EXIT:0` (after one `cargo fmt` — the new asserts were too long) | `sdk-fmt.log` |
| `rm -f Cargo.lock && cargo horizon-mod build` ×2 | exit 0 both, `cmp` **identical**, **59,244 B**, `bc86c31e…6f06` | `sdk-build.log`, `sdk-build-second.log` |
| `cargo horizon-mod check cloudglass.hmod` | `cloudglass 0.2.2 (native-mod, format native-1/0a875da91…/e59da909…, for 26.3)`, `CHECK_EXIT:0` | `sdk-check.log` |
| `cargo horizon-mod fits cloudglass.hmod --build 0a875da` | `0a875da  made for`, `FITS_EXIT:0` | `fits-0a875da.log` |
| `cargo horizon-mod fits cloudglass.hmod --build 0b14f8a` (a different build) | `0b14f8a  fits`, `FITS_EXIT:0` | `fits-0b14f8a.log` |
| `verify-sdk-package.py cloudglass` | **1/1** | `slice3/verify-sdk-package.log` |
| package | 165 entries, version 0.2.2, **no `Cargo.lock`**, `uses.json` names `hook:gui_layer_pre` | `unzip -l` |

**In-game legs** (`launcher-game.sh build cloudglass` printed `Compiling cloudglass (1 of 1)`
and exported `native-0a875da-0ab71aebfa5a`; every run through `build-slot.sh run --step e2e`,
offscreen, log ending `EXIT:<status>`):

| Run | Result | Log |
|---|---|---|
| default | **PASS + EXIT:0** — the full content leg plus the tint: off **221.8**, vanilla glass **222.3**, cloud glass at the eye **154.8**, cloud glass at the feet **242.6** | `e2e-launcher-0.2.2.log` |
| `COUNTERFACTUAL=1` | **PASS + EXIT:0** — vanilla loot/walk differentials unchanged, glass walking stops at 1.20 | `e2e-counterfactual-0.2.2.log` |
| `SELFTEST=1` | **FAIL + EXIT:1** by design (`white cloud glass dropped 1, expected nothing`) | `e2e-selftest-0.2.2.log` |
| `TINT_SELFTEST=1` | **FAIL + EXIT:1** by design (`a block at the feet did not tint … this MUST fail`), while the same run's eye case still measures **150.6** vs off **220.8** | `e2e-tint-selftest-0.2.2.log` |
| `CONTROL=1 GAME=$CONTROL_GAME` | **FAIL + EXIT:1** by design (`x=0 reads 'minecraft:air'`) | `e2e-control-0.2.2.log` |
| the new phase against the previous 0.2.1 package | **FAIL + EXIT:1** — the red proof | `e2e-red-previous-package.log` |

`python3 ports/tools/check-e2e-logs.py cloudglass-e2e --strict` → **exit 0, 12/12 logs**.

**Delivered artifact.** `ports/cloudglass/cloudglass.hmod`, **59,244 B**, SHA-256
`bc86c31e60c7f540329ed01dbf3bf03c2a920b822084ba3763e59780e9fc6f06`, version **0.2.2**,
`native-1/0a875da91dbb0fdcb7ba8c42c11341aa229af51a/e59da9094f0c2fdda6c627fe9eff22dec6a906f0`,
**165 entries**, no packed `Cargo.lock`, `src/runtime.rs` packed byte-identical
(`d2f0b1b9…`).

**Deviations recorded (not defects).**

1. **Layer choice.** Upstream's layer sits above `VanillaGuiLayers.CAMERA_OVERLAYS`, below the
   crosshair. The SDK's HUD layers are the ones `gui_layer_pre` names; the overlay draws in
   `minecraft:crosshair` in first person (the same paint position) and in `minecraft:hotbar` in
   the other camera modes, because vanilla only draws a crosshair in first person
   (`game.rs:8120`) and the hotbar is the next layer that always draws with the HUD. Under F1
   no HUD layer fires, and upstream's `RenderGuiEvent` path is hidden under F1 too.
2. **The 3D debug crosshair (F3+B style `debug_crosshair`) skips the crosshair layer**, so in
   first person with that debug option on the tint is absent; no player-facing setting besides
   debug reaches it.
3. The overlay is a flat fill, as upstream's `graphics.fill` is; there is no gradient or
   texture.

**Upstream defects fixed:** none found in this slice — the eye-block predicate, the alpha and
the colour are internally consistent with the data and the block class.

Skills: superpowers/using-superpowers,brainstorming,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

### Next slice (proposal)

No remaining family in this port's gap list is implementable at this pin except the two
cosmetic content-schema gaps already recorded (beacon beam tint, note-block instrument); both
are `blocked(content-schema)` by design (`Gaps` 2–3), not work. The next slice for this port
would be a **confirmation re-run** at the next pin if a Nightly introduces a content field for
either; otherwise the port is complete.

## Slice 4 — re-cut at `7ec3f5b`, beacon beam tint + note-block hat (2026-12-16, version 0.2.3)

**Gate (first, quoted).** Scoped goal source, notes tail verbatim: *"No remaining family in
this port's gap list is implementable at this pin except the two cosmetic content-schema gaps
already recorded (beacon beam tint, note-block instrument); both are `blocked(content-schema)`
by design (`Gaps` 2–3), not work. The next slice for this port would be a **confirmation
re-run** at the next pin if a Nightly introduces a content field for either; otherwise the
port is complete."* Licence: MIT rank 0 (`licence-gate.py` exit 0 dispatchable;
`dispatch-gate.py` exit 0: OURS on main, publish an **Update**, never an Add; main entry
versions 0.2.0/0.2.1/0.2.2 via `gh api`, so 0.2.3 was verified unused). Manifest named retired
pin `0a875da…` (delivered 0.2.2: 59,244 B, `bc86c31e…`) → re-cut at
`7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins `e59da909…`, bump 0.2.2 → **0.2.3** (manual
pin flips; no repin tool run). Author repo `AdLf0208/cloud_glass` exists (Tier G hosted).
Resume-check: no prior `7ec3f5b` hosted run for this port; old e2e logs were `0a875da`-era.

**Re-gate at `7ec3f5b`.** The content schema still has no instrument/beacon field
(`BlockProperties` in `horizon-mod-package/src/content.rs:131` has no instrument), but the
native surface now expresses both: `Hooks::note_block_play` carries a mutable
`instrument: &mut NoteInstrument` (Hat variant), and `BlockPart::beacon_color_multiplier`
(scope=block, `color: &mut Option<u32>`) answers the beam colour per block on both sides.
So both tail gaps are landed as native glue over the pure runtime, not content fields.

**Per-part verdicts.**

- **Beacon beam tint — landed and proven in game.** `runtime::beacon_color` (= `tint_for`,
  upstream `BeaconBeamBlock.getColor()` = dye diffuse) + `CloudGlassPart` attached to all 16
  blocks in `register`. E2E screenshot differential (beam column *above* the tint block):
  orange cloud glass red-minus-blue **57.7** vs vanilla glass **-12.7** and air **-11.9**
  (run 49686291110). Vision read-open: orange beam above orange block; white beam through
  vanilla glass. Red run 49666145638 showed the white beam above the orange block (no part).
- **Note-block hat — landed; play path proven in game, instrument identity
  `blocked(ctl-sound-observation)`.** `runtime::is_cloud_glass` + `note_block_play` hook sets
  `NoteInstrument::Hat` when the block below the note block is a cloud glass block. Unit
  tests pin the mapping (12 tests, was 10). In game: tune-click cycles the note 0→1 through
  `note_play` (the call that carries the hook) on cloud glass and on the stone control
  (`instrument=harp,note=1` / `instrument=basedrum,note=1` reply states). No ctl readout
  names a played sound, and `ctl block` exposes only the bare id for the sculk sensor, so
  the hat *sound* identity is unit-proven only. Recorded deviation: the note block *state*
  still shows the template-derived instrument (harp over cloud glass) because the facts row
  has no content override at this pin; the played sound is the hook's hat.

**TDD.** Red hosted run 49666145638: fmt diff + e2e `EXIT:1` at the note phase, beacon frame
visually white above the block (metric confounded by the block in frame; crop then moved
above the block). Two further hosted iterations fixed the beacon framing (re-aim per shot;
tp+fall pitch race) and the note trigger (pin never plays on punch; tune-interact does).
Baseline intact: 10 unit tests before, 12 after; every prior e2e phase green in the final run.

**Hosted acceptance (run 49686291110, `ROUTE_DECISION backend=github kind=full`;
auto-route chose Circle first per the 2026-12-16 spend-Circle-first rule, Circle dispatch
answered HTTP 403, so `GHSLICE_BACKEND=github` override was used and quoted).** Ladder:
fmt `EXIT:0`, unit **12 passed** `EXIT:0`, clippy `EXIT:0`; package build `EXIT:0`
(portable). E2E default **PASS + EXIT:0** (all prior phases + beacon + note above, tint
150.8 vs off 219.5); inverted SELFTEST leg **FAIL + EXIT:1** (`white cloud glass dropped 1,
expected nothing`). Screenshots exported (`e2e-shots-49686291110`): read-open verdicts match
the parsed metrics (orange beam, orange eye overlay); sha256 manifest kept in
`evidence/cloudglass-topup/shots-49686291110-manifest.txt`, PNGs deleted locally.

**Package duty.** `cargo horizon-mod build` ×2 byte-identical (`cmp`), deployed to port root:
**62,342 B**, SHA-256 `8b21c75aa48eaf5dd76f8948758ca5cfe48c53d43315026e1b3c4e6ce3dbc9e8`,
version **0.2.3** inside, `native-1/7ec3f5b46c…/e59da909…`, `cargo horizon-mod check` green.

**Coverage updates (supersede slice-2 rows).**

| Family | Status |
|---|---|
| beacon beam tint (`BeaconBeamBlock.getColor`) | **tested** — *beacon beam* screenshot differential (orange 57.7 vs glass -12.7, air -11.9 R-B) |
| note-block instrument (`instrument(HAT)`) | **tested (play path) + blocked(ctl-sound-observation)** — tune/play cycles on cloud + stone; hat value unit-pinned; state display deviation recorded |

Skills: superpowers/using-superpowers,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

### Changelog for 0.2.3

> Re-cut at Horizon `7ec3f5b` (released launcher 0.2.110). The two cosmetic gaps left from
> slice 3 are now landed as native glue: every cloud glass block tints a beacon beam with its
> dye colour (`beacon_color_multiplier` part, screenshot-proven), and a note block standing
> on cloud glass plays the hat via `note_block_play` (play path proven in game; the hat value
> is unit-proven, as no ctl readout names a played sound). Version 0.2.3.

### Next slice (proposal)

No family remains except the note-block *state* display: the state still derives its
instrument from the template facts (`harp` over cloud glass) because `BlockProperties` has
no instrument field at `7ec3f5b`. Next slice: a confirmation re-run if a Nightly adds an
`instrument` content field — assert via `ctl block`/`interact` reply state
`instrument=hat,note=1` over `cloudglass:orange_cloud_glass` (today it reads `harp`); the
played sound already matches upstream, so that slice is display-only. Otherwise complete.

## Slice 5 - top-up audit at `7ec3f5b` (2026-12-16): no workable family, audit-close

**Gate (first, before any edit).** Scoped goal source, this file's tail `## Next slice`
verbatim: *"No family remains except the note-block *state* display: the state still derives its
instrument from the template facts (`harp` over cloud glass) because `BlockProperties` has no
instrument field at `7ec3f5b`. Next slice: a confirmation re-run if a Nightly adds an
`instrument` content field - assert via `ctl block`/`interact` reply state `instrument=hat,note=1`
over `cloudglass:orange_cloud_glass` (today it reads `harp`); the played sound already matches
upstream, so that slice is display-only. Otherwise complete."*

**Re-gate of that row at `7ec3f5b` (grep cites).**

- `ports/_shared/pins/horizon-7ec3f5b/crates/horizon-mod-package/src/content.rs:131`
  `BlockProperties` declares `hardness, explosion_resistance, light, dynamic_light,
  requires_tool, friction, map_color, sounds, random_ticks, render_shape, push_reaction,
  occludes, destroy_overlay` - `grep -c instrument` = **0**: no content field for the note-block
  state, so the row is `blocked(content-schema)` exactly as recorded.
- `horizon-mod-vocab/src/hooks/native_note_block_change.rs`: `note_block_change` carries
  `new_note: &mut i32` (0-24) and `cancel` only - it cannot set the instrument either.
- Next Gaps/coverage rows, re-gated:
  - **Map colour not visually checked** (Gaps 5): `block_state_map_color` exists as a host read
    (`horizon-mod-vocab/src/host/block_states.rs:158`) but `horizon-ctl`'s `block` command
    returns only `{"ok":true,"block":<state text>}` (`horizon-client/src/game/runtime/
    blockctl.rs:107`), so there is no in-game readout; proving it needs a map-screen harness,
    not a pin surface. The declaration data itself is carried and unit-pinned.
  - **No title-style creative-tab insertion** (Gaps 6): `build_creative_mode_tab_contents`
    (`horizon-mod-vocab/src/hooks/build_creative_mode_tab_contents.rs`) adds stacks to
    **existing** tabs; it cannot create a tab or reorder the tab list, so upstream's
    `inserted before CreativeModeTabs.SPAWN_EGGS` position stays inexpressible.
  - **`c:` tags command visibility** (Gaps 4): already tested in Slice 2 - the pin now resolves
    the content `c:` tags in `/execute if block|items` and both tag families have positive and
    negative checks (coverage row *tags: tested*).
- **Licence:** `licence-gate.py cloudglass` -> `cloudglass: MIT  status=ported -> dispatchable`,
  `LICENCE_EXIT:0` (MIT, rank 0).
- **Dispatch:** `dispatch-gate.py cloudglass` -> `cloudglass: licence -> MIT: ok` /
  `cloudglass: registry -> OURS on main (status=ported): publish an Update, never an Add`,
  `DISPATCH_EXIT:0`. `precheck-mod.py cloudglass` exits **3** (already ported - continuation
  only).
- **Manifest/package re-measured:** `horizon-mod.toml` `version = "0.2.3"`, `[native] horizon =
  7ec3f5b46c2cd06bff377e8080bffef3e7edff19`, `mixins = e59da909...` (already the campaign pin -
  **no re-cut**); `cloudglass.hmod` **62,342 B**, SHA-256
  `8b21c75aa48eaf5dd76f8948758ca5cfe48c53d43315026e1b3c4e6ce3dbc9e8`.
- **Merge state:** registry `main` entry head is **0.2.3** (ours, `kind = "native-mod"`,
  `owners = ["AdLf0208"]`, `source = https://github.com/AdLf0208/cloud_glass`); PR **#2446**
  `Update cloudglass 0.2.3` is **MERGED** (2026-12-16T01:32:56Z); `gh pr list --search
  cloudglass --state open` -> `[]`. Next patch 0.2.4 is unused, but nothing bumps.
- **Author repo:** `AdLf0208/cloud_glass` exists (`main` 98329af). `test/github-actions-
  cloudglass` (ed4aa1a, `[skip ci]`) carries `.circleci/config.yml` (the current
  `template-circle.yml`, mod-substituted), `README.md`, `RECEIPT.md` and `notes.md`;
  `CONTENT.md` is **absent** - `gh-slice.sh prepare` copies only `Cargo.toml horizon-mod.toml
  src assets data tools .cargo`, and a slice never pushes `main`, so it is recorded for the
  orchestrator's next push rather than invented here.
- **Resume-check:** standing green hosted run **49686291110** (`ROUTE_DECISION backend=github
  kind=full`, override after a Circle dispatch answered HTTP 403) already proved the 0.2.3
  bytes: ladder green, e2e `PASS` + `EXIT:0`, inverted SELFTEST `FAIL` + `EXIT:1`. Adopted, not
  re-run - identical bytes would only redo verified work.

**Per-part verdicts.**

| row | pin surface | verdict |
|---|---|---|
| note-block state instrument | `BlockProperties` has no `instrument`; `note_block_change` only sets `new_note` | `blocked(content-schema)` - unchanged |
| map colour (visual) | host read exists, no `horizon-ctl` readout | `blocked(no-ctl-map-readout)` - harness gap, declaration data carried |
| creative-tab order | `build_creative_mode_tab_contents` adds stacks only | `blocked(content-tab-order)` - pin cannot reorder tabs |
| beacon beam tint / note play path | landed in Slice 4 | no work |

**No version was made.** The package is unchanged and 0.2.3 stays delivered (the evidence-only
ruling: an audit-close is not a version). Gates on the unchanged bytes: `check-slice.py
cloudglass --strict` -> `ok ... problems=0`; `check-e2e-logs.py cloudglass --strict` -> `logs=10
ok=10 missing-exit=0 bad-exit=0`; `verify-sdk-package.py cloudglass` -> `1/1 package(s)
verified` (its log names are historical: `sdk-test.log` shows 10 tests and `fits-0a875da.log`
the retired pin, while the current runtime suite is 12 per Slice 4).

Visual: headless (no new e2e leg was dispatched in this audit-close slice: the adopted standing run 49686291110's frames were verified and deleted in Slice 4, and no offscreen capture exists without a new run of identical bytes), no frames, no visual claim

CI: backend=github (adopted standing run 49686291110; ROUTE_DECISION backend=github kind=full override=--backend); first tried circle -> failed: Circle dispatch answered HTTP 403 on the spend-Circle-first auto-route; fallback github

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

### Next slice (proposal)

No workable family remains. The only open row is the note-block *state* display, and it is
`blocked(content-schema)`: `BlockProperties` at `7ec3f5b` has no `instrument` field
(`content.rs:131`) and `note_block_change` cannot set it. Tier fit if a Nightly adds the field:
`data` tier, display-only. The concrete assertion would be a `ctl block`/`interact` reply
reading `instrument=hat,note=1` over `cloudglass:orange_cloud_glass` (today it reads `harp`),
with the played sound already matching upstream. Otherwise this port is complete.

## Slice 6 - top-up re-audit at `7ec3f5b` (2026-12-19): still `blocked(content-schema)`, and the upstream tip now has the field

**Gate (first, before any edit).** Scoped goal source, this file's tail `## Next slice` at
dispatch: *"No workable family remains. The only open row is the note-block state display, and
it is `blocked(content-schema)`: `BlockProperties` at `7ec3f5b` has no `instrument` field
(`content.rs:131`) and `note_block_change` cannot set it. … Otherwise this port is complete."*

- **Licence:** `licence-gate.py cloudglass` -> `cloudglass: MIT  status=ported -> dispatchable`,
  `LICENCE_EXIT:0` (MIT, rank 0).
- **Dispatch:** `dispatch-gate.py cloudglass` -> `cloudglass: licence -> MIT: ok` /
  `cloudglass: registry -> OURS on main (status=ported): publish an Update, never an Add`,
  `DISPATCH_EXIT:0`.
- **Registry / PR state:** `mods/cloudglass.toml` on `horizon-rust/horizon-mods` `main` heads at
  version **0.2.3** (ours, `kind = "native-mod"`, `owners = ["AdLf0208"]`,
  `source = https://github.com/AdLf0208/cloud_glass`); PR **#2446** `Update cloudglass 0.2.3` is
  **MERGED** (`gh pr view`: 2026-12-16T01:32:56Z); `gh pr list --state open --search cloudglass`
  -> `[]`. Author repo `AdLf0208/cloud_glass`: `main` 98329af,
  `test/github-actions-cloudglass` ed4aa1a. Next patch 0.2.4 is unused; nothing bumps.
- **Manifest / package re-measured:** `horizon-mod.toml` `version = "0.2.3"`,
  `[native] horizon = 7ec3f5b46c…`, `mixins = e59da909…`; `cloudglass.hmod` **62,342 B**, SHA-256
  `8b21c75aa48eaf5dd76f8948758ca5cfe48c53d43315026e1b3c4e6ce3dbc9e8` (matches the gate).
- **Jar census re-derived:** `CloudGlass-1.21.1-1.1.0.jar` (licence-cache) -> **208 files**, 92
  under `assets/cloudglass`; the sixteen blocks and their recipes/loot/lang are the whole carried
  set (no panes), as recorded in `FINDINGS.md` (upstream has `instrument(NoteBlockInstrument.HAT)`).

**Re-gate of the row at `7ec3f5b` (exact symbol greps).**

- `ports/_shared/pins/horizon-7ec3f5b/crates/horizon-mod-package/src/content.rs:131`
  `BlockProperties` declares hardness, explosion_resistance, light, dynamic_light, requires_tool,
  friction, map_color, sounds, random_ticks, render_shape, push_reaction, occludes and
  destroy_overlay - `grep -c -i instrument` = **0**: no content field overrides the
  template-derived note-block instrument.
- `crates/horizon-mod-vocab/src/hooks/native_note_block_change.rs`: `NoteBlockChangeEvent` carries
  `context`, `new_note: i32` and `cancelled` only - it cannot set the instrument.
- `crates/horizon-world/src/level/shapes.rs:1242-1259` `note_block_instrument` reads
  `facts(below_state).instrument` (and the above state for top instruments) and writes the note
  block's `instrument` property: the state display is the block below's facts row.
- The `BlockPart` surface in this SDK (`api/crates/horizon-mod-vocab/generated/mod_api_generated.rs:9500`)
  answers `explosion_resistance_is_pure`, `neighbor_changed`, `random_tick` (plus the stamped
  beacon part) - no instrument answer. `note_block_play`'s mutable `instrument` is the played
  sound, not the state.

**Pin watch (read-only; informs the next ruling, changes nothing here).**
`check-pin-updates.py`: `PIN MOVED: 1661 commit(s) ahead` (`horizon latest 66f5deab32b8`,
`mixins latest 4b21053b4915`). Reading `content.rs` at that commit (raw.githubusercontent,
read-only) shows `BlockProperties.instrument: Option<NoteInstrument>` at tip lines 188-190
(serde `SCREAMING_SNAKE_CASE`, so `"hat"` is `HAT`). The row is unblockable by a **pin move**,
which is an owner ruling (repin audit first); this slice stays at `7ec3f5b` and records it.
Evidence: `../_shared/evidence/cloudglass-topup/tip-66f5deab-instrument.txt`.

**Per-part verdicts (coverage table: no row changed).**

| row | pin surface at `7ec3f5b` | verdict |
|---|---|---|
| note-block state instrument | `BlockProperties` has no `instrument`; `NoteBlockChangeEvent` sets `new_note`/cancel only | `blocked(content-schema)` - unchanged |
| note-block played sound | `note_block_play` mutable `NoteInstrument`; the hook sets Hat | landed (Slice 4), no work |
| beacon beam tint | `BlockPart::beacon_color_multiplier` | landed (Slice 4), no work |
| map colour (visual) | host read exists, no `horizon-ctl` map readout | `blocked(no-ctl-map-readout)` - unchanged |
| creative-tab order | `build_creative_mode_tab_contents` adds stacks only | `blocked(content-tab-order)` - unchanged |

**No version was made.** No product byte changed, so 0.2.3 stays delivered (an audit-close is not
a version). No hosted run was dispatched: the standing green run **49686291110** already proves
these bytes, and re-running identical bytes would redo verified work. Its recorded lines:
fmt `EXIT:0`, clippy `EXIT:0`, unit **12 passed** `EXIT:0`, package build `EXIT:0`, e2e
**PASS + `EXIT:0`**, inverted SELFTEST **FAIL + `EXIT:1`** (`white cloud glass dropped 1,
expected nothing`). The shipped `README.md` (inside the package) still says 0.2.2 in its Contents
table - stale text, no behaviour; it is a packed file, so correcting it belongs to the next
product slice that rebuilds, not to this evidence-only one.

**Gates on the unchanged bytes.**

| gate | result |
|---|---|
| `check-slice.py cloudglass --strict` | `ok cloudglass: pin, ladder, both verdicts, notes`; `problems=0` |
| `check-e2e-logs.py cloudglass --strict` | `logs=10 ok=10 missing-exit=0 bad-exit=0` |
| `check-skills.py --notes ports/cloudglass --strict` | PASS |
| `verify-sdk-package.py cloudglass` | `1/1 package(s) verified` (its log names are historical: `sdk-test.log` shows 10 tests and `fits-0a875da.log` the retired pin; the current runtime suite is 12 per Slice 4) |

Visual: headless (no new e2e leg was dispatched in this audit-close slice: the adopted standing run 49686291110's frames were verified and deleted in Slice 4, and no offscreen capture exists without a new run of identical bytes), no frames, no visual claim

CI: backend=github (adopted standing run 49686291110; ROUTE_DECISION backend=github kind=full override=--backend); first tried circle -> failed: Circle dispatch answered HTTP 403 on the spend-Circle-first auto-route; fallback github

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-port

### Next slice (proposal)

The note-block *state* display is the last open row and now has a concrete unblock path: a
**pin move**. At `7ec3f5b` it stays `blocked(content-schema)` (no `instrument` in
`BlockProperties`; no hook writes the note block's `instrument` state). Upstream tip
`66f5deab32b8` carries `BlockProperties.instrument: Option<NoteInstrument>`
(`content.rs:188-190`), so after an owner pin ruling and its repin audit the display-only slice
is: add `"instrument": "hat"` to the sixteen block declarations
(`data/cloudglass/horizon/block/*.json`), assert in game via `ctl block` (or the note-block
interact reply) that a note block on `cloudglass:orange_cloud_glass` reads
`instrument=hat,note=1` (today `harp`), keep the played-hat hook phase green, bump the version
and rebuild the package hosted. Tier `data`, display-only; otherwise the port is complete.

## Slice 7 - top-up re-dispatch at `7ec3f5b` (2026-12-19): pin-gated, `blocked(content-schema)`, no version

**Gate (first, before any edit).** The dispatch asks for the note-block *state* display, whose
only unblock is a pin move. The campaign pin is still **`7ec3f5b`** (`AGENTS.md` campaign pin,
`ARCHITECTURE.md` §5, `var/autopilot/NEXT.md`); no owner pin ruling to the upstream tip exists in
the tree and no repin audit for it was run, so no pin move is licensed in this slice.

- Licence: `licence-gate.py cloudglass` -> `cloudglass: MIT  status=ported -> dispatchable`, `LICENCE_EXIT:0` (MIT, rank 0).
- Dispatch: `dispatch-gate.py cloudglass` -> `cloudglass: licence -> MIT: ok` / `cloudglass: registry -> OURS on main (status=ported): publish an Update, never an Add`, `DISPATCH_EXIT:0`; `precheck-mod.py cloudglass` -> `PRECHECK_EXIT:3` (continue, do not scaffold).
- Registry / PR state: `mods/cloudglass.toml` on `main` heads at **0.2.3** (ours, `kind = "native-mod"`, `owners = ["AdLf0208"]`, `source = https://github.com/AdLf0208/cloud_glass`); PR **#2446** `Update cloudglass 0.2.3` is **MERGED** (2026-12-16T01:32:56Z); `gh pr list --state open --search cloudglass` -> `[]`.
- Manifest `version = "0.2.3"`, `[native] horizon = 7ec3f5b…`, `mixins = e59da909…`; delivered `cloudglass.hmod` **62,342 B**, SHA-256 `8b21c75a…c9e8` (matches `main`).
- Jar census: `CloudGlass-1.21.1-1.1.0.jar` -> 208 files, 92 under `assets/cloudglass` (no panes; upstream sets `NoteBlockInstrument.HAT`).

**The row, re-gated at `7ec3f5b` (exact symbols).**

- `crates/horizon-mod-package/src/content.rs:131` `pub struct BlockProperties` - `grep -c -i instrument` = **0**. The struct is `#[serde(deny_unknown_fields)]` (line 130), so adding `"instrument": "hat"` at this pin would make the content root **refuse** the declaration, not silently ignore it.
- `crates/horizon-mod-vocab/src/hooks/note_block_play.rs:25` - `instrument: &mut NoteInstrument` is the **played sound**; it does not write the note block's state.
- `crates/horizon-mod-vocab/src/hooks/native_note_block_change.rs` - `note_block_change` carries `new_note` (0-24) and cancel only.
- `crates/horizon-world/src/level/shapes.rs:1242` `note_block_instrument` reads `facts(below_state).instrument`; the state display is the block below's facts row.
- No `BlockPart` method answers instrument (`grep -rn 'fn .*instrument' crates/horizon-mod-vocab/src` -> none).

Verdict: **`blocked(content-schema)`** at the campaign pin. The unblock is a pin move (owner
ruling + repin audit), which this dispatch does not carry. No product byte could change.

**Pin watch (read-only).** `check-pin-updates.py` -> `PIN MOVED: 1664 commit(s) ahead` (horizon
latest `66f5deab32b8`, mixins latest `4b21053b4915`). At the tip `BlockProperties.instrument:
Option<NoteInstrument>` exists (`content.rs:188-190`), serde `SCREAMING_SNAKE_CASE`, so the
declaration spelling at the tip is `"HAT"` - the dispatch text says `"hat"`, so the exact spelling
must be re-verified at the adopted pin. Evidence:
`../_shared/evidence/cloudglass-topup/tip-66f5deab-instrument.txt`.

**Coverage (no row changed from Slice 6).**

| row | pin surface at `7ec3f5b` | verdict |
|---|---|---|
| note-block state instrument | `BlockProperties` has no `instrument`; `note_block_change` sets `new_note`/cancel only | `blocked(content-schema)` - unchanged |
| note-block played sound | `note_block_play` mutable `NoteInstrument`; the hook sets Hat | landed (Slice 4), no work |
| beacon beam tint | `BlockPart::beacon_color_multiplier` | landed (Slice 4), no work |

**Runs (adopted standing run, no new dispatch).** Run **49686291110** on
`test/github-actions-cloudglass`, `ROUTE_DECISION backend=github kind=full`: fmt `EXIT:0`,
clippy `EXIT:0` (0 warnings), unit **12 passed** `EXIT:0`, package build `EXIT:0`, e2e
**PASS + `EXIT:0`**, inverted SELFTEST **FAIL + `EXIT:1`** (`white cloud glass dropped 1,
expected nothing`). The e2e PASS line records `instrument=harp,note=1` over orange cloud glass
(stone control `basedrum`). No red/green pair was run: no product byte changed, and re-running
identical bytes would redo verified work.

**Package.** Unchanged and delivered: **62,342 B**, SHA-256
`8b21c75aa48eaf5dd76f8948758ca5cfe48c53d43315026e1b3c4e6ce3dbc9e8`, version 0.2.3,
`native-1/7ec3f5b…/e59da909…`.

**Final gates on the unchanged bytes (all exit 0).** `check-slice.py cloudglass --strict` ->
`problems=0`; `check-e2e-logs.py cloudglass --strict` -> `logs=10 ok=10 missing-exit=0
bad-exit=0`; `check-skills.py --notes ports/cloudglass --strict` -> PASS;
`check-skills.py --vision`/`--ci ports/cloudglass/notes.md` -> PASS;
`verify-sdk-package.py cloudglass` -> `1/1` (its log names are historical: `sdk-test.log`
shows 10 tests and `fits-0a875da.log` the retired pin; the current suite is 12 per Slice 4).

Visual: headless (no new e2e leg was dispatched: the pin has no instrument field, so no product byte could change; offscreen frames cannot be produced without a new run of identical bytes, and the standing run 49686291110's frames were verified and deleted in Slice 4), no frames, no visual claim

CI: backend=github (adopted standing run 49686291110; ROUTE_DECISION backend=github kind=full override=--backend); first tried circle -> failed: Circle dispatch answered HTTP 403 on the spend-Circle-first auto-route; fallback github

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices,rust-review

### Next slice (proposal)

The note-block *state* display stays `blocked(content-schema)` until a **pin move** (owner
ruling + repin audit). Once the pin is adopted, the display-only slice is: add the instrument
field to the sixteen declarations (`data/cloudglass/horizon/block/*.json`, exact key/value
spelling re-verified at that pin), bump 0.2.3 -> 0.2.4, rebuild hosted, and assert in game that
after a tune-click on a note block placed on `cloudglass:orange_cloud_glass`, the interact reply's
`.block.state` reads `minecraft:note_block[instrument=hat,note=1,powered=false]` (today
`instrument=harp,note=1`) while the stone control stays `instrument=basedrum,note=1`, and keep
the played-hat phase green. Also fix the packed README's stale 0.2.2 Contents row in that same
rebuild. Tier `data`; otherwise the port is complete.

## Slice 8 - top-up re-dispatch at `7ec3f5b` (2026-12-22): still pin-gated, `blocked(content-schema)`, no version

**Gate (first, before any edit).** The dispatch asks for the note-block *state* display, whose only unblock is a **pin move** (owner ruling + repin audit) - the brief says so itself. The campaign pin is still **`7ec3f5b`** (`AGENTS.md` campaign pin, `ARCHITECTURE.md` §5, `var/autopilot/NEXT.md`); no owner pin ruling to the upstream tip exists in the tree and no repin audit for it was run, so no pin move is licensed in this slice.

- Licence: `licence-gate.py cloudglass` -> `cloudglass: MIT  status=ported -> dispatchable`, `LICENCE_EXIT:0` (MIT, rank 0).
- Dispatch: `dispatch-gate.py cloudglass` -> `cloudglass: licence -> MIT: ok` / `cloudglass: registry -> OURS on main (status=ported): publish an Update, never an Add`, `DISPATCH_EXIT:0`; `precheck-mod.py cloudglass` -> `PRECHECK_EXIT:3` (already ported - continuation only).
- Registry / PR state: `mods/cloudglass.toml` on `horizon-rust/horizon-mods` `main` heads at **0.2.3** (ours, `kind = "native-mod"`, `owners = ["AdLf0208"]`, `source = https://github.com/AdLf0208/cloud_glass`; the entry's version list is 0.2.3/0.2.0/0.2.1/0.2.2); PR **#2446** `Update cloudglass 0.2.3` is **MERGED** (`gh pr view`: 2026-12-16T01:32:56Z); `gh pr list --state open --search cloudglass` -> `[]`. Next patch 0.2.4 is unused; nothing bumps.
- Manifest / package re-measured: `horizon-mod.toml` `version = "0.2.3"`, `[native] horizon = 7ec3f5b46c…`, `mixins = e59da909…`; `cloudglass.hmod` **62,342 B**, SHA-256 `8b21c75aa48eaf5dd76f8948758ca5cfe48c53d43315026e1b3c4e6ce3dbc9e8` (matches the brief's gate and `main`).
- Jar census re-derived: `CloudGlass-1.21.1-1.1.0.jar` (`ports/_shared/licence-cache/`) -> **208 files**, 92 under `assets/cloudglass`; the sixteen blocks and their recipes/loot/lang are the whole carried set (no panes), as `FINDINGS.md` records (upstream sets `instrument(NoteBlockInstrument.HAT)`).

**The row, re-gated at `7ec3f5b` (exact symbol greps).**

- `ports/_shared/pins/horizon-7ec3f5b/crates/horizon-mod-package/src/content.rs:131` `pub struct BlockProperties` - line 130 is `#[serde(deny_unknown_fields)]`, and `grep -c -i instrument` = **0**: no content field overrides the template-derived note-block instrument; a declaration carrying `"instrument"` would be **refused**, not ignored.
- `crates/horizon-mod-vocab/src/hooks/note_block_play.rs:25` - `instrument: &mut NoteInstrument` is the **played sound**; it does not write the note block's state.
- `crates/horizon-mod-vocab/src/hooks/native_note_block_change.rs` - `note_block_change` carries `new_note` (0-24) and `cancel` only.
- `crates/horizon-world/src/level/shapes.rs:1242` `note_block_instrument` reads `facts(below_state).instrument` (and the above state for top instruments); the state display is the block below's facts row.
- `grep -rn 'fn .*instrument' crates/horizon-mod-vocab/src` -> **none**: no `BlockPart` method answers instrument.

Verdict: **`blocked(content-schema)`** at the campaign pin. No product byte could change, so no version and no rebuild.

**Pin watch (read-only).** `check-pin-updates.py` -> `PIN MOVED: 2118 commit(s) ahead` (`horizon latest 652d41260c04`, `mixins latest 4b21053b4915`), `PIN_CHECK_EXIT:2`. The tip carries `BlockProperties.instrument` (recorded at `66f5deab` in `../_shared/evidence/cloudglass-topup/tip-66f5deab-instrument.txt`: `Option<NoteInstrument>`, serde `SCREAMING_SNAKE_CASE`, so the declaration spelling - `"hat"` in the brief vs `"HAT"` at the tip - is re-verified at the adopted pin). Adoption is a **pin move** (owner ruling + repin audit), which this dispatch does not carry.

**Coverage (no row changed from Slice 7).**

| row | pin surface at `7ec3f5b` | verdict |
|---|---|---|
| note-block state instrument | `BlockProperties` has no `instrument`; `note_block_change` sets `new_note`/cancel only | `blocked(content-schema)` - unchanged |
| note-block played sound | `note_block_play` mutable `NoteInstrument`; the hook sets Hat | landed (Slice 4), no work |
| beacon beam tint | `BlockPart::beacon_color_multiplier` | landed (Slice 4), no work |

**Runs (adopted standing run, no new dispatch).** Run **49686291110** on `test/github-actions-cloudglass`, `ROUTE_DECISION backend=github kind=full`: fmt `EXIT:0`, clippy `EXIT:0` (0 warnings), unit **12 passed** `EXIT:0`, package build `EXIT:0`, e2e **PASS + `EXIT:0`**, inverted SELFTEST **FAIL + `EXIT:1`** (`white cloud glass dropped 1, expected nothing`). Its e2e PASS line records `instrument=harp,note=1` over orange cloud glass (stone control `basedrum`). No red/green pair was run: no product byte changed, and re-running identical bytes would redo verified work. The packed `README.md` still says 0.2.2 in its Contents row (line 56) - stale text, no behaviour; it is a packed file, so correcting it belongs to the next product slice that rebuilds.

**Package.** Unchanged and delivered: **62,342 B**, SHA-256 `8b21c75a…c9e8`, version 0.2.3, `native-1/7ec3f5b…/e59da909…`.

**Final gates on the unchanged bytes (all exit 0).**

| gate | result |
|---|---|
| `check-slice.py cloudglass --strict` | `ok cloudglass: pin, ladder, both verdicts, notes`; `problems=0` |
| `check-e2e-logs.py cloudglass --strict` | `logs=10 ok=10 missing-exit=0 bad-exit=0` |
| `check-skills.py --notes ports/cloudglass --strict` | PASS |
| `check-skills.py --vision`/`--ci ports/cloudglass/notes.md` | PASS |
| `verify-sdk-package.py cloudglass` | `1/1 package(s) verified` (its log names are historical: `sdk-test.log` shows 10 tests and `fits-0a875da.log` the retired pin; the current suite is 12 per Slice 4) |

Visual: headless (pin-gated evidence-only slice: no new e2e leg was dispatched because the pin has no `instrument` field and no product byte could change; the harness supports `--offscreen`/`ctl screenshot`/`SHOT_DIR` but frames cannot be produced without a new run of identical bytes, and the standing run 49686291110's frames were verified and deleted in Slice 4), no frames, no visual claim

CI: backend=github (adopted standing run 49686291110; ROUTE_DECISION backend=github kind=full override=--backend); first tried circle -> failed: Circle dispatch answered HTTP 403 on the spend-Circle-first auto-route; fallback github

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

### Next slice (proposal)

The note-block *state* display stays `blocked(content-schema)` until a **pin move** (owner ruling + repin audit). Once the pin is adopted, the display-only slice is: add the instrument field to the sixteen declarations (`data/cloudglass/horizon/block/*.json`, exact key/value spelling re-verified at that pin), bump 0.2.3 -> 0.2.4, rebuild hosted, and assert in game that after a tune-click on a note block placed on `cloudglass:orange_cloud_glass` the interact reply's `.block.state` reads `minecraft:note_block[instrument=hat,note=1,powered=false]` (today `instrument=harp,note=1`) while the stone control stays `instrument=basedrum,note=1`, keeping the played-hat phase green; fix the packed README's stale 0.2.2 Contents row in the same rebuild. Otherwise the port is complete.

## Slice 9 - top-up re-gate at `7ec3f5b` (2026-12-22): pin-gated schema rows unchanged, no version

**Gate (first, before any edit).** The dispatch is the next top-up re-gate: re-check the pin-gated schema rows at the campaign pin and record a new slice section; no product change is expected. The campaign pin is still **`7ec3f5b`** (`AGENTS.md` campaign pin, `ARCHITECTURE.md` §5); no owner pin ruling to the upstream tip exists in the tree and no repin audit for it was run, so no pin move is licensed in this slice.

- Licence: `licence-gate.py cloudglass` -> `cloudglass: MIT  status=ported -> dispatchable`, `LICENCE_EXIT:0` (MIT, rank 0).
- Dispatch: `dispatch-gate.py cloudglass` -> `cloudglass: licence -> MIT: ok` / `cloudglass: registry -> OURS on main (status=ported): publish an Update, never an Add`, `DISPATCH_EXIT:0`; `precheck-mod.py cloudglass` -> `PRECHECK_EXIT:3` (already ported - continuation only).
- Registry / PR state: `mods/cloudglass.toml` on `horizon-rust/horizon-mods` `main` heads at **0.2.3** (ours, `kind = "native-mod"`, `owners = ["AdLf0208"]`, `source = https://github.com/AdLf0208/cloud_glass`); PR **#2446** `Update cloudglass 0.2.3` is **MERGED** (`gh pr view --json state,mergedAt`: 2026-12-16T01:32:56Z); `gh pr list --state open --search cloudglass` -> `[]`. Next patch 0.2.4 is unused; nothing bumps.
- Manifest / delivered package re-measured: `horizon-mod.toml` `version = "0.2.3"`, `[native] horizon = 7ec3f5b46c…`, `mixins = e59da909…`; `cloudglass.hmod` **62,342 B**, SHA-256 `8b21c75aa48eaf5dd76f8948758ca5cfe48c53d43315026e1b3c4e6ce3dbc9e8` (matches the gate). The package's own manifest reads 0.2.3; its packed `README.md` Contents row still says 0.2.2 (stale text, no behaviour, corrected by the next product rebuild).
- Jar census re-derived: `CloudGlass-1.21.1-1.1.0.jar` (`ports/_shared/licence-cache/`) -> **208 files**, 92 under `assets/cloudglass`; the sixteen blocks and their recipes/loot/lang are the whole carried set (no panes), as `FINDINGS.md` records (upstream sets `instrument(NoteBlockInstrument.HAT)`).

**The pin-gated schema rows, re-gated at `7ec3f5b` (exact symbols).**

- **Note-block state instrument** (the notes-tail row): `ports/_shared/pins/horizon-7ec3f5b/crates/horizon-mod-package/src/content.rs:131` `pub struct BlockProperties` - line 130 `#[serde(deny_unknown_fields)]`, `grep -ci instrument` = **0**: no content field overrides the template-derived instrument, and a declaration carrying `"instrument"` would be **refused**, not ignored. `crates/horizon-mod-vocab/src/hooks/note_block_play.rs:25` `instrument: &mut NoteInstrument` is the **played sound**, not the state. `crates/horizon-mod-vocab/src/hooks/native_note_block_change.rs` `note_block_change` sets `new_note` (0-24)/cancel only. `crates/horizon-world/src/level/shapes.rs:1242` `note_block_instrument` reads `facts(below_state).instrument` - the state display is the block below's facts row. `grep -rn 'fn .*instrument' crates/horizon-mod-vocab/src` -> **none**: no `BlockPart` method answers instrument. Verdict: **`blocked(content-schema)`** - unchanged.
- **Map colour (visual)** (Gaps 5): `crates/horizon-mod-vocab/src/host/block_states.rs:158` `block_state_map_color` exists as a host read, but `horizon-ctl`'s `block` reply is the state text only (`crates/horizon-client/src/game/runtime/blockctl.rs:107` `json!({"ok": true, "block": state_text})`; `:131` the same shape for `fill`). Verdict: **`blocked(no-ctl-map-readout)`** - unchanged; the declaration data is carried and unit-pinned.
- **Creative-tab order** (Gaps 6): `crates/horizon-mod-vocab/src/hooks/build_creative_mode_tab_contents.rs` - the hook adds stacks to **existing** tabs; it cannot create a tab or reorder the tab list. Verdict: **`blocked(content-tab-order)`** - unchanged.
- **Beacon beam tint / note played sound**: landed in Slice 4 (`BlockPart::beacon_color_multiplier`; `note_block_play` sets Hat) - no work.

**Pin watch (read-only; informs the next ruling, changes nothing here).** `check-pin-updates.py` -> `PIN MOVED: 2118 commit(s) ahead` (`horizon pin 7ec3f5b46c2c` -> `latest 652d41260c04`; `mixins pin e59da9094f0c` -> `latest 4b21053b4915`), `PIN_CHECK_EXIT:2`. The tip still carries the field: `content.rs` at `652d41260c04` has `pub instrument: Option<NoteInstrument>` (serde `SCREAMING_SNAKE_CASE`, so the declaration spelling at the tip is `"HAT"`, not the dispatch's `"hat"` - it must be re-verified at an adopted pin). Evidence: `../_shared/evidence/cloudglass-topup/tip-652d41260c04-instrument.txt` (and the older `tip-66f5deab-instrument.txt`). Adoption is a **pin move** (owner ruling + repin audit), which this dispatch does not carry.

**Coverage (no row changed from Slice 8).**

| row | pin surface at `7ec3f5b` | verdict |
|---|---|---|
| note-block state instrument | `BlockProperties` has no `instrument`; `note_block_change` sets `new_note`/cancel only | `blocked(content-schema)` - unchanged |
| note-block played sound | `note_block_play` mutable `NoteInstrument`; the hook sets Hat | landed (Slice 4), no work |
| beacon beam tint | `BlockPart::beacon_color_multiplier` | landed (Slice 4), no work |
| map colour (visual) | host read exists, no `horizon-ctl` map readout | `blocked(no-ctl-map-readout)` - unchanged |
| creative-tab order | `build_creative_mode_tab_contents` adds stacks only | `blocked(content-tab-order)` - unchanged |

**Runs (adopted standing run, no new dispatch).** Run **49686291110** on `test/github-actions-cloudglass`, `ROUTE_DECISION backend=github kind=full`: fmt `EXIT:0`, clippy `EXIT:0` (0 warnings), unit **12 passed** `EXIT:0`, package build `EXIT:0`, e2e **PASS + `EXIT:0`**, inverted SELFTEST **FAIL + `EXIT:1`** (`white cloud glass dropped 1, expected nothing`). Its e2e PASS line records `instrument=harp,note=1` over orange cloud glass (stone control `basedrum`). No red/green pair was run: no product byte changed, and re-running identical bytes would redo verified work.

**Package.** Unchanged and delivered: **62,342 B**, SHA-256 `8b21c75aa48eaf5dd76f8948758ca5cfe48c53d43315026e1b3c4e6ce3dbc9e8`, version 0.2.3, `native-1/7ec3f5b…/e59da909…`. No rebuild (two-build byte-identity was proven in Slice 4; the bytes are identical now).

**Bookkeeping fix (not a product change).** Slice 8 disclosed that `check-e2e-logs.py --strict --shots` reported `NO-SHOTS` because the 0.2.3 manifest sat under `evidence/cloudglass-topup/` while the gate scans `evidence/cloudglass/`. `ports/_shared/evidence/cloudglass/shots-49686291110-verdict.txt` now carries the Slice-4 read-open verdict and the sha256 list (copied from `cloudglass-topup/shots-49686291110-manifest.txt`; the PNGs were deleted after the verdict). `check-e2e-logs.py cloudglass --strict --shots` -> `logs=10 ok=10 missing-exit=0 bad-exit=0 shot-problems=0`, exit 0. No PNG was re-added.

**Harness pre-edit inspection (owner ruling 2026-12-19).** `ports/cloudglass/tools/e2e.sh` already captures in the default leg: `--offscreen` at line 125, `ctl screenshot` at 483 (tint) and 560 (beacon), `SHOT_DIR` copies at 525-528 and 576. Nothing was added or edited because no in-game leg ran this slice.

**Final gates on the unchanged bytes (all exit 0).**

| gate | result |
|---|---|
| `check-slice.py cloudglass --strict` | `ok cloudglass: pin, ladder, both verdicts, notes`; `problems=0` |
| `check-e2e-logs.py cloudglass --strict` | `logs=10 ok=10 missing-exit=0 bad-exit=0` |
| `check-e2e-logs.py cloudglass --strict --shots` | `shot-problems=0` (the path gap above is closed) |
| `check-skills.py --notes ports/cloudglass --strict` | PASS |
| `check-skills.py --vision`/`--ci ports/cloudglass/notes.md` | PASS |
| `verify-sdk-package.py cloudglass` | `1/1 package(s) verified` (its log names are historical: `sdk-test.log` shows 10 tests and `fits-0a875da.log` the retired pin; the current suite is 12 per Slice 4) |

Visual: headless (pin-gated evidence-only slice: no new e2e leg was dispatched because the pin has no `instrument` field and no product byte could change; the harness supports `--offscreen`/`ctl screenshot`/`SHOT_DIR` (tools/e2e.sh:125,483,525-528,560,576) but frames cannot be produced without a new run of identical bytes, and the standing run 49686291110's frames were verified and deleted in Slice 4), no frames, no visual claim

CI: backend=github (adopted standing run 49686291110; ROUTE_DECISION backend=github kind=full override=--backend); first tried circle -> failed: Circle dispatch answered HTTP 403 on the spend-Circle-first auto-route; fallback github

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

### Next slice (proposal)

The note-block *state* display stays `blocked(content-schema)` until a **pin move** (owner ruling + repin audit). Once the pin is adopted, the display-only slice is: add the instrument field to the sixteen declarations (`data/cloudglass/horizon/block/*.json`, exact key/value spelling re-verified at that pin - the tip's serde spelling is `"HAT"`), bump 0.2.3 -> 0.2.4, rebuild hosted, and assert in game that after a tune-click on a note block placed on `cloudglass:orange_cloud_glass`, the interact reply's `.block.state` reads `minecraft:note_block[instrument=hat,note=1,powered=false]` (today `instrument=harp,note=1`) while the stone control stays `instrument=basedrum,note=1`, and keep the played-hat phase green. Fix the packed README's stale 0.2.2 Contents row in the same rebuild. Tier `data`; otherwise the port is complete.

## Slice 10 - top-up re-gate at `7ec3f5b` (2026-12-22): pin-gated instrument/map/tab rows unchanged, no version

**Gate (first, before any edit).** The dispatch is the next re-gate pass after Slice 9: re-run the pin-gated instrument/map/tab checks at the campaign pin and record a new slice section; no product change is expected. The campaign pin is still **`7ec3f5b`** (`AGENTS.md` campaign pin, `ARCHITECTURE.md` §5); no owner pin ruling to the upstream tip exists in the tree and no repin audit for it was run, so no pin move is licensed in this slice.

- Licence: `licence-gate.py cloudglass` -> `cloudglass: MIT  status=ported -> dispatchable`, `LICENCE_EXIT:0` (MIT, rank 0).
- Dispatch: `dispatch-gate.py cloudglass` -> `cloudglass: licence -> MIT: ok` / `cloudglass: registry -> OURS on main (status=ported): publish an Update, never an Add`, `DISPATCH_EXIT:0`; `precheck-mod.py cloudglass` -> `PRECHECK_EXIT:3` (already ported - continuation only).
- Registry / PR state: `mods/cloudglass.toml` on `horizon-rust/horizon-mods` `main` heads at **0.2.3** (ours, `kind = "native-mod"`, `owners = ["AdLf0208"]`, `source = https://github.com/AdLf0208/cloud_glass`; version list 0.2.3/0.2.0/0.2.1/0.2.2); PR **#2446** `Update cloudglass 0.2.3` is **MERGED** (`gh pr view --json state,mergedAt`: 2026-12-16T01:32:56Z); `gh pr list --state open --search cloudglass` -> `[]`. Next patch 0.2.4 is unused; nothing bumps.
- Manifest / delivered package re-measured: `horizon-mod.toml` `version = "0.2.3"`, `[native] horizon = 7ec3f5b46c…`, `mixins = e59da909…`; `cloudglass.hmod` **62,342 B**, SHA-256 `8b21c75aa48eaf5dd76f8948758ca5cfe48c53d43315026e1b3c4e6ce3dbc9e8` (matches the gate). The package's own manifest reads 0.2.3; its packed `README.md` Contents row still says 0.2.2 (stale text, no behaviour, corrected by the next product rebuild).
- Jar census re-derived: `CloudGlass-1.21.1-1.1.0.jar` (`ports/_shared/licence-cache/`, 83,371 B) -> **208 files**, 92 under `assets/cloudglass`; the sixteen blocks and their recipes/loot/lang are the whole carried set (no panes), as `FINDINGS.md` records (upstream sets `instrument(NoteBlockInstrument.HAT)`).

**The pin-gated instrument/map/tab rows, re-gated at `7ec3f5b` (exact symbols).**

- **Note-block state instrument**: `ports/_shared/pins/horizon-7ec3f5b/crates/horizon-mod-package/src/content.rs:131` `pub struct BlockProperties` - line 130 `#[serde(deny_unknown_fields)]`, `grep -ci instrument` = **0**: no content field overrides the template-derived instrument, and a declaration carrying `"instrument"` would be **refused**, not ignored. `crates/horizon-mod-vocab/src/hooks/note_block_play.rs:25` `instrument: &mut NoteInstrument` is the **played sound**, not the state. `crates/horizon-mod-vocab/src/hooks/native_note_block_change.rs` `note_block_change` sets `new_note` (0-24)/cancel only. `crates/horizon-world/src/level/shapes.rs:1242` `note_block_instrument` reads `facts(below_state).instrument` (and the above state for top instruments) - the state display is the block below's facts row. `grep -rn 'fn .*instrument' crates/horizon-mod-vocab/src` -> **none**: no `BlockPart` method answers instrument. Verdict: **`blocked(content-schema)`** - unchanged.
- **Map colour (visual)** (Gaps 5): `crates/horizon-mod-vocab/src/host/block_states.rs:158` `block_state_map_color` exists as a host read, but `horizon-ctl`'s `block` reply is the state text only (`crates/horizon-client/src/game/runtime/blockctl.rs:107` `json!({"ok": true, "block": state_text})`; `:131` the same shape for `fill`). Verdict: **`blocked(no-ctl-map-readout)`** - unchanged; the declaration data is carried and unit-pinned.
- **Creative-tab order** (Gaps 6): `crates/horizon-mod-vocab/src/hooks/build_creative_mode_tab_contents.rs` - the hook adds stacks to **existing** tabs; it cannot create a tab or reorder the tab list. Verdict: **`blocked(content-tab-order)`** - unchanged.
- **Beacon beam tint / note played sound**: landed in Slice 4 (`BlockPart::beacon_color_multiplier`; `note_block_play` sets Hat) - no work.

**Pin watch (read-only; informs the next ruling, changes nothing here).** `check-pin-updates.py` -> `PIN MOVED: 2118 commit(s) ahead` (`horizon pin 7ec3f5b46c2c` -> `latest 652d41260c04`; `mixins pin e59da9094f0c` -> `latest 4b21053b4915`), `PIN_CHECK_EXIT:2`; the hook/helper delta is not measurable (no `native-hooks.json` at one end). Unchanged from Slice 9's measurement: the tip still carries `BlockProperties.instrument` (`Option<NoteInstrument>`, serde `SCREAMING_SNAKE_CASE`, so the declaration spelling at the tip is `"HAT"`, not the dispatch's `"hat"` - re-verify at an adopted pin). Evidence: `ports/_shared/evidence/cloudglass-topup/tip-652d41260c04-instrument.txt` (and the older `tip-66f5deab-instrument.txt`). Adoption is a **pin move** (owner ruling + repin audit), which this dispatch does not carry.

**Coverage (no row changed from Slice 9).**

| row | pin surface at `7ec3f5b` | verdict |
|---|---|---|
| note-block state instrument | `BlockProperties` has no `instrument`; `note_block_change` sets `new_note`/cancel only | `blocked(content-schema)` - unchanged |
| note-block played sound | `note_block_play` mutable `NoteInstrument`; the hook sets Hat | landed (Slice 4), no work |
| beacon beam tint | `BlockPart::beacon_color_multiplier` | landed (Slice 4), no work |
| map colour (visual) | host read exists, no `horizon-ctl` map readout | `blocked(no-ctl-map-readout)` - unchanged |
| creative-tab order | `build_creative_mode_tab_contents` adds stacks only | `blocked(content-tab-order)` - unchanged |

**Runs (adopted standing run, no new dispatch).** Run **49686291110** on `test/github-actions-cloudglass` (re-verified this pass: `gh run view --json status,conclusion,headBranch` -> `completed`/`success`, branch `test/github-actions-cloudglass`), `ROUTE_DECISION backend=github kind=full`: fmt `EXIT:0`, clippy `EXIT:0` (0 warnings), unit **12 passed** `EXIT:0`, package build `EXIT:0`, e2e **PASS + `EXIT:0`**, inverted SELFTEST **FAIL + `EXIT:1`** (`white cloud glass dropped 1, expected nothing`). Its e2e PASS line records `instrument=harp,note=1` over orange cloud glass (stone control `basedrum`). No red/green pair was run: no product byte changed, and re-running identical bytes would redo verified work.

**Package.** Unchanged and delivered: **62,342 B**, SHA-256 `8b21c75aa48eaf5dd76f8948758ca5cfe48c53d43315026e1b3c4e6ce3dbc9e8`, version 0.2.3, `native-1/7ec3f5b…/e59da909…`. No rebuild (two-build byte-identity was proven in Slice 4; the bytes are identical now).

**Harness pre-edit inspection (owner ruling 2026-12-19).** `ports/cloudglass/tools/e2e.sh` already captures in the default leg: `--offscreen` at line 125, `ctl screenshot` at 483 (tint) and 560 (beacon), `SHOT_DIR` copies at 525-528 and 576. Nothing was added or edited because no in-game leg ran this slice.

**Final gates on the unchanged bytes (all exit 0).**

| gate | result |
|---|---|
| `check-slice.py cloudglass --strict` | `ok cloudglass: pin, ladder, both verdicts, notes`; `problems=0` |
| `check-e2e-logs.py cloudglass --strict` | `logs=10 ok=10 missing-exit=0 bad-exit=0` |
| `check-e2e-logs.py cloudglass --strict --shots` | `shot-problems=0` |
| `check-skills.py --notes ports/cloudglass --strict` | PASS |
| `check-skills.py --vision`/`--ci ports/cloudglass/notes.md` | PASS |
| `verify-sdk-package.py cloudglass` | `1/1 package(s) verified` (its log names are historical: `sdk-test.log` shows 10 tests and `fits-0a875da.log` the retired pin; the current suite is 12 per Slice 4) |

Visual: headless (pin-gated evidence-only slice: no new e2e leg was dispatched because the pin has no `instrument` field and no product byte could change; the harness supports `--offscreen`/`ctl screenshot`/`SHOT_DIR` (tools/e2e.sh:125,483,525-528,560,576) but frames cannot be produced without a new run of identical bytes, and the standing run 49686291110's frames were verified and deleted in Slice 4), no frames, no visual claim

CI: backend=github (adopted standing run 49686291110; ROUTE_DECISION backend=github kind=full override=--backend); first tried circle -> failed: Circle dispatch answered HTTP 403 on the spend-Circle-first auto-route; fallback github

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

### Next slice (proposal)

The note-block *state* display stays `blocked(content-schema)` until a **pin move** (owner ruling + repin audit). Once the pin is adopted, the display-only slice is: add the instrument field to the sixteen declarations (`data/cloudglass/horizon/block/*.json`, exact key/value spelling re-verified at that pin - the tip's serde spelling is `"HAT"`), bump 0.2.3 -> 0.2.4, rebuild hosted, and assert in game that after a tune-click on a note block placed on `cloudglass:orange_cloud_glass`, the interact reply's `.block.state` reads `minecraft:note_block[instrument=hat,note=1,powered=false]` (today `instrument=harp,note=1`) while the stone control stays `instrument=basedrum,note=1`, and keep the played-hat phase green. Fix the packed README's stale 0.2.2 Contents row in the same rebuild. Tier `data`; otherwise the port is complete.

## Slice 11 - top-up re-gate at `7ec3f5b` (2026-12-22): pin-gated instrument/map/tab rows unchanged, no version

**Gate (first, before any edit).** The dispatch is the next re-gate pass after Slice 10: re-run the pin-gated instrument/map/tab checks at the campaign pin and record a new slice section; no product change is expected. The campaign pin is still **`7ec3f5b`** (`AGENTS.md` campaign pin, `ARCHITECTURE.md` §5); no owner pin ruling to the upstream tip exists in the tree and no repin audit for it was run, so no pin move is licensed in this slice.

- Licence: `licence-gate.py cloudglass` -> `cloudglass: MIT  status=ported -> dispatchable`, `LICENCE_EXIT:0` (MIT, rank 0).
- Dispatch: `dispatch-gate.py cloudglass` -> `cloudglass: licence -> MIT: ok` / `cloudglass: registry -> OURS on main (status=ported): publish an Update, never an Add`, `DISPATCH_EXIT:0`; `precheck-mod.py cloudglass` -> `PRECHECK_EXIT:3` (already ported - continuation only).
- Registry / PR state: `mods/cloudglass.toml` on `horizon-rust/horizon-mods` `main` heads at **0.2.3** (ours, `kind = "native-mod"`, `owners = ["AdLf0208"]`, `source = https://github.com/AdLf0208/cloud_glass`; version list 0.2.3/0.2.0/0.2.1/0.2.2 read via `gh api contents`); PR **#2446** `Update cloudglass 0.2.3` is **MERGED** (`gh pr view --json state,mergedAt,title`: 2026-12-16T01:32:56Z); `gh pr list --state open --search cloudglass` -> `[]`. Next patch 0.2.4 is unused; nothing bumps.
- Manifest / delivered package re-measured: `horizon-mod.toml` `version = "0.2.3"`, `[native] horizon = 7ec3f5b46c…`, `mixins = e59da909…`; `cloudglass.hmod` **62,342 B**, SHA-256 `8b21c75aa48eaf5dd76f8948758ca5cfe48c53d43315026e1b3c4e6ce3dbc9e8`, **165 entries**, packed manifest 0.2.3 and `uses.json` `made_for: 7ec3f5b46c…` (matches the gate). The packed `README.md` Contents row still says 0.2.2 (stale text, no behaviour, corrected by the next product rebuild).
- Jar census re-derived: `CloudGlass-1.21.1-1.1.0.jar` (`ports/_shared/licence-cache/`, 83,371 B) -> **208 files**, 92 under `assets/cloudglass`; the sixteen blocks and their recipes/loot/lang are the whole carried set (no panes), as `FINDINGS.md` records (upstream sets `instrument(NoteBlockInstrument.HAT)`).

**The pin-gated instrument/map/tab rows, re-gated at `7ec3f5b` (exact symbols).**

- **Note-block state instrument**: `ports/_shared/pins/horizon-7ec3f5b/crates/horizon-mod-package/src/content.rs:131` `pub struct BlockProperties` - line 130 `#[serde(deny_unknown_fields)]`, its 13 fields are hardness, explosion_resistance, light, dynamic_light, requires_tool, friction, map_color, sounds, random_ticks, render_shape, push_reaction, occludes, destroy_overlay; `grep -ci instrument` = **0**: no content field overrides the template-derived instrument, and a declaration carrying `"instrument"` would be **refused**, not ignored. `crates/horizon-mod-vocab/src/hooks/note_block_play.rs:25` `instrument: &mut NoteInstrument` is the **played sound**, not the state. `crates/horizon-mod-vocab/src/hooks/native_note_block_change.rs` `note_block_change` sets `new_note` (0-24)/cancel only. `crates/horizon-world/src/level/shapes.rs:1242` `note_block_instrument` reads `facts(below_state).instrument` (and the above state for top instruments) - the state display is the block below's facts row. `grep -rn 'fn .*instrument' crates/horizon-mod-vocab/src` -> **none**: no `BlockPart` method answers instrument. Verdict: **`blocked(content-schema)`** - unchanged.
- **Map colour (visual)** (Gaps 5): `crates/horizon-mod-vocab/src/host/block_states.rs:158` `block_state_map_color` exists as a host read, but `horizon-ctl`'s `block` reply is the state text only (`crates/horizon-client/src/game/runtime/blockctl.rs:107` `json!({"ok": true, "block": state_text})`; `:131` the same shape for `fill`). Verdict: **`blocked(no-ctl-map-readout)`** - unchanged; the declaration data is carried and unit-pinned.
- **Creative-tab order** (Gaps 6): `crates/horizon-mod-vocab/src/hooks/build_creative_mode_tab_contents.rs` - the hook adds stacks to **existing** tabs; it cannot create a tab or reorder the tab list. Verdict: **`blocked(content-tab-order)`** - unchanged.
- **Beacon beam tint / note played sound**: landed in Slice 4 (`BlockPart::beacon_color_multiplier`; `note_block_play` sets Hat) - no work.

**Pin watch (read-only; informs the next ruling, changes nothing here).** `check-pin-updates.py` -> `PIN MOVED: 2118 commit(s) ahead` (`horizon pin 7ec3f5b46c2c` -> `latest 652d41260c04`; `mixins pin e59da9094f0c` -> `latest 4b21053b4915`); the tool's contract exit is 2 for a moved pin (the shell log's `PIN_CHECK_EXIT:0` is `tail`'s status through the pipe, not the tool's). The hook/helper delta is not measurable (no `native-hooks.json` at one end). Unchanged from Slice 10's measurement: the tip still carries `BlockProperties.instrument` (`Option<NoteInstrument>`, serde `SCREAMING_SNAKE_CASE`, so the declaration spelling at the tip is `"HAT"`, not the dispatch's `"hat"` - re-verify at an adopted pin). Evidence: `../_shared/evidence/cloudglass-topup/tip-652d41260c04-instrument.txt` (and the older `tip-66f5deab-instrument.txt`). Adoption is a **pin move** (owner ruling + repin audit), which this dispatch does not carry.

**Coverage (no row changed from Slice 10).**

| row | pin surface at `7ec3f5b` | verdict |
|---|---|---|
| note-block state instrument | `BlockProperties` has no `instrument`; `note_block_change` sets `new_note`/cancel only | `blocked(content-schema)` - unchanged |
| note-block played sound | `note_block_play` mutable `NoteInstrument`; the hook sets Hat | landed (Slice 4), no work |
| beacon beam tint | `BlockPart::beacon_color_multiplier` | landed (Slice 4), no work |
| map colour (visual) | host read exists, no `horizon-ctl` map readout | `blocked(no-ctl-map-readout)` - unchanged |
| creative-tab order | `build_creative_mode_tab_contents` adds stacks only | `blocked(content-tab-order)` - unchanged |

**Runs (adopted standing run, no new dispatch).** Run **49686291110** on `test/github-actions-cloudglass` (re-verified this pass: `gh run view --json status,conclusion,headBranch` -> `completed`/`success`, branch `test/github-actions-cloudglass`, created 2026-12-16T00:44:51Z), `ROUTE_DECISION backend=github kind=full` (`route-decision.txt`: `ROUTE_BACKEND=github`, `ROUTE_KIND=full`): fmt `EXIT:0`, clippy `EXIT:0` (0 warnings), unit **12 passed** `EXIT:0`, package build `EXIT:0` (portable), e2e **PASS + `EXIT:0`**, inverted SELFTEST **FAIL + `EXIT:1`** (`FAIL: selftest: white cloud glass dropped 1, expected nothing (must FAIL)`). Its e2e PASS line records `instrument=harp,note=1` over orange cloud glass (stone control `basedrum`). No red/green pair was run: no product byte changed, and re-running identical bytes would redo verified work.

**Package.** Unchanged and delivered: **62,342 B**, SHA-256 `8b21c75aa48eaf5dd76f8948758ca5cfe48c53d43315026e1b3c4e6ce3dbc9e8`, version 0.2.3, `native-1/7ec3f5b…/e59da909…`. No rebuild (two-build byte-identity was proven in Slice 4; the bytes are identical now).

**Harness pre-edit inspection (owner ruling 2026-12-19).** `ports/cloudglass/tools/e2e.sh` already captures in the default leg: `--offscreen` at line 125, `ctl screenshot` at 483 (tint) and 560 (beacon), `SHOT_DIR` copies at 525-528 and 576. Nothing was added or edited because no in-game leg ran this slice.

**Final gates on the unchanged bytes (all exit 0).**

| gate | result |
|---|---|
| `check-slice.py cloudglass --strict` | `ok cloudglass: pin, ladder, both verdicts, notes`; `problems=0` |
| `check-e2e-logs.py cloudglass --strict` | `logs=10 ok=10 missing-exit=0 bad-exit=0` |
| `check-e2e-logs.py cloudglass --strict --shots` | `shot-problems=0` |
| `check-skills.py --notes ports/cloudglass --strict` | PASS |
| `check-skills.py --vision`/`--ci ports/cloudglass/notes.md` | PASS |
| `verify-sdk-package.py cloudglass` | `1/1 package(s) verified` (its log names are historical: `sdk-test.log` shows 10 tests and `fits-0a875da.log` the retired pin; the current suite is 12 per Slice 4) |

Visual: headless (pin-gated evidence-only slice: no new e2e leg was dispatched because the pin has no `instrument` field and no product byte could change; the harness supports `--offscreen`/`ctl screenshot`/`SHOT_DIR` (tools/e2e.sh:125,483,525-528,560,576) but frames cannot be produced without a new run of identical bytes, and the standing run 49686291110's frames were verified and deleted in Slice 4), no frames, no visual claim

CI: backend=github (adopted standing run 49686291110; ROUTE_DECISION backend=github kind=full override=--backend); first tried circle -> failed: Circle dispatch answered HTTP 403 on the spend-Circle-first auto-route; fallback github

Skills: superpowers/using-superpowers,writing-plans,verification-before-completion; BeautifulRust/rust-best-practices

### Next slice (proposal)

The note-block *state* display stays `blocked(content-schema)` until a **pin move** (owner ruling + repin audit). Once the pin is adopted, the display-only slice is: add the instrument field to the sixteen declarations (`data/cloudglass/horizon/block/*.json`, exact key/value spelling re-verified at that pin - the tip's serde spelling is `"HAT"`), bump 0.2.3 -> 0.2.4, rebuild hosted, and assert in game that after a tune-click on a note block placed on `cloudglass:orange_cloud_glass`, the interact reply's `.block.state` reads `minecraft:note_block[instrument=hat,note=1,powered=false]` (today `instrument=harp,note=1`) while the stone control stays `instrument=basedrum,note=1`, and keep the played-hat phase green. Fix the packed README's stale 0.2.2 Contents row in the same rebuild. Tier `data`; otherwise the port is complete.

## Slice 12 - top-up re-gate at `7ec3f5b` (2026-12-22): pin-gated instrument/map/tab rows unchanged, no version

**Gate (first, before any edit).** The dispatch is the next re-gate pass after Slice 11: re-run the pin-gated instrument/map/tab checks at the campaign pin and record a new slice section; no product change is expected. The campaign pin is still **`7ec3f5b`** (`AGENTS.md` campaign pin, `ARCHITECTURE.md` §5); no owner pin ruling to the upstream tip exists in the tree and no repin audit for it was run, so no pin move is licensed in this slice.

- Licence: `licence-gate.py cloudglass` -> `cloudglass: MIT  status=ported -> dispatchable`, `LICENCE_EXIT:0` (MIT, rank 0).
- Dispatch: `dispatch-gate.py cloudglass` -> `cloudglass: licence -> MIT: ok` / `cloudglass: registry -> OURS on main (status=ported): publish an Update, never an Add`, `DISPATCH_EXIT:0`; `precheck-mod.py cloudglass` -> `PRECHECK_EXIT:3` (already ported - continuation only).
- Registry / PR state: `mods/cloudglass.toml` on `horizon-rust/horizon-mods` `main` heads at **0.2.3** (ours, `kind = "native-mod"`, `owners = ["AdLf0208"]`, `source = https://github.com/AdLf0208/cloud_glass`; version list 0.2.3/0.2.0/0.2.1/0.2.2 read via `gh api contents`); PR **#2446** `Update cloudglass 0.2.3` is **MERGED** (`gh pr view --json state,mergedAt,title`: 2026-12-16T01:32:56Z); `gh pr list --state open --search cloudglass` -> `[]`. Next patch 0.2.4 is unused; nothing bumps.
- Manifest / delivered package re-measured: `horizon-mod.toml` `version = "0.2.3"`, `[native] horizon = 7ec3f5b46c…`, `mixins = e59da909…`; `cloudglass.hmod` **62,342 B**, SHA-256 `8b21c75aa48eaf5dd76f8948758ca5cfe48c53d43315026e1b3c4e6ce3dbc9e8`, **165 entries**, packed manifest 0.2.3, `uses.json` `made_for: 7ec3f5b46c…` (matches the brief's gate). The packed `README.md` Contents row still says 0.2.2 (line 56; stale text, no behaviour, corrected by the next product rebuild).
- Jar census re-derived: `CloudGlass-1.21.1-1.1.0.jar` (`ports/_shared/licence-cache/`) -> **208 files**, 92 under `assets/cloudglass`; the sixteen blocks and their recipes/loot/lang are the whole carried set (no panes), as `FINDINGS.md` records (upstream sets `instrument(NoteBlockInstrument.HAT)`).

**The pin-gated instrument/map/tab rows, re-gated at `7ec3f5b` (exact symbols).**

- **Note-block state instrument**: `ports/_shared/pins/horizon-7ec3f5b/crates/horizon-mod-package/src/content.rs:131` `pub struct BlockProperties` - line 130 `#[serde(deny_unknown_fields)]`, 13 fields (hardness, explosion_resistance, light, dynamic_light, requires_tool, friction, map_color, sounds, random_ticks, render_shape, push_reaction, occludes, destroy_overlay), `grep -ci instrument` = **0**: no content field overrides the template-derived instrument, and a declaration carrying `"instrument"` would be **refused**, not ignored. `crates/horizon-mod-vocab/src/hooks/note_block_play.rs:25` `instrument: &mut NoteInstrument` is the **played sound**, not the state. `crates/horizon-mod-vocab/src/hooks/native_note_block_change.rs` `note_block_change` documents `context` (dimension, position, instrument, old note) and a settable `new_note` (0-24) plus cancel - it can change the note, never the instrument. `crates/horizon-world/src/level/shapes.rs:1242` `note_block_instrument` reads `facts(above_state/below_state).instrument` and writes the note block's `instrument` state property - the state display is the facts row of the block above/below. `grep -rn 'fn .*instrument' crates/horizon-mod-vocab/src` -> **none**: no `BlockPart` method answers instrument. Verdict: **`blocked(content-schema)`** - unchanged.
- **Map colour (visual)** (Gaps 5): `crates/horizon-mod-vocab/src/host/block_states.rs:158` `block_state_map_color` exists as a host read, but `horizon-ctl` has no map-colour readout: `crates/horizon-client/src/game/runtime/blockctl.rs` replies with the state text only for `setblock` (:107) and `getblock` (:131), and `fill` (:126) returns `{"ok": true, "count": N}` - no reply carries a map colour. Verdict: **`blocked(no-ctl-map-readout)`** - unchanged; the declaration data is carried and unit-pinned.
- **Creative-tab order** (Gaps 6): `crates/horizon-mod-vocab/src/hooks/build_creative_mode_tab_contents.rs` - the hook adds stacks to **existing** tabs (`minecraft:ingredients` or another mod's `<mod id>:<name>`); it cannot create a tab or reorder the tab list. Verdict: **`blocked(content-tab-order)`** - unchanged.
- **Beacon beam tint / note played sound**: landed in Slice 4 (`BlockPart::beacon_color_multiplier`; `note_block_play` sets Hat) - no work.

**Pin watch (read-only; informs the next ruling, changes nothing here).** `check-pin-updates.py` (re-run this pass) -> `PIN MOVED: 2118 commit(s) ahead` (`horizon pin 7ec3f5b46c2c` -> `latest 652d41260c04`; `mixins pin e59da9094f0c` -> `latest 4b21053b4915`), `PIN_CHECK_EXIT:2` (the tool's contract exit for a moved pin), with its own warning `hook/worldgen files changed - run the repin audit before dispatching` and `hooks/helpers: not measurable (no native-hooks.json at one end)`. Unchanged from Slice 11's measurement: the tip still carries `BlockProperties.instrument` (`Option<NoteInstrument>`, serde `SCREAMING_SNAKE_CASE`, so the declaration spelling at the tip is `"HAT"`, not the dispatch's `"hat"` - re-verify at an adopted pin). Evidence: `../_shared/evidence/cloudglass-topup/tip-652d41260c04-instrument.txt` (and the older `tip-66f5deab-instrument.txt`). Adoption is a **pin move** (owner ruling + repin audit), which this dispatch does not carry.

**Coverage (no row changed from Slice 11).**

| row | pin surface at `7ec3f5b` | verdict |
|---|---|---|
| note-block state instrument | `BlockProperties` has no `instrument`; `note_block_change` sets `new_note`/cancel only | `blocked(content-schema)` - unchanged |
| note-block played sound | `note_block_play` mutable `NoteInstrument`; the hook sets Hat | landed (Slice 4), no work |
| beacon beam tint | `BlockPart::beacon_color_multiplier` | landed (Slice 4), no work |
| map colour (visual) | host read exists, no `horizon-ctl` map readout | `blocked(no-ctl-map-readout)` - unchanged |
| creative-tab order | `build_creative_mode_tab_contents` adds stacks only | `blocked(content-tab-order)` - unchanged |

**Runs (adopted standing run, no new dispatch).** Run **49686291110** on `test/github-actions-cloudglass` (re-verified this pass: `gh run view --json status,conclusion,headBranch` -> `completed`/`success`, branch `test/github-actions-cloudglass`, head sha `d240b75d3781`, created 2026-12-16T00:44:51Z), `ROUTE_DECISION backend=github kind=full` (`route-decision.txt`: `ROUTE_BACKEND=github`, `ROUTE_KIND=full`, `ROUTE_RATIONALE=forced by GHSLICE_BACKEND=github`): fmt `EXIT:0`, clippy `EXIT:0` (0 warnings), unit **12 passed** `EXIT:0`, package build `EXIT:0`, e2e **PASS + `EXIT:0`**, inverted SELFTEST **FAIL + `EXIT:1`** (`FAIL: selftest: white cloud glass dropped 1, expected nothing (must FAIL)`). Its e2e PASS line records `instrument=harp,note=1` over orange cloud glass (stone control `basedrum`). No red/green pair was run: no product byte changed, and re-running identical bytes would redo verified work.

**Package.** Unchanged and delivered: **62,342 B**, SHA-256 `8b21c75aa48eaf5dd76f8948758ca5cfe48c53d43315026e1b3c4e6ce3dbc9e8`, version 0.2.3, `native-1/7ec3f5b…/e59da909…`. No rebuild (two-build byte-identity was proven in Slice 4; the bytes are identical now).

**Harness pre-edit inspection (owner ruling 2026-12-19).** `ports/cloudglass/tools/e2e.sh` already captures in the default leg: `--offscreen` at line 125, `ctl screenshot` at 483 (tint) and 560 (beacon), `SHOT_DIR` copies at 525-528 and 576. Nothing was added or edited because no in-game leg ran this slice.

**Final gates on the unchanged bytes (all exit 0).**

| gate | result |
|---|---|
| `check-slice.py cloudglass --strict` | `ok cloudglass: pin, ladder, both verdicts, notes`; `problems=0` |
| `check-e2e-logs.py cloudglass --strict` | `logs=10 ok=10 missing-exit=0 bad-exit=0` |
| `check-e2e-logs.py cloudglass --strict --shots` | `shot-problems=0` |
| `check-skills.py --notes ports/cloudglass --strict` | PASS |
| `check-skills.py --vision`/`--ci ports/cloudglass/notes.md` | PASS |
| `verify-sdk-package.py cloudglass` | `1/1 package(s) verified` (its log names are historical: `sdk-test.log` shows 10 tests and `fits-0a875da.log` the retired pin; the current runtime suite is 12 per Slice 4) |

Visual: headless (pin-gated evidence-only slice: no new e2e leg was dispatched because the pin has no `instrument` field and no product byte could change; the harness supports `--offscreen`/`ctl screenshot`/`SHOT_DIR` (tools/e2e.sh:125,483,525-528,560,576) but frames cannot be produced without a new run of identical bytes, and the standing run 49686291110's frames were verified and deleted in Slice 4), no frames, no visual claim

CI: backend=github (adopted standing run 49686291110; ROUTE_DECISION backend=github kind=full override=--backend); first tried circle -> failed: Circle dispatch answered HTTP 403 on the spend-Circle-first auto-route; fallback github

Skills: superpowers/using-superpowers,writing-plans,verification-before-completion; BeautifulRust/rust-best-practices,rust-review

### Next slice (proposal)

The note-block *state* display stays `blocked(content-schema)` until a **pin move** (owner ruling + repin audit). Once the pin is adopted, the display-only slice is: add the instrument field to the sixteen declarations (`data/cloudglass/horizon/block/*.json`, exact key/value spelling re-verified at that pin - the tip's serde spelling is `"HAT"`), bump 0.2.3 -> 0.2.4, rebuild hosted, and assert in game that after a tune-click on a note block placed on `cloudglass:orange_cloud_glass`, the interact reply's `.block.state` reads `minecraft:note_block[instrument=hat,note=1,powered=false]` (today `instrument=harp,note=1`) while the stone control stays `instrument=basedrum,note=1`, and keep the played-hat phase green. Fix the packed README's stale 0.2.2 Contents row in the same rebuild. Tier `data`; otherwise the port is complete.

## Slice 13 - top-up re-gate at `7ec3f5b` (2026-12-22): pin-gated instrument/map/tab rows unchanged, no version

**Gate (first, before any edit).** The dispatch is the next re-gate pass after Slice 12: re-run the pin-gated instrument/map/tab checks at the campaign pin and record a new slice section; no product change is expected. The campaign pin is still **`7ec3f5b`** (`AGENTS.md` campaign pin, `ARCHITECTURE.md` §5); no owner pin ruling to the upstream tip exists in the tree and no repin audit for it was run, so no pin move is licensed in this slice.

- Licence: `licence-gate.py cloudglass` -> `cloudglass: MIT  status=ported -> dispatchable`, `LICENCE_EXIT:0` (MIT, rank 0).
- Dispatch: `dispatch-gate.py cloudglass` -> `cloudglass: licence -> MIT: ok` / `cloudglass: registry -> OURS on main (status=ported): publish an Update, never an Add`, `DISPATCH_EXIT:0`; `precheck-mod.py cloudglass` -> `PRECHECK_EXIT:3` (already ported - continuation only).
- Registry / PR state: `mods/cloudglass.toml` on `horizon-rust/horizon-mods` `main` heads at **0.2.3** (ours, `kind = "native-mod"`, `owners = ["AdLf0208"]`, `source = https://github.com/AdLf0208/cloud_glass`; version list 0.2.3/0.2.0/0.2.1/0.2.2 read via `gh api contents`); PR **#2446** `Update cloudglass 0.2.3` is **MERGED** (`gh pr view --json state,mergedAt,title`: 2026-12-16T01:32:56Z); `gh pr list --state open --search cloudglass` -> `[]`. Next patch 0.2.4 is unused; nothing bumps.
- Manifest / delivered package re-measured: `horizon-mod.toml` `version = "0.2.3"`, `[native] horizon = 7ec3f5b46c…`, `mixins = e59da909…`; `cloudglass.hmod` **62,342 B**, SHA-256 `8b21c75aa48eaf5dd76f8948758ca5cfe48c53d43315026e1b3c4e6ce3dbc9e8`, **165 entries**, packed manifest 0.2.3, `uses.json` `made_for: 7ec3f5b46c…` (matches the brief's gate). The packed `README.md` Contents row still says 0.2.2 (line 56; stale text, no behaviour, corrected by the next product rebuild).
- Jar census re-derived: `CloudGlass-1.21.1-1.1.0.jar` (`ports/_shared/licence-cache/`, 83,371 B) -> **208 files**, 92 under `assets/cloudglass`; the sixteen blocks and their recipes/loot/lang are the whole carried set (no panes), as `FINDINGS.md` records (upstream sets `instrument(NoteBlockInstrument.HAT)`).

**The pin-gated instrument/map/tab rows, re-gated at `7ec3f5b` (exact symbols).**

- **Note-block state instrument**: `ports/_shared/pins/horizon-7ec3f5b/crates/horizon-mod-package/src/content.rs:131` `pub struct BlockProperties` - line 130 `#[serde(deny_unknown_fields)]`, 13 fields (hardness, explosion_resistance, light, dynamic_light, requires_tool, friction, map_color, sounds, random_ticks, render_shape, push_reaction, occludes, destroy_overlay), `grep -ci instrument` = **0**: no content field overrides the template-derived instrument, and a declaration carrying `"instrument"` would be **refused**, not ignored. `crates/horizon-mod-vocab/src/hooks/note_block_play.rs:25` `instrument: &mut NoteInstrument` is the **played sound**, not the state. `crates/horizon-mod-vocab/src/hooks/native_note_block_change.rs` `note_block_change` documents `context` (dimension, position, instrument, old note) and a settable `new_note` (0-24) plus cancel - it can change the note, never the instrument. `crates/horizon-world/src/level/shapes.rs:1242` `note_block_instrument` reads `facts(above_state/below_state).instrument` and writes the note block's `instrument` state property - the state display is the facts row of the block above/below. `grep -rn 'fn .*instrument' crates/horizon-mod-vocab/src` -> **none**: no `BlockPart` method answers instrument. Verdict: **`blocked(content-schema)`** - unchanged.
- **Map colour (visual)** (Gaps 5): `crates/horizon-mod-vocab/src/host/block_states.rs:158` `block_state_map_color` exists as a host read, but `horizon-ctl` has no map-colour readout: `crates/horizon-client/src/game/runtime/blockctl.rs` replies with the state text only for `setblock` (:98-107) and `getblock` (:128-131), and `fill` (:110-126) returns `{"ok": true, "count": N}` - no reply carries a map colour. Verdict: **`blocked(no-ctl-map-readout)`** - unchanged; the declaration data is carried and unit-pinned.
- **Creative-tab order** (Gaps 6): `crates/horizon-mod-vocab/src/hooks/build_creative_mode_tab_contents.rs` - the hook adds stacks to **existing** tabs (`minecraft:ingredients` or another mod's `<mod id>:<name>`); it cannot create a tab or reorder the tab list. Verdict: **`blocked(content-tab-order)`** - unchanged.
- **Beacon beam tint / note played sound**: landed in Slice 4 (`BlockPart::beacon_color_multiplier`; `note_block_play` sets Hat) - no work.

**Pin watch (read-only; informs the next ruling, changes nothing here).** `check-pin-updates.py` (re-run this pass) -> `PIN MOVED: 2148 commit(s) ahead` (`horizon pin 7ec3f5b46c2c` -> `latest d01099eec73b`; `mixins pin e59da9094f0c` -> `latest 4b21053b4915`), `PIN_CHECK_EXIT:2` (the tool's contract exit for a moved pin), with its own warning `hook/worldgen files changed - run the repin audit before dispatching` and `hooks/helpers: not measurable (no native-hooks.json at one end)`. The tip still carries `BlockProperties.instrument` (`content.rs:205`, `Option<NoteInstrument>`, serde `SCREAMING_SNAKE_CASE` at `:222`, so the declaration spelling at the tip is `"HAT"`, not the dispatch's `"hat"` - re-verify at an adopted pin). Evidence: `../_shared/evidence/cloudglass-topup/tip-d01099eec73b-instrument.txt` (and the older `tip-652d41260c04-instrument.txt`, `tip-66f5deab-instrument.txt`). Adoption is a **pin move** (owner ruling + repin audit), which this dispatch does not carry.

**Coverage (no row changed from Slice 12).**

| row | pin surface at `7ec3f5b` | verdict |
|---|---|---|
| note-block state instrument | `BlockProperties` has no `instrument`; `note_block_change` sets `new_note`/cancel only | `blocked(content-schema)` - unchanged |
| note-block played sound | `note_block_play` mutable `NoteInstrument`; the hook sets Hat | landed (Slice 4), no work |
| beacon beam tint | `BlockPart::beacon_color_multiplier` | landed (Slice 4), no work |
| map colour (visual) | host read exists, no `horizon-ctl` map readout | `blocked(no-ctl-map-readout)` - unchanged |
| creative-tab order | `build_creative_mode_tab_contents` adds stacks only | `blocked(content-tab-order)` - unchanged |

**Runs (adopted standing run, no new dispatch).** Run **49686291110** on `test/github-actions-cloudglass` (re-verified this pass: `gh run view --json status,conclusion,headBranch,headSha,createdAt` -> `completed`/`success`, branch `test/github-actions-cloudglass`, head sha `d240b75d3781`, created 2026-12-16T00:44:51Z), `ROUTE_DECISION backend=github kind=full`: fmt `EXIT:0`, clippy `EXIT:0` (0 warnings), unit **12 passed** `EXIT:0`, package build `EXIT:0`, e2e **PASS + `EXIT:0`**, inverted SELFTEST **FAIL + `EXIT:1`** (`FAIL: selftest: white cloud glass dropped 1, expected nothing (must FAIL)`). Its e2e PASS line records `instrument=harp,note=1` over orange cloud glass (stone control `basedrum`). No red/green pair was run: no product byte changed, and re-running identical bytes would redo verified work.

**Package.** Unchanged and delivered: **62,342 B**, SHA-256 `8b21c75aa48eaf5dd76f8948758ca5cfe48c53d43315026e1b3c4e6ce3dbc9e8`, version 0.2.3, `native-1/7ec3f5b…/e59da909…`. No rebuild (two-build byte-identity was proven in Slice 4; the bytes are identical now).

**Harness pre-edit inspection (owner ruling 2026-12-19).** `ports/cloudglass/tools/e2e.sh` already captures in the default leg: `--offscreen` at line 125, `ctl screenshot` at 483 (tint) and 560 (beacon), `SHOT_DIR` copies at 525-528 and 576. Nothing was added or edited because no in-game leg ran this slice.

**Final gates on the unchanged bytes (all exit 0).**

| gate | result |
|---|---|
| `check-slice.py cloudglass --strict` | `ok cloudglass: pin, ladder, both verdicts, notes`; `problems=0` |
| `check-e2e-logs.py cloudglass --strict` | `logs=10 ok=10 missing-exit=0 bad-exit=0` |
| `check-e2e-logs.py cloudglass --strict --shots` | `shot-problems=0` |
| `check-skills.py --notes ports/cloudglass --strict` | PASS |
| `check-skills.py --vision`/`--ci ports/cloudglass/notes.md` | PASS |
| `verify-sdk-package.py cloudglass` | `1/1 package(s) verified` (its log names are historical: `sdk-test.log` shows 10 tests and `fits-0a875da.log` the retired pin; the current runtime suite is 12 per Slice 4) |

Visual: headless (pin-gated evidence-only slice: no new e2e leg was dispatched because the pin has no `instrument` field and no product byte could change; the harness supports `--offscreen`/`ctl screenshot`/`SHOT_DIR` (tools/e2e.sh:125,483,525-528,560,576) but frames cannot be produced without a new run of identical bytes, and the standing run 49686291110's frames were verified and deleted in Slice 4), no frames, no visual claim

CI: backend=github (adopted standing run 49686291110; ROUTE_DECISION backend=github kind=full override=--backend); first tried circle -> failed: Circle dispatch answered HTTP 403 on the spend-Circle-first auto-route; fallback github

Skills: superpowers/using-superpowers,writing-plans,verification-before-completion; BeautifulRust/rust-best-practices,rust-review

### Next slice (proposal)

The note-block *state* display stays `blocked(content-schema)` until a **pin move** (owner ruling + repin audit). Once the pin is adopted, the display-only slice is: add the instrument field to the sixteen declarations (`data/cloudglass/horizon/block/*.json`, exact key/value spelling re-verified at that pin - the tip's serde spelling is `"HAT"`), bump 0.2.3 -> 0.2.4, rebuild hosted, and assert in game that after a tune-click on a note block placed on `cloudglass:orange_cloud_glass`, the interact reply's `.block.state` reads `minecraft:note_block[instrument=hat,note=1,powered=false]` (today `instrument=harp,note=1`) while the stone control stays `instrument=basedrum,note=1`, and keep the played-hat phase green. Fix the packed README's stale 0.2.2 Contents row in the same rebuild. Tier `data`; otherwise the port is complete.

## Slice 14 - top-up re-gate at `7ec3f5b` (2026-12-22): pin-gated instrument/map/tab rows unchanged, no version

**Gate (first, before any edit).** The dispatch is the next re-gate pass after Slice 13: re-run the pin-gated instrument/map/tab checks at the campaign pin and record a new slice section; no product change is expected. The campaign pin is still **`7ec3f5b`** (`AGENTS.md` campaign pin, `ARCHITECTURE.md` §5); no owner pin ruling to the upstream tip exists in the tree and no repin audit for it was run, so no pin move is licensed in this slice.

- Licence: `licence-gate.py cloudglass` -> `cloudglass: MIT  status=ported -> dispatchable`, `LICENCE_EXIT:0` (MIT, rank 0).
- Dispatch: `dispatch-gate.py cloudglass` -> `cloudglass: licence -> MIT: ok` / `cloudglass: registry -> OURS on main (status=ported): publish an Update, never an Add`, `DISPATCH_EXIT:0`; `precheck-mod.py cloudglass` -> `PRECHECK_EXIT:3` (already ported - continuation only).
- Registry / PR state: `mods/cloudglass.toml` on `horizon-rust/horizon-mods` `main` heads at **0.2.3** (ours, `kind = "native-mod"`, `owners = ["AdLf0208"]`, `source = https://github.com/AdLf0208/cloud_glass`; version list 0.2.3/0.2.0/0.2.1/0.2.2 read via `gh api contents`); PR **#2446** `Update cloudglass 0.2.3` is **MERGED** (`gh pr view --json state,mergedAt,title`: 2026-12-16T01:32:56Z); `gh pr list --state open --search cloudglass` -> `[]`. Next patch 0.2.4 is unused; nothing bumps.
- Manifest / delivered package re-measured: `horizon-mod.toml` `version = "0.2.3"`, `[native] horizon = 7ec3f5b46c…`, `mixins = e59da909…`; `cloudglass.hmod` **62,342 B**, SHA-256 `8b21c75aa48eaf5dd76f8948758ca5cfe48c53d43315026e1b3c4e6ce3dbc9e8`, **165 entries**, packed manifest 0.2.3, `uses.json` `made_for: 7ec3f5b46c…` (matches the brief's gate). The packed `README.md` Contents row still says 0.2.2 (line 56; stale text, no behaviour, corrected by the next product rebuild).
- Jar census re-derived: `CloudGlass-1.21.1-1.1.0.jar` (`ports/_shared/licence-cache/`, 83,371 B) -> **208 files**, 92 under `assets/cloudglass`; the sixteen blocks and their recipes/loot/lang are the whole carried set (no panes), as `FINDINGS.md` records (upstream sets `instrument(NoteBlockInstrument.HAT)`).

**The pin-gated instrument/map/tab rows, re-gated at `7ec3f5b` (exact symbols).**

- **Note-block state instrument**: `ports/_shared/pins/horizon-7ec3f5b/crates/horizon-mod-package/src/content.rs:131` `pub struct BlockProperties` - line 130 `#[serde(deny_unknown_fields)]`, 13 fields (hardness, explosion_resistance, light, dynamic_light, requires_tool, friction, map_color, sounds, random_ticks, render_shape, push_reaction, occludes, destroy_overlay), `grep -ci instrument` = **0**: no content field overrides the template-derived instrument, and a declaration carrying `"instrument"` would be **refused**, not ignored. `crates/horizon-mod-vocab/src/hooks/note_block_play.rs:25` `instrument: &mut NoteInstrument` is the **played sound**, not the state. `crates/horizon-mod-vocab/src/hooks/native_note_block_change.rs` documents `context` (dimension, position, instrument, old note) and a settable `new_note` (0-24) plus cancel - it can change the note, never the instrument. `crates/horizon-world/src/level/shapes.rs:1242` `note_block_instrument` reads `facts(above_state/below_state).instrument` and writes the note block's `instrument` state property - the state display is the facts row of the block above/below. `grep -rn 'fn .*instrument' crates/horizon-mod-vocab/src` -> **none**: no `BlockPart` method answers instrument. Verdict: **`blocked(content-schema)`** - unchanged.
- **Map colour (visual)** (Gaps 5): `crates/horizon-mod-vocab/src/host/block_states.rs:158` `block_state_map_color` exists as a host read, but `horizon-ctl` has no map-colour readout: `crates/horizon-client/src/game/runtime/blockctl.rs` replies with the state text only for `setblock` (:107) and `getblock` (:131), and `fill` (:126) returns `{"ok": true, "count": N}` - no reply carries a map colour. Verdict: **`blocked(no-ctl-map-readout)`** - unchanged; the declaration data is carried and unit-pinned.
- **Creative-tab order** (Gaps 6): `crates/horizon-mod-vocab/src/hooks/build_creative_mode_tab_contents.rs` - the hook adds stacks to **existing** tabs (`minecraft:ingredients` or another mod's `<mod id>:<name>`); it cannot create a tab or reorder the tab list. Verdict: **`blocked(content-tab-order)`** - unchanged.
- **Beacon beam tint / note played sound**: landed in Slice 4 (`BlockPart::beacon_color_multiplier`; `note_block_play` sets Hat) - no work.

**Pin watch (read-only; informs the next ruling, changes nothing here).** `check-pin-updates.py` (re-run this pass) -> `PIN MOVED: 2165 commit(s) ahead` (`horizon pin 7ec3f5b46c2c` -> `latest a8813cfb246b`; `mixins pin e59da9094f0c` -> `latest 4b21053b4915`), `PIN_CHECK_EXIT:2` (the tool's contract exit for a moved pin), with its own warning `hook/worldgen files changed - run the repin audit before dispatching` and `hooks/helpers: not measurable (no native-hooks.json at one end)`. The tip moved 17 commits since Slice 13 (`d01099eec73b` -> `a8813cfb246b`) and still carries `BlockProperties.instrument` (`content.rs:205`, `Option<NoteInstrument>`, serde `SCREAMING_SNAKE_CASE` at `:222`, so the declaration spelling at the tip is `"HAT"`, not the dispatch's `"hat"` - re-verify at an adopted pin). Evidence: `../_shared/evidence/cloudglass-topup/tip-a8813cfb246b-instrument.txt` (and the older `tip-d01099eec73b-instrument.txt`, `tip-652d41260c04-instrument.txt`, `tip-66f5deab-instrument.txt`). Adoption is a **pin move** (owner ruling + repin audit), which this dispatch does not carry.

**Coverage (no row changed from Slice 13).**

| row | pin surface at `7ec3f5b` | verdict |
|---|---|---|
| note-block state instrument | `BlockProperties` has no `instrument`; `note_block_change` sets `new_note`/cancel only | `blocked(content-schema)` - unchanged |
| note-block played sound | `note_block_play` mutable `NoteInstrument`; the hook sets Hat | landed (Slice 4), no work |
| beacon beam tint | `BlockPart::beacon_color_multiplier` | landed (Slice 4), no work |
| map colour (visual) | host read exists, no `horizon-ctl` map readout | `blocked(no-ctl-map-readout)` - unchanged |
| creative-tab order | `build_creative_mode_tab_contents` adds stacks only | `blocked(content-tab-order)` - unchanged |

**Runs (adopted standing run, no new dispatch).** Run **49686291110** on `test/github-actions-cloudglass` (re-verified this pass: `gh run view --json status,conclusion,headBranch,headSha,createdAt` -> `completed`/`success`, branch `test/github-actions-cloudglass`, head sha `d240b75d3781`, created 2026-12-16T00:44:51Z), `ROUTE_DECISION backend=github kind=full` (`route-decision.txt`: `ROUTE_BACKEND=github`, `ROUTE_KIND=full`, `ROUTE_RATIONALE=forced by GHSLICE_BACKEND=github`, `ROUTE_DECISION backend=github kind=full run=49686291110`): fmt `EXIT:0`, clippy `EXIT:0` (0 warnings), unit **12 passed** `EXIT:0` (the lib target; the second target reports 0 tests), package build `EXIT:0`, e2e **PASS + `EXIT:0`**, inverted SELFTEST **FAIL + `EXIT:1`** (`FAIL: selftest: white cloud glass dropped 1, expected nothing (must FAIL)`). Its e2e PASS line records `instrument=harp,note=1` over orange cloud glass (stone control `basedrum`). No red/green pair was run: no product byte changed, and re-running identical bytes would redo verified work.

**Package.** Unchanged and delivered: **62,342 B**, SHA-256 `8b21c75aa48eaf5dd76f8948758ca5cfe48c53d43315026e1b3c4e6ce3dbc9e8`, version 0.2.3, `native-1/7ec3f5b…/e59da909…`. No rebuild (two-build byte-identity was proven in Slice 4; the bytes are identical now).

**Harness pre-edit inspection (owner ruling 2026-12-19).** `ports/cloudglass/tools/e2e.sh` already captures in the default leg: `--offscreen` at line 125, `ctl screenshot` at 483 (tint) and 560 (beacon), `SHOT_DIR` copies at 525-528 and 576. Nothing was added or edited because no in-game leg ran this slice.

**Final gates on the unchanged bytes (all exit 0).**

| gate | result |
|---|---|
| `check-slice.py cloudglass --strict` | `ok cloudglass: pin, ladder, both verdicts, notes`; `problems=0` |
| `check-e2e-logs.py cloudglass --strict` | `logs=10 ok=10 missing-exit=0 bad-exit=0` |
| `check-e2e-logs.py cloudglass --strict --shots` | `shot-problems=0` |
| `check-skills.py --notes ports/cloudglass --strict` | PASS |
| `check-skills.py --vision`/`--ci ports/cloudglass/notes.md` | PASS |
| `verify-sdk-package.py cloudglass` | `1/1 package(s) verified` (its log names are historical: `sdk-test.log` shows 10 tests and `fits-0a875da.log` the retired pin; the current runtime suite is 12 per the standing run) |

Visual: headless (pin-gated evidence-only slice: no new e2e leg was dispatched because the pin has no `instrument` field and no product byte could change; the harness supports `--offscreen`/`ctl screenshot`/`SHOT_DIR` (tools/e2e.sh:125,483,525-528,560,576) but frames cannot be produced without a new run of identical bytes, and the standing run 49686291110's frames were verified and deleted in Slice 4), no frames, no visual claim

CI: backend=github (adopted standing run 49686291110; ROUTE_DECISION backend=github kind=full run=49686291110; ROUTE_RATIONALE=forced by GHSLICE_BACKEND=github); single backend: no other backend tried

Skills: superpowers/using-superpowers,writing-plans,verification-before-completion; BeautifulRust/rust-best-practices

### Next slice (proposal)

The note-block *state* display stays `blocked(content-schema)` until a **pin move** (owner ruling + repin audit). Once the pin is adopted, the display-only slice is: add the instrument field to the sixteen declarations (`data/cloudglass/horizon/block/*.json`, exact key/value spelling re-verified at that pin - the tip's serde spelling is `"HAT"`), bump 0.2.3 -> 0.2.4, rebuild hosted, and assert in game that after a tune-click on a note block placed on `cloudglass:orange_cloud_glass`, the interact reply's `.block.state` reads `minecraft:note_block[instrument=hat,note=1,powered=false]` (today `instrument=harp,note=1`) while the stone control stays `instrument=basedrum,note=1`, and keep the played-hat phase green. Fix the packed README's stale 0.2.2 Contents row in the same rebuild. Tier `data`; otherwise the port is complete.

## Slice 15 - top-up re-gate at `7ec3f5b` (2026-12-22): pin-gated instrument/map/tab rows unchanged, no version

**Gate (first, before any edit).** The dispatch is the next re-gate pass after Slice 14: re-run the pin-gated instrument/map/tab checks at the campaign pin and record a new slice section; no product change is expected. The campaign pin is still **`7ec3f5b`** (`AGENTS.md` campaign pin, `ARCHITECTURE.md` §5); no owner pin ruling to the upstream tip exists in the tree and no repin audit for it was run, so no pin move is licensed in this slice.

- Licence: `licence-gate.py cloudglass` -> `cloudglass: MIT  status=ported -> dispatchable`, `LICENCE_EXIT:0` (MIT, rank 0).
- Dispatch: `dispatch-gate.py cloudglass` -> `cloudglass: licence -> MIT: ok` / `cloudglass: registry -> OURS on main (status=ported): publish an Update, never an Add`, `DISPATCH_EXIT:0`; `precheck-mod.py cloudglass` -> `PRECHECK_EXIT:3` (already ported - continuation only).
- Registry / PR state: `mods/cloudglass.toml` on `horizon-rust/horizon-mods` `main` heads at **0.2.3** (ours, `kind = "native-mod"`, `name = "Cloud Glass"`, `owners = ["AdLf0208"]`, `source = https://github.com/AdLf0208/cloud_glass`; version list 0.2.3/0.2.0/0.2.1/0.2.2 read via `gh api contents`); PR **#2446** `Update cloudglass 0.2.3` is **MERGED** (`gh pr view --json state,mergedAt,title`: 2026-12-16T01:32:56Z); `gh pr list --state open --search cloudglass` -> `[]`; the GitLab mirror has no open request either (`GET /projects/89912220/merge_requests?state=opened&search=cloudglass` -> `[]`). Next patch 0.2.4 is unused; nothing bumps.
- Manifest / delivered package re-measured: `horizon-mod.toml` `version = "0.2.3"`, `[native] horizon = 7ec3f5b46c…`, `mixins = e59da909…`; `cloudglass.hmod` **62,342 B**, SHA-256 `8b21c75aa48eaf5dd76f8948758ca5cfe48c53d43315026e1b3c4e6ce3dbc9e8`, **165 entries**, packed manifest 0.2.3 (`api = "0.2"`, `side = "both"`), `uses.json made_for 7ec3f5b46c…` (matches the brief's gate). The packed `README.md` Contents row still says 0.2.2 (line 56; stale text, no behaviour, corrected by the next product rebuild).
- Jar census re-derived: `CloudGlass-1.21.1-1.1.0.jar` (`ports/_shared/licence-cache/`, 83,371 B) -> **208 files**, 92 under `assets/cloudglass`; the sixteen blocks and their recipes/loot/lang are the whole carried set (no panes), as `FINDINGS.md` records (upstream sets `instrument(NoteBlockInstrument.HAT)`).

**The pin-gated instrument/map/tab rows, re-gated at `7ec3f5b` (exact symbols).**

- **Note-block state instrument**: `ports/_shared/pins/horizon-7ec3f5b/crates/horizon-mod-package/src/content.rs:131` `pub struct BlockProperties` - line 130 `#[serde(deny_unknown_fields)]`, 13 fields (hardness, explosion_resistance, light, dynamic_light, requires_tool, friction, map_color, sounds, random_ticks, render_shape, push_reaction, occludes, destroy_overlay), `grep -ci instrument` = **0**: no content field overrides the template-derived instrument, and a declaration carrying `"instrument"` would be **refused**, not ignored. `crates/horizon-mod-vocab/src/hooks/note_block_play.rs:25` `instrument: &mut NoteInstrument` is the **played sound**, not the state. `crates/horizon-mod-vocab/src/hooks/native_note_block_change.rs` documents `context` (dimension, position, instrument, old note) and a settable `new_note` (0-24) plus cancel - it can change the note, never the instrument. `crates/horizon-world/src/level/shapes.rs:1242` `note_block_instrument` reads `facts(above_state/below_state).instrument` and writes the note block's `instrument` state property - the state display is the facts row of the block above/below. `grep -rn 'fn .*instrument' crates/horizon-mod-vocab/src` -> **none**: no `BlockPart` method answers instrument. Verdict: **`blocked(content-schema)`** - unchanged.
- **Map colour (visual)** (Gaps 5): `crates/horizon-mod-vocab/src/host/block_states.rs:158` `block_state_map_color` exists as a host read, but `horizon-ctl` has no map-colour readout: `crates/horizon-client/src/game/runtime/blockctl.rs` replies with the state text only for `setblock` (:107) and `getblock` (:131), and `fill` (:126) returns `{"ok": true, "count": N}` - no reply carries a map colour. Verdict: **`blocked(no-ctl-map-readout)`** - unchanged; the declaration data is carried and unit-pinned.
- **Creative-tab order** (Gaps 6): `crates/horizon-mod-vocab/src/hooks/build_creative_mode_tab_contents.rs` - the hook adds stacks to **existing** tabs (`minecraft:ingredients` or another mod's `<mod id>:<name>`); it cannot create a tab or reorder the tab list. Verdict: **`blocked(content-tab-order)`** - unchanged.
- **Beacon beam tint / note played sound**: landed in Slice 4 (`BlockPart::beacon_color_multiplier`; `note_block_play` sets Hat) - no work.

**Pin watch (read-only; informs the next ruling, changes nothing here).** `check-pin-updates.py` (re-run this pass) -> `PIN MOVED: 2165 commit(s) ahead` (`horizon pin 7ec3f5b46c2c` -> `latest a8813cfb246b`; `mixins pin e59da9094f0c` -> `latest 4b21053b4915`), `PIN_CHECK_EXIT:2` (the tool's contract exit for a moved pin), with its own warning `hook/worldgen files changed - run the repin audit before dispatching` and `hooks/helpers: not measurable (no native-hooks.json at one end)`. The tip is **unchanged since Slice 14** (`a8813cfb246b`), so no new evidence file was written; the recorded quote still holds: `BlockProperties.instrument` at `content.rs:205` (`Option<NoteInstrument>`, serde `SCREAMING_SNAKE_CASE` at `:222`, so the declaration spelling at the tip is `"HAT"`, not the dispatch's `"hat"` - re-verify at an adopted pin). Evidence: `../_shared/evidence/cloudglass-topup/tip-a8813cfb246b-instrument.txt` (and the older `tip-d01099eec73b-instrument.txt`, `tip-652d41260c04-instrument.txt`, `tip-66f5deab-instrument.txt`). Adoption is a **pin move** (owner ruling + repin audit), which this dispatch does not carry.

**Coverage (no row changed from Slice 14).**

| row | pin surface at `7ec3f5b` | verdict |
|---|---|---|
| note-block state instrument | `BlockProperties` has no `instrument`; `note_block_change` sets `new_note`/cancel only | `blocked(content-schema)` - unchanged |
| note-block played sound | `note_block_play` mutable `NoteInstrument`; the hook sets Hat | landed (Slice 4), no work |
| beacon beam tint | `BlockPart::beacon_color_multiplier` | landed (Slice 4), no work |
| map colour (visual) | host read exists, no `horizon-ctl` map readout | `blocked(no-ctl-map-readout)` - unchanged |
| creative-tab order | `build_creative_mode_tab_contents` adds stacks only | `blocked(content-tab-order)` - unchanged |

**Runs (adopted standing run, no new dispatch).** Run **49686291110** on `test/github-actions-cloudglass` (re-verified this pass: `gh run view --json status,conclusion,headBranch,headSha,createdAt` -> `completed`/`success`, branch `test/github-actions-cloudglass`, head sha `d240b75d3781`, created 2026-12-16T00:44:51Z), `ROUTE_DECISION backend=github kind=full` (`route-decision.txt`: `ROUTE_BACKEND=github`, `ROUTE_KIND=full`, `ROUTE_RATIONALE=forced by GHSLICE_BACKEND=github`, `ROUTE_DECISION backend=github kind=full run=49686291110`): fmt `EXIT:0`, clippy `EXIT:0` (0 warnings), unit **12 passed** `EXIT:0` (the lib target; the second target reports 0 tests), package build `EXIT:0`, e2e **PASS + `EXIT:0`**, inverted SELFTEST **FAIL + `EXIT:1`** (`FAIL: selftest: white cloud glass dropped 1, expected nothing (must FAIL)`). Its e2e PASS line records `instrument=harp,note=1` over orange cloud glass (stone control `basedrum`). No red/green pair was run: no product byte changed, and re-running identical bytes would redo verified work.

**Package.** Unchanged and delivered: **62,342 B**, SHA-256 `8b21c75aa48eaf5dd76f8948758ca5cfe48c53d43315026e1b3c4e6ce3dbc9e8`, version 0.2.3, `native-1/7ec3f5b…/e59da909…`. No rebuild (two-build byte-identity was proven in Slice 4; the bytes are identical now).

**Harness pre-edit inspection (owner ruling 2026-12-19).** `ports/cloudglass/tools/e2e.sh` already captures in the default leg: `--offscreen` at line 125, `ctl screenshot` at 483 (tint) and 560 (beacon), `SHOT_DIR` copies at 525-528 and 576. Nothing was added or edited because no in-game leg ran this slice.

**Final gates on the unchanged bytes (all exit 0).**

| gate | result |
|---|---|
| `check-slice.py cloudglass --strict` | `ok cloudglass: pin, ladder, both verdicts, notes`; `problems=0` |
| `check-e2e-logs.py cloudglass --strict` | `logs=10 ok=10 missing-exit=0 bad-exit=0` |
| `check-e2e-logs.py cloudglass --strict --shots` | `shot-problems=0` |
| `check-skills.py --notes ports/cloudglass --strict` | PASS |
| `check-skills.py --vision`/`--ci ports/cloudglass/notes.md` | PASS |
| `verify-sdk-package.py cloudglass` | `1/1 package(s) verified` (its log names are historical: `sdk-test.log` shows 10 tests and `fits-0a875da.log` the retired pin; the current runtime suite is 12 per the standing run) |

Visual: headless (pin-gated evidence-only slice: no in-game leg ran - the pin has no `instrument` field and no product byte could change; the harness supports `--offscreen`/`ctl screenshot`/`SHOT_DIR` (tools/e2e.sh:125,483,525-528,560,576) but frames cannot be produced without a new run of identical bytes, and the standing run 49686291110's frames were verified and deleted in Slice 4), no frames, no visual claim

CI: backend=github (adopted standing run 49686291110; ROUTE_DECISION backend=github kind=full run=49686291110; ROUTE_RATIONALE=forced by GHSLICE_BACKEND=github); single backend: no other backend tried

Skills: superpowers/using-superpowers,writing-plans,verification-before-completion; BeautifulRust/rust-best-practices

### Next slice (proposal)

The note-block *state* display stays `blocked(content-schema)` until a **pin move** (owner ruling + repin audit). Once the pin is adopted, the display-only slice is: add the instrument field to the sixteen declarations (`data/cloudglass/horizon/block/*.json`, exact key/value spelling re-verified at that pin - the tip's serde spelling is `"HAT"`), bump 0.2.3 -> 0.2.4, rebuild hosted, and assert in game that after a tune-click on a note block placed on `cloudglass:orange_cloud_glass`, the interact reply's `.block.state` reads `minecraft:note_block[instrument=hat,note=1,powered=false]` (today `instrument=harp,note=1`) while the stone control stays `instrument=basedrum,note=1`, and keep the played-hat phase green. Fix the packed README's stale 0.2.2 Contents row in the same rebuild. Tier `data`; otherwise the port is complete.

## Slice 16 - top-up re-gate at `7ec3f5b` (2026-12-22): pin-gated instrument/map/tab rows unchanged, no version

**Gate (first, before any edit).** The dispatch is the next re-gate pass after Slice 15: re-run the pin-gated instrument/map/tab checks at the campaign pin and record a new slice section; no product change is expected. The campaign pin is still **`7ec3f5b`** (`AGENTS.md` campaign pin, `ARCHITECTURE.md` §5); no owner pin ruling to the upstream tip exists in the tree and no repin audit for it was run, so no pin move is licensed in this slice.

- Licence: `licence-gate.py cloudglass` -> `cloudglass: MIT  status=ported -> dispatchable`, `LICENCE_EXIT:0` (MIT, rank 0).
- Dispatch: `dispatch-gate.py cloudglass` -> `cloudglass: licence -> MIT: ok` / `cloudglass: registry -> OURS on main (status=ported): publish an Update, never an Add`, `DISPATCH_EXIT:0`; `precheck-mod.py cloudglass` -> `PRECHECK_EXIT:3` (already ported - continuation only).
- Registry / PR state: `mods/cloudglass.toml` on `horizon-rust/horizon-mods` `main` heads at **0.2.3** (ours, `kind = "native-mod"`, `name = "Cloud Glass"`, `owners = ["AdLf0208"]`, `source = https://github.com/AdLf0208/cloud_glass`; version list 0.2.3/0.2.0/0.2.1/0.2.2 read via `gh api contents`); PR **#2446** `Update cloudglass 0.2.3` is **MERGED** (`gh pr view --json state,mergedAt,title`: 2026-12-16T01:32:56Z); `gh pr list --state open --search cloudglass` -> `[]`. The GitLab mirror re-query did not complete this pass (network timeout, no verdict); no cloudglass request was open there at Slice 15. Next patch 0.2.4 is unused; nothing bumps.
- Manifest / delivered package re-measured: `horizon-mod.toml` `version = "0.2.3"`, `[native] horizon = 7ec3f5b46c…`, `mixins = e59da909…`; `cloudglass.hmod` **62,342 B**, SHA-256 `8b21c75aa48eaf5dd76f8948758ca5cfe48c53d43315026e1b3c4e6ce3dbc9e8`, **165 entries**, packed manifest 0.2.3 (`api = "0.2"`, `side = "both"`), `uses.json made_for 7ec3f5b46c…` (matches the brief's gate). The packed `README.md` Contents row still says 0.2.2 (line 56; stale text, no behaviour, corrected by the next product rebuild).
- Jar census re-derived: `CloudGlass-1.21.1-1.1.0.jar` (`ports/_shared/licence-cache/`, 83,371 B) -> **208 files**, 92 under `assets/cloudglass`; the sixteen blocks and their recipes/loot/lang are the whole carried set (no panes), as `FINDINGS.md` records (upstream sets `instrument(NoteBlockInstrument.HAT)`, `FINDINGS.md:56`).
- Declarations carry no instrument: `ports/cloudglass/data/cloudglass/horizon/block/` has **16** files and `grep -l instrument` finds **0** - the declarations stay within `BlockProperties`' schema.

**The pin-gated instrument/map/tab rows, re-gated at `7ec3f5b` (exact symbols).**

- **Note-block state instrument**: `ports/_shared/pins/horizon-7ec3f5b/crates/horizon-mod-package/src/content.rs:131` `pub struct BlockProperties` - line 130 `#[serde(deny_unknown_fields)]`, 13 fields (hardness, explosion_resistance, light, dynamic_light, requires_tool, friction, map_color, sounds, random_ticks, render_shape, push_reaction, occludes, destroy_overlay), `grep -ci instrument` = **0**: no content field overrides the template-derived instrument, and a declaration carrying `"instrument"` would be **refused**, not ignored. `crates/horizon-mod-vocab/src/hooks/note_block_play.rs:25` `instrument: &mut NoteInstrument` is the **played sound**, not the state. `crates/horizon-mod-vocab/src/hooks/native_note_block_change.rs` documents `context` (dimension, position, instrument, old note) and a settable `new_note` (0-24) plus cancel - it can change the note, never the instrument. `crates/horizon-world/src/level/shapes.rs:1242` `note_block_instrument` reads `facts(above_state/below_state).instrument` and writes the note block's `instrument` state property - the state display is the facts row of the block above/below. `grep -rn 'fn .*instrument' crates/horizon-mod-vocab/src` -> **none**: no `BlockPart` method answers instrument. Verdict: **`blocked(content-schema)`** - unchanged.
- **Map colour (visual)** (Gaps 5): `crates/horizon-mod-vocab/src/host/block_states.rs:158` `block_state_map_color` exists as a host read, but `horizon-ctl` has no map-colour readout: `crates/horizon-client/src/game/runtime/blockctl.rs` replies with the state text only for `setblock` (:107) and `getblock` (:131), and `fill` (:126) returns `{"ok": true, "count": N}` - no reply carries a map colour. Verdict: **`blocked(no-ctl-map-readout)`** - unchanged; the declaration data is carried and unit-pinned.
- **Creative-tab order** (Gaps 6): `crates/horizon-mod-vocab/src/hooks/build_creative_mode_tab_contents.rs` - the hook adds stacks to **existing** tabs (`minecraft:ingredients` or another mod's `<mod id>:<name>`); it cannot create a tab or reorder the tab list. Verdict: **`blocked(content-tab-order)`** - unchanged.
- **Beacon beam tint / note played sound**: landed in Slice 4 (`BlockPart::beacon_color_multiplier`; `note_block_play` sets Hat) - no work.

**Pin watch (read-only; informs the next ruling, changes nothing here).** `check-pin-updates.py` (first attempt timed out at 120 s; completed on retry, `PIN_CHECK_EXIT:2`) -> `PIN MOVED: 2165 commit(s) ahead` (`horizon pin 7ec3f5b46c2c` -> `latest a8813cfb246b`; `mixins pin e59da9094f0c` -> `latest 4b21053b4915`), with its own warnings `hook/worldgen files changed - run the repin audit before dispatching` and `catalog: unavailable at the pin, or the tip - the hook/helper delta cannot be measured here; compare surface.json instead`. A direct `gh api` read the same pass returned `horizon-rust/horizon` main head `89bf772eeb65` (compare `7ec3f5b46c2c...89bf772eeb65` -> 2166 commits ahead) - one more commit than the tool's read (the tip moved between reads, or the API served a stale head); either reading is a moved pin. The tip carries `BlockProperties.instrument` (`Option<NoteInstrument>`, serde `SCREAMING_SNAKE_CASE` at the tip, so the declaration spelling is `"HAT"`, not the dispatch's `"hat"` - re-verify at an adopted pin), recorded at `a8813cfb246b` in `../_shared/evidence/cloudglass-topup/tip-a8813cfb246b-instrument.txt` (older tips: `tip-d01099eec73b-`, `tip-652d41260c04-`, `tip-66f5deab-`). Adoption is a **pin move** (owner ruling + repin audit), which this dispatch does not carry.

**Coverage (no row changed from Slice 15).**

| row | pin surface at `7ec3f5b` | verdict |
|---|---|---|
| note-block state instrument | `BlockProperties` has no `instrument`; `note_block_change` sets `new_note`/cancel only | `blocked(content-schema)` - unchanged |
| note-block played sound | `note_block_play` mutable `NoteInstrument`; the hook sets Hat | landed (Slice 4), no work |
| beacon beam tint | `BlockPart::beacon_color_multiplier` | landed (Slice 4), no work |
| map colour (visual) | host read exists, no `horizon-ctl` map readout | `blocked(no-ctl-map-readout)` - unchanged |
| creative-tab order | `build_creative_mode_tab_contents` adds stacks only | `blocked(content-tab-order)` - unchanged |

**Runs (adopted standing run, no new dispatch).** Run **49686291110** on `test/github-actions-cloudglass` (re-verified this pass: `gh run view --json status,conclusion,headBranch,headSha,createdAt` -> `completed`/`success`, branch `test/github-actions-cloudglass`, head sha `d240b75d3781`, created 2026-12-16T00:44:51Z), `ROUTE_DECISION backend=github kind=full` (`route-decision.txt`: `ROUTE_BACKEND=github`, `ROUTE_KIND=full`, `ROUTE_RATIONALE=forced by GHSLICE_BACKEND=github`, `ROUTE_DECISION backend=github kind=full run=49686291110`): fmt `EXIT:0`, clippy `EXIT:0` (0 warnings), unit **12 passed** `EXIT:0` (the lib target; the second target reports 0 tests), package build `EXIT:0`, e2e **PASS + `EXIT:0`**, inverted SELFTEST **FAIL + `EXIT:1`** (`FAIL: selftest: white cloud glass dropped 1, expected nothing (must FAIL)`). Its e2e PASS line records `instrument=harp,note=1` over orange cloud glass (stone control `basedrum`). No red/green pair was run: no product byte changed, and re-running identical bytes would redo verified work.

**Package.** Unchanged and delivered: **62,342 B**, SHA-256 `8b21c75aa48eaf5dd76f8948758ca5cfe48c53d43315026e1b3c4e6ce3dbc9e8`, version 0.2.3, `native-1/7ec3f5b…/e59da909…`. No rebuild (two-build byte-identity was proven in Slice 4; the bytes are identical now).

**Harness pre-edit inspection (owner ruling 2026-12-19).** `ports/cloudglass/tools/e2e.sh` already captures in the default leg: `--offscreen` at line 125, `ctl screenshot` at 483 (tint) and 560 (beacon), `SHOT_DIR` copies at 525-528 and 576. Nothing was added or edited because no in-game leg ran this slice.

**Final gates on the unchanged bytes (all exit 0).**

| gate | result |
|---|---|
| `check-slice.py cloudglass --strict` | `ok cloudglass: pin, ladder, both verdicts, notes`; `problems=0` |
| `check-e2e-logs.py cloudglass --strict` | `logs=10 ok=10 missing-exit=0 bad-exit=0` |
| `check-e2e-logs.py cloudglass --strict --shots` | `shot-problems=0` |
| `check-skills.py --notes ports/cloudglass --strict` | PASS |
| `check-skills.py --vision`/`--ci ports/cloudglass/notes.md` | PASS |
| `verify-sdk-package.py cloudglass` | `1/1 package(s) verified` (its log names are historical: `sdk-test.log` shows 10 tests and `fits-0a875da.log` the retired pin; the current runtime suite is 12 per the standing run) |

Visual: headless (pin-gated evidence-only slice: no in-game leg ran - the pin has no `instrument` field and no product byte could change; the harness supports `--offscreen`/`ctl screenshot`/`SHOT_DIR` (tools/e2e.sh:125,483,525-528,560,576) but frames cannot be produced without a new run of identical bytes, and the standing run 49686291110's frames were verified and deleted in Slice 4), no frames, no visual claim

CI: backend=github (adopted standing run 49686291110; ROUTE_DECISION backend=github kind=full run=49686291110; ROUTE_RATIONALE=forced by GHSLICE_BACKEND=github); single backend: no other backend tried

Skills: superpowers/using-superpowers,writing-plans,verification-before-completion; BeautifulRust/rust-best-practices,rust-review

### Next slice (proposal)

The note-block *state* display stays `blocked(content-schema)` until a **pin move** (owner ruling + repin audit). Once the pin is adopted, the display-only slice is: add the instrument field to the sixteen declarations (`data/cloudglass/horizon/block/*.json`, exact key/value spelling re-verified at that pin - the tip's serde spelling is `"HAT"`), bump 0.2.3 -> 0.2.4, rebuild hosted, and assert in game that after a tune-click on a note block placed on `cloudglass:orange_cloud_glass`, the interact reply's `.block.state` reads `minecraft:note_block[instrument=hat,note=1,powered=false]` (today `instrument=harp,note=1`) while the stone control stays `instrument=basedrum,note=1`, and keep the played-hat phase green. Fix the packed README's stale 0.2.2 Contents row in the same rebuild. Tier `data`; otherwise the port is complete.

## Slice 17 - top-up re-gate at `7ec3f5b` (2026-12-22): pin-gated instrument/map/tab rows unchanged, no version

**Gate (first, before any edit).** The dispatch is the next re-gate pass after Slice 16: re-run the pin-gated instrument/map/tab checks at the campaign pin and record a new slice section; no product change is expected. The campaign pin is still **`7ec3f5b`** (`AGENTS.md` campaign pin, `ARCHITECTURE.md` §5); no owner pin ruling to the upstream tip exists in the tree and no repin audit for it was run, so no pin move is licensed in this slice.

- Licence: `licence-gate.py cloudglass` -> `cloudglass: MIT  status=ported -> dispatchable`, `LICENCE_EXIT:0` (MIT, rank 0).
- Dispatch: `dispatch-gate.py cloudglass` -> `cloudglass: licence -> MIT: ok` / `cloudglass: registry -> OURS on main (status=ported): publish an Update, never an Add`, `DISPATCH_EXIT:0`; `precheck-mod.py cloudglass` -> `PRECHECK_EXIT:3` (already ported - continuation only).
- Registry / PR state: `mods/cloudglass.toml` on `horizon-rust/horizon-mods` `main` heads at **0.2.3** (ours, `kind = "native-mod"`, `name = "Cloud Glass"`, `owners = ["AdLf0208"]`, `source = https://github.com/AdLf0208/cloud_glass`; version list 0.2.3/0.2.0/0.2.1/0.2.2 read via `gh api contents`); PR **#2446** `Update cloudglass 0.2.3` is **MERGED** (`gh pr view --json state,mergedAt,title`: 2026-12-16T01:32:56Z); `gh pr list --state open --search cloudglass` -> `[]`. The GitLab mirror re-query this pass answered `[]` (`GET /projects/89912220/merge_requests?state=opened&search=cloudglass`). Next patch 0.2.4 is unused; nothing bumps.
- Manifest / delivered package re-measured: `horizon-mod.toml` `version = "0.2.3"`, `[native] horizon = 7ec3f5b46c…`, `mixins = e59da909…`; `cloudglass.hmod` **62,342 B**, SHA-256 `8b21c75aa48eaf5dd76f8948758ca5cfe48c53d43315026e1b3c4e6ce3dbc9e8`, **165 entries**, packed manifest 0.2.3, `uses.json made_for 7ec3f5b46c…` (matches the brief's gate). The packed `README.md` Contents row still says 0.2.2 (stale text, no behaviour, corrected by the next product rebuild).
- Jar census re-derived: `CloudGlass-1.21.1-1.1.0.jar` (`ports/_shared/licence-cache/`, 83,371 B) -> **208 files**, 92 under `assets/cloudglass`; the sixteen blocks and their recipes/loot/lang are the whole carried set (no panes), as `FINDINGS.md` records (upstream sets `instrument(NoteBlockInstrument.HAT)`, `FINDINGS.md:56`).
- Declarations carry no instrument: `ports/cloudglass/data/cloudglass/horizon/block/` has **16** files and `grep -l instrument` finds **0** - the declarations stay within `BlockProperties`' schema.

**The pin-gated instrument/map/tab rows, re-gated at `7ec3f5b` (exact symbols).**

- **Note-block state instrument**: `ports/_shared/pins/horizon-7ec3f5b/crates/horizon-mod-package/src/content.rs:131` `pub struct BlockProperties` - line 130 `#[serde(deny_unknown_fields)]`, 13 fields (hardness, explosion_resistance, light, dynamic_light, requires_tool, friction, map_color, sounds, random_ticks, render_shape, push_reaction, occludes, destroy_overlay), `grep -ci instrument` = **0**: no content field overrides the template-derived instrument, and a declaration carrying `"instrument"` would be **refused**, not ignored. `crates/horizon-mod-vocab/src/hooks/note_block_play.rs:25` `instrument: &mut NoteInstrument` is the **played sound**, not the state. `crates/horizon-mod-vocab/src/hooks/native_note_block_change.rs` documents `context` (dimension, position, instrument, old note) and a settable `new_note` (0-24) plus cancel - it can change the note, never the instrument. `crates/horizon-world/src/level/shapes.rs:1242` `note_block_instrument` reads `facts(above_state/below_state).instrument` and writes the note block's `instrument` state property - the state display is the facts row of the block above/below. `grep -rn 'fn .*instrument' crates/horizon-mod-vocab/src` -> **none**: no `BlockPart` method answers instrument. Verdict: **`blocked(content-schema)`** - unchanged.
- **Map colour (visual)** (Gaps 5): `crates/horizon-mod-vocab/src/host/block_states.rs:158` `block_state_map_color` exists as a host read, but `horizon-ctl` has no map-colour readout: `crates/horizon-client/src/game/runtime/blockctl.rs` replies with the state text only for `setblock` (:107) and `getblock` (:131), and `fill` (:126) returns `{"ok": true, "count": N}` - no reply carries a map colour. Verdict: **`blocked(no-ctl-map-readout)`** - unchanged; the declaration data is carried and unit-pinned.
- **Creative-tab order** (Gaps 6): `crates/horizon-mod-vocab/src/hooks/build_creative_mode_tab_contents.rs` - the hook adds stacks to **existing** tabs (`minecraft:ingredients` or another mod's `<mod id>:<name>`); it cannot create a tab or reorder the tab list. Verdict: **`blocked(content-tab-order)`** - unchanged.
- **Beacon beam tint / note played sound**: landed in Slice 4 (`BlockPart::beacon_color_multiplier`; `note_block_play` sets Hat) - no work.

**Pin watch (read-only; informs the next ruling, changes nothing here).** `check-pin-updates.py` (re-run this pass) -> `PIN MOVED: 2166 commit(s) ahead` (`horizon pin 7ec3f5b46c2c` -> `latest 89bf772eeb65`; `mixins pin e59da9094f0c` -> `latest 4b21053b4915`), `PIN_CHECK_EXIT:2` (the tool's contract exit for a moved pin), with its own warning `hook/worldgen files changed - run the repin audit before dispatching` and `hooks/helpers: not measurable (no native-hooks.json at one end)`. The tool's tip read now agrees with Slice 16's direct `gh api` reading (`89bf772eeb65`). The tip still carries `BlockProperties.instrument` (`content.rs:205`, `Option<NoteInstrument>`, serde `SCREAMING_SNAKE_CASE` at `:222` behind `deserialize_note_instrument` at `:319`, so the declaration spelling at the tip is `"HAT"`, not the dispatch's `"hat"` - re-verify at an adopted pin). Evidence: `../_shared/evidence/cloudglass-topup/tip-89bf772eeb65-instrument.txt` (and the older `tip-a8813cfb246b-`, `tip-d01099eec73b-`, `tip-652d41260c04-`, `tip-66f5deab-` files). Adoption is a **pin move** (owner ruling + repin audit), which this dispatch does not carry.

**Coverage (no row changed from Slice 16).**

| row | pin surface at `7ec3f5b` | verdict |
|---|---|---|
| note-block state instrument | `BlockProperties` has no `instrument`; `note_block_change` sets `new_note`/cancel only | `blocked(content-schema)` - unchanged |
| note-block played sound | `note_block_play` mutable `NoteInstrument`; the hook sets Hat | landed (Slice 4), no work |
| beacon beam tint | `BlockPart::beacon_color_multiplier` | landed (Slice 4), no work |
| map colour (visual) | host read exists, no `horizon-ctl` map readout | `blocked(no-ctl-map-readout)` - unchanged |
| creative-tab order | `build_creative_mode_tab_contents` adds stacks only | `blocked(content-tab-order)` - unchanged |

**Runs (adopted standing run, no new dispatch).** Run **49686291110** on `test/github-actions-cloudglass` (re-verified this pass: `gh run view --json status,conclusion,headBranch,headSha,createdAt` -> `completed`/`success`, branch `test/github-actions-cloudglass`, head sha `d240b75d3781`, created 2026-12-16T00:44:51Z), `ROUTE_DECISION backend=github kind=full` (`route-decision.txt`: `ROUTE_BACKEND=github`, `ROUTE_KIND=full`, `ROUTE_RATIONALE=forced by GHSLICE_BACKEND=github`, `ROUTE_DECISION backend=github kind=full run=49686291110`): fmt `EXIT:0`, clippy `EXIT:0` (0 warnings), unit **12 passed** `EXIT:0` (the lib target; the second target reports 0 tests), package build `EXIT:0`, e2e **PASS + `EXIT:0`**, inverted SELFTEST **FAIL + `EXIT:1`** (`FAIL: selftest: white cloud glass dropped 1, expected nothing (must FAIL)`). Its e2e PASS line records `instrument=harp,note=1` over orange cloud glass (stone control `basedrum`). No red/green pair was run: no product byte changed, and re-running identical bytes would redo verified work.

**Package.** Unchanged and delivered: **62,342 B**, SHA-256 `8b21c75aa48eaf5dd76f8948758ca5cfe48c53d43315026e1b3c4e6ce3dbc9e8`, version 0.2.3, `native-1/7ec3f5b…/e59da909…`. No rebuild (two-build byte-identity was proven in Slice 4; the bytes are identical now).

**Harness pre-edit inspection (owner ruling 2026-12-19).** `ports/cloudglass/tools/e2e.sh` already captures in the default leg: `--offscreen` at line 125, `ctl screenshot` at 483 (tint) and 560 (beacon), `SHOT_DIR` copies at 525-528 and 576. Nothing was added or edited because no in-game leg ran this slice.

**Final gates on the unchanged bytes (all exit 0).**

| gate | result |
|---|---|
| `check-slice.py cloudglass --strict` | `ok cloudglass: pin, ladder, both verdicts, notes`; `problems=0` |
| `check-e2e-logs.py cloudglass --strict` | `logs=10 ok=10 missing-exit=0 bad-exit=0` |
| `check-e2e-logs.py cloudglass --strict --shots` | `shot-problems=0` |
| `check-skills.py --notes ports/cloudglass --strict` | PASS |
| `check-skills.py --vision`/`--ci ports/cloudglass/notes.md` | PASS |
| `verify-sdk-package.py cloudglass` | `1/1 package(s) verified` (its log names are historical: `sdk-test.log` shows 10 tests and `fits-0a875da.log` the retired pin; the current runtime suite is 12 per the standing run) |

Visual: headless (pin-gated evidence-only slice: no in-game leg ran - the pin has no `instrument` field and no product byte could change; the harness supports `--offscreen`/`ctl screenshot`/`SHOT_DIR` (tools/e2e.sh:125,483,525-528,560,576) but frames cannot be produced without a new run of identical bytes, and the standing run 49686291110's frames were verified and deleted in Slice 4), no frames, no visual claim

CI: backend=github (adopted standing run 49686291110; ROUTE_DECISION backend=github kind=full run=49686291110; ROUTE_RATIONALE=forced by GHSLICE_BACKEND=github); single backend: no other backend tried

Skills: superpowers/using-superpowers,writing-plans,verification-before-completion; BeautifulRust/rust-best-practices,rust-review

### Next slice (proposal)

The note-block *state* display stays `blocked(content-schema)` until a **pin move** (owner ruling + repin audit). Once the pin is adopted, the display-only slice is: add the instrument field to the sixteen declarations (`data/cloudglass/horizon/block/*.json`, exact key/value spelling re-verified at that pin - the tip's serde spelling is `"HAT"`), bump 0.2.3 -> 0.2.4, rebuild hosted, and assert in game that after a tune-click on a note block placed on `cloudglass:orange_cloud_glass`, the interact reply's `.block.state` reads `minecraft:note_block[instrument=hat,note=1,powered=false]` (today `instrument=harp,note=1`) while the stone control stays `instrument=basedrum,note=1`, and keep the played-hat phase green. Fix the packed README's stale 0.2.2 Contents row in the same rebuild. Tier `data`; otherwise the port is complete.

## Slice 18 - top-up re-gate at `7ec3f5b` (2026-12-22): pin-gated instrument/map/tab rows unchanged, no version

**Gate (first, before any edit).** The dispatch is the next re-gate pass after Slice 17: re-run the pin-gated instrument/map/tab checks at the campaign pin and record a new slice section; no product change is expected. The campaign pin is still **`7ec3f5b`** (`AGENTS.md` campaign pin, `ARCHITECTURE.md` §5); no owner pin ruling to the upstream tip exists in the tree and no repin audit for it was run, so no pin move is licensed in this slice.

- Licence: `licence-gate.py cloudglass` -> `cloudglass: MIT  status=ported -> dispatchable`, `LICENCE_EXIT:0` (MIT, rank 0).
- Dispatch: `dispatch-gate.py cloudglass` -> `cloudglass: licence -> MIT: ok` / `cloudglass: registry -> OURS on main (status=ported): publish an Update, never an Add`, `DISPATCH_EXIT:0`; `precheck-mod.py cloudglass` -> `PRECHECK_EXIT:3` (already ported - continuation only).
- Registry / PR state: `mods/cloudglass.toml` on `horizon-rust/horizon-mods` `main` heads at **0.2.3** (ours, `kind = "native-mod"`, `name = "Cloud Glass"`, `owners = ["AdLf0208"]`, `source = https://github.com/AdLf0208/cloud_glass`; version list 0.2.3/0.2.0/0.2.1/0.2.2 read via `gh api contents`); PR **#2446** `Update cloudglass 0.2.3` is **MERGED** (`gh pr view --json state,mergedAt,title`: 2026-12-16T01:32:56Z); `gh pr list --state open --search cloudglass` -> `[]`. Next patch 0.2.4 is unused; nothing bumps.
- Manifest / delivered package re-measured: `horizon-mod.toml` `version = "0.2.3"`, `[native] horizon = 7ec3f5b46c…`, `mixins = e59da909…`; `cloudglass.hmod` **62,342 B**, SHA-256 `8b21c75aa48eaf5dd76f8948758ca5cfe48c53d43315026e1b3c4e6ce3dbc9e8`, **165 entries**, packed manifest 0.2.3, `uses.json made_for 7ec3f5b46c…` (matches the brief's gate). The packed `README.md` Contents row still says 0.2.2 (line 56; stale text, no behaviour, corrected by the next product rebuild).
- Jar census re-derived: `CloudGlass-1.21.1-1.1.0.jar` (`ports/_shared/licence-cache/`, 83,371 B) -> **208 files**, 92 under `assets/cloudglass`; the sixteen blocks and their recipes/loot/lang are the whole carried set (no panes), as `FINDINGS.md` records (upstream sets `instrument(NoteBlockInstrument.HAT)`, `FINDINGS.md:56`).
- Declarations carry no instrument: `ports/cloudglass/data/cloudglass/horizon/block/` has **16** files and `grep -l instrument` finds **0** - the declarations stay within `BlockProperties`' schema.

**The pin-gated instrument/map/tab rows, re-gated at `7ec3f5b` (exact symbols).**

- **Note-block state instrument**: `ports/_shared/pins/horizon-7ec3f5b/crates/horizon-mod-package/src/content.rs:131` `pub struct BlockProperties` - line 130 `#[serde(deny_unknown_fields)]`, 13 fields (hardness, explosion_resistance, light, dynamic_light, requires_tool, friction, map_color, sounds, random_ticks, render_shape, push_reaction, occludes, destroy_overlay), `grep -ci instrument` = **0**: no content field overrides the template-derived instrument, and a declaration carrying `"instrument"` would be **refused**, not ignored. `crates/horizon-mod-vocab/src/hooks/note_block_play.rs:25` `instrument: &mut NoteInstrument` is the **played sound**, not the state. `crates/horizon-mod-vocab/src/hooks/native_note_block_change.rs` documents `context` (dimension, position, instrument, old note) and a settable `new_note` (0-24) plus cancel - it can change the note, never the instrument. `crates/horizon-world/src/level/shapes.rs:1242` `note_block_instrument` reads `facts(above_state/below_state).instrument` and writes the note block's `instrument` state property - the state display is the facts row of the block above/below. `grep -rn 'fn .*instrument' crates/horizon-mod-vocab/src` -> **none**: no `BlockPart` method answers instrument. Verdict: **`blocked(content-schema)`** - unchanged.
- **Map colour (visual)** (Gaps 5): `crates/horizon-mod-vocab/src/host/block_states.rs:158` `block_state_map_color` exists as a host read, but `horizon-ctl` has no map-colour readout: `crates/horizon-client/src/game/runtime/blockctl.rs` replies with the state text only for `setblock` (:107) and `getblock` (:131), and `fill` (:126) returns `{"ok": true, "count": N}` - no reply carries a map colour. Verdict: **`blocked(no-ctl-map-readout)`** - unchanged; the declaration data is carried and unit-pinned.
- **Creative-tab order** (Gaps 6): `crates/horizon-mod-vocab/src/hooks/build_creative_mode_tab_contents.rs` - the hook adds stacks to **existing** tabs (`minecraft:ingredients` or another mod's `<mod id>:<name>`); it cannot create a tab or reorder the tab list. Verdict: **`blocked(content-tab-order)`** - unchanged.
- **Beacon beam tint / note played sound**: landed in Slice 4 (`BlockPart::beacon_color_multiplier`; `note_block_play` sets Hat) - no work.

**Pin watch (read-only; informs the next ruling, changes nothing here).** `check-pin-updates.py` (first attempt timed out at 180 s; completed on retry) -> `PIN MOVED: 2180 commit(s) ahead` (`horizon pin 7ec3f5b46c2c` -> `latest e76584649bc9`; `mixins pin e59da9094f0c` -> `latest 4b21053b4915`), `PIN_CHECK_EXIT:2` (the tool's contract exit for a moved pin), with its own warnings `hook/worldgen files changed - run the repin audit before dispatching` and `hooks/helpers: not measurable (no native-hooks.json at one end)`. The tip moved 14 commits since Slice 17 (`89bf772eeb65` -> `e76584649bc9`) and still carries `BlockProperties.instrument` (`content.rs:205`, `Option<NoteInstrument>`, serde `SCREAMING_SNAKE_CASE` at `:222` behind `deserialize_note_instrument` at `:319`, so the declaration spelling at the tip is `"HAT"`, not the dispatch's `"hat"` - re-verify at an adopted pin). Evidence: `../_shared/evidence/cloudglass-topup/tip-e76584649bc9-instrument.txt` (and the older `tip-89bf772eeb65-`, `tip-a8813cfb246b-`, `tip-d01099eec73b-`, `tip-652d41260c04-`, `tip-66f5deab-` files). Adoption is a **pin move** (owner ruling + repin audit), which this dispatch does not carry.

**Coverage (no row changed from Slice 17).**

| row | pin surface at `7ec3f5b` | verdict |
|---|---|---|
| note-block state instrument | `BlockProperties` has no `instrument`; `note_block_change` sets `new_note`/cancel only | `blocked(content-schema)` - unchanged |
| note-block played sound | `note_block_play` mutable `NoteInstrument`; the hook sets Hat | landed (Slice 4), no work |
| beacon beam tint | `BlockPart::beacon_color_multiplier` | landed (Slice 4), no work |
| map colour (visual) | host read exists, no `horizon-ctl` map readout | `blocked(no-ctl-map-readout)` - unchanged |
| creative-tab order | `build_creative_mode_tab_contents` adds stacks only | `blocked(content-tab-order)` - unchanged |

**Runs (adopted standing run, no new dispatch).** Run **49686291110** on `test/github-actions-cloudglass` (re-verified this pass: `gh run view --json status,conclusion,headBranch,headSha,createdAt` -> `completed`/`success`, branch `test/github-actions-cloudglass`, head sha `d240b75d3781`, created 2026-12-16T00:44:51Z), `ROUTE_DECISION backend=github kind=full` (`route-decision.txt`: `ROUTE_BACKEND=github`, `ROUTE_KIND=full`, `ROUTE_RATIONALE=forced by GHSLICE_BACKEND=github`, `ROUTE_DECISION backend=github kind=full run=49686291110`): fmt `EXIT:0`, clippy `EXIT:0` (0 warnings), unit **12 passed** `EXIT:0` (the lib target; the second target reports 0 tests), package build `EXIT:0`, e2e **PASS + `EXIT:0`**, inverted SELFTEST **FAIL + `EXIT:1`** (`FAIL: selftest: white cloud glass dropped 1, expected nothing (must FAIL)`). Its e2e PASS line records `instrument=harp,note=1` over orange cloud glass (stone control `basedrum`). No red/green pair was run: no product byte changed, so there is no red run and no new green run id - re-running identical bytes would redo verified work.

**Package.** Unchanged and delivered: **62,342 B**, SHA-256 `8b21c75aa48eaf5dd76f8948758ca5cfe48c53d43315026e1b3c4e6ce3dbc9e8`, version 0.2.3, `native-1/7ec3f5b…/e59da909…`. No rebuild (two-build byte-identity was proven in Slice 4; the bytes are identical now).

**Harness pre-edit inspection (owner ruling 2026-12-19).** `ports/cloudglass/tools/e2e.sh` already captures in the default leg: `--offscreen` at line 125, `ctl screenshot` at 483 (tint) and 560 (beacon), `SHOT_DIR` copies at 525-528 and 576. Nothing was added or edited because no in-game leg ran this slice.

**Final gates on the unchanged bytes (all exit 0).**

| gate | result |
|---|---|
| `check-slice.py cloudglass --strict` | `ok cloudglass: pin, ladder, both verdicts, notes`; `problems=0` |
| `check-e2e-logs.py cloudglass --strict` | `logs=10 ok=10 missing-exit=0 bad-exit=0` |
| `check-e2e-logs.py cloudglass --strict --shots` | `shot-problems=0` |
| `check-skills.py --notes ports/cloudglass --strict` | PASS |
| `check-skills.py --vision`/`--ci ports/cloudglass/notes.md` | PASS |
| `verify-sdk-package.py cloudglass` | `1/1 package(s) verified` (its log names are historical: `sdk-test.log` shows 10 tests and `fits-0a875da.log` the retired pin; the current runtime suite is 12 per the standing run) |

Visual: headless (pin-gated evidence-only slice: no in-game leg ran - the pin has no `instrument` field and no product byte could change; the harness supports `--offscreen`/`ctl screenshot`/`SHOT_DIR` (tools/e2e.sh:125,483,525-528,560,576) but frames cannot be produced without a new run of identical bytes, and the standing run 49686291110's frames were verified and deleted in Slice 4), no frames, no visual claim

CI: backend=github (adopted standing run 49686291110; ROUTE_DECISION backend=github kind=full run=49686291110; ROUTE_RATIONALE=forced by GHSLICE_BACKEND=github); single backend: no other backend tried

Skills: superpowers/using-superpowers,writing-plans,verification-before-completion; BeautifulRust/none (no Rust change)

### Next slice (proposal)

The note-block *state* display stays `blocked(content-schema)` until a **pin move** (owner ruling + repin audit). Once the pin is adopted, the display-only slice is: add the instrument field to the sixteen declarations (`data/cloudglass/horizon/block/*.json`, exact key/value spelling re-verified at that pin - the tip's serde spelling is `"HAT"`), bump 0.2.3 -> 0.2.4, rebuild hosted, and assert in game that after a tune-click on a note block placed on `cloudglass:orange_cloud_glass`, the interact reply's `.block.state` reads `minecraft:note_block[instrument=hat,note=1,powered=false]` (today `instrument=harp,note=1`) while the stone control stays `instrument=basedrum,note=1`, and keep the played-hat phase green. Fix the packed README's stale 0.2.2 Contents row in the same rebuild. Tier `data`; otherwise the port is complete.

## Slice 19 - top-up re-gate at `7ec3f5b` (2026-12-22): pin-gated instrument/map/tab rows unchanged, no version

**Gate (first, before any edit).** The dispatch is the next re-gate pass after Slice 18: re-run the pin-gated instrument/map/tab checks at the campaign pin and record a new slice section; no product change is expected. The campaign pin is still **`7ec3f5b`** (`AGENTS.md` campaign pin, `ARCHITECTURE.md` §5); no owner pin ruling to the upstream tip exists in the tree and no repin audit for it was run, so no pin move is licensed in this slice.

- Live-owner check: `opencode api GET /api/session/active` joined with `/api/session` titles - the only active session titled for this port is this one (`ses_d63d69a20ffe…`, "cloudglass topup slice"); no other live writer owns `ports/cloudglass`.
- Licence: `licence-gate.py cloudglass` -> `cloudglass: MIT  status=ported -> dispatchable`, `LICENCE_EXIT:0` (MIT, rank 0).
- Dispatch: `dispatch-gate.py cloudglass` -> `cloudglass: licence -> MIT: ok` / `cloudglass: registry -> OURS on main (status=ported): publish an Update, never an Add`, `DISPATCH_EXIT:0`; `precheck-mod.py cloudglass` -> `PRECHECK_EXIT:3` (already ported - continuation only).
- Registry / PR state: `mods/cloudglass.toml` on `horizon-rust/horizon-mods` `main` heads at **0.2.3** (ours, `kind = "native-mod"`, `name = "Cloud Glass"`, `owners = ["AdLf0208"]`, `source = https://github.com/AdLf0208/cloud_glass`; version list 0.2.3/0.2.0/0.2.1/0.2.2 read via `gh api contents`); PR **#2446** `Update cloudglass 0.2.3` is **MERGED** (`gh pr view --json state,mergedAt,title` this pass: 2026-12-16T01:32:56Z); `gh pr list --state open --search cloudglass` -> `[]`. Next patch 0.2.4 is unused; nothing bumps.
- Manifest / delivered package re-measured: `horizon-mod.toml` `version = "0.2.3"`, `[native] horizon = 7ec3f5b46c…`, `mixins = e59da909…`; `cloudglass.hmod` **62,342 B**, SHA-256 `8b21c75aa48eaf5dd76f8948758ca5cfe48c53d43315026e1b3c4e6ce3dbc9e8`, **165 entries**, packed manifest 0.2.3 (matches the brief's gate). The packed `README.md` Contents row still says 0.2.2 (and "10 tests"; stale text, no behaviour, corrected by the next product rebuild).
- Jar census re-derived: `CloudGlass-1.21.1-1.1.0.jar` (`ports/_shared/licence-cache/`, 83,371 B) -> **208 files**, 92 under `assets/cloudglass`; the sixteen blocks and their recipes/loot/lang are the whole carried set (no panes), as `FINDINGS.md` records (upstream sets `instrument(NoteBlockInstrument.HAT)`, `FINDINGS.md:56`).
- Declarations carry no instrument: `ports/cloudglass/data/cloudglass/horizon/block/` has **16** files and `grep -l instrument` finds **0** - the declarations stay within `BlockProperties`' schema (e.g. `orange_cloud_glass.json`: template `minecraft:cobweb`, hardness 0.3, explosion_resistance 0.3, map_color 15, requires_tool false, sounds `minecraft:glass`, item true).

**The pin-gated instrument/map/tab rows, re-gated at `7ec3f5b` (exact symbols; evidence `../_shared/evidence/cloudglass-topup/regate-7ec3f5b-slice19.txt`).**

- **Note-block state instrument**: `ports/_shared/pins/horizon-7ec3f5b/crates/horizon-mod-package/src/content.rs:131` `pub struct BlockProperties` - line 130 `#[serde(deny_unknown_fields)]`, 13 fields (hardness, explosion_resistance, light, dynamic_light, requires_tool, friction, map_color, sounds, random_ticks, render_shape, push_reaction, occludes, destroy_overlay), `grep -i instrument` = **0 hits (exit 1)**: no content field overrides the template-derived instrument, and a declaration carrying `"instrument"` would be **refused**, not ignored. `crates/horizon-mod-vocab/src/hooks/note_block_play.rs:25` `instrument: &mut NoteInstrument` is the **played sound**, not the state. `crates/horizon-mod-vocab/src/client/types.rs:411` `NoteBlockChange` carries `dimension`, `pos`, `instrument` (read-only, "before tuning", :417) and `old_note` (:419); the `note_block_change` hook's `out = "cancel"` (`hooks/native_note_block_change.rs:12`) and its `new_note: &mut i32` binding (`horizon-client/src/game/native_hooks/native_note_block_change.rs:13`) can change the note, never the instrument. `crates/horizon-world/src/level/shapes.rs:1242` `note_block_instrument` reads `facts(above_state/below_state).instrument` and writes the note block's `instrument` state property - the state display is the facts row of the block above/below. `grep -rn 'fn .*instrument' crates/horizon-mod-vocab/src` -> **none (exit 1)**: no `BlockPart` method answers instrument. Verdict: **`blocked(content-schema)`** - unchanged.
- **Map colour (visual)** (Gaps 5): `crates/horizon-mod-vocab/src/host/block_states.rs:158` `block_state_map_color` exists as a host read, but `horizon-ctl` has no map-colour readout: `crates/horizon-client/src/game/runtime/blockctl.rs` replies with the state text only for `setblock` (:107) and `getblock` (:131), and `fill` (:126) returns `{"ok": true, "count": N}` - no reply carries a map colour. Verdict: **`blocked(no-ctl-map-readout)`** - unchanged; the declaration data is carried (`map_color: 15` for orange) and unit-pinned (`runtime.rs` colour-table tests).
- **Creative-tab order** (Gaps 6): `crates/horizon-mod-vocab/src/hooks/build_creative_mode_tab_contents.rs` - `contract = "collect"`, `out = "items"` (:18-19): the hook adds stacks to **existing** tabs (`minecraft:ingredients` or another mod's `<mod id>:<name>`); it cannot create a tab or reorder the tab list. Verdict: **`blocked(content-tab-order)`** - unchanged.
- **Beacon beam tint / note played sound**: landed in Slice 4 (`support.rs:73` sets `NoteInstrument::Hat`; `support.rs:85` `beacon_color_multiplier`; `runtime.rs` 12 tests) - no work.

**Pin watch (read-only; informs the next ruling, changes nothing here).** `check-pin-updates.py` (300 s budget, completed this pass) -> `PIN MOVED: 2180 commit(s) ahead` (`horizon pin 7ec3f5b46c2c` -> `latest e76584649bc9`; `mixins pin e59da9094f0c` -> `latest 4b21053b4915`), `PIN_CHECK_EXIT:2` (the tool's contract exit for a moved pin), with its own warnings `hook/worldgen files changed - run the repin audit before dispatching` and `hooks/helpers: not measurable (no native-hooks.json at one end)`; cross-checked with short `gh api` calls (horizon latest `e76584649bc9ce36…`, mixins latest `4b21053b4915…`). The tip is the same sha Slice 18 read and still carries `BlockProperties.instrument` (`content.rs:203-205`, `Option<NoteInstrument>`, serde `SCREAMING_SNAKE_CASE` at `:222` behind `deserialize_note_instrument` at `:319`, so the declaration spelling at the tip is `"HAT"`, not the dispatch's `"hat"` - re-verify at an adopted pin). Evidence: `../_shared/evidence/cloudglass-topup/tip-e76584649bc9-instrument-slice19.txt`. Adoption is a **pin move** (owner ruling + repin audit), which this dispatch does not carry.

**Coverage (no row changed from Slice 18).**

| row | pin surface at `7ec3f5b` | verdict |
|---|---|---|
| note-block state instrument | `BlockProperties` has no `instrument`; `note_block_change` sets `new_note`/cancel only | `blocked(content-schema)` - unchanged |
| note-block played sound | `note_block_play` mutable `NoteInstrument`; the hook sets Hat | landed (Slice 4), no work |
| beacon beam tint | `BlockPart::beacon_color_multiplier` | landed (Slice 4), no work |
| map colour (visual) | host read exists, no `horizon-ctl` map readout | `blocked(no-ctl-map-readout)` - unchanged |
| creative-tab order | `build_creative_mode_tab_contents` adds stacks only | `blocked(content-tab-order)` - unchanged |

**Runs (adopted standing run, no new dispatch).** Run **49686291110** on `test/github-actions-cloudglass` (re-verified this pass: `gh run view --json status,conclusion,headBranch,headSha,createdAt` -> `completed`/`success`, branch `test/github-actions-cloudglass`, head sha `d240b75d3781`, created 2026-12-16T00:44:51Z), `ROUTE_DECISION backend=github kind=full` (`route-decision.txt`: `ROUTE_BACKEND=github`, `ROUTE_KIND=full`, `ROUTE_RATIONALE=forced by GHSLICE_BACKEND=github`, `ROUTE_DECISION backend=github kind=full run=49686291110`): fmt `EXIT:0`, clippy `EXIT:0` (0 warnings), unit **12 passed** `EXIT:0` (the lib target; the second target reports 0 tests), package build `EXIT:0`, e2e **PASS + `EXIT:0`**, inverted SELFTEST **FAIL + `EXIT:1`** (`FAIL: selftest: white cloud glass dropped 1, expected nothing (must FAIL)`). Its e2e PASS line records `instrument=harp,note=1` over orange cloud glass (stone control `basedrum`). No red/green pair was run: no product byte changed, so there is no red run and no new green run id - re-running identical bytes would redo verified work.

**Package.** Unchanged and delivered: **62,342 B**, SHA-256 `8b21c75aa48eaf5dd76f8948758ca5cfe48c53d43315026e1b3c4e6ce3dbc9e8`, version 0.2.3, `native-1/7ec3f5b…/e59da909…`. No rebuild (two-build byte-identity was proven in Slice 4; the bytes are identical now).

**Harness pre-edit inspection (owner ruling 2026-12-19).** `ports/cloudglass/tools/e2e.sh` already captures in the default leg: `--offscreen` at line 125, `ctl screenshot` at 483 (tint) and 560 (beacon), `SHOT_DIR` copies at 525-528 and 576. Nothing was added or edited because no in-game leg ran this slice.

**Final gates on the unchanged bytes (all exit 0).**

| gate | result |
|---|---|
| `check-slice.py cloudglass --strict` | `ok cloudglass: pin, ladder, both verdicts, notes`; `problems=0` |
| `check-e2e-logs.py cloudglass --strict` | `logs=10 ok=10 missing-exit=0 bad-exit=0` |
| `check-e2e-logs.py cloudglass --strict --shots` | `shot-problems=0` |
| `check-skills.py --notes ports/cloudglass --strict` | PASS |
| `check-skills.py --vision`/`--ci ports/cloudglass/notes.md` | PASS |
| `verify-sdk-package.py cloudglass` | `1/1 package(s) verified` (its log names are historical: `sdk-test.log` shows 10 tests and `fits-0a875da.log` the retired pin; the current runtime suite is 12 per the standing run) |

Visual: headless (pin-gated evidence-only slice: no in-game leg ran - the pin has no `instrument` field and no product byte could change; the harness supports `--offscreen`/`ctl screenshot`/`SHOT_DIR` (tools/e2e.sh:125,483,525-528,560,576) but frames cannot be produced without a new run of identical bytes, and the standing run 49686291110's frames were verified and deleted in Slice 4), no frames, no visual claim

CI: backend=github (adopted standing run 49686291110; ROUTE_DECISION backend=github kind=full run=49686291110; ROUTE_RATIONALE=forced by GHSLICE_BACKEND=github); single backend: no other backend tried

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices (loaded; no Rust change)

### Next slice (proposal)

The note-block *state* display stays `blocked(content-schema)` until a **pin move** (owner ruling + repin audit). Once the pin is adopted, the display-only slice is: add the instrument field to the sixteen declarations (`data/cloudglass/horizon/block/*.json`, exact key/value spelling re-verified at that pin - the tip's serde spelling is `"HAT"`), bump 0.2.3 -> 0.2.4, rebuild hosted, and assert in game that after a tune-click on a note block placed on `cloudglass:orange_cloud_glass`, the interact reply's `.block.state` reads `minecraft:note_block[instrument=hat,note=1,powered=false]` (today `instrument=harp,note=1`) while the stone control stays `instrument=basedrum,note=1`, and keep the played-hat phase green. Fix the packed README's stale 0.2.2 Contents row in the same rebuild. Tier `data`; otherwise the port is complete.

## Slice 20 - top-up re-gate at `7ec3f5b` (2026-12-22): pin-gated instrument/map/tab rows unchanged, no version

**Gate (first, before any edit).** The dispatch is the next re-gate pass after Slice 19: re-run the pin-gated instrument/map/tab checks at the campaign pin and record a new slice section; no product change is expected. The campaign pin is still **`7ec3f5b`** (`AGENTS.md` campaign pin, `ARCHITECTURE.md` §5); no owner pin ruling to the upstream tip exists in the tree and no repin audit for it was run, so no pin move is licensed in this slice.

- Live-owner check: `opencode api GET /api/session/active` joined with `/api/session` titles - 45 active sessions, and the only one titled for this port is this dispatch (`ses_d63cc6f9dffe…`, "cloudglass topup slice"); no other live writer owns `ports/cloudglass`.
- Licence: `licence-gate.py cloudglass` -> `cloudglass: MIT  status=ported -> dispatchable`, `LICENCE_EXIT:0` (MIT, rank 0).
- Dispatch: `dispatch-gate.py cloudglass` -> `cloudglass: licence -> MIT: ok` / `cloudglass: registry -> OURS on main (status=ported): publish an Update, never an Add`, `DISPATCH_EXIT:0`; `precheck-mod.py cloudglass` -> `PRECHECK_EXIT:3` (already ported - continuation only).
- Registry / PR state: `mods/cloudglass.toml` on `horizon-rust/horizon-mods` `main` heads at **0.2.3** (ours, `kind = "native-mod"`, `name = "Cloud Glass"`, `owners = ["AdLf0208"]`, `source = https://github.com/AdLf0208/cloud_glass`; version list 0.2.3/0.2.0/0.2.1/0.2.2 read via `gh api contents`); PR **#2446** `Update cloudglass 0.2.3` is **MERGED** (`gh pr view --json state,mergedAt,title` this pass: 2026-12-16T01:32:56Z); `gh pr list --state open --search cloudglass` -> `[]`. Next patch 0.2.4 is unused; nothing bumps.
- Manifest / delivered package re-measured: `horizon-mod.toml` `version = "0.2.3"`, `[native] horizon = 7ec3f5b46c…`, `mixins = e59da909…`; `cloudglass.hmod` **62,342 B**, SHA-256 `8b21c75aa48eaf5dd76f8948758ca5cfe48c53d43315026e1b3c4e6ce3dbc9e8`, **165 entries**, packed manifest 0.2.3 (matches the brief's gate). The packed `README.md` Contents row still says 0.2.2 (and "10 tests"; stale text, no behaviour, corrected by the next product rebuild).
- Jar census re-derived: `CloudGlass-1.21.1-1.1.0.jar` (`ports/_shared/licence-cache/`) -> **208 files**, 92 under `assets/cloudglass`; the sixteen blocks and their recipes/loot/lang are the whole carried set (no panes), as `FINDINGS.md` records (upstream sets `instrument(NoteBlockInstrument.HAT)`, `FINDINGS.md:56`).
- Declarations carry no instrument: `ports/cloudglass/data/cloudglass/horizon/block/` has **16** files and `grep -l instrument` finds **0** - the declarations stay within `BlockProperties`' schema.

**The pin-gated instrument/map/tab rows, re-gated at `7ec3f5b` (exact symbols; evidence `../_shared/evidence/cloudglass-topup/regate-7ec3f5b-slice20.txt`).**

- **Note-block state instrument**: `ports/_shared/pins/horizon-7ec3f5b/crates/horizon-mod-package/src/content.rs:131` `pub struct BlockProperties` - line 130 `#[serde(deny_unknown_fields)]`, 13 fields (hardness, explosion_resistance, light, dynamic_light, requires_tool, friction, map_color, sounds, random_ticks, render_shape, push_reaction, occludes, destroy_overlay), `grep -ci instrument` = **0**: no content field overrides the template-derived instrument, and a declaration carrying `"instrument"` would be **refused**, not ignored. `crates/horizon-mod-vocab/src/hooks/note_block_play.rs:25` `instrument: &mut NoteInstrument` is the **played sound**, not the state. `crates/horizon-mod-vocab/src/hooks/native_note_block_change.rs` documents `context` (dimension, position, instrument, old note) and a settable `new_note` (0-24) plus cancel - it can change the note, never the instrument. `crates/horizon-world/src/level/shapes.rs:1242` `note_block_instrument` reads `facts(above_state/below_state).instrument` and writes the note block's `instrument` state property - the state display is the facts row of the block above/below. `grep -rn 'fn .*instrument' crates/horizon-mod-vocab/src` -> **none (exit 1)**: no `BlockPart` method answers instrument. Verdict: **`blocked(content-schema)`** - unchanged.
- **Map colour (visual)** (Gaps 5): `crates/horizon-mod-vocab/src/host/block_states.rs:158` `block_state_map_color` exists as a host read, but `horizon-ctl` has no map-colour readout: `crates/horizon-client/src/game/runtime/blockctl.rs` replies with the state text only for `setblock` (:107) and `getblock` (:131), and `fill` (:126) returns `{"ok": true, "count": N}` - no reply carries a map colour. Verdict: **`blocked(no-ctl-map-readout)`** - unchanged; the declaration data is carried (`map_color: 15` for orange) and unit-pinned (`runtime.rs` colour-table tests).
- **Creative-tab order** (Gaps 6): `crates/horizon-mod-vocab/src/hooks/build_creative_mode_tab_contents.rs` - `contract = "collect"`, `out = "items"` (:18-19): the hook adds stacks to **existing** tabs (`minecraft:ingredients` or another mod's `<mod id>:<name>`); it cannot create a tab or reorder the tab list. Verdict: **`blocked(content-tab-order)`** - unchanged.
- **Beacon beam tint / note played sound**: landed in Slice 4 (`support.rs:73` sets `NoteInstrument::Hat`; `support.rs:85` `beacon_color_multiplier`; `runtime.rs` 12 tests) - no work.

**Pin watch (read-only; informs the next ruling, changes nothing here).** `check-pin-updates.py` (400 s budget, completed this pass) -> `PIN MOVED: 2181 commit(s) ahead` (`horizon pin 7ec3f5b46c2c` -> `latest b62ad621c88f`; `mixins pin e59da9094f0c` -> `latest 4b21053b4915`), `PIN_CHECK_EXIT:2` (the tool's contract exit for a moved pin), with its own warnings `hook/worldgen files changed - run the repin audit before dispatching` and `hooks/helpers: not measurable (no native-hooks.json at one end)`. The tip moved one commit since Slice 19 (`e76584649bc9` -> `b62ad621c88f`) and still carries `BlockProperties.instrument` (`content.rs:203-205`, `Option<NoteInstrument>`, serde `SCREAMING_SNAKE_CASE` at `:223` behind `deserialize_note_instrument` at `:319`, so the declaration spelling at the tip is `"HAT"`, not the dispatch's `"hat"` - re-verify at an adopted pin). Evidence: `../_shared/evidence/cloudglass-topup/tip-b62ad621c88f-instrument-slice20.txt` (and the older tip files). Adoption is a **pin move** (owner ruling + repin audit), which this dispatch does not carry.

**Coverage (no row changed from Slice 19).**

| row | pin surface at `7ec3f5b` | verdict |
|---|---|---|
| note-block state instrument | `BlockProperties` has no `instrument`; `note_block_change` sets `new_note`/cancel only | `blocked(content-schema)` - unchanged |
| note-block played sound | `note_block_play` mutable `NoteInstrument`; the hook sets Hat | landed (Slice 4), no work |
| beacon beam tint | `BlockPart::beacon_color_multiplier` | landed (Slice 4), no work |
| map colour (visual) | host read exists, no `horizon-ctl` map readout | `blocked(no-ctl-map-readout)` - unchanged |
| creative-tab order | `build_creative_mode_tab_contents` adds stacks only | `blocked(content-tab-order)` - unchanged |

**Runs (adopted standing run, no new dispatch).** Run **49686291110** on `test/github-actions-cloudglass` (re-verified this pass: `gh run view --json status,conclusion,headBranch,headSha,createdAt` -> `completed`/`success`, branch `test/github-actions-cloudglass`, head sha `d240b75d3781`, created 2026-12-16T00:44:51Z), `ROUTE_DECISION backend=github kind=full` (`route-decision.txt`: `ROUTE_BACKEND=github`, `ROUTE_KIND=full`, `ROUTE_RATIONALE=forced by GHSLICE_BACKEND=github`, `ROUTE_DECISION backend=github kind=full run=49686291110`): fmt `EXIT:0`, clippy `EXIT:0` (0 warnings), unit **12 passed** `EXIT:0` (the lib target; the second target reports 0 tests), package build `EXIT:0`, e2e **PASS + `EXIT:0`**, inverted SELFTEST **FAIL + `EXIT:1`** (`FAIL: selftest: white cloud glass dropped 1, expected nothing (must FAIL)`). Its e2e PASS line records `instrument=harp,note=1` over orange cloud glass (stone control `basedrum`), the eye overlay at orange distance 150.8 vs off 219.5, and the beacon beam red-blue 57.7 vs vanilla glass -12.7 / air -11.9. No red/green pair was run: no product byte changed, so there is no red run and no new green run id - re-running identical bytes would redo verified work.

**Package.** Unchanged and delivered: **62,342 B**, SHA-256 `8b21c75aa48eaf5dd76f8948758ca5cfe48c53d43315026e1b3c4e6ce3dbc9e8`, version 0.2.3, `native-1/7ec3f5b…/e59da909…`. No rebuild (two-build byte-identity was proven in Slice 4; the bytes are identical now).

**Harness pre-edit inspection (owner ruling 2026-12-19).** `ports/cloudglass/tools/e2e.sh` already captures in the default leg: `--offscreen` at line 125, `ctl screenshot` at 483 (tint) and 560 (beacon), `SHOT_DIR` copies at 525-528 and 576. Nothing was added or edited because no in-game leg ran this slice.

**Final gates on the unchanged bytes (all exit 0).**

| gate | result |
|---|---|
| `check-slice.py cloudglass --strict` | `ok cloudglass: pin, ladder, both verdicts, notes`; `problems=0` |
| `check-e2e-logs.py cloudglass --strict` | `logs=10 ok=10 missing-exit=0 bad-exit=0` |
| `check-e2e-logs.py cloudglass --strict --shots` | `shot-problems=0` |
| `check-skills.py --notes ports/cloudglass --strict` | PASS |
| `check-skills.py --vision`/`--ci ports/cloudglass/notes.md` | PASS |
| `verify-sdk-package.py cloudglass` | `1/1 package(s) verified` (its log names are historical: `sdk-test.log` shows 10 tests and `fits-0a875da.log` the retired pin; the current runtime suite is 12 per the standing run) |

Visual: headless (pin-gated evidence-only slice: no in-game leg ran - the pin has no `instrument` field and no product byte could change; the harness supports `--offscreen`/`ctl screenshot`/`SHOT_DIR` (tools/e2e.sh:125,483,525-528,560,576) but frames cannot be produced without a new run of identical bytes, and the standing run 49686291110's frames were verified and deleted in Slice 4), no frames, no visual claim

CI: backend=github (adopted standing run 49686291110; ROUTE_DECISION backend=github kind=full run=49686291110; ROUTE_RATIONALE=forced by GHSLICE_BACKEND=github); single backend: no other backend tried

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices (loaded; no Rust change)

### Next slice (proposal)

The note-block *state* display stays `blocked(content-schema)` until a **pin move** (owner ruling + repin audit). Once the pin is adopted, the display-only slice is: add the instrument field to the sixteen declarations (`data/cloudglass/horizon/block/*.json`, exact key/value spelling re-verified at that pin - the tip's serde spelling is `"HAT"`), bump 0.2.3 -> 0.2.4, rebuild hosted, and assert in game that after a tune-click on a note block placed on `cloudglass:orange_cloud_glass`, the interact reply's `.block.state` reads `minecraft:note_block[instrument=hat,note=1,powered=false]` (today `instrument=harp,note=1`) while the stone control stays `instrument=basedrum,note=1`, and keep the played-hat phase green. Fix the packed README's stale 0.2.2 Contents row in the same rebuild. Tier `data`; otherwise the port is complete.

## Slice 21 - top-up re-gate at `7ec3f5b` (2026-12-22): pin-gated instrument/map/tab rows unchanged, no version

**Gate (first, before any edit).** The dispatch is the next re-gate pass after Slice 20: re-run the pin-gated instrument/map/tab checks at the campaign pin and record a new slice section; no product change is expected. The campaign pin is still **`7ec3f5b`** (`AGENTS.md` campaign pin, `ARCHITECTURE.md` §5); no owner pin ruling to the upstream tip exists in the tree and no repin audit for it was run, so no pin move is licensed in this slice.

- Live-owner check: `opencode api GET /api/session/active` joined with `/api/session` titles - the only session titled for this port is this dispatch (`ses_d63c26e9bffe…`, "cloudglass topup slice"); no other live writer owns `ports/cloudglass`.
- Licence: `licence-gate.py cloudglass` -> `cloudglass: MIT  status=ported -> dispatchable`, `LICENCE_EXIT:0` (MIT, rank 0).
- Dispatch: `dispatch-gate.py cloudglass` -> `cloudglass: licence -> MIT: ok` / `cloudglass: registry -> OURS on main (status=ported): publish an Update, never an Add`, `DISPATCH_EXIT:0`; `precheck-mod.py cloudglass` -> `PRECHECK_EXIT:3` (already ported - continuation only).
- Registry / PR state: `mods/cloudglass.toml` on `horizon-rust/horizon-mods` `main` heads at **0.2.3** (ours, `kind = "native-mod"`, `name = "Cloud Glass"`, `owners = ["AdLf0208"]`, `source = https://github.com/AdLf0208/cloud_glass`; version list 0.2.3/0.2.0/0.2.1/0.2.2 read via `gh api contents`); PR **#2446** `Update cloudglass 0.2.3` is **MERGED** (`gh pr view --json state,mergedAt,title`: 2026-12-16T01:32:56Z); `gh pr list --state open --search cloudglass` -> `[]`. Next patch 0.2.4 is unused; nothing bumps.
- Manifest / delivered package re-measured: `horizon-mod.toml` `version = "0.2.3"`, `[native] horizon = 7ec3f5b46c…`, `mixins = e59da909…`; `cloudglass.hmod` **62,342 B**, SHA-256 `8b21c75aa48eaf5dd76f8948758ca5cfe48c53d43315026e1b3c4e6ce3dbc9e8` (matches the brief's gate). The packed `README.md` Contents row still says 0.2.2 (and "10 tests"; stale text, no behaviour, corrected by the next product rebuild).
- Jar census re-derived: `CloudGlass-1.21.1-1.1.0.jar` (`ports/_shared/licence-cache/`) -> **208 files**, 92 under `assets/cloudglass`; the sixteen blocks and their recipes/loot/lang are the whole carried set (no panes), as `FINDINGS.md` records (upstream sets `instrument(NoteBlockInstrument.HAT)`, `FINDINGS.md:56`).
- Declarations carry no instrument: `ports/cloudglass/data/cloudglass/horizon/block/` has **16** files and `grep -l instrument` finds **0**.

**The pin-gated instrument/map/tab rows, re-gated at `7ec3f5b` (exact symbols; evidence `../_shared/evidence/cloudglass-topup/regate-7ec3f5b-slice21.txt`).**

- **Note-block state instrument**: `ports/_shared/pins/horizon-7ec3f5b/crates/horizon-mod-package/src/content.rs:131` `pub struct BlockProperties` - line 130 `#[serde(deny_unknown_fields)]`, 13 fields (hardness, explosion_resistance, light, dynamic_light, requires_tool, friction, map_color, sounds, random_ticks, render_shape, push_reaction, occludes, destroy_overlay), `grep -ci instrument` = **0**: no content field overrides the template-derived instrument, and a declaration carrying `"instrument"` would be **refused**, not ignored. `crates/horizon-mod-vocab/src/hooks/note_block_play.rs:25` `instrument: &mut NoteInstrument` is the **played sound**, not the state. `crates/horizon-mod-vocab/src/hooks/native_note_block_change.rs` documents `context` (dimension, position, instrument, old note) and a settable `new_note` (0-24) plus cancel - it can change the note, never the instrument. `crates/horizon-world/src/level/shapes.rs:1242` `note_block_instrument` reads `facts(above_state/below_state).instrument` and writes the note block's `instrument` state property - the state display is the facts row of the block above/below. `grep -rn 'fn .*instrument' crates/horizon-mod-vocab/src` -> **none (exit 1)**: no `BlockPart` method answers instrument. Verdict: **`blocked(content-schema)`** - unchanged.
- **Map colour (visual)** (Gaps 5): `crates/horizon-mod-vocab/src/host/block_states.rs:158` `block_state_map_color` exists as a host read, but `horizon-ctl` has no map-colour readout: `crates/horizon-client/src/game/runtime/blockctl.rs` replies with the state text only for `setblock` (:107) and `getblock` (:131), and `fill` (:126) returns `{"ok": true, "count": N}` - no reply carries a map colour. Verdict: **`blocked(no-ctl-map-readout)`** - unchanged; the declaration data is carried (`map_color: 15` for orange) and unit-pinned (`runtime.rs` colour-table tests).
- **Creative-tab order** (Gaps 6): `crates/horizon-mod-vocab/src/hooks/build_creative_mode_tab_contents.rs` - `contract = "collect"`, `out = "items"`: the hook adds stacks to **existing** tabs (`minecraft:ingredients` or another mod's `<mod id>:<name>`); it cannot create a tab or reorder the tab list. Verdict: **`blocked(content-tab-order)`** - unchanged.
- **Beacon beam tint / note played sound**: landed in Slice 4 (`support.rs:73` sets `NoteInstrument::Hat`; `support.rs:85` `beacon_color_multiplier`; `runtime.rs` 12 tests) - no work.

**Pin watch (read-only; informs the next ruling, changes nothing here).** `check-pin-updates.py` -> `PIN MOVED: 2195 commit(s) ahead` (`horizon pin 7ec3f5b46c2c` -> `latest 84669fe01195`; `mixins pin e59da9094f0c` -> `latest 4b21053b4915`), `PIN_CHECK_EXIT:2` (the tool's contract exit for a moved pin), with its own warnings `hook/worldgen files changed - run the repin audit before dispatching` and `hooks/helpers: not measurable (no native-hooks.json at one end)`. The tip moved since Slice 20 (`b62ad621c88f` -> `84669fe01195`) and still carries `BlockProperties.instrument` (`content.rs:203-205`, `Option<NoteInstrument>`, serde `SCREAMING_SNAKE_CASE` at `:223` behind `deserialize_note_instrument` at `:319-322`, so the declaration spelling at the tip is `"HAT"`, not the dispatch's `"hat"` - re-verify at an adopted pin; the tip's own content tests declare `"instrument":"{name}"` from `NoteInstrument::ALL`). Evidence: `../_shared/evidence/cloudglass-topup/tip-84669fe01195-instrument-slice21.txt` (and the older tip files). Adoption is a **pin move** (owner ruling + repin audit), which this dispatch does not carry.

**Coverage (no row changed from Slice 20).**

| row | pin surface at `7ec3f5b` | verdict |
|---|---|---|
| note-block state instrument | `BlockProperties` has no `instrument`; `note_block_change` sets `new_note`/cancel only | `blocked(content-schema)` - unchanged |
| note-block played sound | `note_block_play` mutable `NoteInstrument`; the hook sets Hat | landed (Slice 4), no work |
| beacon beam tint | `BlockPart::beacon_color_multiplier` | landed (Slice 4), no work |
| map colour (visual) | host read exists, no `horizon-ctl` map readout | `blocked(no-ctl-map-readout)` - unchanged |
| creative-tab order | `build_creative_mode_tab_contents` adds stacks only | `blocked(content-tab-order)` - unchanged |

**Runs (adopted standing run, no new dispatch).** Run **49686291110** on `test/github-actions-cloudglass` (re-verified this pass: `gh run view --json status,conclusion,headBranch,headSha,createdAt` -> `completed`/`success`, branch `test/github-actions-cloudglass`, head sha `d240b75d3781`, created 2026-12-16T00:44:51Z), `ROUTE_DECISION backend=github kind=full` (`route-decision.txt`: `ROUTE_BACKEND=github`, `ROUTE_KIND=full`, `ROUTE_RATIONALE=forced by GHSLICE_BACKEND=github`, `ROUTE_DECISION backend=github kind=full run=49686291110`): fmt `EXIT:0`, clippy `EXIT:0` (0 warnings), unit **12 passed** `EXIT:0` (the lib target; the second target reports 0 tests), package build `EXIT:0`, e2e **PASS + `EXIT:0`**, inverted SELFTEST **FAIL + `EXIT:1`** (`FAIL: selftest: white cloud glass dropped 1, expected nothing (must FAIL)`). Its e2e PASS line records `instrument=harp,note=1` over orange cloud glass (stone control `basedrum`), the eye overlay at orange distance 150.8 vs off 219.5, and the beacon beam red-blue 57.7 vs vanilla glass -12.7 / air -11.9. No red/green pair was run: no product byte changed, and re-running identical bytes would redo verified work.

**Package.** Unchanged and delivered: **62,342 B**, SHA-256 `8b21c75aa48eaf5dd76f8948758ca5cfe48c53d43315026e1b3c4e6ce3dbc9e8`, version 0.2.3, `native-1/7ec3f5b…/e59da909…`. No rebuild (two-build byte-identity was proven in Slice 4; the bytes are identical now).

**Harness pre-edit inspection (owner ruling 2026-12-19).** `ports/cloudglass/tools/e2e.sh` already captures in the default leg: `--offscreen` at line 125, `ctl screenshot` at 483 (tint) and 560 (beacon), `SHOT_DIR` copies at 525-528 and 576. Nothing was added or edited because no in-game leg ran this slice.

**Final gates on the unchanged bytes (all exit 0).**

| gate | result |
|---|---|
| `check-slice.py cloudglass --strict` | `ok cloudglass: pin, ladder, both verdicts, notes`; `problems=0` |
| `check-e2e-logs.py cloudglass --strict` | `logs=10 ok=10 missing-exit=0 bad-exit=0` |
| `check-e2e-logs.py cloudglass --strict --shots` | `shot-problems=0` |
| `check-skills.py --notes ports/cloudglass --strict` | PASS |
| `check-skills.py --vision`/`--ci ports/cloudglass/notes.md` | PASS |
| `verify-sdk-package.py cloudglass` | `1/1 package(s) verified` (its log names are historical: `sdk-test.log` shows 10 tests and `fits-0a875da.log` the retired pin; the current runtime suite is 12 per the standing run) |

Visual: headless (pin-gated evidence-only slice: no in-game leg ran - the pin has no `instrument` field and no product byte could change; the harness supports `--offscreen`/`ctl screenshot`/`SHOT_DIR` (tools/e2e.sh:125,483,525-528,560,576) but frames cannot be produced without a new run of identical bytes, and the standing run 49686291110's frames were verified and deleted in Slice 4), no frames, no visual claim

CI: backend=github (adopted standing run 49686291110; ROUTE_DECISION backend=github kind=full run=49686291110; ROUTE_RATIONALE=forced by GHSLICE_BACKEND=github); single backend: no other backend tried

Skills: superpowers/using-superpowers,writing-plans,verification-before-completion; BeautifulRust/rust-best-practices (loaded; no Rust change)

### Next slice (proposal)

The note-block *state* display stays `blocked(content-schema)` until a **pin move** (owner ruling + repin audit). Once the pin is adopted, the display-only slice is: add the instrument field to the sixteen declarations (`data/cloudglass/horizon/block/*.json`, exact key/value spelling re-verified at that pin - the tip's serde spelling is `"HAT"`), bump 0.2.3 -> 0.2.4, rebuild hosted, and assert in game that after a tune-click on a note block placed on `cloudglass:orange_cloud_glass`, the interact reply's `.block.state` reads `minecraft:note_block[instrument=hat,note=1,powered=false]` (today `instrument=harp,note=1`) while the stone control stays `instrument=basedrum,note=1`, and keep the played-hat phase green. Fix the packed README's stale 0.2.2 Contents row in the same rebuild. Tier `data`; otherwise the port is complete.

## Slice 22 - top-up re-gate at `7ec3f5b` (2026-12-22): pin-gated instrument/map/tab rows unchanged, no version

**Gate (first, before any edit).** The dispatch is the next re-gate pass after Slice 21: re-run the pin-gated instrument/map/tab checks at the campaign pin and record a new slice section; no product change is expected. The campaign pin is still **`7ec3f5b`** (`AGENTS.md` campaign pin, `ARCHITECTURE.md` §5); no owner pin ruling to the upstream tip exists in the tree and no repin audit for it was run, so no pin move is licensed in this slice.

- Live-owner check: `opencode api GET /api/session/active` joined with `/api/session` titles - 51 active sessions; the only one titled for this port is this dispatch (`ses_d63b840d7ffe…`, "cloudglass topup slice"); no other live writer owns `ports/cloudglass`.
- Licence: `licence-gate.py cloudglass` -> `cloudglass: MIT  status=ported -> dispatchable`, `LICENCE_EXIT:0` (MIT, rank 0).
- Dispatch: `dispatch-gate.py cloudglass` -> `cloudglass: licence -> MIT: ok` / `cloudglass: registry -> OURS on main (status=ported): publish an Update, never an Add`, `DISPATCH_EXIT:0`; `precheck-mod.py cloudglass` -> `PRECHECK_EXIT:3` (already ported - continuation only).
- Registry / PR state: `mods/cloudglass.toml` on `horizon-rust/horizon-mods` `main` heads at **0.2.3** (ours, `kind = "native-mod"`, `name = "Cloud Glass"`, `owners = ["AdLf0208"]`, `source = https://github.com/AdLf0208/cloud_glass`; version list 0.2.3/0.2.0/0.2.1/0.2.2 read via `gh api contents`); PR **#2446** `Update cloudglass 0.2.3` is **MERGED** (`gh pr view --json state,mergedAt,title`: 2026-12-16T01:32:56Z); `gh pr list --state open --search cloudglass` -> `[]`. Next patch 0.2.4 is unused; nothing bumps.
- Manifest / delivered package re-measured: `horizon-mod.toml` `version = "0.2.3"`, `[native] horizon = 7ec3f5b46c…`, `mixins = e59da909…`; `cloudglass.hmod` **62,342 B**, SHA-256 `8b21c75aa48eaf5dd76f8948758ca5cfe48c53d43315026e1b3c4e6ce3dbc9e8`, **165 entries**, `uses.json` `made_for: 7ec3f5b46c…` (matches the brief's gate). The packed `README.md` Contents row still says 0.2.2 (and "10 tests"; stale text, no behaviour, corrected by the next product rebuild).
- Jar census re-derived: `CloudGlass-1.21.1-1.1.0.jar` (`ports/_shared/licence-cache/`) -> **208 files**, 92 under `assets/cloudglass`; the sixteen blocks and their recipes/loot/lang are the whole carried set (no panes), as `FINDINGS.md` records (upstream sets `instrument(NoteBlockInstrument.HAT)`, `FINDINGS.md:56`).
- Declarations carry no instrument: `ports/cloudglass/data/cloudglass/horizon/block/` has **16** files and `grep -l instrument` finds **0**.

**The pin-gated instrument/map/tab rows, re-gated at `7ec3f5b` (exact symbols; evidence `../_shared/evidence/cloudglass-topup/regate-7ec3f5b-slice22.txt`).**

- **Note-block state instrument**: `ports/_shared/pins/horizon-7ec3f5b/crates/horizon-mod-package/src/content.rs:131` `pub struct BlockProperties` - line 130 `#[serde(deny_unknown_fields)]`, 13 fields (hardness, explosion_resistance, light, dynamic_light, requires_tool, friction, map_color, sounds, random_ticks, render_shape, push_reaction, occludes, destroy_overlay), `grep -ci instrument` = **0**: no content field overrides the template-derived instrument, and a declaration carrying `"instrument"` would be **refused**, not ignored. `crates/horizon-mod-vocab/src/hooks/note_block_play.rs:25` `instrument: &mut NoteInstrument` is the **played sound**, not the state. `crates/horizon-mod-vocab/src/hooks/native_note_block_change.rs` documents `context` (dimension, position, instrument, old note) and a settable `new_note` (0-24) plus cancel - it can change the note, never the instrument. `crates/horizon-world/src/level/shapes.rs:1242` `note_block_instrument` reads `facts(above_state/below_state).instrument` and writes the note block's `instrument` state property - the state display is the facts row of the block above/below. `grep -rn 'fn .*instrument' crates/horizon-mod-vocab/src` -> **none (exit 1)**: no `BlockPart` method answers instrument. Verdict: **`blocked(content-schema)`** - unchanged.
- **Map colour (visual)** (Gaps 5): `crates/horizon-mod-vocab/src/host/block_states.rs:158` `block_state_map_color` exists as a host read, but `horizon-ctl` has no map-colour readout: `crates/horizon-client/src/game/runtime/blockctl.rs` replies with the state text only for `setblock` (:107) and `getblock` (:131), and `fill` (:126) returns `{"ok": true, "count": N}` - no reply carries a map colour. Verdict: **`blocked(no-ctl-map-readout)`** - unchanged; the declaration data is carried and unit-pinned.
- **Creative-tab order** (Gaps 6): `crates/horizon-mod-vocab/src/hooks/build_creative_mode_tab_contents.rs` - `contract = "collect"`, `out = "items"`: the hook adds stacks to **existing** tabs; it cannot create a tab or reorder the tab list. Verdict: **`blocked(content-tab-order)`** - unchanged.
- **Beacon beam tint / note played sound**: landed in Slice 4 (`support.rs` sets `NoteInstrument::Hat`; `beacon_color_multiplier` part; `runtime.rs` 12 tests) - no work.

**Pin watch (read-only; informs the next ruling, changes nothing here).** `check-pin-updates.py` -> `PIN MOVED: 2199 commit(s) ahead` (`horizon pin 7ec3f5b46c2c` -> `latest 2b716ffba362`; `mixins pin e59da9094f0c` -> `latest 4b21053b4915`), `PIN_CHECK_EXIT:2` (the tool's contract exit for a moved pin), with its own warnings `hook/worldgen files changed - run the repin audit before dispatching` and `hooks/helpers: not measurable (no native-hooks.json at one end)`. The tip moved since Slice 21 (`84669fe01195` -> `2b716ffba362`) and still carries `BlockProperties.instrument` (`content.rs:203-205`, `Option<NoteInstrument>`, serde `SCREAMING_SNAKE_CASE` behind `deserialize_note_instrument` at `:319-322`, so the declaration spelling at the tip is `"HAT"`, not the dispatch's `"hat"` - re-verify at an adopted pin). Evidence: `../_shared/evidence/cloudglass-topup/tip-2b716ffba362-instrument-slice22.txt` (and the older tip files). Adoption is a **pin move** (owner ruling + repin audit), which this dispatch does not carry.

**Coverage (no row changed from Slice 21).**

| row | pin surface at `7ec3f5b` | verdict |
|---|---|---|
| note-block state instrument | `BlockProperties` has no `instrument`; `note_block_change` sets `new_note`/cancel only | `blocked(content-schema)` - unchanged |
| note-block played sound | `note_block_play` mutable `NoteInstrument`; the hook sets Hat | landed (Slice 4), no work |
| beacon beam tint | `BlockPart::beacon_color_multiplier` | landed (Slice 4), no work |
| map colour (visual) | host read exists, no `horizon-ctl` map readout | `blocked(no-ctl-map-readout)` - unchanged |
| creative-tab order | `build_creative_mode_tab_contents` adds stacks only | `blocked(content-tab-order)` - unchanged |

**Runs (adopted standing run, no new dispatch).** Run **49686291110** on `test/github-actions-cloudglass` (re-verified this pass: `gh run view --repo AdLf0208/cloud_glass --json status,conclusion,headBranch,headSha,createdAt` -> `completed`/`success`, branch `test/github-actions-cloudglass`, head sha `d240b75d3781`, created 2026-12-16T00:44:51Z), `ROUTE_DECISION backend=github kind=full` (`route-decision.txt`: `ROUTE_BACKEND=github`, `ROUTE_KIND=full`, `ROUTE_RATIONALE=forced by GHSLICE_BACKEND=github`, `ROUTE_DECISION backend=github kind=full run=49686291110`): fmt `EXIT:0`, clippy `EXIT:0` (0 warnings), unit **12 passed** `EXIT:0` (`test result: ok. 12 passed; 0 failed`), package build `EXIT:0`, e2e **PASS + `EXIT:0`**, inverted SELFTEST **FAIL + `EXIT:1`** (`FAIL: selftest: white cloud glass dropped 1, expected nothing (must FAIL)`). Its e2e PASS line records `instrument=harp,note=1` over orange cloud glass (stone control `basedrum`), the eye overlay at orange distance 150.8 vs off 219.5, and the beacon beam red-blue 57.7 vs vanilla glass -12.7 / air -11.9. No red/green pair was run: no product byte changed, and re-running identical bytes would redo verified work.

**Package.** Unchanged and delivered: **62,342 B**, SHA-256 `8b21c75aa48eaf5dd76f8948758ca5cfe48c53d43315026e1b3c4e6ce3dbc9e8`, version 0.2.3, `native-1/7ec3f5b…/e59da909…`. No rebuild (two-build byte-identity was proven in Slice 4; the bytes are identical now).

**Harness pre-edit inspection (owner ruling 2026-12-19).** `ports/cloudglass/tools/e2e.sh` already captures in the default leg: `--offscreen` at line 125, `ctl screenshot` at 483 (tint) and 560 (beacon), `SHOT_DIR` copies at 525-528 and 576. Nothing was added or edited because no in-game leg ran this slice.

Visual: headless (pin-gated evidence-only slice: no in-game leg ran - the pin has no `instrument` field and no product byte could change; the harness supports `--offscreen`/`ctl screenshot`/`SHOT_DIR` (tools/e2e.sh:125,483,525-528,560,576) but frames cannot be produced without a new run of identical bytes, and the standing run 49686291110's frames were verified and deleted in Slice 4), no frames, no visual claim

CI: backend=github (adopted standing run 49686291110; ROUTE_DECISION backend=github kind=full run=49686291110; ROUTE_RATIONALE=forced by GHSLICE_BACKEND=github); single backend: no other backend tried

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review

### Next slice (proposal)

The note-block *state* display stays `blocked(content-schema)` until a **pin move** (owner ruling + repin audit). Once the pin is adopted, the display-only slice is: add the instrument field to the sixteen declarations (`data/cloudglass/horizon/block/*.json`, exact key/value spelling re-verified at that pin - the tip's serde spelling is `"HAT"`), bump 0.2.3 -> 0.2.4, rebuild hosted, and assert in game that after a tune-click on a note block placed on `cloudglass:orange_cloud_glass`, the interact reply's `.block.state` reads `minecraft:note_block[instrument=hat,note=1,powered=false]` (today `instrument=harp,note=1`) while the stone control stays `instrument=basedrum,note=1`, and keep the played-hat phase green. Fix the packed README's stale 0.2.2 Contents row in the same rebuild. Tier `data`; otherwise the port is complete.

## Slice 23 - top-up re-gate at `7ec3f5b` (2026-12-22): pin-gated instrument/map/tab rows unchanged, no version

**Gate (first, before any edit).** The dispatch is the next re-gate pass after Slice 22: re-run the pin-gated instrument/map/tab checks at the campaign pin and record a new slice section; no product change is expected. The campaign pin is still **`7ec3f5b`** (`AGENTS.md` campaign pin, `ARCHITECTURE.md` §5); no owner pin ruling to the upstream tip exists in the tree and no repin audit for it was run, so no pin move is licensed in this slice.

- Live-owner check: `opencode api GET /api/session/active` joined with `/api/session` titles - 50 active sessions; the only live session titled for this port is this dispatch (`ses_d63a8c454ffe…`, "cloudglass topup slice") - the other session with that title (`ses_d63b840d7ffe…`) is idle (Slice 22's finished run); no other live writer owns `ports/cloudglass`.
- Licence: `licence-gate.py cloudglass` -> `cloudglass: MIT  status=ported -> dispatchable`, `LICENCE_EXIT:0` (MIT, rank 0).
- Dispatch: `dispatch-gate.py cloudglass` -> `cloudglass: licence -> MIT: ok` / `cloudglass: registry -> OURS on main (status=ported): publish an Update, never an Add`, `DISPATCH_EXIT:0`; `precheck-mod.py cloudglass` -> `PRECHECK_EXIT:3` (already ported - continuation only).
- Registry / PR state: `mods/cloudglass.toml` on `horizon-rust/horizon-mods` `main` heads at **0.2.3** (ours, `kind = "native-mod"`, `name = "Cloud Glass"`, `owners = ["AdLf0208"]`, `source = https://github.com/AdLf0208/cloud_glass`; version list 0.2.3/0.2.0/0.2.1/0.2.2 read via `gh api contents`); PR **#2446** `Update cloudglass 0.2.3` is **MERGED** (`gh pr view --json state,mergedAt,title`: 2026-12-16T01:32:56Z); `gh pr list --state open --search cloudglass` -> `[]`. Next patch 0.2.4 is unused; nothing bumps.
- Manifest / delivered package re-measured: `horizon-mod.toml` `version = "0.2.3"`, `[native] horizon = 7ec3f5b46c2cd06bff377e8080bffef3e7edff19`, `mixins = e59da9094f0c2fdda6c627fe9eff22dec6a906f0`; `cloudglass.hmod` **62,342 B**, SHA-256 `8b21c75aa48eaf5dd76f8948758ca5cfe48c53d43315026e1b3c4e6ce3dbc9e8`, **165 entries**, `uses.json` `made_for: 7ec3f5b46c…` (matches the brief's gate). The packed `README.md` Contents row still says 0.2.2 (and "10 tests"; stale text, no behaviour, corrected by the next product rebuild).
- Jar census re-derived: `CloudGlass-1.21.1-1.1.0.jar` (`ports/_shared/licence-cache/`) -> **208 files**, 92 under `assets/cloudglass`; the sixteen blocks and their recipes/loot/lang are the whole carried set (no panes), as `FINDINGS.md` records (upstream sets `instrument(NoteBlockInstrument.HAT)`, `FINDINGS.md:56`).
- Declarations carry no instrument: `ports/cloudglass/data/cloudglass/horizon/block/` has **16** files and `grep -l instrument` finds **0**.

**The pin-gated instrument/map/tab rows, re-gated at `7ec3f5b` (exact symbols; evidence `../_shared/evidence/cloudglass-topup/regate-7ec3f5b-slice23.txt`).**

- **Note-block state instrument**: `ports/_shared/pins/horizon-7ec3f5b/crates/horizon-mod-package/src/content.rs:131` `pub struct BlockProperties` - line 130 `#[serde(deny_unknown_fields)]`, 13 fields (hardness, explosion_resistance, light, dynamic_light, requires_tool, friction, map_color, sounds, random_ticks, render_shape, push_reaction, occludes, destroy_overlay), `grep -ci instrument` = **0**: no content field overrides the template-derived instrument, and a declaration carrying `"instrument"` would be **refused**, not ignored. `crates/horizon-mod-vocab/src/hooks/note_block_play.rs:25` `instrument: &mut NoteInstrument` is the **played sound**, not the state. `crates/horizon-mod-vocab/src/hooks/native_note_block_change.rs` documents `context` (dimension, position, instrument, old note) and a settable `new_note` (0-24) plus cancel - it can change the note, never the instrument. `crates/horizon-world/src/level/shapes.rs:1242` `note_block_instrument` reads `facts(above_state/below_state).instrument` and writes the note block's `instrument` state property - the state display is the facts row of the block above/below. `grep -rn 'fn .*instrument' crates/horizon-mod-vocab/src` -> **none (exit 1)**: no `BlockPart` method answers instrument. Verdict: **`blocked(content-schema)`** - unchanged.
- **Map colour (visual)** (Gaps 5): `crates/horizon-mod-vocab/src/host/block_states.rs:158` `block_state_map_color` exists as a host read, but `horizon-ctl` has no map-colour readout: `crates/horizon-client/src/game/runtime/blockctl.rs` replies with the state text only for `setblock` (:107) and `getblock` (:131), and `fill` (:126) returns `{"ok": true, "count": N}` - no reply carries a map colour (`grep -i map_color` = none, exit 1). Verdict: **`blocked(no-ctl-map-readout)`** - unchanged; the declaration data is carried and unit-pinned.
- **Creative-tab order** (Gaps 6): `crates/horizon-mod-vocab/src/hooks/build_creative_mode_tab_contents.rs` - `contract = "collect"`, `out = "items"`: the hook adds stacks to **existing** tabs (`minecraft:ingredients` or another mod's `<mod id>:<name>`); it cannot create a tab or reorder the tab list. Verdict: **`blocked(content-tab-order)`** - unchanged.
- **Beacon beam tint / note played sound**: landed in Slice 4 (`support.rs` sets `NoteInstrument::Hat`; `beacon_color_multiplier` part; `runtime.rs` 12 tests) - no work.

**Pin watch (read-only; informs the next ruling, changes nothing here).** `check-pin-updates.py` -> `PIN MOVED: 2200 commit(s) ahead` (`horizon pin 7ec3f5b46c2c` -> `latest d968f20d599e`; `mixins pin e59da9094f0c` -> `latest 4b21053b4915`), `PIN_CHECK_EXIT:2` (the tool's contract exit for a moved pin), with its own warnings `hook/worldgen files changed - run the repin audit before dispatching` and `hooks/helpers: not measurable (no native-hooks.json at one end)`. The tip moved since Slice 22 (`2b716ffba362` -> `d968f20d599e`) and still carries `BlockProperties.instrument` (`content.rs:203-205`, `Option<NoteInstrument>`, serde `SCREAMING_SNAKE_CASE` at `:223` behind `deserialize_note_instrument` at `:319-322`, so the declaration spelling at the tip is `"HAT"`, not the dispatch's `"hat"` - re-verify at an adopted pin). Evidence: `../_shared/evidence/cloudglass-topup/tip-d968f20d599e-instrument-slice23.txt` (and the older tip files). Adoption is a **pin move** (owner ruling + repin audit), which this dispatch does not carry.

**Coverage (no row changed from Slice 22).**

| row | pin surface at `7ec3f5b` | verdict |
|---|---|---|
| note-block state instrument | `BlockProperties` has no `instrument`; `note_block_change` sets `new_note`/cancel only | `blocked(content-schema)` - unchanged |
| note-block played sound | `note_block_play` mutable `NoteInstrument`; the hook sets Hat | landed (Slice 4), no work |
| beacon beam tint | `BlockPart::beacon_color_multiplier` | landed (Slice 4), no work |
| map colour (visual) | host read exists, no `horizon-ctl` map readout | `blocked(no-ctl-map-readout)` - unchanged |
| creative-tab order | `build_creative_mode_tab_contents` adds stacks only | `blocked(content-tab-order)` - unchanged |

**Runs (adopted standing run, no new dispatch).** Run **49686291110** on `test/github-actions-cloudglass` (re-verified this pass: `gh run view --repo AdLf0208/cloud_glass --json status,conclusion,headBranch,headSha,createdAt` -> `completed`/`success`, branch `test/github-actions-cloudglass`, head sha `d240b75d3781`, created 2026-12-16T00:44:51Z; `gh run list --limit 5` shows it is the newest run on the branch), `ROUTE_DECISION backend=github kind=full` (`route-decision.txt`: `ROUTE_BACKEND=github`, `ROUTE_KIND=full`, `ROUTE_RATIONALE=forced by GHSLICE_BACKEND=github`, `ROUTE_DECISION backend=github kind=full run=49686291110`): fmt `EXIT:0`, clippy `EXIT:0` (0 warnings), unit **12 passed** `EXIT:0` (`test result: ok. 12 passed; 0 failed`), package build `EXIT:0`, e2e **PASS + `EXIT:0`**, inverted SELFTEST **FAIL + `EXIT:1`** (`FAIL: selftest: white cloud glass dropped 1, expected nothing (must FAIL)`). Its e2e PASS line records `instrument=harp,note=1` over orange cloud glass (stone control `basedrum`), the eye overlay at orange distance 150.8 vs off 219.5, and the beacon beam red-blue 57.7 vs vanilla glass -12.7 / air -11.9. No red/green pair was run: no product byte changed, so there is no red run and no new green run id - re-running identical bytes would redo verified work.

**Package.** Unchanged and delivered: **62,342 B**, SHA-256 `8b21c75aa48eaf5dd76f8948758ca5cfe48c53d43315026e1b3c4e6ce3dbc9e8`, version 0.2.3, `native-1/7ec3f5b…/e59da909…`. No rebuild (two-build byte-identity was proven in Slice 4; the bytes are identical now).

**Harness pre-edit inspection (owner ruling 2026-12-19).** `ports/cloudglass/tools/e2e.sh` already captures in the default leg: `--offscreen` at line 125, `ctl screenshot` at 483 (tint) and 560 (beacon), `SHOT_DIR` copies at 525-528 and 576. Nothing was added or edited because no in-game leg ran this slice.

Visual: headless (pin-gated evidence-only slice: no in-game leg ran - the pin has no `instrument` field and no product byte could change; the harness supports `--offscreen`/`ctl screenshot`/`SHOT_DIR` (tools/e2e.sh:125,483,525-528,560,576) but frames cannot be produced without a new run of identical bytes, and the standing run 49686291110's frames were verified and deleted in Slice 4), no frames, no visual claim

CI: backend=github (adopted standing run 49686291110; ROUTE_DECISION backend=github kind=full run=49686291110; ROUTE_RATIONALE=forced by GHSLICE_BACKEND=github); single backend: no other backend tried

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review (loaded; no Rust change)

### Next slice (proposal)

The note-block *state* display stays `blocked(content-schema)` until a **pin move** (owner ruling + repin audit). Once the pin is adopted, the display-only slice is: add the instrument field to the sixteen declarations (`data/cloudglass/horizon/block/*.json`, exact key/value spelling re-verified at that pin - the tip's serde spelling is `"HAT"`), bump 0.2.3 -> 0.2.4, rebuild hosted, and assert in game that after a tune-click on a note block placed on `cloudglass:orange_cloud_glass`, the interact reply's `.block.state` reads `minecraft:note_block[instrument=hat,note=1,powered=false]` (today `instrument=harp,note=1`) while the stone control stays `instrument=basedrum,note=1`, and keep the played-hat phase green. Fix the packed README's stale 0.2.2 Contents row in the same rebuild. Tier `data`; otherwise the port is complete.

## Slice 24 - top-up re-gate at `7ec3f5b` (2026-12-22): pin-gated instrument/map/tab rows unchanged, no version

**Gate (first, before any edit).** The dispatch is the next re-gate pass after Slice 23: re-run the pin-gated instrument/map/tab checks at the campaign pin and record a new slice section; no product change is expected. The campaign pin is still **`7ec3f5b`** (`AGENTS.md` campaign pin, `ARCHITECTURE.md` §5; `var/autopilot/NEXT.md` lists cloudglass as audit-closed, pin-blocked); no owner pin ruling to the upstream tip exists in the tree and no repin audit for it was run, so no pin move is licensed in this slice.

- Live-owner check: `opencode api GET /api/session/active` joined with `/api/session` titles - 52 active sessions; the only one titled for this port is this dispatch (`ses_d639c17ccffe…`, "cloudglass topup slice"); the other cloudglass session (`ses_d63a8c454ffe…`) is idle; no other live writer owns `ports/cloudglass`.
- Licence: `licence-gate.py cloudglass` -> `cloudglass: MIT  status=ported -> dispatchable`, `LICENCE_EXIT:0` (MIT, rank 0).
- Dispatch: `dispatch-gate.py cloudglass` -> `cloudglass: licence -> MIT: ok` / `cloudglass: registry -> OURS on main (status=ported): publish an Update, never an Add`, `DISPATCH_EXIT:0`; `precheck-mod.py cloudglass` -> `PRECHECK_EXIT:3` (already ported - continuation only).
- Registry / PR state: `mods/cloudglass.toml` on `horizon-rust/horizon-mods` `main` heads at **0.2.3** (ours, `kind = "native-mod"`, `name = "Cloud Glass"`, `owners = ["AdLf0208"]`, `source = https://github.com/AdLf0208/cloud_glass`; version list 0.2.3/0.2.0/0.2.1/0.2.2 read via `gh api contents`); PR **#2446** `Update cloudglass 0.2.3` is **MERGED** (`gh pr view --json state,mergedAt,title`: 2026-12-16T01:32:56Z); `gh pr list --state open --search cloudglass` -> `[]`. Next patch 0.2.4 is unused; nothing bumps.
- Manifest / delivered package re-measured: `horizon-mod.toml` `version = "0.2.3"`, `[native] horizon = 7ec3f5b46c2cd06bff377e8080bffef3e7edff19`, `mixins = e59da9094f0c2fdda6c627fe9eff22dec6a906f0`; `cloudglass.hmod` **62,342 B**, SHA-256 `8b21c75aa48eaf5dd76f8948758ca5cfe48c53d43315026e1b3c4e6ce3dbc9e8`, **165 entries**, packed manifest 0.2.3 (`api = "0.2"`, `side = "both"`), `uses.json` `made_for: 7ec3f5b46c…` (matches the brief's gate). The packed `README.md` Contents row still says 0.2.2 (stale text, no behaviour, corrected by the next product rebuild).
- Jar census re-derived: `CloudGlass-1.21.1-1.1.0.jar` (`ports/_shared/licence-cache/`, 83,371 B) -> **208 files**, 92 under `assets/cloudglass`; the sixteen blocks and their recipes/loot/lang are the whole carried set (no panes), as `FINDINGS.md` records (upstream sets `instrument(NoteBlockInstrument.HAT)`, `FINDINGS.md:56`).
- Declarations carry no instrument: `ports/cloudglass/data/cloudglass/horizon/block/` has **16** files and `grep -l instrument` finds **0**.

**The pin-gated instrument/map/tab rows, re-gated at `7ec3f5b` (exact symbols; evidence `../_shared/evidence/cloudglass-topup/regate-7ec3f5b-slice24.txt`).**

- **Note-block state instrument**: `ports/_shared/pins/horizon-7ec3f5b/crates/horizon-mod-package/src/content.rs:131` `pub struct BlockProperties` - line 130 `#[serde(deny_unknown_fields)]`, 13 fields (hardness, explosion_resistance, light, dynamic_light, requires_tool, friction, map_color, sounds, random_ticks, render_shape, push_reaction, occludes, destroy_overlay), `grep -ci instrument` = **0**: no content field overrides the template-derived instrument, and a declaration carrying `"instrument"` would be **refused**, not ignored. `crates/horizon-mod-vocab/src/hooks/note_block_play.rs:25` `instrument: &mut NoteInstrument` is the **played sound**, not the state. `crates/horizon-mod-vocab/src/hooks/native_note_block_change.rs` documents `context` (dimension, position, instrument, old note) and a settable `new_note` (0-24) plus cancel - it can change the note, never the instrument. `crates/horizon-world/src/level/shapes.rs:1242` `note_block_instrument` reads `facts(above_state/below_state).instrument` and writes the note block's `instrument` state property - the state display is the facts row of the block above/below. `grep -rn 'fn .*instrument' crates/horizon-mod-vocab/src` -> **none (exit 1)**: no `BlockPart` method answers instrument. Verdict: **`blocked(content-schema)`** - unchanged.
- **Map colour (visual)** (Gaps 5): `crates/horizon-mod-vocab/src/host/block_states.rs:158` `block_state_map_color` exists as a host read, but `horizon-ctl` has no map-colour readout: `crates/horizon-client/src/game/runtime/blockctl.rs` replies with the state text only for `setblock` (:107) and `getblock` (:131), and `fill` (:126) returns `{"ok": true, "count": N}` - no reply carries a map colour. Verdict: **`blocked(no-ctl-map-readout)`** - unchanged; the declaration data is carried and unit-pinned.
- **Creative-tab order** (Gaps 6): `crates/horizon-mod-vocab/src/hooks/build_creative_mode_tab_contents.rs` - `contract = "collect"`, `out = "items"`: the hook adds stacks to **existing** tabs (`minecraft:ingredients` or another mod's `<mod id>:<name>`); it cannot create a tab or reorder the tab list. Verdict: **`blocked(content-tab-order)`** - unchanged.
- **Beacon beam tint / note played sound**: landed in Slice 4 (`support.rs` sets `NoteInstrument::Hat`; `beacon_color_multiplier` part; `runtime.rs` 12 tests) - no work.

**Pin watch (read-only; informs the next ruling, changes nothing here).** `check-pin-updates.py` -> `PIN MOVED: 2203 commit(s) ahead` (`horizon pin 7ec3f5b46c2c` -> `latest 34aa0cb9b512`; `mixins pin e59da9094f0c` -> `latest 4b21053b4915`), `PIN_CHECK_EXIT:2` (the tool's contract exit for a moved pin), with its own warnings `hook/worldgen files changed - run the repin audit before dispatching` and `hooks/helpers: not measurable (no native-hooks.json at one end)`. The tip moved 3 commits since Slice 23 (`d968f20d599e` -> `34aa0cb9b512`) and still carries `BlockProperties.instrument` (`content.rs:205`, `Option<NoteInstrument>`, serde `SCREAMING_SNAKE_CASE` on the enum, so the declaration spelling at the tip is `"HAT"`, not the dispatch's `"hat"` - re-verify at an adopted pin). Evidence: `../_shared/evidence/cloudglass-topup/tip-34aa0cb9b512-instrument-slice24.txt` (and the older tip files). Adoption is a **pin move** (owner ruling + repin audit), which this dispatch does not carry.

**Coverage (no row changed from Slice 23).**

| row | pin surface at `7ec3f5b` | verdict |
|---|---|---|
| note-block state instrument | `BlockProperties` has no `instrument`; `note_block_change` sets `new_note`/cancel only | `blocked(content-schema)` - unchanged |
| note-block played sound | `note_block_play` mutable `NoteInstrument`; the hook sets Hat | landed (Slice 4), no work |
| beacon beam tint | `BlockPart::beacon_color_multiplier` | landed (Slice 4), no work |
| map colour (visual) | host read exists, no `horizon-ctl` map readout | `blocked(no-ctl-map-readout)` - unchanged |
| creative-tab order | `build_creative_mode_tab_contents` adds stacks only | `blocked(content-tab-order)` - unchanged |

**Runs (adopted standing run, no new dispatch).** Run **49686291110** on `test/github-actions-cloudglass` (re-verified this pass: `gh run view --repo AdLf0208/cloud_glass --json status,conclusion,headBranch,headSha,createdAt` -> `completed`/`success`, branch `test/github-actions-cloudglass`, head sha `d240b75d3781`, created 2026-12-16T00:44:51Z; `gh run list --limit 5` shows it is the newest run on the branch), `ROUTE_DECISION backend=github kind=full` (`route-decision.txt`: `ROUTE_BACKEND=github`, `ROUTE_KIND=full`, `ROUTE_RATIONALE=forced by GHSLICE_BACKEND=github`, `ROUTE_DECISION backend=github kind=full run=49686291110`): fmt `EXIT:0`, clippy `EXIT:0` (0 warnings), unit **12 passed** `EXIT:0`, package build `EXIT:0`, e2e **PASS + `EXIT:0`**, inverted SELFTEST **FAIL + `EXIT:1`** (`FAIL: selftest: white cloud glass dropped 1, expected nothing (must FAIL)`). Its e2e PASS line records `instrument=harp,note=1` over orange cloud glass (stone control `basedrum`), the eye overlay at orange distance 150.8 vs off 219.5, and the beacon beam red-blue 57.7 vs vanilla glass -12.7 / air -11.9. No red/green pair was run: no product byte changed, so there is no red run and no new green run id - re-running identical bytes would redo verified work.

**Package.** Unchanged and delivered: **62,342 B**, SHA-256 `8b21c75aa48eaf5dd76f8948758ca5cfe48c53d43315026e1b3c4e6ce3dbc9e8`, version 0.2.3, `native-1/7ec3f5b…/e59da909…`. No rebuild (two-build byte-identity was proven in Slice 4; the bytes are identical now).

**Harness pre-edit inspection (owner ruling 2026-12-19).** `ports/cloudglass/tools/e2e.sh` already captures in the default leg: `--offscreen` at line 125, `ctl screenshot` at 483 (tint) and 560 (beacon), `SHOT_DIR` copies at 525-528 and 576. Nothing was added or edited because no in-game leg ran this slice.

Visual: headless (pin-gated evidence-only slice: no in-game leg ran - the pin has no `instrument` field and no product byte could change; the harness supports `--offscreen`/`ctl screenshot`/`SHOT_DIR` (tools/e2e.sh:125,483,525-528,560,576) but frames cannot be produced without a new run of identical bytes, and the standing run 49686291110's frames were verified and deleted in Slice 4), no frames, no visual claim

CI: backend=github (adopted standing run 49686291110; ROUTE_DECISION backend=github kind=full run=49686291110; ROUTE_RATIONALE=forced by GHSLICE_BACKEND=github); single backend: no other backend tried

Skills: superpowers/using-superpowers,writing-plans,verification-before-completion; BeautifulRust/rust-best-practices (loaded; no Rust change)

### Next slice (proposal)

The note-block *state* display stays `blocked(content-schema)` until a **pin move** (owner ruling + repin audit). Once the pin is adopted, the display-only slice is: add the instrument field to the sixteen declarations (`data/cloudglass/horizon/block/*.json`, exact key/value spelling re-verified at that pin - the tip's serde spelling is `"HAT"`), bump 0.2.3 -> 0.2.4, rebuild hosted, and assert in game that after a tune-click on a note block placed on `cloudglass:orange_cloud_glass`, the interact reply's `.block.state` reads `minecraft:note_block[instrument=hat,note=1,powered=false]` (today `instrument=harp,note=1`) while the stone control stays `instrument=basedrum,note=1`, and keep the played-hat phase green. Fix the packed README's stale 0.2.2 Contents row in the same rebuild. Tier `data`; otherwise the port is complete.

## Slice 25 - top-up re-gate at `7ec3f5b` (2026-12-22): pin-gated instrument/map/tab rows unchanged, no version

**Gate (first, before any edit).** The dispatch is the next re-gate pass after Slice 24: re-run the pin-gated instrument/map/tab checks at the campaign pin and record a new slice section; no product change is expected. The campaign pin is still **`7ec3f5b`** (`AGENTS.md` campaign pin, `ARCHITECTURE.md` §5; `var/autopilot/NEXT.md` lists cloudglass as audit-closed, pin-blocked); no owner pin ruling to the upstream tip exists in the tree and no repin audit for it was run, so no pin move is licensed in this slice.

- Live-owner check: `opencode api GET /api/session/active` joined with `/api/session` titles - 50 sessions; the only one titled for this port is this dispatch (`ses_d6391aabbffe…`, "cloudglass topup slice"); no other live writer owns `ports/cloudglass`.
- Licence: `licence-gate.py cloudglass` -> `cloudglass: MIT  status=ported -> dispatchable`, `LICENCE_EXIT:0` (MIT, rank 0).
- Dispatch: `dispatch-gate.py cloudglass` -> `cloudglass: licence -> MIT: ok` / `cloudglass: registry -> OURS on main (status=ported): publish an Update, never an Add`, `DISPATCH_EXIT:0`; `precheck-mod.py cloudglass` -> `PRECHECK_EXIT:3` (already ported - continuation only).
- Registry / PR state: `mods/cloudglass.toml` on `horizon-rust/horizon-mods` `main` heads at **0.2.3** (ours, `kind = "native-mod"`, `name = "Cloud Glass"`, `owners = ["AdLf0208"]`, `source = https://github.com/AdLf0208/cloud_glass`; version list 0.2.3/0.2.0/0.2.1/0.2.2 read via `gh api contents`); PR **#2446** `Update cloudglass 0.2.3` is **MERGED** (`gh pr view --json state,mergedAt,title`: 2026-12-16T01:32:56Z); `gh pr list --state open --search cloudglass` -> `[]`. Next patch 0.2.4 is unused; nothing bumps.
- Manifest / delivered package re-measured: `horizon-mod.toml` `version = "0.2.3"`, `[native] horizon = 7ec3f5b46c2cd06bff377e8080bffef3e7edff19`, `mixins = e59da9094f0c2fdda6c627fe9eff22dec6a906f0`; `cloudglass.hmod` **62,342 B**, SHA-256 `8b21c75aa48eaf5dd76f8948758ca5cfe48c53d43315026e1b3c4e6ce3dbc9e8`, **165 entries**, packed manifest 0.2.3 (`api = "0.2"`, `side = "both"`), `uses.json` `made_for: 7ec3f5b46c…` (matches the brief's gate). The packed `README.md` Contents row still says 0.2.2 (line 56; stale text, no behaviour, corrected by the next product rebuild).
- Jar census re-derived: `CloudGlass-1.21.1-1.1.0.jar` (`ports/_shared/licence-cache/`, 83,371 B) -> **208 files**, 92 under `assets/cloudglass`; the sixteen blocks and their recipes/loot/lang are the whole carried set (no panes), as `FINDINGS.md` records (upstream sets `instrument(NoteBlockInstrument.HAT)`, `FINDINGS.md:56`).
- Declarations carry no instrument: `ports/cloudglass/data/cloudglass/horizon/block/` has **16** files and `grep -l instrument` finds **0**.

**The pin-gated instrument/map/tab rows, re-gated at `7ec3f5b` (exact symbols; evidence `../_shared/evidence/cloudglass-topup/regate-7ec3f5b-slice25.txt`).**

- **Note-block state instrument**: `ports/_shared/pins/horizon-7ec3f5b/crates/horizon-mod-package/src/content.rs:131` `pub struct BlockProperties` - line 130 `#[serde(deny_unknown_fields)]`, 13 fields (hardness, explosion_resistance, light, dynamic_light, requires_tool, friction, map_color, sounds, random_ticks, render_shape, push_reaction, occludes, destroy_overlay), `grep -ci instrument` = **0**: no content field overrides the template-derived instrument, and a declaration carrying `"instrument"` would be **refused**, not ignored. `crates/horizon-mod-vocab/src/hooks/note_block_play.rs:25` `instrument: &mut NoteInstrument` is the **played sound**, not the state. `crates/horizon-mod-vocab/src/hooks/native_note_block_change.rs` documents `context` (dimension, position, instrument, old note) and a settable `new_note` (0-24) plus cancel - it can change the note, never the instrument. `crates/horizon-world/src/level/shapes.rs:1242` `note_block_instrument` reads `facts(above_state/below_state).instrument` and writes the note block's `instrument` state property - the state display is the facts row of the block above/below. `grep -rn 'fn .*instrument' crates/horizon-mod-vocab/src` -> **none (exit 1)**: no `BlockPart` method answers instrument. Verdict: **`blocked(content-schema)`** - unchanged.
- **Map colour (visual)** (Gaps 5): `crates/horizon-mod-vocab/src/host/block_states.rs:158` `block_state_map_color` exists as a host read, but `horizon-ctl` has no map-colour readout: `crates/horizon-client/src/game/runtime/blockctl.rs` replies with the state text only for `setblock` (:107) and `getblock` (:131), and `fill` (:126) returns `{"ok": true, "count": N}` - no reply carries a map colour. Verdict: **`blocked(no-ctl-map-readout)`** - unchanged; the declaration data is carried and unit-pinned.
- **Creative-tab order** (Gaps 6): `crates/horizon-mod-vocab/src/hooks/build_creative_mode_tab_contents.rs` - `contract = "collect"`, `out = "items"`: the hook adds stacks to **existing** tabs (`minecraft:ingredients` or another mod's `<mod id>:<name>`); it cannot create a tab or reorder the tab list. Verdict: **`blocked(content-tab-order)`** - unchanged.
- **Beacon beam tint / note played sound**: landed in Slice 4 (`support.rs` sets `NoteInstrument::Hat`; `beacon_color_multiplier` part; `runtime.rs` 12 tests) - no work.

**Pin watch (read-only; informs the next ruling, changes nothing here).** `check-pin-updates.py` -> `PIN MOVED: 2220 commit(s) ahead` (`horizon pin 7ec3f5b46c2c` -> `latest daa0828680fd`; `mixins pin e59da9094f0c` -> `latest 4b21053b4915`), `PIN_CHECK_EXIT:2` (the tool's contract exit for a moved pin), with its own warnings `hook/worldgen files changed - run the repin audit before dispatching` and `hooks/helpers: not measurable (no native-hooks.json at one end)`. The tip moved 17 commits since Slice 24 (`34aa0cb9b512` -> `daa0828680fd`) and still carries `BlockProperties.instrument` (`content.rs:203-205`, `Option<NoteInstrument>`, serde `SCREAMING_SNAKE_CASE` on the enum at `:222`, so the declaration spelling at the tip is `"HAT"`, not the dispatch's `"hat"` - re-verify at an adopted pin). Evidence: `../_shared/evidence/cloudglass-topup/tip-daa0828680fd-instrument-slice25.txt` (and the older tip files). Adoption is a **pin move** (owner ruling + repin audit), which this dispatch does not carry.

**Coverage (no row changed from Slice 24).**

| row | pin surface at `7ec3f5b` | verdict |
|---|---|---|
| note-block state instrument | `BlockProperties` has no `instrument`; `note_block_change` sets `new_note`/cancel only | `blocked(content-schema)` - unchanged |
| note-block played sound | `note_block_play` mutable `NoteInstrument`; the hook sets Hat | landed (Slice 4), no work |
| beacon beam tint | `BlockPart::beacon_color_multiplier` | landed (Slice 4), no work |
| map colour (visual) | host read exists, no `horizon-ctl` map readout | `blocked(no-ctl-map-readout)` - unchanged |
| creative-tab order | `build_creative_mode_tab_contents` adds stacks only | `blocked(content-tab-order)` - unchanged |

**Runs (adopted standing run, no new dispatch).** Run **49686291110** on `test/github-actions-cloudglass` (re-verified this pass: `gh run view --json status,conclusion,headBranch,headSha,createdAt` -> `completed`/`success`, branch `test/github-actions-cloudglass`, head sha `d240b75d3781`, created 2026-12-16T00:44:51Z; `gh run list --limit 5` shows it is the newest run on the branch), `ROUTE_DECISION backend=github kind=full` (`route-decision.txt`: `ROUTE_BACKEND=github`, `ROUTE_KIND=full`, `ROUTE_RATIONALE=forced by GHSLICE_BACKEND=github`, `ROUTE_DECISION backend=github kind=full run=49686291110`): fmt `EXIT:0`, clippy `EXIT:0` (0 warnings), unit **12 passed** `EXIT:0` (the lib target; the second target reports 0 tests), package build `EXIT:0`, e2e **PASS + `EXIT:0`**, inverted SELFTEST **FAIL + `EXIT:1`** (`FAIL: selftest: white cloud glass dropped 1, expected nothing (must FAIL)`). Its e2e PASS line records `instrument=harp,note=1` over orange cloud glass (stone control `basedrum`), the eye overlay at orange distance 150.8 vs off 219.5, and the beacon beam red-blue 57.7 vs vanilla glass -12.7 / air -11.9. No red/green pair was run: no product byte changed, so there is no red run and no new green run id - re-running identical bytes would redo verified work.

**Package.** Unchanged and delivered: **62,342 B**, SHA-256 `8b21c75aa48eaf5dd76f8948758ca5cfe48c53d43315026e1b3c4e6ce3dbc9e8`, version 0.2.3, `native-1/7ec3f5b…/e59da909…`. No rebuild (two-build byte-identity was proven in Slice 4; the bytes are identical now).

**Harness pre-edit inspection (owner ruling 2026-12-19).** `ports/cloudglass/tools/e2e.sh` already captures in the default leg: `--offscreen` at line 125, `ctl screenshot` at 483 (tint) and 560 (beacon), `SHOT_DIR` copies at 525-528 and 576. Nothing was added or edited because no in-game leg ran this slice.

**Final gates on the unchanged bytes (all exit 0).**

| gate | result |
|---|---|
| `check-slice.py cloudglass --strict` | `ok cloudglass: pin, ladder, both verdicts, notes`; `problems=0` |
| `check-e2e-logs.py cloudglass --strict` | `logs=10 ok=10 missing-exit=0 bad-exit=0` |
| `check-e2e-logs.py cloudglass --strict --shots` | `shot-problems=0` |
| `check-skills.py --notes ports/cloudglass --strict` | PASS |
| `check-skills.py --vision`/`--ci ports/cloudglass/notes.md` | PASS |
| `verify-sdk-package.py cloudglass` | `1/1 package(s) verified` (its log names are historical: `sdk-test.log` shows 10 tests and `fits-0a875da.log` the retired pin; the current runtime suite is 12 per Slice 4) |

Visual: headless (pin-gated evidence-only slice: no in-game leg ran - the pin has no `instrument` field and no product byte could change; the harness supports `--offscreen`/`ctl screenshot`/`SHOT_DIR` (tools/e2e.sh:125,483,525-528,560,576) but frames cannot be produced without a new run of identical bytes, and the standing run 49686291110's frames were verified and deleted in Slice 4), no frames, no visual claim

CI: backend=github (adopted standing run 49686291110; ROUTE_DECISION backend=github kind=full run=49686291110; ROUTE_RATIONALE=forced by GHSLICE_BACKEND=github); single backend: no other backend tried

Skills: superpowers/using-superpowers,writing-plans,verification-before-completion; BeautifulRust/rust-best-practices (loaded; no Rust change)

### Next slice (proposal)

The note-block *state* display stays `blocked(content-schema)` until a **pin move** (owner ruling + repin audit). Once the pin is adopted, the display-only slice is: add the instrument field to the sixteen declarations (`data/cloudglass/horizon/block/*.json`, exact key/value spelling re-verified at that pin - the tip's serde spelling is `"HAT"`), bump 0.2.3 -> 0.2.4, rebuild hosted, and assert in game that after a tune-click on a note block placed on `cloudglass:orange_cloud_glass`, the interact reply's `.block.state` reads `minecraft:note_block[instrument=hat,note=1,powered=false]` (today `instrument=harp,note=1`) while the stone control stays `instrument=basedrum,note=1`, and keep the played-hat phase green. Fix the packed README's stale 0.2.2 Contents row in the same rebuild. Tier `data`; otherwise the port is complete.

## Slice 26 - top-up re-gate at `7ec3f5b` (2026-12-22): pin-gated instrument/map/tab rows unchanged, no version

**Gate (first, before any edit).** The dispatch is the next re-gate pass after Slice 25: re-run the pin-gated instrument/map/tab checks at the campaign pin and record a new slice section; no product change is expected. The campaign pin is still **`7ec3f5b`** (`AGENTS.md` campaign pin, `ARCHITECTURE.md` §5); no owner pin ruling to the upstream tip exists in the tree and no repin audit for it was run, so no pin move is licensed in this slice.

- Live-owner check: `opencode api GET /api/session/active` joined with `/api/session` titles - 52 active sessions, 50 listed; the only session titled for this port is this dispatch (`ses_d6388d64dffe…`, "cloudglass topup slice"); no other live writer owns `ports/cloudglass`.
- Licence: `licence-gate.py cloudglass` -> `cloudglass: MIT  status=ported -> dispatchable`, `LICENCE_EXIT:0` (MIT, rank 0).
- Dispatch: `dispatch-gate.py cloudglass` -> `cloudglass: licence -> MIT: ok` / `cloudglass: registry -> OURS on main (status=ported): publish an Update, never an Add`, `DISPATCH_EXIT:0`; `precheck-mod.py cloudglass` -> `PRECHECK_EXIT:3` (already ported - continuation only).
- Registry / PR state: `mods/cloudglass.toml` on `horizon-rust/horizon-mods` `main` heads at **0.2.3** (ours, `kind = "native-mod"`, `name = "Cloud Glass"`, `owners = ["AdLf0208"]`, `source = https://github.com/AdLf0208/cloud_glass`; version list 0.2.3/0.2.0/0.2.1/0.2.2 read via `gh api contents`); PR **#2446** `Update cloudglass 0.2.3` is **MERGED** (`gh pr view --json state,mergedAt,title`: 2026-12-16T01:32:56Z); `gh pr list --state open --search cloudglass` -> `[]`. Next patch 0.2.4 is unused; nothing bumps.
- Manifest / delivered package re-measured: `horizon-mod.toml` `version = "0.2.3"`, `[native] horizon = 7ec3f5b46c2cd06bff377e8080bffef3e7edff19`, `mixins = e59da9094f0c2fdda6c627fe9eff22dec6a906f0`; `cloudglass.hmod` **62,342 B**, SHA-256 `8b21c75aa48eaf5dd76f8948758ca5cfe48c53d43315026e1b3c4e6ce3dbc9e8`, **165 entries**, packed manifest 0.2.3 (`api = "0.2"`, `side = "both"`), `uses.json` `made_for: 7ec3f5b46c…` (matches the brief's gate). The packed `README.md` Contents row still says 0.2.2 (line 56; stale text, no behaviour, corrected by the next product rebuild).
- Jar census re-derived: `CloudGlass-1.21.1-1.1.0.jar` (`ports/_shared/licence-cache/`, 83,371 B) -> **208 files**, 92 under `assets/cloudglass`; the sixteen blocks and their recipes/loot/lang are the whole carried set (no panes), as `FINDINGS.md` records (upstream sets `instrument(NoteBlockInstrument.HAT)`, `FINDINGS.md:56`).
- Declarations carry no instrument: `ports/cloudglass/data/cloudglass/horizon/block/` has **16** files and `grep -l instrument` finds **0**.

**The pin-gated instrument/map/tab rows, re-gated at `7ec3f5b` (exact symbols; evidence `../_shared/evidence/cloudglass-topup/regate-7ec3f5b-slice26.txt`).**

- **Note-block state instrument**: `ports/_shared/pins/horizon-7ec3f5b/crates/horizon-mod-package/src/content.rs:131` `pub struct BlockProperties` - line 130 `#[serde(deny_unknown_fields)]`, 13 fields (hardness, explosion_resistance, light, dynamic_light, requires_tool, friction, map_color, sounds, random_ticks, render_shape, push_reaction, occludes, destroy_overlay), `grep -ci instrument` = **0**: no content field overrides the template-derived instrument, and a declaration carrying `"instrument"` would be **refused**, not ignored. `crates/horizon-mod-vocab/src/hooks/note_block_play.rs:25` `instrument: &mut NoteInstrument` is the **played sound**, not the state. `crates/horizon-mod-vocab/src/hooks/native_note_block_change.rs` documents `context` (dimension, position, instrument, old note) and a settable `new_note` (0-24) plus cancel - it can change the note, never the instrument. `crates/horizon-world/src/level/shapes.rs:1242` `note_block_instrument` reads `facts(above_state/below_state).instrument` and writes the note block's `instrument` state property - the state display is the facts row of the block above/below. `grep -rn 'fn .*instrument' crates/horizon-mod-vocab/src` -> **none (exit 1)**: no `BlockPart` method answers instrument. Verdict: **`blocked(content-schema)`** - unchanged.
- **Map colour (visual)** (Gaps 5): `crates/horizon-mod-vocab/src/host/block_states.rs:158` `block_state_map_color` exists as a host read, but `horizon-ctl` has no map-colour readout: `crates/horizon-client/src/game/runtime/blockctl.rs` replies with the state text only for `setblock` (:98, reply :107) and `getblock` (:128, reply :131), and `fill` (:110) returns `{"ok": true, "count": N}` (:126) - no reply carries a map colour. Verdict: **`blocked(no-ctl-map-readout)`** - unchanged; the declaration data is carried and unit-pinned.
- **Creative-tab order** (Gaps 6): `crates/horizon-mod-vocab/src/hooks/build_creative_mode_tab_contents.rs:18-19` - `contract = "collect"`, `out = "items"`: the hook adds stacks to **existing** tabs (`minecraft:ingredients` or another mod's `<mod id>:<name>`); it cannot create a tab or reorder the tab list. Verdict: **`blocked(content-tab-order)`** - unchanged.
- **Beacon beam tint / note played sound**: landed in Slice 4 (`support.rs` sets `NoteInstrument::Hat`; `beacon_color_multiplier` part; `runtime.rs` 12 tests) - no work.

**Pin watch (read-only; informs the next ruling, changes nothing here).** `check-pin-updates.py` -> `PIN MOVED: 2249 commit(s) ahead` (`horizon pin 7ec3f5b46c2c` -> `latest e21a7e27fac8`; `mixins pin e59da9094f0c` -> `latest 4b21053b4915`), `PIN_CHECK_EXIT:2` (the tool's contract exit for a moved pin), with its own warnings `hook/worldgen files changed - run the repin audit before dispatching` and `hooks/helpers: not measurable (no native-hooks.json at one end)`. The tip moved 29 commits since Slice 25 (`daa0828680fd` -> `e21a7e27fac8`) and still carries `BlockProperties.instrument` (`content.rs:203-205`, `Option<NoteInstrument>`, serde `SCREAMING_SNAKE_CASE` on the enum at `:222`, so the declaration spelling at the tip is `"HAT"`, not the dispatch's `"hat"` - re-verify at an adopted pin). Evidence: `../_shared/evidence/cloudglass-topup/tip-e21a7e27fac8-instrument-slice26.txt` (and the older tip files). Adoption is a **pin move** (owner ruling + repin audit), which this dispatch does not carry.

**Coverage (no row changed from Slice 25).**

| row | pin surface at `7ec3f5b` | verdict |
|---|---|---|
| note-block state instrument | `BlockProperties` has no `instrument`; `note_block_change` sets `new_note`/cancel only | `blocked(content-schema)` - unchanged |
| note-block played sound | `note_block_play` mutable `NoteInstrument`; the hook sets Hat | landed (Slice 4), no work |
| beacon beam tint | `BlockPart::beacon_color_multiplier` | landed (Slice 4), no work |
| map colour (visual) | host read exists, no `horizon-ctl` map readout | `blocked(no-ctl-map-readout)` - unchanged |
| creative-tab order | `build_creative_mode_tab_contents` adds stacks only | `blocked(content-tab-order)` - unchanged |

**Runs (adopted standing run, no new dispatch).** Run **49686291110** on `test/github-actions-cloudglass` (re-verified this pass: `gh run view --json status,conclusion,headBranch,headSha,createdAt,workflowName` -> `completed`/`success`, `test-pipeline`, branch `test/github-actions-cloudglass`, head sha `d240b75d3781`, created 2026-12-16T00:44:51Z; `gh run list --branch test/github-actions-cloudglass --limit 3` shows it is the newest run on the branch), `ROUTE_DECISION backend=github kind=full` (`route-decision.txt`: `ROUTE_BACKEND=github`, `ROUTE_KIND=full`, `ROUTE_RATIONALE=forced by GHSLICE_BACKEND=github`, `ROUTE_DECISION backend=github kind=full run=49686291110`): fmt `EXIT:0`, clippy `EXIT:0` (0 warnings), unit **12 passed** `EXIT:0` (the lib target; the second target reports 0 tests), package build `EXIT:0`, e2e **PASS + `EXIT:0`**, inverted SELFTEST **FAIL + `EXIT:1`** (`FAIL: selftest: white cloud glass dropped 1, expected nothing (must FAIL)`). Its e2e PASS line records `instrument=harp,note=1` over orange cloud glass (stone control `basedrum`), the eye overlay at orange distance 150.8 vs off 219.5, and the beacon beam red-blue 57.7 vs vanilla glass -12.7 / air -11.9. No red/green pair was run: no product byte changed, so there is no red run and no new green run id - re-running identical bytes would redo verified work.

**Package.** Unchanged and delivered: **62,342 B**, SHA-256 `8b21c75aa48eaf5dd76f8948758ca5cfe48c53d43315026e1b3c4e6ce3dbc9e8`, version 0.2.3, `native-1/7ec3f5b…/e59da909…`. No rebuild (two-build byte-identity was proven in Slice 4; the bytes are identical now).

**Harness pre-edit inspection (owner ruling 2026-12-19).** `ports/cloudglass/tools/e2e.sh` already captures in the default leg: `--offscreen` at line 125, `ctl screenshot` at 483 (tint) and 560 (beacon), `SHOT_DIR` copies at 525-528 and 576. Nothing was added or edited because no in-game leg ran this slice.

**Final gates on the unchanged bytes (all exit 0).**

| gate | result |
|---|---|
| `check-slice.py cloudglass --strict` | `ok cloudglass: pin, ladder, both verdicts, notes`; `problems=0` |
| `check-e2e-logs.py cloudglass --strict` | `logs=10 ok=10 missing-exit=0 bad-exit=0` |
| `check-e2e-logs.py cloudglass --strict --shots` | `shot-problems=0` |
| `check-skills.py --notes ports/cloudglass --strict` | PASS |
| `check-skills.py --vision`/`--ci ports/cloudglass/notes.md` | PASS |
| `verify-sdk-package.py cloudglass` | `1/1 package(s) verified` (its log names are historical: `sdk-test.log` shows 10 tests and `fits-0a875da.log` the retired pin; the current runtime suite is 12 per Slice 4) |

Visual: headless (pin-gated evidence-only slice: no in-game leg ran - the pin has no `instrument` field and no product byte could change; the harness supports `--offscreen`/`ctl screenshot`/`SHOT_DIR` (tools/e2e.sh:125,483,525-528,560,576) but frames cannot be produced without a new run of identical bytes, and the standing run 49686291110's frames were verified and deleted in Slice 4), no frames, no visual claim

CI: backend=github (adopted standing run 49686291110; ROUTE_DECISION backend=github kind=full run=49686291110; ROUTE_RATIONALE=forced by GHSLICE_BACKEND=github); single backend: no other backend tried

Skills: superpowers/using-superpowers,writing-plans,verification-before-completion; BeautifulRust/rust-best-practices (loaded; no Rust change)

### Next slice (proposal)

The note-block *state* display stays `blocked(content-schema)` until a **pin move** (owner ruling + repin audit). Once the pin is adopted, the display-only slice is: add the instrument field to the sixteen declarations (`data/cloudglass/horizon/block/*.json`, exact key/value spelling re-verified at that pin - the tip's serde spelling is `"HAT"`), bump 0.2.3 -> 0.2.4, rebuild hosted, and assert in game that after a tune-click on a note block placed on `cloudglass:orange_cloud_glass`, the interact reply's `.block.state` reads `minecraft:note_block[instrument=hat,note=1,powered=false]` (today `instrument=harp,note=1`) while the stone control stays `instrument=basedrum,note=1`, and keep the played-hat phase green. Fix the packed README's stale 0.2.2 Contents row in the same rebuild. Tier `data`; otherwise the port is complete.

## Slice 27 - top-up re-gate at `7ec3f5b` (2026-12-22): pin-gated instrument/map/tab rows unchanged, no version

**Gate (first, before any edit).** The dispatch is the next re-gate pass after Slice 26: re-run the pin-gated instrument/map/tab checks at the campaign pin and record a new slice section; no product change is expected. The campaign pin is still **`7ec3f5b`** (`AGENTS.md` campaign pin, `ARCHITECTURE.md` §5); no owner pin ruling to the upstream tip exists in the tree and no repin audit for it was run, so no pin move is licensed in this slice.

- Live-owner check: `opencode api GET /api/session/active` joined with `/api/session` titles - 53 active sessions, 50 listed; the only cloudglass-titled session is this dispatch (`ses_d637e9ca1ffe…`, "cloudglass topup slice"); the Slice-26 session `ses_d6388d64dffe…` is not active; no other live writer owns `ports/cloudglass`.
- Licence: `licence-gate.py cloudglass` -> `cloudglass: MIT  status=ported -> dispatchable`, `LICENCE_EXIT:0` (MIT, rank 0).
- Dispatch: `dispatch-gate.py cloudglass` -> `cloudglass: licence -> MIT: ok` / `cloudglass: registry -> OURS on main (status=ported): publish an Update, never an Add`, `DISPATCH_EXIT:0`; `precheck-mod.py cloudglass` -> `PRECHECK_EXIT:3` (already ported - continuation only).
- Registry / PR state: `mods/cloudglass.toml` on `horizon-rust/horizon-mods` `main` heads at **0.2.3** (ours, `kind = "native-mod"`, `name = "Cloud Glass"`, `owners = ["AdLf0208"]`, `source = https://github.com/AdLf0208/cloud_glass`; version list 0.2.3/0.2.0/0.2.1/0.2.2 read via `gh api contents`); PR **#2446** `Update cloudglass 0.2.3` is **MERGED** (`gh pr view --json state,mergedAt,title`: 2026-12-16T01:32:56Z); `gh pr list --state open --search cloudglass` -> `[]`. Next patch 0.2.4 is unused; nothing bumps.
- Manifest / delivered package re-measured: `horizon-mod.toml` `version = "0.2.3"`, `[native] horizon = 7ec3f5b46c2cd06bff377e8080bffef3e7edff19`, `mixins = e59da9094f0c2fdda6c627fe9eff22dec6a906f0`; `cloudglass.hmod` **62,342 B**, SHA-256 `8b21c75aa48eaf5dd76f8948758ca5cfe48c53d43315026e1b3c4e6ce3dbc9e8`, **165 entries**, packed manifest 0.2.3 (`api = "0.2"`, `side = "both"`), `uses.json` `made_for: 7ec3f5b46c…` (matches the brief's gate). The packed `README.md` Contents row still says 0.2.2 (line 56; stale text, no behaviour, corrected by the next product rebuild).
- Jar census re-derived: `CloudGlass-1.21.1-1.1.0.jar` (`ports/_shared/licence-cache/`, 83,371 B) -> **208 files**, 92 under `assets/cloudglass`; the sixteen blocks and their recipes/loot/lang are the whole carried set (no panes), as `FINDINGS.md` records (upstream sets `instrument(NoteBlockInstrument.HAT)`, `FINDINGS.md:56`).
- Declarations carry no instrument: `ports/cloudglass/data/cloudglass/horizon/block/` has **16** files and `grep -l instrument` finds **0**.

**The pin-gated instrument/map/tab rows, re-gated at `7ec3f5b` (exact symbols; evidence `../_shared/evidence/cloudglass-topup/regate-7ec3f5b-slice27.txt`).**

- **Note-block state instrument**: `ports/_shared/pins/horizon-7ec3f5b/crates/horizon-mod-package/src/content.rs:131` `pub struct BlockProperties` - line 130 `#[serde(deny_unknown_fields)]`, 13 fields (hardness, explosion_resistance, light, dynamic_light, requires_tool, friction, map_color, sounds, random_ticks, render_shape, push_reaction, occludes, destroy_overlay), `grep -ci instrument` = **0**: no content field overrides the template-derived instrument, and a declaration carrying `"instrument"` would be **refused**, not ignored. `crates/horizon-mod-vocab/src/hooks/note_block_play.rs:25` `instrument: &mut NoteInstrument` is the **played sound**, not the state. `crates/horizon-mod-vocab/src/hooks/native_note_block_change.rs` documents `context` (dimension, position, instrument, old note) and a settable `new_note` (0-24) plus cancel - it can change the note, never the instrument. `crates/horizon-world/src/level/shapes.rs:1242` `note_block_instrument` reads `facts(above_state/below_state).instrument` and writes the note block's `instrument` state property - the state display is the facts row of the block above/below. `grep -rn 'fn .*instrument' crates/horizon-mod-vocab/src` -> **none (exit 1)**: no `BlockPart` method answers instrument. Verdict: **`blocked(content-schema)`** - unchanged.
- **Map colour (visual)** (Gaps 5): `crates/horizon-mod-vocab/src/host/block_states.rs:158` `block_state_map_color` exists as a host read, but `horizon-ctl` has no map-colour readout: `crates/horizon-client/src/game/runtime/blockctl.rs` replies with the state text only for `setblock` (:98, reply :107) and `getblock` (:128, reply :131), and `fill` (:110) returns `{"ok": true, "count": N}` (:126) - no reply carries a map colour. Verdict: **`blocked(no-ctl-map-readout)`** - unchanged; the declaration data is carried and unit-pinned.
- **Creative-tab order** (Gaps 6): `crates/horizon-mod-vocab/src/hooks/build_creative_mode_tab_contents.rs:18-19` - `contract = "collect"`, `out = "items"`: the hook adds stacks to **existing** tabs (`minecraft:ingredients` or another mod's `<mod id>:<name>`); it cannot create a tab or reorder the tab list. Verdict: **`blocked(content-tab-order)`** - unchanged.
- **Beacon beam tint / note played sound**: landed in Slice 4 (`support.rs` sets `NoteInstrument::Hat`; `beacon_color_multiplier` part; `runtime.rs` 12 tests) - no work.

**Pin watch (read-only; informs the next ruling, changes nothing here).** `check-pin-updates.py` -> `PIN MOVED: 2249 commit(s) ahead` (`horizon pin 7ec3f5b46c2c` -> `latest e21a7e27fac8`; `mixins pin e59da9094f0c` -> `latest 4b21053b4915`), `PIN_CHECK_EXIT:2` (the tool's contract exit for a moved pin), with its own warnings `hook/worldgen files changed - run the repin audit before dispatching` and `hooks/helpers: not measurable (no native-hooks.json at one end)` (a first attempt hit the 240 s shell timeout; the re-run completed). The tip is unchanged since Slice 26 and still carries `BlockProperties.instrument` (`content.rs:203-205`, `Option<NoteInstrument>`, serde `SCREAMING_SNAKE_CASE` on the enum at `:222`, so the declaration spelling at the tip is `"HAT"`, not the dispatch's `"hat"` - re-verify at an adopted pin). Evidence: `../_shared/evidence/cloudglass-topup/tip-e21a7e27fac8-instrument-slice27.txt` (and the older tip files). Adoption is a **pin move** (owner ruling + repin audit), which this dispatch does not carry.

**Coverage (no row changed from Slice 26).**

| row | pin surface at `7ec3f5b` | verdict |
|---|---|---|
| note-block state instrument | `BlockProperties` has no `instrument`; `note_block_change` sets `new_note`/cancel only | `blocked(content-schema)` - unchanged |
| note-block played sound | `note_block_play` mutable `NoteInstrument`; the hook sets Hat | landed (Slice 4), no work |
| beacon beam tint | `BlockPart::beacon_color_multiplier` | landed (Slice 4), no work |
| map colour (visual) | host read exists, no `horizon-ctl` map readout | `blocked(no-ctl-map-readout)` - unchanged |
| creative-tab order | `build_creative_mode_tab_contents` adds stacks only | `blocked(content-tab-order)` - unchanged |

**Runs (adopted standing run, no new dispatch).** Run **49686291110** on `test/github-actions-cloudglass` (re-verified this pass: `gh run view --json status,conclusion,headBranch,headSha,createdAt,workflowName` -> `completed`/`success`, `test-pipeline`, branch `test/github-actions-cloudglass`, head sha `d240b75d3781`, created 2026-12-16T00:44:51Z; `gh run list --branch test/github-actions-cloudglass --limit 3` shows it is the newest run on the branch), `ROUTE_DECISION backend=github kind=full` (`route-decision.txt`: `ROUTE_BACKEND=github`, `ROUTE_KIND=full`, `ROUTE_RATIONALE=forced by GHSLICE_BACKEND=github`, `ROUTE_DECISION backend=github kind=full run=49686291110`): fmt `EXIT:0`, clippy `EXIT:0` (0 warnings), unit **12 passed** `EXIT:0` (the lib target; the second target reports 0 tests), package build `EXIT:0`, e2e **PASS + `EXIT:0`**, inverted SELFTEST **FAIL + `EXIT:1`** (`FAIL: selftest: white cloud glass dropped 1, expected nothing (must FAIL)`). Its e2e PASS line records `instrument=harp,note=1` over orange cloud glass (stone control `basedrum`), the eye overlay at orange distance 150.8 vs off 219.5, and the beacon beam red-blue 57.7 vs vanilla glass -12.7 / air -11.9. No red/green pair was run: no product byte changed, so there is no red run and no new green run id - re-running identical bytes would redo verified work.

**Package.** Unchanged and delivered: **62,342 B**, SHA-256 `8b21c75aa48eaf5dd76f8948758ca5cfe48c53d43315026e1b3c4e6ce3dbc9e8`, version 0.2.3, `native-1/7ec3f5b…/e59da909…`. No rebuild (two-build byte-identity was proven in Slice 4; the bytes are identical now).

**Harness pre-edit inspection (owner ruling 2026-12-19).** `ports/cloudglass/tools/e2e.sh` already captures in the default leg: `--offscreen` at line 125, `ctl screenshot` at 483 (tint) and 560 (beacon), `SHOT_DIR` copies at 525-528 and 576. Nothing was added or edited because no in-game leg ran this slice.

**Final gates on the unchanged bytes (all exit 0).**

| gate | result |
|---|---|
| `check-slice.py cloudglass --strict` | `ok cloudglass: pin, ladder, both verdicts, notes`; `problems=0` |
| `check-e2e-logs.py cloudglass --strict` | `logs=10 ok=10 missing-exit=0 bad-exit=0` |
| `check-e2e-logs.py cloudglass --strict --shots` | `shot-problems=0` |
| `check-skills.py --notes ports/cloudglass --strict` | PASS |
| `check-skills.py --vision`/`--ci ports/cloudglass/notes.md` | PASS |
| `verify-sdk-package.py cloudglass` | `1/1 package(s) verified` (its log names are historical: `sdk-test.log` shows 10 tests and `fits-0a875da.log` the retired pin; the current runtime suite is 12 per Slice 4) |

Visual: headless (pin-gated evidence-only slice: no in-game leg ran - the pin has no `instrument` field and no product byte could change; the harness supports `--offscreen`/`ctl screenshot`/`SHOT_DIR` (tools/e2e.sh:125,483,525-528,560,576) but frames cannot be produced without a new run of identical bytes, and the standing run 49686291110's frames were verified and deleted in Slice 4), no frames, no visual claim

CI: backend=github (adopted standing run 49686291110; ROUTE_DECISION backend=github kind=full run=49686291110; ROUTE_RATIONALE=forced by GHSLICE_BACKEND=github); single backend: no other backend tried

Skills: superpowers/using-superpowers,writing-plans,verification-before-completion; BeautifulRust/rust-best-practices (loaded; no Rust change)

### Next slice (proposal)

The note-block *state* display stays `blocked(content-schema)` until a **pin move** (owner ruling + repin audit). Once the pin is adopted, the display-only slice is: add the instrument field to the sixteen declarations (`data/cloudglass/horizon/block/*.json`, exact key/value spelling re-verified at that pin - the tip's serde spelling is `"HAT"`), bump 0.2.3 -> 0.2.4, rebuild hosted, and assert in game that after a tune-click on a note block placed on `cloudglass:orange_cloud_glass`, the interact reply's `.block.state` reads `minecraft:note_block[instrument=hat,note=1,powered=false]` (today `instrument=harp,note=1`) while the stone control stays `instrument=basedrum,note=1`, and keep the played-hat phase green. Fix the packed README's stale 0.2.2 Contents row in the same rebuild. Tier `data`; otherwise the port is complete.

## Slice 28 - top-up re-gate at `7ec3f5b` (2026-12-22): pin-gated instrument/map/tab rows unchanged, no version

**Gate (first, before any edit).** The dispatch is the next re-gate pass after Slice 27: re-run the pin-gated instrument/map/tab checks at the campaign pin and record a new slice section; no product change is expected. The campaign pin is still **`7ec3f5b`** (`AGENTS.md` campaign pin, `ARCHITECTURE.md` §5); no owner pin ruling to the upstream tip exists in the tree and no repin audit for it was run, so no pin move is licensed in this slice.

- Live-owner check: `opencode api GET /api/session/active` joined with `/api/session` titles - 51 active sessions, 50 listed; the only cloudglass-titled session is this dispatch (`ses_d63708fb0ffe…`, "cloudglass topup slice"); no other live writer owns `ports/cloudglass`.
- Licence: `licence-gate.py cloudglass` -> `cloudglass: MIT  status=ported -> dispatchable`, `LICENCE_EXIT:0` (MIT, rank 0).
- Dispatch: `dispatch-gate.py cloudglass` -> `cloudglass: licence -> MIT: ok` / `cloudglass: registry -> OURS on main (status=ported): publish an Update, never an Add`, `DISPATCH_EXIT:0`; `precheck-mod.py cloudglass` -> `PRECHECK_EXIT:3` (already ported - continuation only).
- Registry / PR state: `mods/cloudglass.toml` on `horizon-rust/horizon-mods` `main` heads at **0.2.3** (ours, `kind = "native-mod"`, `name = "Cloud Glass"`, `owners = ["AdLf0208"]`, `source = https://github.com/AdLf0208/cloud_glass`; version list 0.2.3/0.2.0/0.2.1/0.2.2 read via `gh api contents`); PR **#2446** `Update cloudglass 0.2.3` is **MERGED** (`gh pr view --json state,mergedAt,title`: 2026-12-16T01:32:56Z); `gh pr list --state open --search cloudglass` -> `[]`. Next patch 0.2.4 is unused; nothing bumps.
- Manifest / delivered package re-measured: `horizon-mod.toml` `version = "0.2.3"`, `[native] horizon = 7ec3f5b46c2cd06bff377e8080bffef3e7edff19`, `mixins = e59da9094f0c2fdda6c627fe9eff22dec6a906f0`; `cloudglass.hmod` **62,342 B**, SHA-256 `8b21c75aa48eaf5dd76f8948758ca5cfe48c53d43315026e1b3c4e6ce3dbc9e8`, **165 entries**, packed manifest 0.2.3 (`api = "0.2"`, `side = "both"`), `uses.json` `made_for: 7ec3f5b46c…` (matches the brief's gate). The packed `README.md` Contents row still says 0.2.2 (line 56; stale text, no behaviour, corrected by the next product rebuild).
- Jar census re-derived: `CloudGlass-1.21.1-1.1.0.jar` (`ports/_shared/licence-cache/`, 83,371 B) -> **208 files**, 92 under `assets/cloudglass`; the sixteen blocks and their recipes/loot/lang are the whole carried set (no panes), as `FINDINGS.md` records (upstream sets `instrument(NoteBlockInstrument.HAT)`, `FINDINGS.md:56`).
- Declarations carry no instrument: `ports/cloudglass/data/cloudglass/horizon/block/` has **16** files and `grep -l instrument` finds **0**.

**The pin-gated instrument/map/tab rows, re-gated at `7ec3f5b` (exact symbols; evidence `../_shared/evidence/cloudglass-topup/regate-7ec3f5b-slice28.txt`).**

- **Note-block state instrument**: `ports/_shared/pins/horizon-7ec3f5b/crates/horizon-mod-package/src/content.rs:131` `pub struct BlockProperties` - line 130 `#[serde(deny_unknown_fields)]`, 13 fields (hardness, explosion_resistance, light, dynamic_light, requires_tool, friction, map_color, sounds, random_ticks, render_shape, push_reaction, occludes, destroy_overlay), `grep -ci instrument` = **0**: no content field overrides the template-derived instrument, and a declaration carrying `"instrument"` would be **refused**, not ignored. `crates/horizon-mod-vocab/src/hooks/note_block_play.rs:25` `instrument: &mut NoteInstrument` is the **played sound**, not the state. `crates/horizon-mod-vocab/src/hooks/native_note_block_change.rs` documents `context` (dimension, position, instrument, old note) and a settable `new_note` (0-24) plus cancel - it can change the note, never the instrument. `crates/horizon-world/src/level/shapes.rs:1242` `note_block_instrument` reads `facts(above_state/below_state).instrument` and writes the note block's `instrument` state property - the state display is the facts row of the block above/below. `grep -rn 'fn .*instrument' crates/horizon-mod-vocab/src` -> **none (exit 1)**: no `BlockPart` method answers instrument. Verdict: **`blocked(content-schema)`** - unchanged.
- **Map colour (visual)** (Gaps 5): `crates/horizon-mod-vocab/src/host/block_states.rs:158` `block_state_map_color` exists as a host read, but `horizon-ctl` has no map-colour readout: `crates/horizon-client/src/game/runtime/blockctl.rs` replies with the state text only for `setblock` (:98, reply :107) and `getblock` (:128, reply :131), and `fill` (:110) returns `{"ok": true, "count": N}` (:126) - no reply carries a map colour. Verdict: **`blocked(no-ctl-map-readout)`** - unchanged; the declaration data is carried and unit-pinned.
- **Creative-tab order** (Gaps 6): `crates/horizon-mod-vocab/src/hooks/build_creative_mode_tab_contents.rs:18-19` - `contract = "collect"`, `out = "items"`: the hook adds stacks to **existing** tabs (`minecraft:ingredients` or another mod's `<mod id>:<name>`); it cannot create a tab or reorder the tab list. Verdict: **`blocked(content-tab-order)`** - unchanged.
- **Beacon beam tint / note played sound**: landed in Slice 4 (`support.rs` sets `NoteInstrument::Hat`; `beacon_color_multiplier` part; `runtime.rs` 12 tests) - no work.

**Pin watch (read-only; informs the next ruling, changes nothing here).** `check-pin-updates.py` -> `PIN MOVED: 2270 commit(s) ahead` (`horizon pin 7ec3f5b46c2c` -> `latest 79ccf1987cfc`; `mixins pin e59da9094f0c` -> `latest 4b21053b4915`), `PIN_CHECK_EXIT:2` (the tool's contract exit for a moved pin), with its own warnings `hook/worldgen files changed - run the repin audit before dispatching` and `hooks/helpers: not measurable (no native-hooks.json at one end)`. The tip still carries `BlockProperties.instrument` (`content.rs:203-205`, `Option<NoteInstrument>`, serde `SCREAMING_SNAKE_CASE` on the enum at `:222`, so the declaration spelling at the tip is `"HAT"`, not the dispatch's `"hat"` - re-verify at an adopted pin). Evidence: `../_shared/evidence/cloudglass-topup/tip-79ccf1987cfc-instrument-slice28.txt` (and the older tip files). Adoption is a **pin move** (owner ruling + repin audit), which this dispatch does not carry.

**Coverage (no row changed from Slice 27).**

| row | pin surface at `7ec3f5b` | verdict |
|---|---|---|
| note-block state instrument | `BlockProperties` has no `instrument`; `note_block_change` sets `new_note`/cancel only | `blocked(content-schema)` - unchanged |
| note-block played sound | `note_block_play` mutable `NoteInstrument`; the hook sets Hat | landed (Slice 4), no work |
| beacon beam tint | `BlockPart::beacon_color_multiplier` | landed (Slice 4), no work |
| map colour (visual) | host read exists, no `horizon-ctl` map readout | `blocked(no-ctl-map-readout)` - unchanged |
| creative-tab order | `build_creative_mode_tab_contents` adds stacks only | `blocked(content-tab-order)` - unchanged |

**Runs (adopted standing run, no new dispatch).** Run **49686291110** on `test/github-actions-cloudglass` (re-verified this pass: `gh run view --json status,conclusion,headBranch,headSha,createdAt,workflowName` -> `completed`/`success`, `test-pipeline`, branch `test/github-actions-cloudglass`, head sha `d240b75d3781`, created 2026-12-16T00:44:51Z; `gh run list --branch test/github-actions-cloudglass --limit 3` shows it is the newest run on the branch), `ROUTE_DECISION backend=github kind=full` (`route-decision.txt`: `ROUTE_BACKEND=github`, `ROUTE_KIND=full`, `ROUTE_RATIONALE=forced by GHSLICE_BACKEND=github`, `ROUTE_DECISION backend=github kind=full run=49686291110`): fmt `EXIT:0`, clippy `EXIT:0` (0 warnings), unit **12 passed** `EXIT:0` (the lib target; the second target reports 0 tests), package build `EXIT:0`, e2e **PASS + `EXIT:0`**, inverted SELFTEST **FAIL + `EXIT:1`** (`FAIL: selftest: white cloud glass dropped 1, expected nothing (must FAIL)`). Its e2e PASS line records `instrument=harp,note=1` over orange cloud glass (stone control `basedrum`), the eye overlay at orange distance 150.8 vs off 219.5, and the beacon beam red-blue 57.7 vs vanilla glass -12.7 / air -11.9. No red/green pair was run: no product byte changed, so there is no red run and no new green run id - re-running identical bytes would redo verified work.

**Package.** Unchanged and delivered: **62,342 B**, SHA-256 `8b21c75aa48eaf5dd76f8948758ca5cfe48c53d43315026e1b3c4e6ce3dbc9e8`, version 0.2.3, `native-1/7ec3f5b…/e59da909…`. No rebuild (two-build byte-identity was proven in Slice 4; the bytes are identical now).

**Harness pre-edit inspection (owner ruling 2026-12-19).** `ports/cloudglass/tools/e2e.sh` already captures in the default leg: `--offscreen` at line 125, `ctl screenshot` at 483 (tint) and 560 (beacon), `SHOT_DIR` copies at 525-528 and 576. Nothing was added or edited because no in-game leg ran this slice.

**Final gates on the unchanged bytes (all exit 0).**

| gate | result |
|---|---|
| `check-slice.py cloudglass --strict` | `ok cloudglass: pin, ladder, both verdicts, notes`; `problems=0` |
| `check-e2e-logs.py cloudglass --strict` | `logs=10 ok=10 missing-exit=0 bad-exit=0` |
| `check-e2e-logs.py cloudglass --strict --shots` | `shot-problems=0` |
| `check-skills.py --notes ports/cloudglass --strict` | PASS |
| `check-skills.py --vision`/`--ci ports/cloudglass/notes.md` | PASS |
| `verify-sdk-package.py cloudglass` | `1/1 package(s) verified` (its log names are historical: `sdk-test.log` shows 10 tests and `fits-0a875da.log` the retired pin; the current runtime suite is 12 per Slice 4) |

Visual: headless (pin-gated evidence-only slice: no in-game leg ran - the pin has no `instrument` field and no product byte could change; the harness supports `--offscreen`/`ctl screenshot`/`SHOT_DIR` (tools/e2e.sh:125,483,525-528,560,576) but frames cannot be produced without a new run of identical bytes, and the standing run 49686291110's frames were verified and deleted in Slice 4), no frames, no visual claim

CI: backend=github (adopted standing run 49686291110; ROUTE_DECISION backend=github kind=full run=49686291110; ROUTE_RATIONALE=forced by GHSLICE_BACKEND=github); single backend: no other backend tried

Skills: superpowers/using-superpowers,writing-plans,verification-before-completion; BeautifulRust/rust-best-practices (loaded; no Rust change)

### Next slice (proposal)

The note-block *state* display stays `blocked(content-schema)` until a **pin move** (owner ruling + repin audit). Once the pin is adopted, the display-only slice is: add the instrument field to the sixteen declarations (`data/cloudglass/horizon/block/*.json`, exact key/value spelling re-verified at that pin - the tip's serde spelling is `"HAT"`), bump 0.2.3 -> 0.2.4, rebuild hosted, and assert in game that after a tune-click on a note block placed on `cloudglass:orange_cloud_glass`, the interact reply's `.block.state` reads `minecraft:note_block[instrument=hat,note=1,powered=false]` (today `instrument=harp,note=1`) while the stone control stays `instrument=basedrum,note=1`, and keep the played-hat phase green. Fix the packed README's stale 0.2.2 Contents row in the same rebuild. Tier `data`; otherwise the port is complete.

## Slice 29 - top-up re-gate at `7ec3f5b` (2026-12-22): pin-gated instrument/map/tab rows unchanged, no version

**Gate (first, before any edit).** The dispatch is the next re-gate pass after Slice 28: re-run the pin-gated instrument/map/tab checks at the campaign pin and record a new slice section; no product change is expected. The campaign pin is still **`7ec3f5b`** (`AGENTS.md` campaign pin, `ARCHITECTURE.md` §5); no owner pin ruling to the upstream tip exists in the tree and no repin audit for it was run, so no pin move is licensed in this slice.

- Live-owner check: `opencode api GET /api/session/active` joined with `/api/session` titles - 49 active sessions; the only cloudglass-titled session that is active is this dispatch (`ses_d6364980bffe…`, "cloudglass topup slice"); the Slice-28 session (`ses_d63708fb0ffe…`) is idle; no other live writer owns `ports/cloudglass`.
- Licence: `licence-gate.py cloudglass` -> `cloudglass: MIT  status=ported -> dispatchable`, `LICENCE_EXIT:0` (MIT, rank 0).
- Dispatch: `dispatch-gate.py cloudglass` -> `cloudglass: licence -> MIT: ok` / `cloudglass: registry -> OURS on main (status=ported): publish an Update, never an Add`, `DISPATCH_EXIT:0`; `precheck-mod.py cloudglass` -> `PRECHECK_EXIT:3` (already ported - continuation only).
- Registry / PR state: `mods/cloudglass.toml` on `horizon-rust/horizon-mods` `main` heads at **0.2.3** (ours, `kind = "native-mod"`, `name = "Cloud Glass"`, `owners = ["AdLf0208"]`, `source = https://github.com/AdLf0208/cloud_glass`; version list 0.2.3/0.2.0/0.2.1/0.2.2 read via `gh api contents`); PR **#2446** `Update cloudglass 0.2.3` is **MERGED** (`gh pr view --json state,mergedAt,title`: 2026-12-16T01:32:56Z); `gh pr list --state open --search cloudglass` -> `[]`. Next patch 0.2.4 is unused; nothing bumps.
- Manifest / delivered package re-measured: `horizon-mod.toml` `version = "0.2.3"`, `[native] horizon = 7ec3f5b46c2cd06bff377e8080bffef3e7edff19`, `mixins = e59da9094f0c2fdda6c627fe9eff22dec6a906f0`; `cloudglass.hmod` **62,342 B**, SHA-256 `8b21c75aa48eaf5dd76f8948758ca5cfe48c53d43315026e1b3c4e6ce3dbc9e8`, **165 entries**, `uses.json` `made_for: 7ec3f5b46c…` (matches the brief's gate). The packed `README.md` Contents row still says 0.2.2 (line 56, "10 tests"; stale text, no behaviour, corrected by the next product rebuild).
- Jar census re-derived: `CloudGlass-1.21.1-1.1.0.jar` (`ports/_shared/licence-cache/`, 83,371 B) -> **208 files**, 92 under `assets/cloudglass`; the sixteen blocks and their recipes/loot/lang are the whole carried set (no panes), as `FINDINGS.md` records (upstream sets `instrument(NoteBlockInstrument.HAT)`, `FINDINGS.md:56`).
- Declarations carry no instrument: `ports/cloudglass/data/cloudglass/horizon/block/` has **16** files and `grep -l instrument` finds **0**.

**The pin-gated instrument/map/tab rows, re-gated at `7ec3f5b` (exact symbols; evidence `../_shared/evidence/cloudglass-topup/regate-7ec3f5b-slice29.txt`).**

- **Note-block state instrument**: `ports/_shared/pins/horizon-7ec3f5b/crates/horizon-mod-package/src/content.rs:131` `pub struct BlockProperties` - line 130 `#[serde(deny_unknown_fields)]`, 13 fields (hardness, explosion_resistance, light, dynamic_light, requires_tool, friction, map_color, sounds, random_ticks, render_shape, push_reaction, occludes, destroy_overlay), `grep -ci instrument` = **0**: no content field overrides the template-derived instrument, and a declaration carrying `"instrument"` would be **refused**, not ignored. `crates/horizon-mod-vocab/src/hooks/note_block_play.rs:25` `instrument: &mut NoteInstrument` is the **played sound**, not the state. `crates/horizon-mod-vocab/src/hooks/native_note_block_change.rs` documents `context` (dimension, position, instrument, old note) and a settable `new_note` (0-24) plus cancel - it can change the note, never the instrument. `crates/horizon-world/src/level/shapes.rs:1242` `note_block_instrument` reads `facts(above_state/below_state).instrument` and writes the note block's `instrument` state property - the state display is the facts row of the block above/below. `grep -rn 'fn .*instrument' crates/horizon-mod-vocab/src` -> **none (exit 1)**: no `BlockPart` method answers instrument. Verdict: **`blocked(content-schema)`** - unchanged.
- **Map colour (visual)** (Gaps 5): `crates/horizon-mod-vocab/src/host/block_states.rs:158` `block_state_map_color` exists as a host read, but `horizon-ctl` has no map-colour readout: `crates/horizon-client/src/game/runtime/blockctl.rs` replies with the state text only for `setblock` (:98, reply :107) and `getblock` (:128, reply :131), and `fill` (:110) returns `{"ok": true, "count": N}` (:126) - no reply carries a map colour (`grep -i map_color` = none, exit 1). Verdict: **`blocked(no-ctl-map-readout)`** - unchanged; the declaration data is carried and unit-pinned.
- **Creative-tab order** (Gaps 6): `crates/horizon-mod-vocab/src/hooks/build_creative_mode_tab_contents.rs:18-19` - `contract = "collect"`, `out = "items"`: the hook adds stacks to **existing** tabs (`minecraft:ingredients` or another mod's `<mod id>:<name>`); it cannot create a tab or reorder the tab list. Verdict: **`blocked(content-tab-order)`** - unchanged.
- **Beacon beam tint / note played sound**: landed in Slice 4 (`support.rs` sets `NoteInstrument::Hat`; `beacon_color_multiplier` part; `runtime.rs` 12 tests) - no work.

**Pin watch (read-only; informs the next ruling, changes nothing here).** `check-pin-updates.py` -> `PIN MOVED: 2280 commit(s) ahead` (`horizon pin 7ec3f5b46c2c` -> `latest 550c1a885ffe`; `mixins pin e59da9094f0c` -> `latest 4b21053b4915`), `PIN_CHECK_EXIT:2` (the tool's contract exit for a moved pin), with its own warnings `hook/worldgen files changed - run the repin audit before dispatching` and `hooks/helpers: not measurable (no native-hooks.json at one end)` (a run minutes earlier read 2279 ahead; upstream moved between runs). The tip still carries `BlockProperties.instrument` (`content.rs:205`, `Option<NoteInstrument>`, serde `SCREAMING_SNAKE_CASE` on the enum at `:222`, so the declaration spelling at the tip is `"HAT"`, not the dispatch's `"hat"` - re-verify at an adopted pin). Evidence: `../_shared/evidence/cloudglass-topup/tip-550c1a885ffe-instrument-slice29.txt` (and the older tip files). Adoption is a **pin move** (owner ruling + repin audit), which this dispatch does not carry.

**Coverage (no row changed from Slice 28).**

| row | pin surface at `7ec3f5b` | verdict |
|---|---|---|
| note-block state instrument | `BlockProperties` has no `instrument`; `note_block_change` sets `new_note`/cancel only | `blocked(content-schema)` - unchanged |
| note-block played sound | `note_block_play` mutable `NoteInstrument`; the hook sets Hat | landed (Slice 4), no work |
| beacon beam tint | `BlockPart::beacon_color_multiplier` | landed (Slice 4), no work |
| map colour (visual) | host read exists, no `horizon-ctl` map readout | `blocked(no-ctl-map-readout)` - unchanged |
| creative-tab order | `build_creative_mode_tab_contents` adds stacks only | `blocked(content-tab-order)` - unchanged |

**Runs (adopted standing run, no new dispatch).** Run **49686291110** on `test/github-actions-cloudglass` (re-verified this pass: `gh run view --json status,conclusion,headBranch,headSha,createdAt,workflowName` -> `completed`/`success`, `test-pipeline`, branch `test/github-actions-cloudglass`, head sha `d240b75d3781`, created 2026-12-16T00:44:51Z; `gh run list --branch test/github-actions-cloudglass --limit 3` shows it is the newest run on the branch), `ROUTE_DECISION backend=github kind=full` (`route-decision.txt`: `ROUTE_BACKEND=github`, `ROUTE_KIND=full`, `ROUTE_RATIONALE=forced by GHSLICE_BACKEND=github`, `ROUTE_DECISION backend=github kind=full run=49686291110`): fmt `EXIT:0`, clippy `EXIT:0` (0 warnings), unit **12 passed** `EXIT:0` (the lib target; the second target reports 0 tests), package build `EXIT:0`, e2e **PASS + `EXIT:0`**, inverted SELFTEST **FAIL + `EXIT:1`** (`FAIL: selftest: white cloud glass dropped 1, expected nothing (must FAIL)`). Its e2e PASS line records `instrument=harp,note=1` over orange cloud glass (stone control `basedrum`), the eye overlay at orange distance 150.8 vs off 219.5, and the beacon beam red-blue 57.7 vs vanilla glass -12.7 / air -11.9. No red/green pair was run: no product byte changed, so there is no red run and no new green run id - re-running identical bytes would redo verified work.

**Package.** Unchanged and delivered: **62,342 B**, SHA-256 `8b21c75aa48eaf5dd76f8948758ca5cfe48c53d43315026e1b3c4e6ce3dbc9e8`, version 0.2.3, `native-1/7ec3f5b…/e59da909…`. No rebuild (two-build byte-identity was proven in Slice 4; the bytes are identical now).

**Harness pre-edit inspection (owner ruling 2026-12-19).** `ports/cloudglass/tools/e2e.sh` already captures in the default leg: `--offscreen` at line 125, `ctl screenshot` at 483 (tint) and 560 (beacon), `SHOT_DIR` copies at 525-527 and 576. Nothing was added or edited because no in-game leg ran this slice.

Visual: headless (pin-gated evidence-only slice: no in-game leg ran - the pin has no `instrument` field and no product byte could change; the harness supports `--offscreen`/`ctl screenshot`/`SHOT_DIR` (tools/e2e.sh:125,483,525-528,560,576) but frames cannot be produced without a new run of identical bytes, and the standing run 49686291110's frames were verified and deleted in Slice 4), no frames, no visual claim

CI: backend=github (adopted standing run 49686291110; ROUTE_DECISION backend=github kind=full run=49686291110; ROUTE_RATIONALE=forced by GHSLICE_BACKEND=github); single backend: no other backend tried

Skills: superpowers/using-superpowers,writing-plans,verification-before-completion; BeautifulRust/rust-best-practices (loaded; no Rust change)

### Next slice (proposal)

The note-block *state* display stays `blocked(content-schema)` until a **pin move** (owner ruling + repin audit). Once the pin is adopted, the display-only slice is: add the instrument field to the sixteen declarations (`data/cloudglass/horizon/block/*.json`, exact key/value spelling re-verified at that pin - the tip's serde spelling is `"HAT"`), bump 0.2.3 -> 0.2.4, rebuild hosted, and assert in game that after a tune-click on a note block placed on `cloudglass:orange_cloud_glass`, the interact reply's `.block.state` reads `minecraft:note_block[instrument=hat,note=1,powered=false]` (today `instrument=harp,note=1`) while the stone control stays `instrument=basedrum,note=1`, and keep the played-hat phase green. Fix the packed README's stale 0.2.2 Contents row in the same rebuild. Tier `data`; otherwise the port is complete.

## Slice 30 - top-up re-gate at `7ec3f5b` (2026-12-22): pin-gated instrument/map/tab rows unchanged, no version

**Gate (first, before any edit).** The dispatch is the next re-gate pass after Slice 29: re-run the pin-gated instrument/map/tab checks at the campaign pin and record a new slice section; no product change is expected. The campaign pin is still **`7ec3f5b`** (`AGENTS.md` campaign pin, `ARCHITECTURE.md` §5); no owner pin ruling to the upstream tip exists in the tree and no repin audit for it was run, so no pin move is licensed in this slice.

- Live-owner check: `opencode api GET /api/session/active` joined with `/api/session` titles - 54 active sessions; the only cloudglass-titled active session is this dispatch (`ses_d635836fcffekiZmUgGiY4y1G3`, "cloudglass topup slice"); no other live writer owns `ports/cloudglass`.
- Licence: `licence-gate.py cloudglass` -> `cloudglass: MIT  status=ported -> dispatchable`, `LICENCE_EXIT:0` (MIT, rank 0).
- Dispatch: `dispatch-gate.py cloudglass` -> `cloudglass: licence -> MIT: ok` / `cloudglass: registry -> OURS on main (status=ported): publish an Update, never an Add`, `DISPATCH_EXIT:0`; `precheck-mod.py cloudglass` -> `PRECHECK_EXIT:3` (already ported - continuation only).
- Registry / PR state: `mods/cloudglass.toml` on `horizon-rust/horizon-mods` `main` heads at **0.2.3** (ours, `kind = "native-mod"`, `name = "Cloud Glass"`, `owners = ["AdLf0208"]`, `source = https://github.com/AdLf0208/cloud_glass`); PR **#2446** `Update cloudglass 0.2.3` is **MERGED** (`gh pr view -R horizon-rust/horizon-mods --json state,mergedAt,title`: 2026-12-16T01:32:56Z); `gh pr list -R horizon-rust/horizon-mods --state open --search cloudglass` -> `[]`. Next patch 0.2.4 is unused; nothing bumps.
- Manifest / delivered package re-measured: `horizon-mod.toml` `version = "0.2.3"`, `[native] horizon = 7ec3f5b46c2cd06bff377e8080bffef3e7edff19`, `mixins = e59da9094f0c2fdda6c627fe9eff22dec6a906f0`; `cloudglass.hmod` **62,342 B**, SHA-256 `8b21c75aa48eaf5dd76f8948758ca5cfe48c53d43315026e1b3c4e6ce3dbc9e8`, **165 entries**, packed manifest 0.2.3, `uses.json` `made_for: 7ec3f5b46c…` (matches the brief's gate). The packed `README.md` Contents row still says 0.2.2 (line 56; stale text, no behaviour, corrected by the next product rebuild).
- Jar census re-derived: `CloudGlass-1.21.1-1.1.0.jar` (`ports/_shared/licence-cache/`, 83,371 B) -> **208 files**, 92 under `assets/cloudglass`; the sixteen blocks and their recipes/loot/lang are the whole carried set (no panes), as `FINDINGS.md` records (upstream sets `instrument(NoteBlockInstrument.HAT)`).
- Declarations carry no instrument: `ports/cloudglass/data/cloudglass/horizon/block/` has **16** files and `grep -l instrument` finds **0**.

**The pin-gated instrument/map/tab rows, re-gated at `7ec3f5b` (exact symbols; evidence `../_shared/evidence/cloudglass-topup/regate-7ec3f5b-slice30.txt`).**

- **Note-block state instrument**: `ports/_shared/pins/horizon-7ec3f5b/crates/horizon-mod-package/src/content.rs:131` `pub struct BlockProperties` - line 130 `#[serde(deny_unknown_fields)]`, 13 fields (hardness, explosion_resistance, light, dynamic_light, requires_tool, friction, map_color, sounds, random_ticks, render_shape, push_reaction, occludes, destroy_overlay), `grep -ci instrument` = **0**: no content field overrides the template-derived instrument, and a declaration carrying `"instrument"` would be **refused**, not ignored. `crates/horizon-mod-vocab/src/hooks/note_block_play.rs:25` `instrument: &mut NoteInstrument` is the **played sound**, not the state. `crates/horizon-mod-vocab/src/hooks/native_note_block_change.rs` documents `context` (dimension, position, instrument, old note) and a settable `new_note` (0-24) plus cancel - it can change the note, never the instrument. `crates/horizon-world/src/level/shapes.rs:1242` `note_block_instrument` reads `facts(above_state/below_state).instrument` and writes the note block's `instrument` state property - the state display is the facts row of the block above/below. `grep -rn 'fn .*instrument' crates/horizon-mod-vocab/src` -> **none (exit 1)**: no `BlockPart` method answers instrument. Verdict: **`blocked(content-schema)`** - unchanged.
- **Map colour (visual)** (Gaps 5): `crates/horizon-mod-vocab/src/host/block_states.rs:158` `block_state_map_color` exists as a host read, but `horizon-ctl` has no map-colour readout: `crates/horizon-client/src/game/runtime/blockctl.rs` replies with the state text only for `setblock` (:107) and `getblock` (:131), and `fill` (:126) returns `{"ok": true, "count": N}` - no reply carries a map colour (`grep -i map_color` = none, exit 1). Verdict: **`blocked(no-ctl-map-readout)`** - unchanged; the declaration data is carried and unit-pinned.
- **Creative-tab order** (Gaps 6): `crates/horizon-mod-vocab/src/hooks/build_creative_mode_tab_contents.rs:18-19` - `contract = "collect"`, `out = "items"`: the hook adds stacks to **existing** tabs (`minecraft:ingredients` or another mod's `<mod id>:<name>`); it cannot create a tab or reorder the tab list. Verdict: **`blocked(content-tab-order)`** - unchanged.
- **Beacon beam tint / note played sound**: landed in Slice 4 (`support.rs` sets `NoteInstrument::Hat`; `beacon_color_multiplier` part; `runtime.rs` 12 tests) - no work.

**Pin watch (read-only; informs the next ruling, changes nothing here).** `check-pin-updates.py` -> `PIN MOVED: 2282 commit(s) ahead` (`horizon pin 7ec3f5b46c2c` -> `latest acc85b9ad3a1`; `mixins pin e59da9094f0c` -> `latest 4b21053b4915`), `PIN_CHECK_EXIT:2` (the tool's contract exit for a moved pin), with its own warnings `hook/worldgen files changed - run the repin audit before dispatching` and `hooks/helpers: not measurable (no native-hooks.json at one end)`; a `git ls-remote` moments later read horizon `main` at `148c87d98f71` (upstream moves between calls). The tip still carries `BlockProperties.instrument` (`content.rs:205`, `Option<NoteInstrument>` via `deserialize_note_instrument`; the tip's own tests use enum constant names at `:4058` and refuse `"KAZOO"` at `:5200`), so the declaration spelling at the tip is `"HAT"`, not the dispatch's `"hat"` - re-verify at an adopted pin. Evidence: `../_shared/evidence/cloudglass-topup/tip-acc85b9ad3a1-instrument-slice30.txt` (and the older tip files). Adoption is a **pin move** (owner ruling + repin audit), which this dispatch does not carry.

**Coverage (no row changed from Slice 29).**

| row | pin surface at `7ec3f5b` | verdict |
|---|---|---|
| note-block state instrument | `BlockProperties` has no `instrument`; `note_block_change` sets `new_note`/cancel only | `blocked(content-schema)` - unchanged |
| note-block played sound | `note_block_play` mutable `NoteInstrument`; the hook sets Hat | landed (Slice 4), no work |
| beacon beam tint | `BlockPart::beacon_color_multiplier` | landed (Slice 4), no work |
| map colour (visual) | host read exists, no `horizon-ctl` map readout | `blocked(no-ctl-map-readout)` - unchanged |
| creative-tab order | `build_creative_mode_tab_contents` adds stacks only | `blocked(content-tab-order)` - unchanged |

**Runs (adopted standing run, no new dispatch).** Run **49686291110** on `test/github-actions-cloudglass` (re-verified this pass: `gh run view 49686291110 -R AdLf0208/cloud_glass --json status,conclusion,headBranch,headSha,createdAt,workflowName` -> `completed`/`success`, `test-pipeline`, branch `test/github-actions-cloudglass`, head sha `d240b75d3781`, created 2026-12-16T00:44:51Z; `gh run list --branch test/github-actions-cloudglass --limit 3` shows it as the newest successful run on the branch), `ROUTE_DECISION backend=github kind=full` (`route-decision.txt`: `ROUTE_BACKEND=github`, `ROUTE_KIND=full`, `ROUTE_RATIONALE=forced by GHSLICE_BACKEND=github`, `ROUTE_DECISION backend=github kind=full run=49686291110`): fmt `EXIT:0`, unit **12 passed** `EXIT:0` (the lib target; the second target reports 0 tests), clippy `EXIT:0` (0 warnings), package build `EXIT:0`, e2e **PASS + `EXIT:0`**, inverted SELFTEST **FAIL + `EXIT:1`** (`FAIL: selftest: white cloud glass dropped 1, expected nothing (must FAIL)`). Its e2e PASS line records `instrument=harp,note=1` over orange cloud glass (stone control `basedrum`), the eye overlay at orange distance 150.8 vs off 219.5, and the beacon beam red-blue 57.7 vs vanilla glass -12.7 / air -11.9. No red/green pair was run: no product byte changed, so there is no red run and no new green run id - re-running identical bytes would redo verified work.

**Package.** Unchanged and delivered: **62,342 B**, SHA-256 `8b21c75aa48eaf5dd76f8948758ca5cfe48c53d43315026e1b3c4e6ce3dbc9e8`, version 0.2.3, `native-1/7ec3f5b…/e59da909…`. No rebuild (two-build byte-identity was proven in Slice 4; the bytes are identical now).

**Harness pre-edit inspection (owner ruling 2026-12-19).** `ports/cloudglass/tools/e2e.sh` already captures in the default leg: `--offscreen` at line 125, `ctl screenshot` at 483 (tint) and 560 (beacon), `SHOT_DIR` copies at 525-527 and 576. Nothing was added or edited because no in-game leg ran this slice.

**Final gates on the unchanged bytes (all exit 0).**

| gate | result |
|---|---|
| `check-slice.py cloudglass --strict` | `ok cloudglass: pin, ladder, both verdicts, notes`; `problems=0` |
| `check-e2e-logs.py cloudglass --strict` | `logs=10 ok=10 missing-exit=0 bad-exit=0` |
| `check-e2e-logs.py cloudglass --strict --shots` | `shot-problems=0` |
| `check-skills.py --notes ports/cloudglass --strict` | PASS |
| `check-skills.py --vision`/`--ci ports/cloudglass/notes.md` | PASS |
| `verify-sdk-package.py cloudglass` | `1/1 package(s) verified` (its log names are historical: `sdk-test.log` shows 10 tests and `fits-0a875da.log` the retired pin; the current runtime suite is 12 per Slice 4) |

Visual: headless (pin-gated evidence-only slice: no in-game leg ran - the pin has no `instrument` field and no product byte could change; the harness supports `--offscreen`/`ctl screenshot`/`SHOT_DIR` (tools/e2e.sh:125,483,525-528,560,576) but frames cannot be produced without a new run of identical bytes, and the standing run 49686291110's frames were verified and deleted in Slice 4), no frames, no visual claim

CI: backend=github (adopted standing run 49686291110; ROUTE_DECISION backend=github kind=full run=49686291110; ROUTE_RATIONALE=forced by GHSLICE_BACKEND=github); single backend: no other backend tried

Skills: superpowers/using-superpowers,writing-plans,verification-before-completion; BeautifulRust/rust-best-practices (loaded; no Rust change)

### Next slice (proposal)

The note-block *state* display stays `blocked(content-schema)` until a **pin move** (owner ruling + repin audit). Once the pin is adopted, the display-only slice is: add the instrument field to the sixteen declarations (`data/cloudglass/horizon/block/*.json`, exact key/value spelling re-verified at that pin - the tip's serde spelling is `"HAT"`), bump 0.2.3 -> 0.2.4, rebuild hosted, and assert in game that after a tune-click on a note block placed on `cloudglass:orange_cloud_glass`, the interact reply's `.block.state` reads `minecraft:note_block[instrument=hat,note=1,powered=false]` (today `instrument=harp,note=1`) while the stone control stays `instrument=basedrum,note=1`, and keep the played-hat phase green. Fix the packed README's stale 0.2.2 Contents row in the same rebuild. Tier `data`; otherwise the port is complete.

## Slice 31 - top-up re-gate at `7ec3f5b` (2026-12-22): pin-gated instrument/map/tab rows unchanged, no version

**Gate (first, before any edit).** The dispatch is the next re-gate pass after Slice 30: re-run the pin-gated instrument/map/tab checks at the campaign pin and record a new slice section; no product change is expected. The campaign pin is still **`7ec3f5b`** (`AGENTS.md` campaign pin, `ARCHITECTURE.md` §5); no owner pin ruling to the upstream tip exists in the tree and no repin audit for it was run, so no pin move is licensed in this slice.

- Live-owner check: `opencode api GET /api/session/active` joined with `/api/session` titles - 47 active sessions; the only cloudglass-titled active session is this dispatch (`ses_d634a5d2bffe…`, "cloudglass topup slice"); no other live writer owns `ports/cloudglass`.
- Licence: `licence-gate.py cloudglass` -> `cloudglass: MIT  status=ported -> dispatchable`, `LICENCE_EXIT:0` (MIT, rank 0).
- Dispatch: `dispatch-gate.py cloudglass` -> `cloudglass: licence -> MIT: ok` / `cloudglass: registry -> OURS on main (status=ported): publish an Update, never an Add`, `DISPATCH_EXIT:0`; `precheck-mod.py cloudglass` -> `PRECHECK_EXIT:3` (already ported - continuation only).
- Registry / PR state: `mods/cloudglass.toml` on `horizon-rust/horizon-mods` `main` heads at **0.2.3** (ours, `kind = "native-mod"`, `name = "Cloud Glass"`, `owners = ["AdLf0208"]`, `source = https://github.com/AdLf0208/cloud_glass`; version list 0.2.3/0.2.0/0.2.1/0.2.2 read via `gh api contents`); PR **#2446** `Update cloudglass 0.2.3` is **MERGED** (`gh pr view -R horizon-rust/horizon-mods --json state,mergedAt,title`: 2026-12-16T01:32:56Z); `gh pr list -R horizon-rust/horizon-mods --state open --search cloudglass` -> `[]`. Next patch 0.2.4 is unused; nothing bumps.
- Manifest / delivered package re-measured: `horizon-mod.toml` `version = "0.2.3"`, `[native] horizon = 7ec3f5b46c2cd06bff377e8080bffef3e7edff19`, `mixins = e59da9094f0c2fdda6c627fe9eff22dec6a906f0`; `cloudglass.hmod` **62,342 B**, SHA-256 `8b21c75aa48eaf5dd76f8948758ca5cfe48c53d43315026e1b3c4e6ce3dbc9e8`, **165 entries**, `uses.json` `made_for: 7ec3f5b46c…` (matches the brief's gate). The packed `README.md` Contents row still says 0.2.2 (line 56; stale text, no behaviour, corrected by the next product rebuild).
- Jar census re-derived: `CloudGlass-1.21.1-1.1.0.jar` (`ports/_shared/licence-cache/`, 83,371 B) -> **208 files**, 92 under `assets/cloudglass`; the sixteen blocks and their recipes/loot/lang are the whole carried set (no panes), as `FINDINGS.md` records (upstream sets `instrument(NoteBlockInstrument.HAT)`).
- Declarations carry no instrument: `ports/cloudglass/data/cloudglass/horizon/block/` has **16** files and `grep -l instrument` finds **0**.

**The pin-gated instrument/map/tab rows, re-gated at `7ec3f5b` (exact symbols; evidence `../_shared/evidence/cloudglass-topup/regate-7ec3f5b-slice31.txt`).**

- **Note-block state instrument**: `ports/_shared/pins/horizon-7ec3f5b/crates/horizon-mod-package/src/content.rs:131` `pub struct BlockProperties` - line 130 `#[serde(deny_unknown_fields)]`, 13 fields (hardness, explosion_resistance, light, dynamic_light, requires_tool, friction, map_color, sounds, random_ticks, render_shape, push_reaction, occludes, destroy_overlay), `grep -ci instrument` = **0**: no content field overrides the template-derived instrument, and a declaration carrying `"instrument"` would be **refused**, not ignored. `crates/horizon-mod-vocab/src/hooks/note_block_play.rs:25` `instrument: &mut NoteInstrument` is the **played sound**, not the state. `crates/horizon-mod-vocab/src/hooks/native_note_block_change.rs` documents `context` (dimension, position, instrument, old note) and a settable `new_note` (0-24) plus cancel - it can change the note, never the instrument. `crates/horizon-world/src/level/shapes.rs:1242` `note_block_instrument` reads `facts(above_state/below_state).instrument` and writes the note block's `instrument` state property - the state display is the facts row of the block above/below. `grep -rn 'fn .*instrument' crates/horizon-mod-vocab/src` -> **none (exit 1)**: no `BlockPart` method answers instrument. Verdict: **`blocked(content-schema)`** - unchanged.
- **Map colour (visual)** (Gaps 5): `crates/horizon-mod-vocab/src/host/block_states.rs:158` `block_state_map_color` exists as a host read, but `horizon-ctl` has no map-colour readout: `crates/horizon-client/src/game/runtime/blockctl.rs` replies with the state text only for `setblock` (:107) and `getblock` (:131), and `fill` (:126) returns `{"ok": true, "count": N}` - no reply carries a map colour (`grep -i map_color` = none, exit 1). Verdict: **`blocked(no-ctl-map-readout)`** - unchanged; the declaration data is carried and unit-pinned.
- **Creative-tab order** (Gaps 6): `crates/horizon-mod-vocab/src/hooks/build_creative_mode_tab_contents.rs:18-19` - `contract = "collect"`, `out = "items"`: the hook adds stacks to **existing** tabs (`minecraft:ingredients` or another mod's `<mod id>:<name>`); it cannot create a tab or reorder the tab list. Verdict: **`blocked(content-tab-order)`** - unchanged.
- **Beacon beam tint / note played sound**: landed in Slice 4 (`support.rs` sets `NoteInstrument::Hat`; `beacon_color_multiplier` part; `runtime.rs` 12 tests) - no work.

**Pin watch (read-only; informs the next ruling, changes nothing here).** `check-pin-updates.py` -> `PIN MOVED: 2296 commit(s) ahead` (`horizon pin 7ec3f5b46c2c` -> `latest 02f2b5867cd5`; `mixins pin e59da9094f0c` -> `latest 4b21053b4915`), `PIN_CHECK_EXIT:2` (the tool's contract exit for a moved pin), with its own warnings `hook/worldgen files changed - run the repin audit before dispatching` and `hooks/helpers: not measurable (no native-hooks.json at one end)`. The tip still carries `BlockProperties.instrument` (`content.rs:205`, `Option<NoteInstrument>` via `deserialize_note_instrument`, serde `SCREAMING_SNAKE_CASE` at `:222`, so the declaration spelling at the tip is `"HAT"`, not the dispatch's `"hat"` - re-verify at an adopted pin). Evidence: `../_shared/evidence/cloudglass-topup/tip-02f2b5867cd5-instrument-slice31.txt` (and the older tip files). Adoption is a **pin move** (owner ruling + repin audit), which this dispatch does not carry.

**Coverage (no row changed from Slice 30).**

| row | pin surface at `7ec3f5b` | verdict |
|---|---|---|
| note-block state instrument | `BlockProperties` has no `instrument`; `note_block_change` sets `new_note`/cancel only | `blocked(content-schema)` - unchanged |
| note-block played sound | `note_block_play` mutable `NoteInstrument`; the hook sets Hat | landed (Slice 4), no work |
| beacon beam tint | `BlockPart::beacon_color_multiplier` | landed (Slice 4), no work |
| map colour (visual) | host read exists, no `horizon-ctl` map readout | `blocked(no-ctl-map-readout)` - unchanged |
| creative-tab order | `build_creative_mode_tab_contents` adds stacks only | `blocked(content-tab-order)` - unchanged |

**Runs (adopted standing run, no new dispatch).** Run **49686291110** on `test/github-actions-cloudglass` (re-verified this pass: `gh run view 49686291110 -R AdLf0208/cloud_glass --json status,conclusion,headBranch,headSha,createdAt,workflowName` -> `completed`/`success`, `test-pipeline`, branch `test/github-actions-cloudglass`, head sha `d240b75d3781`, created 2026-12-16T00:44:51Z; `gh run list --branch test/github-actions-cloudglass --limit 3` shows it as the newest successful run on the branch), `ROUTE_DECISION backend=github kind=full` (`route-decision.txt`: `ROUTE_BACKEND=github`, `ROUTE_KIND=full`, `ROUTE_RATIONALE=forced by GHSLICE_BACKEND=github`, `ROUTE_DECISION backend=github kind=full run=49686291110`): fmt `EXIT:0`, unit **12 passed** `EXIT:0`, clippy `EXIT:0` (0 warnings), package build `EXIT:0`, e2e **PASS + `EXIT:0`**, inverted SELFTEST **FAIL + `EXIT:1`** (`FAIL: selftest: white cloud glass dropped 1, expected nothing (must FAIL)`). Its e2e PASS line records `instrument=harp,note=1` over orange cloud glass (stone control `basedrum`), the eye overlay at orange distance 150.8 vs off 219.5, and the beacon beam red-blue 57.7 vs vanilla glass -12.7 / air -11.9. No red/green pair was run: no product byte changed, so there is no red run and no new green run id - re-running identical bytes would redo verified work.

**Package.** Unchanged and delivered: **62,342 B**, SHA-256 `8b21c75aa48eaf5dd76f8948758ca5cfe48c53d43315026e1b3c4e6ce3dbc9e8`, version 0.2.3, `native-1/7ec3f5b…/e59da909…`. No rebuild (two-build byte-identity was proven in Slice 4; the bytes are identical now).

**Harness pre-edit inspection (owner ruling 2026-12-19).** `ports/cloudglass/tools/e2e.sh` already captures in the default leg: `--offscreen` at line 125, `ctl screenshot` at 483 (tint) and 560 (beacon), `SHOT_DIR` copies at 525-527 and 576. Nothing was added or edited because no in-game leg ran this slice.

**Final gates on the unchanged bytes (all exit 0).**

| gate | result |
|---|---|
| `check-slice.py cloudglass --strict --shots` | `ok cloudglass: pin, ladder, both verdicts, notes, shots`; `problems=0` |
| `check-e2e-logs.py cloudglass --strict --shots` | `logs=10 ok=10 missing-exit=0 bad-exit=0 shot-problems=0` |
| `check-skills.py --notes ports/cloudglass --strict` | PASS |
| `check-skills.py --vision`/`--ci ports/cloudglass/notes.md` | PASS |
| `verify-sdk-package.py cloudglass` | `1/1 package(s) verified` |

Visual: headless (pin-gated evidence-only slice: no in-game leg ran - the pin has no `instrument` field and no product byte could change; the harness supports `--offscreen`/`ctl screenshot`/`SHOT_DIR` (tools/e2e.sh:125,483,525-527,560,576) but frames cannot be produced without a new run of identical bytes, and the standing run 49686291110's frames were verified and deleted in Slice 4), no frames, no visual claim

CI: backend=github (adopted standing run 49686291110; ROUTE_DECISION backend=github kind=full run=49686291110; ROUTE_RATIONALE=forced by GHSLICE_BACKEND=github); single backend: no other backend tried

Skills: superpowers/using-superpowers,writing-plans,verification-before-completion; BeautifulRust/rust-best-practices (loaded; no Rust change)

### Next slice (proposal)

The note-block *state* display stays `blocked(content-schema)` until a **pin move** (owner ruling + repin audit). Once the pin is adopted, the display-only slice is: add the instrument field to the sixteen declarations (`data/cloudglass/horizon/block/*.json`, exact key/value spelling re-verified at that pin - the tip's serde spelling is `"HAT"`), bump 0.2.3 -> 0.2.4, rebuild hosted, and assert in game that after a tune-click on a note block placed on `cloudglass:orange_cloud_glass`, the interact reply's `.block.state` reads `minecraft:note_block[instrument=hat,note=1,powered=false]` (today `instrument=harp,note=1`) while the stone control stays `instrument=basedrum,note=1`, and keep the played-hat phase green. Fix the packed README's stale 0.2.2 Contents row in the same rebuild. Tier `data`; otherwise the port is complete.

## Slice 32 - top-up re-gate at `7ec3f5b` (2026-12-22): pin-gated instrument/map/tab rows unchanged, no version

**Gate (first, before any edit).** The dispatch is the next re-gate pass after Slice 31: re-run the pin-gated instrument/map/tab checks at the campaign pin and record a new slice section; no product change is expected. The campaign pin is still **`7ec3f5b`** (`AGENTS.md` campaign pin, `ARCHITECTURE.md` §5); no owner pin ruling to the upstream tip exists in the tree and no repin audit for it was run, so no pin move is licensed in this slice.

- Live-owner check: `opencode api GET /api/session/active` joined with `/api/session` titles - 53 active sessions; the only cloudglass-titled active session is this dispatch (`ses_d633e2985ffe…`, "cloudglass topup slice"); no other live writer owns `ports/cloudglass`.
- Licence: `licence-gate.py cloudglass` -> `cloudglass: MIT  status=ported -> dispatchable`, `LICENCE_EXIT:0` (MIT, rank 0).
- Dispatch: `dispatch-gate.py cloudglass` -> `cloudglass: licence -> MIT: ok` / `cloudglass: registry -> OURS on main (status=ported): publish an Update, never an Add`, `DISPATCH_EXIT:0`; `precheck-mod.py cloudglass` -> `PRECHECK_EXIT:3` (already ported - continuation only).
- Registry / PR state: `mods/cloudglass.toml` on `horizon-rust/horizon-mods` `main` heads at **0.2.3** (ours, `kind = "native-mod"`, `name = "Cloud Glass"`, `owners = ["AdLf0208"]`, `source = https://github.com/AdLf0208/cloud_glass`; version list 0.2.3/0.2.0/0.2.1/0.2.2 read via `gh api contents`); PR **#2446** `Update cloudglass 0.2.3` is **MERGED** (`gh pr view -R horizon-rust/horizon-mods --json state,mergedAt,title`: 2026-12-16T01:32:56Z); `gh pr list -R horizon-rust/horizon-mods --state open --search cloudglass` -> `[]`. Next patch 0.2.4 is unused; nothing bumps.
- Manifest / delivered package re-measured: `horizon-mod.toml` `version = "0.2.3"`, `[native] horizon = 7ec3f5b46c2cd06bff377e8080bffef3e7edff19`, `mixins = e59da9094f0c2fdda6c627fe9eff22dec6a906f0`; `cloudglass.hmod` **62,342 B**, SHA-256 `8b21c75aa48eaf5dd76f8948758ca5cfe48c53d43315026e1b3c4e6ce3dbc9e8`, **165 entries**, packed manifest 0.2.3, `uses.json` `made_for: 7ec3f5b46c…` (matches the brief's gate). The packed `README.md` Contents row still says 0.2.2 (line 56; stale text, no behaviour, corrected by the next product rebuild).
- Jar census re-derived: `CloudGlass-1.21.1-1.1.0.jar` (`ports/_shared/licence-cache/`, 83,371 B) -> **208 files**, 92 under `assets/cloudglass`; the sixteen blocks and their recipes/loot/lang are the whole carried set (no panes), as `FINDINGS.md` records (upstream sets `instrument(NoteBlockInstrument.HAT)`).
- Declarations carry no instrument: `ports/cloudglass/data/cloudglass/horizon/block/` has **16** files and `grep -l instrument` finds **0**.

**The pin-gated instrument/map/tab rows, re-gated at `7ec3f5b` (exact symbols; evidence `../_shared/evidence/cloudglass-topup/regate-7ec3f5b-slice32.txt`).**

- **Note-block state instrument**: `ports/_shared/pins/horizon-7ec3f5b/crates/horizon-mod-package/src/content.rs:131` `pub struct BlockProperties` - line 130 `#[serde(deny_unknown_fields)]`, 13 fields (hardness, explosion_resistance, light, dynamic_light, requires_tool, friction, map_color, sounds, random_ticks, render_shape, push_reaction, occludes, destroy_overlay), `grep -ci instrument` = **0**: no content field overrides the template-derived instrument, and a declaration carrying `"instrument"` would be **refused**, not ignored. `crates/horizon-mod-vocab/src/hooks/note_block_play.rs:25` `instrument: &mut NoteInstrument` is the **played sound**, not the state. `crates/horizon-mod-vocab/src/hooks/native_note_block_change.rs` documents `context` (dimension, position, instrument, old note) and a settable `new_note` (0-24) plus cancel - it can change the note, never the instrument. `crates/horizon-world/src/level/shapes.rs:1242` `note_block_instrument` reads `facts(above_state/below_state).instrument` and writes the note block's `instrument` state property - the state display is the facts row of the block above/below. `grep -rn 'fn .*instrument' crates/horizon-mod-vocab/src` -> **none (exit 1)**: no `BlockPart` method answers instrument. Verdict: **`blocked(content-schema)`** - unchanged.
- **Map colour (visual)** (Gaps 5): `crates/horizon-mod-vocab/src/host/block_states.rs:158` `block_state_map_color` exists as a host read, but `horizon-ctl` has no map-colour readout: `crates/horizon-client/src/game/runtime/blockctl.rs` replies with the state text only for `setblock` (:107) and `getblock` (:131), and `fill` (:126) returns `{"ok": true, "count": N}` - no reply carries a map colour. Verdict: **`blocked(no-ctl-map-readout)`** - unchanged; the declaration data is carried and unit-pinned.
- **Creative-tab order** (Gaps 6): `crates/horizon-mod-vocab/src/hooks/build_creative_mode_tab_contents.rs:18-19` - `contract = "collect"`, `out = "items"`: the hook adds stacks to **existing** tabs (`minecraft:ingredients` or another mod's `<mod id>:<name>`); it cannot create a tab or reorder the tab list. Verdict: **`blocked(content-tab-order)`** - unchanged.
- **Beacon beam tint / note played sound**: landed in Slice 4 (`support.rs` sets `NoteInstrument::Hat`; `beacon_color_multiplier` part; `runtime.rs` 12 tests) - no work.

**Pin watch (read-only; informs the next ruling, changes nothing here).** `check-pin-updates.py` -> `PIN MOVED: 2296 commit(s) ahead` (`horizon pin 7ec3f5b46c2c` -> `latest 02f2b5867cd5`; `mixins pin e59da9094f0c` -> `latest 4b21053b4915`), `PIN_CHECK_EXIT:2` (the tool's contract exit for a moved pin), with its own warnings `hook/worldgen files changed - run the repin audit before dispatching` and `hooks/helpers: not measurable (no native-hooks.json at one end)`. The tip sha is **unchanged since Slice 31**, so its recorded evidence still describes it: `BlockProperties.instrument` at `content.rs:205` (`Option<NoteInstrument>` via `deserialize_note_instrument`, serde `SCREAMING_SNAKE_CASE` at `:222`, so the declaration spelling at the tip is `"HAT"`, not the dispatch's `"hat"` - re-verify at an adopted pin), in `../_shared/evidence/cloudglass-topup/tip-02f2b5867cd5-instrument-slice31.txt`. Adoption is a **pin move** (owner ruling + repin audit), which this dispatch does not carry.

**Coverage (no row changed from Slice 31).**

| row | pin surface at `7ec3f5b` | verdict |
|---|---|---|
| note-block state instrument | `BlockProperties` has no `instrument`; `note_block_change` sets `new_note`/cancel only | `blocked(content-schema)` - unchanged |
| note-block played sound | `note_block_play` mutable `NoteInstrument`; the hook sets Hat | landed (Slice 4), no work |
| beacon beam tint | `BlockPart::beacon_color_multiplier` | landed (Slice 4), no work |
| map colour (visual) | host read exists, no `horizon-ctl` map readout | `blocked(no-ctl-map-readout)` - unchanged |
| creative-tab order | `build_creative_mode_tab_contents` adds stacks only | `blocked(content-tab-order)` - unchanged |

**Runs (adopted standing run, no new dispatch).** Run **49686291110** on `test/github-actions-cloudglass` (re-verified this pass: `gh run view 49686291110 -R AdLf0208/cloud_glass --json status,conclusion,headBranch,headSha,createdAt,workflowName` -> `completed`/`success`, `test-pipeline`, branch `test/github-actions-cloudglass`, head sha `d240b75d3781`, created 2026-12-16T00:44:51Z; `gh run list --branch test/github-actions-cloudglass --limit 3` shows it as the newest successful run on the branch), `ROUTE_DECISION backend=github kind=full` (`route-decision.txt`: `ROUTE_BACKEND=github`, `ROUTE_KIND=full`, `ROUTE_RATIONALE=forced by GHSLICE_BACKEND=github`, `ROUTE_DECISION backend=github kind=full run=49686291110`): fmt `EXIT:0`, unit **12 passed** `EXIT:0`, clippy `EXIT:0` (0 warnings), package build `EXIT:0`, e2e **PASS + `EXIT:0`**, inverted SELFTEST **FAIL + `EXIT:1`** (`FAIL: selftest: white cloud glass dropped 1, expected nothing (must FAIL)`). Its e2e PASS line records `instrument=harp,note=1` over orange cloud glass (stone control `basedrum`), the eye overlay at orange distance 150.8 vs off 219.5, and the beacon beam red-blue 57.7 vs vanilla glass -12.7 / air -11.9. No red/green pair was run: no product byte changed, so there is no red run and no new green run id - re-running identical bytes would redo verified work.

**Package.** Unchanged and delivered: **62,342 B**, SHA-256 `8b21c75aa48eaf5dd76f8948758ca5cfe48c53d43315026e1b3c4e6ce3dbc9e8`, version 0.2.3, `native-1/7ec3f5b…/e59da909…`. No rebuild (two-build byte-identity was proven in Slice 4; the bytes are identical now).

**Harness pre-edit inspection (owner ruling 2026-12-19).** `ports/cloudglass/tools/e2e.sh` already captures in the default leg: `--offscreen` at line 125, `ctl screenshot` at 483 (tint) and 560 (beacon), `SHOT_DIR` copies at 525-527 and 576. Nothing was added or edited because no in-game leg ran this slice.

**Final gates on the unchanged bytes (all exit 0).**

| gate | result |
|---|---|
| `check-slice.py cloudglass --strict --shots` | `ok cloudglass: pin, ladder, both verdicts, notes, shots`; `problems=0` |
| `check-e2e-logs.py cloudglass --strict --shots` | `logs=10 ok=10 missing-exit=0 bad-exit=0 shot-problems=0` |
| `check-skills.py --notes ports/cloudglass --strict` | PASS |
| `check-skills.py --vision`/`--ci ports/cloudglass/notes.md` | PASS |
| `verify-sdk-package.py cloudglass` | `1/1 package(s) verified` |

Visual: headless (pin-gated evidence-only slice: no in-game leg ran - the pin has no `instrument` field and no product byte could change; the harness supports `--offscreen`/`ctl screenshot`/`SHOT_DIR` (tools/e2e.sh:125,483,525-527,560,576) but frames cannot be produced without a new run of identical bytes, and the standing run 49686291110's frames were verified and deleted in Slice 4), no frames, no visual claim

CI: backend=github (adopted standing run 49686291110; ROUTE_DECISION backend=github kind=full run=49686291110; ROUTE_RATIONALE=forced by GHSLICE_BACKEND=github); single backend: no other backend tried

Skills: superpowers/using-superpowers,writing-plans,verification-before-completion; BeautifulRust/rust-best-practices (loaded; no Rust change)

### Next slice (proposal)

The note-block *state* display stays `blocked(content-schema)` until a **pin move** (owner ruling + repin audit). Once the pin is adopted, the display-only slice is: add the instrument field to the sixteen declarations (`data/cloudglass/horizon/block/*.json`, exact key/value spelling re-verified at that pin - the tip's serde spelling is `"HAT"`), bump 0.2.3 -> 0.2.4, rebuild hosted, and assert in game that after a tune-click on a note block placed on `cloudglass:orange_cloud_glass`, the interact reply's `.block.state` reads `minecraft:note_block[instrument=hat,note=1,powered=false]` (today `instrument=harp,note=1`) while the stone control stays `instrument=basedrum,note=1`, and keep the played-hat phase green. Fix the packed README's stale 0.2.2 Contents row in the same rebuild. Tier `data`; otherwise the port is complete.

## Slice 33 - top-up re-gate at `7ec3f5b` (2026-12-22): pin-gated instrument/map/tab rows unchanged, no version

**Gate (first, before any edit).** The dispatch is the next re-gate pass after Slice 32: re-run the pin-gated instrument/map/tab checks at the campaign pin and record a new slice section; no product change is expected. The campaign pin is still **`7ec3f5b`** (`AGENTS.md` campaign pin, `ARCHITECTURE.md` §5); no owner pin ruling to the upstream tip exists in the tree and no repin audit for it was run, so no pin move is licensed in this slice.

- Live-owner check: `opencode api GET /api/session/active` joined with `/api/session` titles - 50 active sessions; the only cloudglass-titled active session is this dispatch (`ses_d633286e4ffe…`, "cloudglass topup slice"); no other live writer owns `ports/cloudglass`.
- Licence: `licence-gate.py cloudglass` -> `cloudglass: MIT  status=ported -> dispatchable`, `LICENCE_EXIT:0` (MIT, rank 0).
- Dispatch: `dispatch-gate.py cloudglass` -> `cloudglass: licence -> MIT: ok` / `cloudglass: registry -> OURS on main (status=ported): publish an Update, never an Add`, `DISPATCH_EXIT:0`; `precheck-mod.py cloudglass` -> `PRECHECK_EXIT:3` (already ported - continuation only).
- Registry / PR state: `mods/cloudglass.toml` on `horizon-rust/horizon-mods` `main` heads at **0.2.3** (ours, `kind = "native-mod"`, `name = "Cloud Glass"`, `owners = ["AdLf0208"]`, `source = https://github.com/AdLf0208/cloud_glass`; version list 0.2.3/0.2.0/0.2.1/0.2.2 read via `gh api contents`); PR **#2446** `Update cloudglass 0.2.3` is **MERGED** (`gh pr view -R horizon-rust/horizon-mods --json state,mergedAt,title`: 2026-12-16T01:32:56Z); `gh pr list -R horizon-rust/horizon-mods --state open --search cloudglass` -> `[]`. Next patch 0.2.4 is unused; nothing bumps.
- Manifest / delivered package re-measured: `horizon-mod.toml` `version = "0.2.3"`, `[native] horizon = 7ec3f5b46c2cd06bff377e8080bffef3e7edff19`, `mixins = e59da9094f0c2fdda6c627fe9eff22dec6a906f0`; `cloudglass.hmod` **62,342 B**, SHA-256 `8b21c75aa48eaf5dd76f8948758ca5cfe48c53d43315026e1b3c4e6ce3dbc9e8`, **165 entries**, packed manifest 0.2.3, `uses.json` `made_for: 7ec3f5b46c…` (matches the brief's gate). The packed `README.md` Contents row still says 0.2.2 (stale text, no behaviour, corrected by the next product rebuild).
- Jar census re-derived: `CloudGlass-1.21.1-1.1.0.jar` (`ports/_shared/licence-cache/`, 83,371 B) -> **208 files**, 92 under `assets/cloudglass`; the sixteen blocks and their recipes/loot/lang are the whole carried set (no panes), as `FINDINGS.md` records (upstream sets `instrument(NoteBlockInstrument.HAT)`, `FINDINGS.md:56`).
- Declarations carry no instrument: `ports/cloudglass/data/cloudglass/horizon/block/` has **16** files and `grep -l instrument` finds **0**.

**The pin-gated instrument/map/tab rows, re-gated at `7ec3f5b` (exact symbols; evidence `../_shared/evidence/cloudglass-topup/regate-7ec3f5b-slice33.txt`).**

- **Note-block state instrument**: `ports/_shared/pins/horizon-7ec3f5b/crates/horizon-mod-package/src/content.rs:131` `pub struct BlockProperties` - line 130 `#[serde(deny_unknown_fields)]`, 13 fields (hardness, explosion_resistance, light, dynamic_light, requires_tool, friction, map_color, sounds, random_ticks, render_shape, push_reaction, occludes, destroy_overlay), `grep -ci instrument` = **0**: no content field overrides the template-derived instrument, and a declaration carrying `"instrument"` would be **refused**, not ignored. `crates/horizon-mod-vocab/src/hooks/note_block_play.rs:25` `instrument: &mut NoteInstrument` is the **played sound**, not the state. `crates/horizon-mod-vocab/src/hooks/native_note_block_change.rs` documents `context` (dimension, position, instrument, old note) and a settable `new_note` (0-24) plus cancel - it can change the note, never the instrument. `crates/horizon-world/src/level/shapes.rs:1242` `note_block_instrument` reads `facts(above_state/below_state).instrument` and writes the note block's `instrument` state property - the state display is the facts row of the block above/below. `grep -rn 'fn .*instrument' crates/horizon-mod-vocab/src` -> **none (exit 1)**: no `BlockPart` method answers instrument. Verdict: **`blocked(content-schema)`** - unchanged.
- **Map colour (visual)** (Gaps 5): `crates/horizon-mod-vocab/src/host/block_states.rs:158` `block_state_map_color` exists as a host read, but `horizon-ctl` has no map-colour readout: `crates/horizon-client/src/game/runtime/blockctl.rs` replies with the state text only for `setblock` (:107) and `getblock` (:131), and `fill` (:126) returns `{"ok": true, "count": N}` - no reply carries a map colour. Verdict: **`blocked(no-ctl-map-readout)`** - unchanged; the declaration data is carried and unit-pinned.
- **Creative-tab order** (Gaps 6): `crates/horizon-mod-vocab/src/hooks/build_creative_mode_tab_contents.rs:18-19` - `contract = "collect"`, `out = "items"`: the hook adds stacks to **existing** tabs (`minecraft:ingredients` or another mod's `<mod id>:<name>`); it cannot create a tab or reorder the tab list. Verdict: **`blocked(content-tab-order)`** - unchanged.
- **Beacon beam tint / note played sound**: landed in Slice 4 (`support.rs` sets `NoteInstrument::Hat`; `beacon_color_multiplier` part; `runtime.rs` 12 tests) - no work.

**Pin watch (read-only; informs the next ruling, changes nothing here).** `check-pin-updates.py` was started this pass but did not complete within ~11 minutes (hung on network with no output; killed), so the reading is direct: `gh api repos/horizon-rust/horizon/compare/7ec3f5b46c2c...6db6c160fb7c` -> `ahead_by 2309, behind_by 0` (horizon `main` `6db6c160fb7c`, mixins `4b21053b4915`). The tip still carries `BlockProperties.instrument` (`content.rs:204-205`, `Option<NoteInstrument>` behind `deserialize_note_instrument` at `:319`, serde `SCREAMING_SNAKE_CASE` at `:222`, so the declaration spelling at the tip is `"HAT"`, not the dispatch's `"hat"` - re-verify at an adopted pin; the tip's own tests use `"instrument":"{name}"` from `NoteInstrument::ALL` and refuse `"KAZOO"`). Evidence: `../_shared/evidence/cloudglass-topup/tip-6db6c160fb7c-instrument-slice33.txt`. Adoption is a **pin move** (owner ruling + repin audit), which this dispatch does not carry.

**Coverage (no row changed from Slice 32).**

| row | pin surface at `7ec3f5b` | verdict |
|---|---|---|
| note-block state instrument | `BlockProperties` has no `instrument`; `note_block_change` sets `new_note`/cancel only | `blocked(content-schema)` - unchanged |
| note-block played sound | `note_block_play` mutable `NoteInstrument`; the hook sets Hat | landed (Slice 4), no work |
| beacon beam tint | `BlockPart::beacon_color_multiplier` | landed (Slice 4), no work |
| map colour (visual) | host read exists, no `horizon-ctl` map readout | `blocked(no-ctl-map-readout)` - unchanged |
| creative-tab order | `build_creative_mode_tab_contents` adds stacks only | `blocked(content-tab-order)` - unchanged |

**Runs (adopted standing run, no new dispatch).** Run **49686291110** on `test/github-actions-cloudglass` (re-verified this pass: `gh run view -R AdLf0208/cloud_glass --json status,conclusion,headBranch,headSha,createdAt,workflowName` -> `completed`/`success`, `test-pipeline`, branch `test/github-actions-cloudglass`, head sha `d240b75d3781`, created 2026-12-16T00:44:51Z; `gh run list --branch test/github-actions-cloudglass --limit 3` shows it is the newest run on the branch), `ROUTE_DECISION backend=github kind=full` (`route-decision.txt`: `ROUTE_BACKEND=github`, `ROUTE_KIND=full`, `ROUTE_RATIONALE=forced by GHSLICE_BACKEND=github`, `ROUTE_DECISION backend=github kind=full run=49686291110`): fmt `EXIT:0`, clippy `EXIT:0` (0 warnings), unit **12 passed** `EXIT:0` (the lib target; the second target reports 0 tests), package build `EXIT:0`, e2e **PASS + `EXIT:0`**, inverted SELFTEST **FAIL + `EXIT:1`** (`FAIL: selftest: white cloud glass dropped 1, expected nothing (must FAIL)`). Its e2e PASS line records `instrument=harp,note=1` over orange cloud glass (stone control `basedrum`), the eye overlay at orange distance 150.8 vs off 219.5, and the beacon beam red-blue 57.7 vs vanilla glass -12.7 / air -11.9. No red/green pair was run: no product byte changed, so there is no red run and no new green run id - re-running identical bytes would redo verified work.

**Package.** Unchanged and delivered: **62,342 B**, SHA-256 `8b21c75aa48eaf5dd76f8948758ca5cfe48c53d43315026e1b3c4e6ce3dbc9e8`, version 0.2.3, `native-1/7ec3f5b…/e59da909…`. No rebuild (two-build byte-identity was proven in Slice 4; the bytes are identical now).

**Harness pre-edit inspection (owner ruling 2026-12-19).** `ports/cloudglass/tools/e2e.sh` already captures in the default leg: `--offscreen` at line 125, `ctl screenshot` at 483 (tint) and 560 (beacon), `SHOT_DIR` copies at 525-528 and 576. Nothing was added or edited because no in-game leg ran this slice.

**Final gates on the unchanged bytes (all exit 0).**

| gate | result |
|---|---|
| `check-slice.py cloudglass --strict --shots` | `ok cloudglass: pin, ladder, both verdicts, notes, shots`; `problems=0` |
| `check-e2e-logs.py cloudglass --strict --shots` | `logs=10 ok=10 missing-exit=0 bad-exit=0 shot-problems=0` |
| `check-skills.py --notes ports/cloudglass --strict` | PASS |
| `check-skills.py --vision`/`--ci ports/cloudglass/notes.md` | PASS |
| `verify-sdk-package.py cloudglass` | `1/1 package(s) verified` (its log names are historical: `sdk-test.log` shows 10 tests and `fits-0a875da.log` the retired pin; the current runtime suite is 12 per the standing run) |

Visual: headless (pin-gated evidence-only slice: no in-game leg ran - the pin has no `instrument` field and no product byte could change; the harness supports `--offscreen`/`ctl screenshot`/`SHOT_DIR` (tools/e2e.sh:125,483,525-528,560,576) but frames cannot be produced without a new run of identical bytes, and the standing run 49686291110's frames were verified and deleted in Slice 4), no frames, no visual claim

CI: backend=github (adopted standing run 49686291110; ROUTE_DECISION backend=github kind=full run=49686291110; ROUTE_RATIONALE=forced by GHSLICE_BACKEND=github); single backend: no other backend tried

Skills: superpowers/using-superpowers,writing-plans,verification-before-completion; BeautifulRust/rust-best-practices (loaded; no Rust change)

### Next slice (proposal)

The note-block *state* display stays `blocked(content-schema)` until a **pin move** (owner ruling + repin audit). Once the pin is adopted, the display-only slice is: add the instrument field to the sixteen declarations (`data/cloudglass/horizon/block/*.json`, exact key/value spelling re-verified at that pin - the tip's serde spelling is `"HAT"`), bump 0.2.3 -> 0.2.4, rebuild hosted, and assert in game that after a tune-click on a note block placed on `cloudglass:orange_cloud_glass`, the interact reply's `.block.state` reads `minecraft:note_block[instrument=hat,note=1,powered=false]` (today `instrument=harp,note=1`) while the stone control stays `instrument=basedrum,note=1`, and keep the played-hat phase green. Fix the packed README's stale 0.2.2 Contents row in the same rebuild. Tier `data`; otherwise the port is complete.

## Slice 34 - top-up re-gate at `7ec3f5b` (2026-12-22): pin-gated instrument/map/tab rows unchanged, no version

**Gate (first, before any edit).** The dispatch is the next re-gate pass after Slice 33: re-run the pin-gated instrument/map/tab checks at the campaign pin and record a new slice section; no product change is expected. The campaign pin is still **`7ec3f5b`** (`AGENTS.md` campaign pin, `ARCHITECTURE.md` §5); no owner pin ruling to the upstream tip exists in the tree and no repin audit for it was run, so no pin move is licensed in this slice.

- Live-owner check: `opencode api GET /api/session/active` joined with `/api/session?limit=500` titles - 49 active sessions; the only cloudglass-titled active session is this dispatch (`ses_d632bd88dffe…`, "cloudglass topup slice"); every other cloudglass-titled session is idle; no other live writer owns `ports/cloudglass`.
- Licence: `licence-gate.py cloudglass` -> `cloudglass: MIT  status=ported -> dispatchable`, `LICENCE_EXIT:0` (MIT, rank 0).
- Dispatch: `dispatch-gate.py cloudglass` -> `cloudglass: licence -> MIT: ok` / `cloudglass: registry -> OURS on main (status=ported): publish an Update, never an Add`, `DISPATCH_EXIT:0`; `precheck-mod.py cloudglass` -> `PRECHECK_EXIT:3` (already ported - continuation only).
- Registry / PR state: `mods/cloudglass.toml` on `horizon-rust/horizon-mods` `main` heads at **0.2.3** (ours, `kind = "native-mod"`, `name = "Cloud Glass"`, `owners = ["AdLf0208"]`, `source = https://github.com/AdLf0208/cloud_glass`; version list 0.2.3/0.2.0/0.2.1/0.2.2 read via `gh api contents`); PR **#2446** `Update cloudglass 0.2.3` is **MERGED** (`gh pr view -R horizon-rust/horizon-mods --json state,mergedAt,title`: 2026-12-16T01:32:56Z); `gh pr list -R horizon-rust/horizon-mods --state open --search cloudglass` -> `[]`. Next patch 0.2.4 is unused; nothing bumps.
- Manifest / delivered package re-measured: `horizon-mod.toml` `version = "0.2.3"`, `[native] horizon = 7ec3f5b46c2cd06bff377e8080bffef3e7edff19`, `mixins = e59da9094f0c2fdda6c627fe9eff22dec6a906f0`; `cloudglass.hmod` **62,342 B**, SHA-256 `8b21c75aa48eaf5dd76f8948758ca5cfe48c53d43315026e1b3c4e6ce3dbc9e8`, **165 entries**, packed manifest 0.2.3, `uses.json` `made_for: 7ec3f5b46c…` (matches the brief's gate). The packed `README.md` Contents row still says 0.2.2 (stale text, no behaviour, corrected by the next product rebuild).
- Jar census re-derived: `CloudGlass-1.21.1-1.1.0.jar` (`ports/_shared/licence-cache/`, 83,371 B) -> **208 files**, 92 under `assets/cloudglass`; the sixteen blocks and their recipes/loot/lang are the whole carried set (no panes), as `FINDINGS.md` records (upstream sets `instrument(NoteBlockInstrument.HAT)`, `FINDINGS.md:56`).
- Declarations carry no instrument: `ports/cloudglass/data/cloudglass/horizon/block/` has **16** files and `grep -l instrument` finds **0**.

**The pin-gated instrument/map/tab rows, re-gated at `7ec3f5b` (exact symbols; evidence `../_shared/evidence/cloudglass-topup/regate-7ec3f5b-slice34.txt`).**

- **Note-block state instrument**: `ports/_shared/pins/horizon-7ec3f5b/crates/horizon-mod-package/src/content.rs:131` `pub struct BlockProperties` - line 130 `#[serde(deny_unknown_fields)]`, 13 fields (hardness, explosion_resistance, light, dynamic_light, requires_tool, friction, map_color, sounds, random_ticks, render_shape, push_reaction, occludes, destroy_overlay), `grep -ci instrument` = **0**: no content field overrides the template-derived instrument, and a declaration carrying `"instrument"` would be **refused**, not ignored. `crates/horizon-mod-vocab/src/hooks/note_block_play.rs:25` `instrument: &mut NoteInstrument` is the **played sound**, not the state. `crates/horizon-mod-vocab/src/hooks/native_note_block_change.rs` documents `context` (dimension, position, instrument, old note) and a settable `new_note` (0-24) plus cancel - it can change the note, never the instrument. `crates/horizon-world/src/level/shapes.rs:1242` `note_block_instrument` reads `facts(above_state/below_state).instrument` and writes the note block's `instrument` state property - the state display is the facts row of the block above/below. `grep -rn 'fn .*instrument' crates/horizon-mod-vocab/src` -> **none (exit 1)**: no `BlockPart` method answers instrument. Verdict: **`blocked(content-schema)`** - unchanged.
- **Map colour (visual)** (Gaps 5): `crates/horizon-mod-vocab/src/host/block_states.rs:158` `block_state_map_color` exists as a host read, but `horizon-ctl` has no map-colour readout: `crates/horizon-client/src/game/runtime/blockctl.rs` replies with the state text only for `setblock` (:107) and `getblock` (:131), and `fill` (:126) returns `{"ok": true, "count": N}` - no reply carries a map colour (`grep -i map_color` = none, exit 1). Verdict: **`blocked(no-ctl-map-readout)`** - unchanged; the declaration data is carried and unit-pinned.
- **Creative-tab order** (Gaps 6): `crates/horizon-mod-vocab/src/hooks/build_creative_mode_tab_contents.rs:18-19` - `contract = "collect"`, `out = "items"`: the hook adds stacks to **existing** tabs (`minecraft:ingredients` or another mod's `<mod id>:<name>`); it cannot create a tab or reorder the tab list. Verdict: **`blocked(content-tab-order)`** - unchanged.
- **Beacon beam tint / note played sound**: landed in Slice 4 (`support.rs` sets `NoteInstrument::Hat`; `beacon_color_multiplier` part; `runtime.rs` 12 tests) - no work.

**Pin watch (read-only; informs the next ruling, changes nothing here).** `check-pin-updates.py` hung on the network again this pass (timeout 90 s, `PIN_CHECK_EXIT:124`), so the reading is direct: `gh api repos/horizon-rust/horizon/commits/main` -> `6db6c160fb7c84148dc2400cf0ae0518ba502ddc` (mixins `4b21053b491513f3991272cca1898e39889de06c`), `gh api repos/horizon-rust/horizon/compare/7ec3f5b46c2c...6db6c160fb7c` -> `ahead_by 2309, behind_by 0`. The tip sha is **unchanged since Slice 33**, and re-verified this pass: `BlockProperties.instrument` at `content.rs:204-205` (`Option<NoteInstrument>` behind `deserialize_note_instrument` at `:319`, serde `SCREAMING_SNAKE_CASE` at `:222`, so the declaration spelling at the tip is `"HAT"`, not the dispatch's `"hat"` - re-verify at an adopted pin; the tip's own tests use `"instrument":"{name}"` from `NoteInstrument::ALL` and refuse `"KAZOO"`). Evidence: `../_shared/evidence/cloudglass-topup/tip-6db6c160fb7c-instrument-slice34.txt`. Adoption is a **pin move** (owner ruling + repin audit), which this dispatch does not carry.

**Coverage (no row changed from Slice 33).**

| row | pin surface at `7ec3f5b` | verdict |
|---|---|---|
| note-block state instrument | `BlockProperties` has no `instrument`; `note_block_change` sets `new_note`/cancel only | `blocked(content-schema)` - unchanged |
| note-block played sound | `note_block_play` mutable `NoteInstrument`; the hook sets Hat | landed (Slice 4), no work |
| beacon beam tint | `BlockPart::beacon_color_multiplier` | landed (Slice 4), no work |
| map colour (visual) | host read exists, no `horizon-ctl` map readout | `blocked(no-ctl-map-readout)` - unchanged |
| creative-tab order | `build_creative_mode_tab_contents` adds stacks only | `blocked(content-tab-order)` - unchanged |

**Runs (adopted standing run, no new dispatch).** Run **49686291110** on `test/github-actions-cloudglass` (re-verified this pass: `gh run view 49686291110 -R AdLf0208/cloud_glass --json status,conclusion,headBranch,headSha,createdAt,workflowName` -> `completed`/`success`, `test-pipeline`, branch `test/github-actions-cloudglass`, head sha `d240b75d3781c7e4c8eb4f5f8c415f028b5361fa`, created 2026-12-16T00:44:51Z - one TLS handshake retry, then exit 0; `gh run list --branch test/github-actions-cloudglass --limit 3` shows it as the newest run on the branch), `ROUTE_DECISION backend=github kind=full` (`route-decision.txt`: `ROUTE_BACKEND=github`, `ROUTE_KIND=full`, `ROUTE_RATIONALE=forced by GHSLICE_BACKEND=github`, `ROUTE_DECISION backend=github kind=full run=49686291110`): fmt `EXIT:0`, clippy `EXIT:0` (0 warnings), unit **12 passed** `EXIT:0` (the lib target; the second target reports 0 tests), package build `EXIT:0`, e2e **PASS + `EXIT:0`**, inverted SELFTEST **FAIL + `EXIT:1`** (`FAIL: selftest: white cloud glass dropped 1, expected nothing (must FAIL)`). Its e2e PASS line records `instrument=harp,note=1` over orange cloud glass (stone control `basedrum`), the eye overlay at orange distance 150.8 vs off 219.5, and the beacon beam red-blue 57.7 vs vanilla glass -12.7 / air -11.9. No red/green pair was run: no product byte changed, so there is no red run and no new green run id - re-running identical bytes would redo verified work.

**Package.** Unchanged and delivered: **62,342 B**, SHA-256 `8b21c75aa48eaf5dd76f8948758ca5cfe48c53d43315026e1b3c4e6ce3dbc9e8`, version 0.2.3, `native-1/7ec3f5b…/e59da909…`. No rebuild (two-build byte-identity was proven in Slice 4; the bytes are identical now).

**Harness pre-edit inspection (owner ruling 2026-12-19).** `ports/cloudglass/tools/e2e.sh` already captures in the default leg: `--offscreen` at line 125, `ctl screenshot` at 483 (tint) and 560 (beacon), `SHOT_DIR` copies at 525-527 and 576. Nothing was added or edited because no in-game leg ran this slice.

**Final gates on the unchanged bytes (all exit 0).**

| gate | result |
|---|---|
| `check-slice.py cloudglass --strict --shots` | `ok cloudglass: pin, ladder, both verdicts, notes, shots`; `problems=0` |
| `check-e2e-logs.py cloudglass --strict --shots` | `logs=10 ok=10 missing-exit=0 bad-exit=0 shot-problems=0` |
| `check-skills.py --notes ports/cloudglass --strict` | PASS |
| `check-skills.py --vision`/`--ci ports/cloudglass/notes.md` | PASS |
| `verify-sdk-package.py cloudglass` | `1/1 package(s) verified` |

Visual: headless (pin-gated evidence-only slice: no in-game leg ran - the pin has no `instrument` field and no product byte could change; the harness supports `--offscreen`/`ctl screenshot`/`SHOT_DIR` (tools/e2e.sh:125,483,525-527,560,576) but frames cannot be produced without a new run of identical bytes, and the standing run 49686291110's frames were verified and deleted in Slice 4), no frames, no visual claim

CI: backend=github (adopted standing run 49686291110; ROUTE_DECISION backend=github kind=full run=49686291110; ROUTE_RATIONALE=forced by GHSLICE_BACKEND=github); single backend: no other backend tried

Skills: superpowers/using-superpowers,writing-plans,verification-before-completion; BeautifulRust/rust-best-practices (loaded; no Rust change)

### Next slice (proposal)

The note-block *state* display stays `blocked(content-schema)` until a **pin move** (owner ruling + repin audit). Once the pin is adopted, the display-only slice is: add the instrument field to the sixteen declarations (`data/cloudglass/horizon/block/*.json`, exact key/value spelling re-verified at that pin - the tip's serde spelling is `"HAT"`), bump 0.2.3 -> 0.2.4, rebuild hosted, and assert in game that after a tune-click on a note block placed on `cloudglass:orange_cloud_glass`, the interact reply's `.block.state` reads `minecraft:note_block[instrument=hat,note=1,powered=false]` (today `instrument=harp,note=1`) while the stone control stays `instrument=basedrum,note=1`, and keep the played-hat phase green. Fix the packed README's stale 0.2.2 Contents row in the same rebuild. Tier `data`; otherwise the port is complete.

## Slice 35 - top-up re-gate at `7ec3f5b` (2026-12-22): pin-gated instrument/map/tab rows unchanged, no version

**Gate (first, before any edit).** The dispatch is the next re-gate pass after Slice 34: re-run the pin-gated instrument/map/tab checks at the campaign pin and record a new slice section; no product change is expected. The campaign pin is still **`7ec3f5b`** (`AGENTS.md` campaign pin, `ARCHITECTURE.md` §5); no owner pin ruling to the upstream tip exists in the tree and no repin audit for it was run, so no pin move is licensed in this slice.

- Live-owner check: `opencode api GET /api/session/active` joined with `/api/session?limit=500` titles - 50 active sessions; the only cloudglass-titled active session is this dispatch (`ses_d63220180ffeSw8dtXkZkCH1lq`, "cloudglass topup slice"); every other cloudglass-titled session is idle; no other live writer owns `ports/cloudglass`.
- Licence: `licence-gate.py cloudglass` -> `cloudglass: MIT  status=ported -> dispatchable`, `LICENCE_EXIT:0` (MIT, rank 0).
- Dispatch: `dispatch-gate.py cloudglass` -> `cloudglass: licence -> MIT: ok` / `cloudglass: registry -> OURS on main (status=ported): publish an Update, never an Add`, `DISPATCH_EXIT:0`; `precheck-mod.py cloudglass` -> `PRECHECK_EXIT:3` (already ported - continuation only).
- Registry / PR state: `mods/cloudglass.toml` on `horizon-rust/horizon-mods` `main` (head `ae1e3a5f6120b4c512b18b82735e107498dc12ec`) heads at **0.2.3** (ours, `kind = "native-mod"`, `name = "Cloud Glass"`, `owners = ["AdLf0208"]`, `source = https://github.com/AdLf0208/cloud_glass`); `gh pr list -R horizon-rust/horizon-mods --state open --search cloudglass` -> `[]`. Next patch 0.2.4 is unused; nothing bumps.
- Manifest / delivered package re-measured: `horizon-mod.toml` `version = "0.2.3"`, `[native] horizon = 7ec3f5b46c2cd06bff377e8080bffef3e7edff19`, `mixins = e59da9094f0c2fdda6c627fe9eff22dec6a906f0`; `cloudglass.hmod` **62,342 B**, SHA-256 `8b21c75aa48eaf5dd76f8948758ca5cfe48c53d43315026e1b3c4e6ce3dbc9e8`, **165 entries**, packed manifest 0.2.3, `uses.json` `made_for: 7ec3f5b46c…` (matches the brief's gate). The packed `README.md` Contents row still says 0.2.2 (stale text, no behaviour, corrected by the next product rebuild).
- Jar census re-derived: `CloudGlass-1.21.1-1.1.0.jar` (`ports/_shared/licence-cache/`, 83,371 B) -> **208 files**, 92 under `assets/cloudglass`; the sixteen blocks and their recipes/loot/lang are the whole carried set (no panes), as `FINDINGS.md` records (upstream sets `instrument(NoteBlockInstrument.HAT)`, `FINDINGS.md:56`).
- Declarations carry no instrument: `ports/cloudglass/data/cloudglass/horizon/block/` has **16** files and `grep -l instrument` finds **0**.

**The pin-gated instrument/map/tab rows, re-gated at `7ec3f5b` (exact symbols; evidence `../_shared/evidence/cloudglass-topup/regate-7ec3f5b-slice35.txt`).**

- **Note-block state instrument**: `ports/_shared/pins/horizon-7ec3f5b/crates/horizon-mod-package/src/content.rs:131` `pub struct BlockProperties` - line 130 `#[serde(deny_unknown_fields)]`, 13 fields (hardness, explosion_resistance, light, dynamic_light, requires_tool, friction, map_color, sounds, random_ticks, render_shape, push_reaction, occludes, destroy_overlay), `grep -ci instrument` = **0**: no content field overrides the template-derived instrument, and a declaration carrying `"instrument"` would be **refused**, not ignored. `crates/horizon-mod-vocab/src/hooks/note_block_play.rs:25` `instrument: &mut NoteInstrument` is the **played sound**, not the state. `crates/horizon-mod-vocab/src/hooks/native_note_block_change.rs` documents `context` (dimension, position, instrument, old note) and a settable `new_note` plus cancel - it can change the note, never the instrument. `crates/horizon-world/src/level/shapes.rs:1242` `note_block_instrument` reads `facts(above_state/below_state).instrument` and writes the note block's `instrument` state property - the state display is the facts row of the block above/below. `grep -rn 'fn .*instrument' crates/horizon-mod-vocab/src` -> **none (exit 1)**: no `BlockPart` method answers instrument. Verdict: **`blocked(content-schema)`** - unchanged.
- **Map colour (visual)** (Gaps 5): `crates/horizon-mod-vocab/src/host/block_states.rs:158` `block_state_map_color` exists as a host read, but `horizon-ctl` has no map-colour readout: `crates/horizon-client/src/game/runtime/blockctl.rs` replies with the state text only for `setblock` (:107) and `getblock` (:131), and `fill` (:126) returns `{"ok": true, "count": N}` - no reply carries a map colour (`grep -i map_color` = none, exit 1). Verdict: **`blocked(no-ctl-map-readout)`** - unchanged; the declaration data is carried and unit-pinned.
- **Creative-tab order** (Gaps 6): `crates/horizon-mod-vocab/src/hooks/build_creative_mode_tab_contents.rs:18-19` - `contract = "collect"`, `out = "items"`: the hook adds stacks to **existing** tabs (`minecraft:ingredients` or another mod's `<mod id>:<name>`); it cannot create a tab or reorder the tab list. Verdict: **`blocked(content-tab-order)`** - unchanged.
- **Beacon beam tint / note played sound**: landed in Slice 4 (`support.rs` sets `NoteInstrument::Hat`; `beacon_color_multiplier` part; `runtime.rs` 12 tests) - no work.

**Pin watch (read-only; informs the next ruling, changes nothing here).** `check-pin-updates.py` is not re-run (it hung on the network in Slices 33-34, timeout 90 s, `PIN_CHECK_EXIT:124`); the reading is direct: `gh api repos/horizon-rust/horizon/commits/main` -> `6db6c160fb7c84148dc2400cf0ae0518ba502ddc`, `gh api repos/horizon-rust/horizon/compare/7ec3f5b46c2c...6db6c160fb7c` -> `ahead_by 2309, behind_by 0`. The tip sha is unchanged since Slice 33, and re-verified this pass: `BlockProperties.instrument` at `content.rs:204-205` (`Option<NoteInstrument>` behind `deserialize_note_instrument` at `:319`; the tip's `BlockProperties` now has 18 fields, so the tip schema keeps growing), the tip's own tests use `"instrument":"{name}"` and refuse `"KAZOO"` (`content.rs:4054-4064`, `:5197-5200`). Evidence: `../_shared/evidence/cloudglass-topup/tip-6db6c160fb7c-instrument-slice35.txt`. Adoption is a **pin move** (owner ruling + repin audit), which this dispatch does not carry.

**Coverage (no row changed from Slice 34).**

| row | pin surface at `7ec3f5b` | verdict |
|---|---|---|
| note-block state instrument | `BlockProperties` has no `instrument`; `note_block_change` sets `new_note`/cancel only | `blocked(content-schema)` - unchanged |
| note-block played sound | `note_block_play` mutable `NoteInstrument`; the hook sets Hat | landed (Slice 4), no work |
| beacon beam tint | `BlockPart::beacon_color_multiplier` | landed (Slice 4), no work |
| map colour (visual) | host read exists, no `horizon-ctl` map readout | `blocked(no-ctl-map-readout)` - unchanged |
| creative-tab order | `build_creative_mode_tab_contents` adds stacks only | `blocked(content-tab-order)` - unchanged |

**Runs (adopted standing run, no new dispatch).** Run **49686291110** on `test/github-actions-cloudglass` (re-verified this pass: `gh run view 49686291110 -R AdLf0208/cloud_glass --json status,conclusion,headBranch,headSha,createdAt,workflowName` -> `completed`/`success`, `test-pipeline`, branch `test/github-actions-cloudglass`, head sha `d240b75d3781c7e4c8eb4f5f8c415f028b5361fa`, created 2026-12-16T00:44:51Z; `gh run list --branch test/github-actions-cloudglass --limit 3` shows it as the newest successful run on the branch), `ROUTE_DECISION backend=github kind=full` (`route-decision.txt`: `ROUTE_BACKEND=github`, `ROUTE_KIND=full`, `ROUTE_RATIONALE=forced by GHSLICE_BACKEND=github`, `ROUTE_DECISION backend=github kind=full run=49686291110`): fmt `EXIT:0`, clippy `EXIT:0` (0 warnings), unit **12 passed** `EXIT:0`, package build `EXIT:0`, e2e **PASS + `EXIT:0`**, inverted SELFTEST **FAIL + `EXIT:1`** (`FAIL: selftest: white cloud glass dropped 1, expected nothing (must FAIL)`). Its e2e PASS line records `instrument=harp,note=1` over orange cloud glass (stone control `basedrum`), the eye overlay at orange distance 150.8 vs off 219.5, and the beacon beam red-blue 57.7 vs vanilla glass -12.7 / air -11.9. No red/green pair was run: no product byte changed, so there is no red run and no new green run id - re-running identical bytes would redo verified work.

**Package.** Unchanged and delivered: **62,342 B**, SHA-256 `8b21c75aa48eaf5dd76f8948758ca5cfe48c53d43315026e1b3c4e6ce3dbc9e8`, version 0.2.3, `native-1/7ec3f5b…/e59da909…`. No rebuild (two-build byte-identity was proven in Slice 4; the bytes are identical now).

**Harness pre-edit inspection (owner ruling 2026-12-19).** `ports/cloudglass/tools/e2e.sh` already captures in the default leg: `--offscreen` at line 125, `ctl screenshot` at 483 (tint) and 560 (beacon), `SHOT_DIR` copies at 525-527 and 576. Nothing was added or edited because no in-game leg ran this slice.

**Final gates on the unchanged bytes (all exit 0).**

| gate | result |
|---|---|
| `check-slice.py cloudglass --strict --shots` | `ok cloudglass: pin, ladder, both verdicts, notes, shots`; `problems=0` |
| `check-e2e-logs.py cloudglass --strict --shots` | `logs=10 ok=10 missing-exit=0 bad-exit=0 shot-problems=0` |
| `check-skills.py --notes ports/cloudglass --strict` | PASS |
| `check-skills.py --vision`/`--ci ports/cloudglass/notes.md` | PASS |
| `verify-sdk-package.py cloudglass` | `1/1 package(s) verified` |

Visual: headless (pin-gated evidence-only slice: no in-game leg ran - the pin has no `instrument` field and no product byte could change; the harness supports `--offscreen`/`ctl screenshot`/`SHOT_DIR` (tools/e2e.sh:125,483,525-527,560,576) but frames cannot be produced without a new run of identical bytes, and the standing run 49686291110's frames were verified and deleted in Slice 4), no frames, no visual claim

CI: backend=github (adopted standing run 49686291110; ROUTE_DECISION backend=github kind=full run=49686291110; ROUTE_RATIONALE=forced by GHSLICE_BACKEND=github); single backend: no other backend tried

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices (loaded; no Rust change)

### Next slice (proposal)

The note-block *state* display stays `blocked(content-schema)` until a **pin move** (owner ruling + repin audit). Once the pin is adopted, the display-only slice is: add the instrument field to the sixteen declarations (`data/cloudglass/horizon/block/*.json`, exact key/value spelling re-verified at that pin - the tip's serde spelling is `"HAT"`), bump 0.2.3 -> 0.2.4, rebuild hosted, and assert in game that after a tune-click on a note block placed on `cloudglass:orange_cloud_glass`, the interact reply's `.block.state` reads `minecraft:note_block[instrument=hat,note=1,powered=false]` (today `instrument=harp,note=1`) while the stone control stays `instrument=basedrum,note=1`, and keep the played-hat phase green. Fix the packed README's stale 0.2.2 Contents row in the same rebuild. Tier `data`; otherwise the port is complete.

## Slice 36 - top-up re-gate at `7ec3f5b` (2026-12-22): pin-gated instrument/map/tab rows unchanged, no version

**Gate (first, before any edit).** The dispatch is the next re-gate pass after Slice 35: re-run the pin-gated instrument/map/tab checks at the campaign pin and record a new slice section; no product change is expected. The campaign pin is still **`7ec3f5b`** (`AGENTS.md` campaign pin, `ARCHITECTURE.md` §5); no owner pin ruling to the upstream tip exists in the tree and no repin audit for it was run, so no pin move is licensed in this slice.

- Live-owner check: `opencode api GET /api/session/active` joined with `/api/session?limit=500` titles - 50 active sessions; the only cloudglass-titled active session is this dispatch (`ses_d631b79afffe6wp6yvN2ol01IB`, "cloudglass topup slice"); every other cloudglass-titled session is idle; no other live writer owns `ports/cloudglass`.
- Licence: `licence-gate.py cloudglass` -> `cloudglass: MIT  status=ported -> dispatchable`, `LICENCE_EXIT:0` (MIT, rank 0).
- Dispatch: `dispatch-gate.py cloudglass` -> `cloudglass: licence -> MIT: ok` / `cloudglass: registry -> OURS on main (status=ported): publish an Update, never an Add`, `DISPATCH_EXIT:0`; `precheck-mod.py cloudglass` -> `PRECHECK_EXIT:3` (already ported - continuation only).
- Registry / PR state: `mods/cloudglass.toml` on `horizon-rust/horizon-mods` `main` (head `998be4aaf47b8baa3f3114480ed537e3eb2d5e95`) heads at **0.2.3** (ours, `kind = "native-mod"`, `name = "Cloud Glass"`, `owners = ["AdLf0208"]`, `source = https://github.com/AdLf0208/cloud_glass`; version list 0.2.3/0.2.0/0.2.1/0.2.2 read via `gh api contents`); `gh pr list -R horizon-rust/horizon-mods --state open --search cloudglass` -> `[]`. Next patch 0.2.4 is unused; nothing bumps.
- Manifest / delivered package re-measured: `horizon-mod.toml` `version = "0.2.3"`, `[native] horizon = 7ec3f5b46c2cd06bff377e8080bffef3e7edff19`, `mixins = e59da9094f0c2fdda6c627fe9eff22dec6a906f0`; `cloudglass.hmod` **62,342 B**, SHA-256 `8b21c75aa48eaf5dd76f8948758ca5cfe48c53d43315026e1b3c4e6ce3dbc9e8`, **165 entries** (matches the brief's gate). The packed `README.md` Contents row still says 0.2.2 (stale text, no behaviour, corrected by the next product rebuild).
- Jar census re-derived: `CloudGlass-1.21.1-1.1.0.jar` (`ports/_shared/licence-cache/`, 83,371 B) -> **208 files**, 92 under `assets/cloudglass`; the sixteen blocks and their recipes/loot/lang are the whole carried set (no panes), as `FINDINGS.md` records (upstream sets `instrument(NoteBlockInstrument.HAT)`, `FINDINGS.md:56`).
- Declarations carry no instrument: `ports/cloudglass/data/cloudglass/horizon/block/` has **16** files and `grep -l instrument` finds **0**.

**The pin-gated instrument/map/tab rows, re-gated at `7ec3f5b` (exact symbols; evidence `../_shared/evidence/cloudglass-topup/regate-7ec3f5b-slice36.txt`).**

- **Note-block state instrument**: `ports/_shared/pins/horizon-7ec3f5b/crates/horizon-mod-package/src/content.rs:131` `pub struct BlockProperties` - line 130 `#[serde(deny_unknown_fields)]`, 13 fields (hardness, explosion_resistance, light, dynamic_light, requires_tool, friction, map_color, sounds, random_ticks, render_shape, push_reaction, occludes, destroy_overlay), `grep -ci instrument` = **0**: no content field overrides the template-derived instrument, and a declaration carrying `"instrument"` would be **refused**, not ignored. `crates/horizon-mod-vocab/src/hooks/note_block_play.rs:25` `instrument: &mut NoteInstrument` is the **played sound**, not the state. `crates/horizon-mod-vocab/src/hooks/native_note_block_change.rs` - `contract = "cancel"`, `out = "cancel"`, `cancellable = true`; it documents `context` (dimension, position, instrument, old note) and a settable `new_note` - it can change the note, never the instrument. `crates/horizon-world/src/level/shapes.rs:1242` `note_block_instrument` reads `facts(above_state/below_state).instrument` and writes the note block's `instrument` state property - the state display is the facts row of the block above/below. `grep -rn 'fn .*instrument' crates/horizon-mod-vocab/src` -> **none (exit 1)**: no `BlockPart` method answers instrument. Verdict: **`blocked(content-schema)`** - unchanged.
- **Map colour (visual)** (Gaps 5): `crates/horizon-mod-vocab/src/host/block_states.rs:158` `block_state_map_color` exists as a host read, but `horizon-ctl` has no map-colour readout: `crates/horizon-client/src/game/runtime/blockctl.rs` replies with the state text only for `setblock` (:107) and `getblock` (:131), and `fill` (:126) returns `{"ok": true, "count": N}` - no reply carries a map colour (`grep -i map_color` = none, exit 1). Verdict: **`blocked(no-ctl-map-readout)`** - unchanged; the declaration data is carried and unit-pinned.
- **Creative-tab order** (Gaps 6): `crates/horizon-mod-vocab/src/hooks/build_creative_mode_tab_contents.rs:18-19` - `contract = "collect"`, `out = "items"`: the hook adds stacks to **existing** tabs (`minecraft:ingredients` or another mod's `<mod id>:<name>`); it cannot create a tab or reorder the tab list. Verdict: **`blocked(content-tab-order)`** - unchanged.
- **Beacon beam tint / note played sound**: landed in Slice 4 (`support.rs` sets `NoteInstrument::Hat`; `beacon_color_multiplier` part; `runtime.rs` 12 tests) - no work.

**Pin watch (read-only; informs the next ruling, changes nothing here).** `check-pin-updates.py` timed out on the network again this pass (100 s, `PIN_CHECK_EXIT:124`), so the reading is direct: `gh api repos/horizon-rust/horizon/commits/main` -> `93ce86cb5c0d55d6391d592b49c232740e9cfdd9` (mixins `4b21053b491513f3991272cca1898e39889de06c`), `gh api repos/horizon-rust/horizon/compare/7ec3f5b46c2c...93ce86cb` -> `ahead_by 2316, behind_by 0`. The tip moved 7 commits since Slice 35 (`6db6c160fb7c` -> `93ce86cb`) and still carries `BlockProperties.instrument` (`content.rs:204-205`, `Option<NoteInstrument>` via `deserialize_note_instrument` at `:319`; the tip's `BlockProperties` has 18 fields; its tests use `"instrument":"{name}"` and refuse `"KAZOO"` at `:5197-5203`). The serde spelling is `SCREAMING_SNAKE_CASE`, so the declaration spelling at the tip is `"HAT"`, not the dispatch's `"hat"` - re-verify at an adopted pin. Evidence: `../_shared/evidence/cloudglass-topup/tip-93ce86cb-instrument-slice36.txt` (and the older tip files). Adoption is a **pin move** (owner ruling + repin audit), which this dispatch does not carry.

**Coverage (no row changed from Slice 35).**

| row | pin surface at `7ec3f5b` | verdict |
|---|---|---|
| note-block state instrument | `BlockProperties` has no `instrument`; `note_block_change` sets `new_note`/cancel only | `blocked(content-schema)` - unchanged |
| note-block played sound | `note_block_play` mutable `NoteInstrument`; the hook sets Hat | landed (Slice 4), no work |
| beacon beam tint | `BlockPart::beacon_color_multiplier` | landed (Slice 4), no work |
| map colour (visual) | host read exists, no `horizon-ctl` map readout | `blocked(no-ctl-map-readout)` - unchanged |
| creative-tab order | `build_creative_mode_tab_contents` adds stacks only | `blocked(content-tab-order)` - unchanged |

**Runs (adopted standing run, no new dispatch).** Run **49686291110** on `test/github-actions-cloudglass` (re-verified this pass: `gh run view 49686291110 -R AdLf0208/cloud_glass --json status,conclusion,headBranch,headSha,createdAt,workflowName` -> `completed`/`success`, `test-pipeline`, branch `test/github-actions-cloudglass`, head sha `d240b75d3781c7e4c8eb4f5f8c415f028b5361fa`, created 2026-12-16T00:44:51Z), `ROUTE_DECISION backend=github kind=full` (`ROUTE_RATIONALE=forced by GHSLICE_BACKEND=github`): fmt `EXIT:0`, clippy `EXIT:0` (0 warnings), unit **12 passed** `EXIT:0`, package build `EXIT:0`, e2e **PASS + `EXIT:0`**, inverted SELFTEST **FAIL + `EXIT:1`** (`FAIL: selftest: white cloud glass dropped 1, expected nothing (must FAIL)`). Its e2e PASS line records `instrument=harp,note=1` over orange cloud glass (stone control `basedrum`), the eye overlay at orange distance 150.8 vs off 219.5, and the beacon beam red-blue 57.7 vs vanilla glass -12.7 / air -11.9. No red/green pair was run: no product byte changed, so there is no red run and no new green run id - re-running identical bytes would redo verified work.

**Package.** Unchanged and delivered: **62,342 B**, SHA-256 `8b21c75aa48eaf5dd76f8948758ca5cfe48c53d43315026e1b3c4e6ce3dbc9e8`, version 0.2.3, `native-1/7ec3f5b…/e59da909…`. No rebuild (two-build byte-identity was proven in Slice 4; the bytes are identical now).

**Harness pre-edit inspection (owner ruling 2026-12-19).** `ports/cloudglass/tools/e2e.sh` already captures in the default leg: `--offscreen` at line 125, `ctl screenshot` at 483 (tint) and 560 (beacon), `SHOT_DIR` copies at 525-527 and 576. Nothing was added or edited because no in-game leg ran this slice.

**Final gates on the unchanged bytes (all exit 0).**

| gate | result |
|---|---|
| `check-slice.py cloudglass --strict --shots` | `ok cloudglass: pin, ladder, both verdicts, notes, shots`; `problems=0` |
| `check-e2e-logs.py cloudglass --strict --shots` | `logs=10 ok=10 missing-exit=0 bad-exit=0 shot-problems=0` |
| `check-skills.py --notes ports/cloudglass --strict` | PASS |
| `check-skills.py --vision`/`--ci` on this section | PASS |
| `verify-sdk-package.py cloudglass` | `1/1 package(s) verified` |

Visual: headless (pin-gated evidence-only slice: no in-game leg ran - the pin has no `instrument` field and no product byte could change; the harness supports `--offscreen`/`ctl screenshot`/`SHOT_DIR` (tools/e2e.sh:125,483,525-527,560,576) but frames cannot be produced without a new run of identical bytes, and the standing run 49686291110's frames were verified and deleted in Slice 4), no frames, no visual claim

CI: backend=github (adopted standing run 49686291110; ROUTE_DECISION backend=github kind=full run=49686291110; ROUTE_RATIONALE=forced by GHSLICE_BACKEND=github); single backend: no other backend tried

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices (loaded; no Rust change)

### Next slice (proposal)

The note-block *state* display stays `blocked(content-schema)` until a **pin move** (owner ruling + repin audit). Once the pin is adopted, the display-only slice is: add the instrument field to the sixteen declarations (`data/cloudglass/horizon/block/*.json`, exact key/value spelling re-verified at that pin - the tip's serde spelling is `"HAT"`), bump 0.2.3 -> 0.2.4, rebuild hosted, and assert in game that after a tune-click on a note block placed on `cloudglass:orange_cloud_glass`, the interact reply's `.block.state` reads `minecraft:note_block[instrument=hat,note=1,powered=false]` (today `instrument=harp,note=1`) while the stone control stays `instrument=basedrum,note=1`, and keep the played-hat phase green. Fix the packed README's stale 0.2.2 Contents row in the same rebuild. Tier `data`; otherwise the port is complete.

## Slice 37 - top-up re-gate at `7ec3f5b` (2026-12-22): pin-gated instrument/map/tab rows unchanged, no version

**Gate (first, before any edit).** The dispatch is the next re-gate pass after Slice 36: re-run the pin-gated instrument/map/tab checks at the campaign pin and record a new slice section; no product change is expected. The campaign pin is still **`7ec3f5b`** (`AGENTS.md` campaign pin, `ARCHITECTURE.md` §5); no owner pin ruling to the upstream tip exists in the tree and no repin audit for it was run, so no pin move is licensed in this slice.

- Live-owner check: `opencode api GET /api/session/active` joined with `/api/session?limit=500` titles - 55 active sessions; the only active cloudglass-titled session is this dispatch (`ses_d6313d5daffegEGxpJTDUkEv6F`, "cloudglass topup slice"); the other 17 cloudglass-titled sessions are idle; no other live writer owns `ports/cloudglass`.
- Licence: `licence-gate.py cloudglass` -> `cloudglass: MIT  status=ported -> dispatchable`, `LICENCE_EXIT:0` (MIT, rank 0).
- Dispatch: `dispatch-gate.py cloudglass` -> `cloudglass: licence -> MIT: ok` / `cloudglass: registry -> OURS on main (status=ported): publish an Update, never an Add`, `DISPATCH_EXIT:0`; `precheck-mod.py cloudglass` -> `PRECHECK_EXIT:3` (already ported - continuation only).
- Registry / PR state: `mods/cloudglass.toml` on `horizon-rust/horizon-mods` `main` (head `8308163bfb9500b42a9adc23f0e8261726348404` this pass) heads at **0.2.3** (ours, `kind = "native-mod"`, `name = "Cloud Glass"`, `owners = ["AdLf0208"]`, `source = https://github.com/AdLf0208/cloud_glass`; version list 0.2.3/0.2.0/0.2.1/0.2.2 read via `gh api contents`); `gh pr list -R horizon-rust/horizon-mods --state open --search cloudglass` -> `[]`; PR **#2446** `Update cloudglass 0.2.3` is **MERGED** (`gh pr view --json state,mergedAt,title`: 2026-12-16T01:32:56Z). Next patch 0.2.4 is unused; nothing bumps.
- Manifest / delivered package re-measured: `horizon-mod.toml` `version = "0.2.3"`, `[native] horizon = 7ec3f5b46c2cd06bff377e8080bffef3e7edff19`, `mixins = e59da9094f0c2fdda6c627fe9eff22dec6a906f0`; `cloudglass.hmod` **62,342 B**, SHA-256 `8b21c75aa48eaf5dd76f8948758ca5cfe48c53d43315026e1b3c4e6ce3dbc9e8`, **165 entries**, packed manifest 0.2.3, `uses.json` `made_for: 7ec3f5b46c…` (matches the brief's gate). The packed `README.md` Contents row still says 0.2.2 (line 56) and "10 tests" (line 58; stale text, no behaviour, corrected by the next product rebuild).
- Jar census re-derived: `CloudGlass-1.21.1-1.1.0.jar` (`ports/_shared/licence-cache/`, 83,371 B) -> **208 files**, 92 under `assets/cloudglass`; the sixteen blocks and their recipes/loot/lang are the whole carried set (no panes), as `FINDINGS.md` records (upstream sets `instrument(NoteBlockInstrument.HAT)`, `FINDINGS.md:56`).
- Declarations carry no instrument: `ports/cloudglass/data/cloudglass/horizon/block/` has **16** files and `grep -l instrument` finds **0**.

**The pin-gated instrument/map/tab rows, re-gated at `7ec3f5b` (exact symbols; evidence `../_shared/evidence/cloudglass-topup/regate-7ec3f5b-slice37.txt`).**

- **Note-block state instrument**: `ports/_shared/pins/horizon-7ec3f5b/crates/horizon-mod-package/src/content.rs:131` `pub struct BlockProperties` - line 130 `#[serde(deny_unknown_fields)]`, 13 fields (hardness, explosion_resistance, light, dynamic_light, requires_tool, friction, map_color, sounds, random_ticks, render_shape, push_reaction, occludes, destroy_overlay), `grep -ci instrument` = **0**: no content field overrides the template-derived instrument, and a declaration carrying `"instrument"` would be **refused**, not ignored. `crates/horizon-mod-vocab/src/hooks/note_block_play.rs:25` `instrument: &mut NoteInstrument` is the **played sound**, not the state. `crates/horizon-mod-vocab/src/hooks/native_note_block_change.rs` - `contract = "cancel"` (:11), `out = "cancel"` (:12), `cancellable = true` (:14); it documents `context` (dimension, position, instrument, old note) and a settable `new_note` - it can change the note, never the instrument. `crates/horizon-world/src/level/shapes.rs:1242` `note_block_instrument` reads `facts(above_state/below_state).instrument` (:1244/:1248) and writes the note block's `instrument` state property - the state display is the facts row of the block above/below. `grep -rn 'fn .*instrument' crates/horizon-mod-vocab/src` -> **none (exit 1)**: no `BlockPart` method answers instrument. Verdict: **`blocked(content-schema)`** - unchanged.
- **Map colour (visual)** (Gaps 5): `crates/horizon-mod-vocab/src/host/block_states.rs:158` `block_state_map_color` exists as a host read, but `horizon-ctl` has no map-colour readout: `crates/horizon-client/src/game/runtime/blockctl.rs` replies with the state text only for `setblock` (:107) and `getblock` (:131), and `fill` (:126) returns `{"ok": true, "count": N}` - no reply carries a map colour (`grep -ci map_color` = 0). Verdict: **`blocked(no-ctl-map-readout)`** - unchanged; the declaration data is carried and unit-pinned.
- **Creative-tab order** (Gaps 6): `crates/horizon-mod-vocab/src/hooks/build_creative_mode_tab_contents.rs:18-19` - `contract = "collect"`, `out = "items"`: the hook adds stacks to **existing** tabs (`minecraft:ingredients` or another mod's `<mod id>:<name>`); it cannot create a tab or reorder the tab list. Verdict: **`blocked(content-tab-order)`** - unchanged.
- **Beacon beam tint / note played sound**: landed in Slice 4 (`support.rs` sets `NoteInstrument::Hat`; `beacon_color_multiplier` part; `runtime.rs` 12 tests) - no work.

**Pin watch (read-only; informs the next ruling, changes nothing here).** `check-pin-updates.py` (completed this pass within its timeout) -> `PIN MOVED: 2321 commit(s) ahead` (`horizon pin 7ec3f5b46c2c` -> `latest 5dc6067adcc3`; `mixins pin e59da9094f0c` -> `latest 4b21053b4915`), `PIN_CHECK_EXIT:2` (the tool's contract exit for a moved pin), with its own warnings `hook/worldgen files changed - run the repin audit before dispatching` and `hooks/helpers: not measurable (no native-hooks.json at one end)`; cross-checked directly: `gh api repos/horizon-rust/horizon/commits/main` -> `5dc6067adcc3027bf2a7799b200b16ab2917839c`, `compare/7ec3f5b46c2c...5dc6067adcc3` -> `ahead_by 2321, behind_by 0`. The tip moved 5 commits since Slice 36 (`93ce86cb` -> `5dc6067adcc3`) and still carries `BlockProperties.instrument` (`content.rs:203-205`, `Option<NoteInstrument>`, serde `SCREAMING_SNAKE_CASE` at `:222` behind `deserialize_note_instrument` at `:319`, so the declaration spelling at the tip is `"HAT"`, not the dispatch's `"hat"` - re-verify at an adopted pin). Evidence: `../_shared/evidence/cloudglass-topup/tip-5dc6067adcc3-instrument-slice37.txt` (and the older tip files). Adoption is a **pin move** (owner ruling + repin audit), which this dispatch does not carry.

**Coverage (no row changed from Slice 36).**

| row | pin surface at `7ec3f5b` | verdict |
|---|---|---|
| note-block state instrument | `BlockProperties` has no `instrument`; `note_block_change` sets `new_note`/cancel only | `blocked(content-schema)` - unchanged |
| note-block played sound | `note_block_play` mutable `NoteInstrument`; the hook sets Hat | landed (Slice 4), no work |
| beacon beam tint | `BlockPart::beacon_color_multiplier` | landed (Slice 4), no work |
| map colour (visual) | host read exists, no `horizon-ctl` map readout | `blocked(no-ctl-map-readout)` - unchanged |
| creative-tab order | `build_creative_mode_tab_contents` adds stacks only | `blocked(content-tab-order)` - unchanged |

**Runs (adopted standing run, no new dispatch).** Run **49686291110** on `test/github-actions-cloudglass` (re-verified this pass: `gh run view 49686291110 -R AdLf0208/cloud_glass --json status,conclusion,headBranch,headSha,createdAt,workflowName` -> `completed`/`success`, `test-pipeline`, branch `test/github-actions-cloudglass`, head sha `d240b75d3781c7e4c8eb4f5f8c415f028b5361fa`, created 2026-12-16T00:44:51Z), `ROUTE_DECISION backend=github kind=full` (`ROUTE_RATIONALE=forced by GHSLICE_BACKEND=github`): fmt `EXIT:0`, clippy `EXIT:0` (0 warnings), unit **12 passed** `EXIT:0`, package build `EXIT:0`, e2e **PASS + `EXIT:0`**, inverted SELFTEST **FAIL + `EXIT:1`** (`FAIL: selftest: white cloud glass dropped 1, expected nothing (must FAIL)`). Its e2e PASS line records `instrument=harp,note=1` over orange cloud glass (stone control `basedrum`), the eye overlay at orange distance 150.8 vs off 219.5, and the beacon beam red-blue 57.7 vs vanilla glass -12.7 / air -11.9. No red/green pair was run: no product byte changed, so there is no red run and no new green run id - re-running identical bytes would redo verified work.

**Package.** Unchanged and delivered: **62,342 B**, SHA-256 `8b21c75aa48eaf5dd76f8948758ca5cfe48c53d43315026e1b3c4e6ce3dbc9e8`, version 0.2.3, `native-1/7ec3f5b…/e59da909…`. No rebuild (two-build byte-identity was proven in Slice 4; the bytes are identical now).

**Harness pre-edit inspection (owner ruling 2026-12-19).** `ports/cloudglass/tools/e2e.sh` already captures in the default leg: `--offscreen` at line 125, `ctl screenshot` at 483 (tint) and 560 (beacon), `SHOT_DIR` copies at 525-527 and 576. Nothing was added or edited because no in-game leg ran this slice.

**Final gates on the unchanged bytes (all exit 0).**

| gate | result |
|---|---|
| `check-slice.py cloudglass --strict --shots` | `ok cloudglass: pin, ladder, both verdicts, notes, shots`; `problems=0` |
| `check-e2e-logs.py cloudglass --strict --shots` | `logs=10 ok=10 missing-exit=0 bad-exit=0 shot-problems=0` |
| `check-skills.py --notes ports/cloudglass --strict` | PASS |
| `check-skills.py --vision`/`--ci` on this section | PASS |
| `verify-sdk-package.py cloudglass` | `1/1 package(s) verified` |

Visual: headless (pin-gated evidence-only slice: no in-game leg ran - the pin has no `instrument` field and no product byte could change; the harness supports `--offscreen`/`ctl screenshot`/`SHOT_DIR` (tools/e2e.sh:125,483,525-527,560,576) but frames cannot be produced without a new run of identical bytes, and the standing run 49686291110's frames were verified and deleted in Slice 4), no frames, no visual claim

CI: backend=github (adopted standing run 49686291110; ROUTE_DECISION backend=github kind=full run=49686291110; ROUTE_RATIONALE=forced by GHSLICE_BACKEND=github); single backend: no other backend tried

Skills: superpowers/using-superpowers,writing-plans,verification-before-completion; BeautifulRust/rust-best-practices (loaded; no Rust change)

### Next slice (proposal)

The note-block *state* display stays `blocked(content-schema)` until a **pin move** (owner ruling + repin audit). Once the pin is adopted, the display-only slice is: add the instrument field to the sixteen declarations (`data/cloudglass/horizon/block/*.json`, exact key/value spelling re-verified at that pin - the tip's serde spelling is `"HAT"`), bump 0.2.3 -> 0.2.4, rebuild hosted, and assert in game that after a tune-click on a note block placed on `cloudglass:orange_cloud_glass`, the interact reply's `.block.state` reads `minecraft:note_block[instrument=hat,note=1,powered=false]` (today `instrument=harp,note=1`) while the stone control stays `instrument=basedrum,note=1`, and keep the played-hat phase green. Fix the packed README's stale 0.2.2 Contents row in the same rebuild. Tier `data`; otherwise the port is complete.

## Slice 38 - top-up re-gate at `7ec3f5b` (2026-12-22): pin-gated instrument/map/tab rows unchanged, no version

**Gate (first, before any edit).** The dispatch is the next re-gate pass after Slice 37: re-run the pin-gated instrument/map/tab checks at the campaign pin and record a new slice section; no product change is expected. The campaign pin is still **`7ec3f5b`** (`AGENTS.md` campaign pin, `ARCHITECTURE.md` §5); a repin assessment dated today (`var/migration/repin-assessment-20261222.md`) recommends adopting SDK cut `c666da0` but explicitly leaves adoption to an owner ruling, and no such ruling exists in the tree, so no pin move is licensed in this slice.

- Live-owner check: `opencode api GET /api/session/active` joined with `/api/session?limit=500` titles - 54 active sessions; the only active cloudglass-titled session is this dispatch (`ses_d6304a73cffeR1E66vaO1pWy4o`, "cloudglass topup slice"); no other live writer owns `ports/cloudglass`.
- Licence: `licence-gate.py cloudglass` -> `cloudglass: MIT  status=ported -> dispatchable`, `LICENCE_EXIT:0` (MIT, rank 0).
- Dispatch: `dispatch-gate.py cloudglass` -> `cloudglass: licence -> MIT: ok` / `cloudglass: registry -> OURS on main (status=ported): publish an Update, never an Add`, `DISPATCH_EXIT:0`; `precheck-mod.py cloudglass` -> `PRECHECK_EXIT:3` (already ported - continuation only).
- Registry / PR state: `mods/cloudglass.toml` on `horizon-rust/horizon-mods` `main` (head `71d76744626211283068dcd809d25d58fac4777a` this pass) heads at **0.2.3** (ours, `kind = "native-mod"`, `name = "Cloud Glass"`, `owners = ["AdLf0208"]`, `source = https://github.com/AdLf0208/cloud_glass`; version list 0.2.3/0.2.0/0.2.1/0.2.2 read via `gh api contents`); `gh pr list -R horizon-rust/horizon-mods --state open --search cloudglass` -> `[]`; PR **#2446** `Update cloudglass 0.2.3` is **MERGED** (`gh pr view --json state,mergedAt,title`: 2026-12-16T01:32:56Z). Next patch 0.2.4 is unused; nothing bumps.
- Manifest / delivered package re-measured: `horizon-mod.toml` `version = "0.2.3"`, `[native] horizon = 7ec3f5b46c2cd06bff377e8080bffef3e7edff19`, `mixins = e59da9094f0c2fdda6c627fe9eff22dec6a906f0`; `cloudglass.hmod` **62,342 B**, SHA-256 `8b21c75aa48eaf5dd76f8948758ca5cfe48c53d43315026e1b3c4e6ce3dbc9e8`, **165 entries** (matches the brief's gate). The packed `README.md` Contents row still says 0.2.2 (line 56) and "10 tests" (line 58; stale text, no behaviour, corrected by the next product rebuild).
- Jar census re-derived: `CloudGlass-1.21.1-1.1.0.jar` (`ports/_shared/licence-cache/`) -> **208 files**, 92 under `assets/cloudglass`; the sixteen blocks and their recipes/loot/lang are the whole carried set (no panes), as `FINDINGS.md` records (upstream sets `instrument(NoteBlockInstrument.HAT)`).
- Declarations carry no instrument: `ports/cloudglass/data/cloudglass/horizon/block/` has **16** files and `grep -l instrument` finds **0**.

**The pin-gated instrument/map/tab rows, re-gated at `7ec3f5b` (exact symbols; evidence `../_shared/evidence/cloudglass-topup/regate-7ec3f5b-slice38.txt`).**

- **Note-block state instrument**: `ports/_shared/pins/horizon-7ec3f5b/crates/horizon-mod-package/src/content.rs:131` `pub struct BlockProperties` - line 130 `#[serde(deny_unknown_fields)]`, 13 fields (hardness, explosion_resistance, light, dynamic_light, requires_tool, friction, map_color, sounds, random_ticks, render_shape, push_reaction, occludes, destroy_overlay), `grep -ci instrument` = **0**: no content field overrides the template-derived instrument, and a declaration carrying `"instrument"` would be **refused**, not ignored. `crates/horizon-mod-vocab/src/hooks/note_block_play.rs:25` `instrument: &mut NoteInstrument` is the **played sound**, not the state. `crates/horizon-mod-vocab/src/hooks/native_note_block_change.rs` - `contract = "cancel"` (:11), `out = "cancel"` (:12), `cancellable = true` (:14); it documents `context` and a settable `new_note` - it can change the note, never the instrument. `crates/horizon-world/src/level/shapes.rs:1242` `note_block_instrument` reads `facts(above_state/below_state).instrument` (:1244/:1248) and writes the note block's `instrument` state property - the state display is the facts row of the block above/below. `grep -rn 'fn .*instrument' crates/horizon-mod-vocab/src` -> **none (exit 1)**: no `BlockPart` method answers instrument. Verdict: **`blocked(content-schema)`** - unchanged.
- **Map colour (visual)** (Gaps 5): `crates/horizon-mod-vocab/src/host/block_states.rs:158` `block_state_map_color` exists as a host read, but `horizon-ctl` has no map-colour readout: `crates/horizon-client/src/game/runtime/blockctl.rs` replies with the state text only for `setblock` (:107) and `getblock` (:131), and `fill` (:126) returns `{"ok": true, "count": N}` - no reply carries a map colour (`grep -ci map_color` = 0). Verdict: **`blocked(no-ctl-map-readout)`** - unchanged; the declaration data is carried and unit-pinned.
- **Creative-tab order** (Gaps 6): `crates/horizon-mod-vocab/src/hooks/build_creative_mode_tab_contents.rs:18-19` - `contract = "collect"`, `out = "items"`: the hook adds stacks to **existing** tabs (`minecraft:ingredients` or another mod's `<mod id>:<name>`); it cannot create a tab or reorder the tab list. Verdict: **`blocked(content-tab-order)`** - unchanged.
- **Beacon beam tint / note played sound**: landed in Slice 4 (`support.rs` sets `NoteInstrument::Hat`; `beacon_color_multiplier` part; `runtime.rs` 12 tests) - no work.

**Pin watch (read-only; informs the next ruling, changes nothing here).** `check-pin-updates.py` (completed this pass within its timeout) -> `PIN MOVED: 2322 commit(s) ahead` (`horizon pin 7ec3f5b46c2c` -> `latest 915523e576ff`; `mixins pin e59da9094f0c` -> `latest 4b21053b4915`), `PIN_CHECK_EXIT:2` (the tool's contract exit for a moved pin), with its own warnings `hook/worldgen files changed - run the repin audit before dispatching` and `hooks/helpers: not measurable (no native-hooks.json at one end)`; cross-checked directly: `gh api repos/horizon-rust/horizon/commits/main` -> `915523e576ff6f5befbaf9d29082afa27caa98d1`, `compare/7ec3f5b46c2c...915523e576ff` -> `ahead_by 2322, behind_by 0`. The tip moved 1 commit since Slice 37 (`5dc6067adcc3` -> `915523e576ff`) and still carries `BlockProperties.instrument` (`content.rs:203-205`, `Option<NoteInstrument>`, serde `SCREAMING_SNAKE_CASE` at `:222` behind `deserialize_note_instrument` at `:319`, so the declaration spelling at the tip is `"HAT"`, not the dispatch's `"hat"` - re-verify at an adopted pin). Evidence: `../_shared/evidence/cloudglass-topup/tip-915523e576ff-instrument-slice38.txt` (and the older tip files). Adoption is a **pin move** (owner ruling + repin audit), which this dispatch does not carry; the 2026-12-22 assessment recommends the latest SDK cut `c666da0`, not main tip, and records `BlockProperties.instrument` among the families it clears.

**Coverage (no row changed from Slice 37).**

| row | pin surface at `7ec3f5b` | verdict |
|---|---|---|
| note-block state instrument | `BlockProperties` has no `instrument`; `note_block_change` sets `new_note`/cancel only | `blocked(content-schema)` - unchanged |
| note-block played sound | `note_block_play` mutable `NoteInstrument`; the hook sets Hat | landed (Slice 4), no work |
| beacon beam tint | `BlockPart::beacon_color_multiplier` | landed (Slice 4), no work |
| map colour (visual) | host read exists, no `horizon-ctl` map readout | `blocked(no-ctl-map-readout)` - unchanged |
| creative-tab order | `build_creative_mode_tab_contents` adds stacks only | `blocked(content-tab-order)` - unchanged |

**Runs (adopted standing run, no new dispatch).** Run **49686291110** on `test/github-actions-cloudglass` (re-verified this pass: `gh run view 49686291110 -R AdLf0208/cloud_glass --json status,conclusion,headBranch,headSha,createdAt,workflowName` -> `completed`/`success`, `test-pipeline`, branch `test/github-actions-cloudglass`, head sha `d240b75d3781c7e4c8eb4f5f8c415f028b5361fa`, created 2026-12-16T00:44:51Z), `ROUTE_DECISION backend=github kind=full` (`ROUTE_RATIONALE=forced by GHSLICE_BACKEND=github`): fmt `EXIT:0`, clippy `EXIT:0` (0 warnings), unit **12 passed** `EXIT:0`, package build `EXIT:0`, e2e **PASS + `EXIT:0`**, inverted SELFTEST **FAIL + `EXIT:1`** (`FAIL: selftest: white cloud glass dropped 1, expected nothing (must FAIL)`). Its e2e PASS line records `instrument=harp,note=1` over orange cloud glass (stone control `basedrum`), the eye overlay at orange distance 150.8 vs off 219.5, and the beacon beam red-blue 57.7 vs vanilla glass -12.7 / air -11.9. No red/green pair was run: no product byte changed, so there is no red run and no new green run id - re-running identical bytes would redo verified work.

**Package.** Unchanged and delivered: **62,342 B**, SHA-256 `8b21c75aa48eaf5dd76f8948758ca5cfe48c53d43315026e1b3c4e6ce3dbc9e8`, version 0.2.3, `native-1/7ec3f5b…/e59da909…`. No rebuild (two-build byte-identity was proven in Slice 4; the bytes are identical now).

**Harness pre-edit inspection (owner ruling 2026-12-19).** `ports/cloudglass/tools/e2e.sh` already captures in the default leg: `--offscreen` at line 125, `ctl screenshot` at 483 (tint) and 560 (beacon), `SHOT_DIR` copies at 525-527 and 576. Nothing was added or edited because no in-game leg ran this slice.

**Final gates on the unchanged bytes (all exit 0).**

| gate | result |
|---|---|
| `check-slice.py cloudglass --strict --shots` | `ok cloudglass: pin, ladder, both verdicts, notes, shots`; `problems=0` |
| `check-e2e-logs.py cloudglass --strict --shots` | `logs=10 ok=10 missing-exit=0 bad-exit=0 shot-problems=0` |
| `verify-sdk-package.py cloudglass` | `1/1 package(s) verified` |
| `check-skills.py --notes ports/cloudglass --strict` | PASS |
| `check-skills.py --vision`/`--ci` on this section | PASS |

Visual: headless (pin-gated evidence-only slice: no in-game leg ran - the pin has no `instrument` field and no product byte could change; the harness supports `--offscreen`/`ctl screenshot`/`SHOT_DIR` (tools/e2e.sh:125,483,525-527,560,576) but frames cannot be produced without a new run of identical bytes, and the standing run 49686291110's frames were verified and deleted in Slice 4), no frames, no visual claim

CI: backend=github (adopted standing run 49686291110; ROUTE_DECISION backend=github kind=full run=49686291110; ROUTE_RATIONALE=forced by GHSLICE_BACKEND=github); single backend: no other backend tried

Skills: superpowers/using-superpowers,writing-plans,verification-before-completion; BeautifulRust/rust-best-practices (loaded; no Rust change)

### Next slice (proposal)

The note-block *state* display stays `blocked(content-schema)` until a **pin move** (owner ruling + repin audit) - the 2026-12-22 assessment recommends `c666da0`, where `BlockProperties` gains `instrument`. Once the pin is adopted, the display-only slice is: add the instrument field to the sixteen declarations (`data/cloudglass/horizon/block/*.json`, exact key/value spelling re-verified at that pin - the tip's serde spelling is `"HAT"`), bump 0.2.3 -> 0.2.4, rebuild hosted, and assert in game that after a tune-click on a note block placed on `cloudglass:orange_cloud_glass`, the interact reply's `.block.state` reads `minecraft:note_block[instrument=hat,note=1,powered=false]` (today `instrument=harp,note=1`) while the stone control stays `instrument=basedrum,note=1`, and keep the played-hat phase green. Fix the packed README's stale 0.2.2 Contents row in the same rebuild. Tier `data`; otherwise the port is complete.

## Slice 39 - top-up re-gate at `7ec3f5b` (2026-12-22): pin-gated instrument/map/tab rows unchanged, no version

**Gate (first, before any edit).** The dispatch is the next re-gate pass after Slice 38: re-run the pin-gated instrument/map/tab checks at the campaign pin and record a new slice section; no product change is expected. The campaign pin is still **`7ec3f5b`** (`AGENTS.md` campaign pin, `ARCHITECTURE.md` §5); the 2026-12-22 repin assessment (`var/migration/repin-assessment-20261222.md`) recommends SDK cut `c666da0` but leaves adoption to an owner ruling, and no such ruling exists in the tree (`var/autopilot/NEXT.md` still names `7ec3f5b`), so no pin move is licensed in this slice.

- Live-owner check: `opencode api GET /api/session/active` joined with `/api/session?limit=500` titles - 55 active sessions; the only active cloudglass-titled session is this dispatch (`ses_d62ea5facffebvq4CQGNqzeuE5`, "cloudglass topup slice"); no other live writer owns `ports/cloudglass`.
- Licence: `licence-gate.py cloudglass` -> `cloudglass: MIT  status=ported -> dispatchable`, `LICENCE_EXIT:0` (MIT, rank 0).
- Dispatch: `dispatch-gate.py cloudglass` -> `cloudglass: licence -> MIT: ok` / `cloudglass: registry -> OURS on main (status=ported): publish an Update, never an Add`, `DISPATCH_EXIT:0`; `precheck-mod.py cloudglass` -> `PRECHECK_EXIT:3` (already ported - continuation only).
- Registry / PR state: `mods/cloudglass.toml` on `horizon-rust/horizon-mods` `main` (head `2697d7ab53b0d5826d2ef4c4f89cbceab2dc1d6c` this pass) heads at **0.2.3** (ours, `kind = "native-mod"`, `name = "Cloud Glass"`, `owners = ["AdLf0208"]`, `source = https://github.com/AdLf0208/cloud_glass`; version list 0.2.3/0.2.0/0.2.1/0.2.2 read via `gh api contents`); `gh pr list -R horizon-rust/horizon-mods --state open --search cloudglass` -> `[]`; PR **#2446** `Update cloudglass 0.2.3` is **MERGED** (`gh pr view --json state,mergedAt,title`: 2026-12-16T01:32:56Z). Next patch 0.2.4 is unused; nothing bumps.
- Manifest / delivered package re-measured: `horizon-mod.toml` `version = "0.2.3"`, `[native] horizon = 7ec3f5b46c2cd06bff377e8080bffef3e7edff19`, `mixins = e59da9094f0c2fdda6c627fe9eff22dec6a906f0`; `cloudglass.hmod` **62,342 B**, SHA-256 `8b21c75aa48eaf5dd76f8948758ca5cfe48c53d43315026e1b3c4e6ce3dbc9e8`, **165 entries**, packed manifest 0.2.3 with the same pins (matches the brief's gate). The packed `README.md` Contents row still says 0.2.2 (line 56) and "10 tests" (line 58; stale text, no behaviour, corrected by the next product rebuild).
- Jar census re-derived: `CloudGlass-1.21.1-1.1.0.jar` (`ports/_shared/licence-cache/`, 83,371 B) -> **208 files**, 92 under `assets/cloudglass`; the sixteen blocks and their recipes/loot/lang are the whole carried set (no panes), as `FINDINGS.md` records (upstream sets `instrument(NoteBlockInstrument.HAT)`, `FINDINGS.md:56`).
- Declarations carry no instrument: `ports/cloudglass/data/cloudglass/horizon/block/` has **16** files and `grep -l instrument` finds **0**.

**The pin-gated instrument/map/tab rows, re-gated at `7ec3f5b` (exact symbols; evidence `../_shared/evidence/cloudglass-topup/regate-7ec3f5b-slice39.txt`).**

- **Note-block state instrument**: `ports/_shared/pins/horizon-7ec3f5b/crates/horizon-mod-package/src/content.rs:131` `pub struct BlockProperties` - line 130 `#[serde(deny_unknown_fields)]`, 13 fields (hardness, explosion_resistance, light, dynamic_light, requires_tool, friction, map_color, sounds, random_ticks, render_shape, push_reaction, occludes, destroy_overlay), `grep -ci instrument` = **0**: no content field overrides the template-derived instrument, and a declaration carrying `"instrument"` would be **refused**, not ignored. `crates/horizon-mod-vocab/src/hooks/note_block_play.rs:25` `instrument: &mut NoteInstrument` is the **played sound**, not the state. `crates/horizon-mod-vocab/src/hooks/native_note_block_change.rs` - `contract = "cancel"` (:11), `out = "cancel"` (:12), `cancellable = true` (:14); it documents `context` and a settable `new_note` - it can change the note, never the instrument. `crates/horizon-world/src/level/shapes.rs:1242` `note_block_instrument` reads `facts(above_state/below_state).instrument` (:1244/:1248) and writes the note block's `instrument` state property - the state display is the facts row of the block above/below. `grep -rn 'fn .*instrument' crates/horizon-mod-vocab/src` -> **none (exit 1)**: no `BlockPart` method answers instrument. Verdict: **`blocked(content-schema)`** - unchanged.
- **Map colour (visual)** (Gaps 5): `crates/horizon-mod-vocab/src/host/block_states.rs:158` `block_state_map_color` exists as a host read, but `horizon-ctl` has no map-colour readout: `crates/horizon-client/src/game/runtime/blockctl.rs` replies with the state text only for `setblock` (:107) and `getblock` (:131), and `fill` (:126) returns `{"ok": true, "count": N}` - no reply carries a map colour (`grep -ci map_color` = 0). Verdict: **`blocked(no-ctl-map-readout)`** - unchanged; the declaration data is carried and unit-pinned.
- **Creative-tab order** (Gaps 6): `crates/horizon-mod-vocab/src/hooks/build_creative_mode_tab_contents.rs:18-19` - `contract = "collect"`, `out = "items"`: the hook adds stacks to **existing** tabs (`minecraft:ingredients` or another mod's `<mod id>:<name>`); it cannot create a tab or reorder the tab list. Verdict: **`blocked(content-tab-order)`** - unchanged.
- **Beacon beam tint / note played sound**: landed in Slice 4 (`support.rs` sets `NoteInstrument::Hat`; `beacon_color_multiplier` part; `runtime.rs` 12 tests) - no work.

**Pin watch (read-only; informs the next ruling, changes nothing here).** `check-pin-updates.py` timed out on the network this pass (160 s, `PIN_CHECK_EXIT:124`), so the reading is direct: `gh api repos/horizon-rust/horizon/commits/main` -> `b9bd1bf6f2837d2c29c84b6c38b9c8f63e71ecc6` (mixins `4b21053b4915`), `gh api repos/horizon-rust/horizon/compare/7ec3f5b46c2c...b9bd1bf6f283` -> `ahead_by 2343, behind_by 0`. The tip moved 21 commits since Slice 38 (`915523e576ff` -> `b9bd1bf6f283`) and still carries `BlockProperties.instrument` (`content.rs:204-205`, `Option<NoteInstrument>` via `deserialize_note_instrument` at `:319`; `NoteInstrument` is serde `SCREAMING_SNAKE_CASE` at `:222`, so the declaration spelling at the tip is `"HAT"`, not the dispatch's `"hat"` - re-verify at an adopted pin). Evidence: `../_shared/evidence/cloudglass-topup/tip-b9bd1bf6-instrument-slice39.txt` (and the older tip files). Adoption is a **pin move** (owner ruling + repin audit), which this dispatch does not carry.

**Coverage (no row changed from Slice 38).**

| row | pin surface at `7ec3f5b` | verdict |
|---|---|---|
| note-block state instrument | `BlockProperties` has no `instrument`; `note_block_change` sets `new_note`/cancel only | `blocked(content-schema)` - unchanged |
| note-block played sound | `note_block_play` mutable `NoteInstrument`; the hook sets Hat | landed (Slice 4), no work |
| beacon beam tint | `BlockPart::beacon_color_multiplier` | landed (Slice 4), no work |
| map colour (visual) | host read exists, no `horizon-ctl` map readout | `blocked(no-ctl-map-readout)` - unchanged |
| creative-tab order | `build_creative_mode_tab_contents` adds stacks only | `blocked(content-tab-order)` - unchanged |

**Runs (adopted standing run, no new dispatch).** Run **49686291110** on `test/github-actions-cloudglass` (re-verified this pass: `gh run view 49686291110 -R AdLf0208/cloud_glass --json status,conclusion,headBranch,headSha,createdAt,workflowName` -> `completed`/`success`, `test-pipeline`, branch `test/github-actions-cloudglass`, head sha `d240b75d3781c7e4c8eb4f5f8c415f028b5361fa`, created 2026-12-16T00:44:51Z), `ROUTE_DECISION backend=github kind=full` (`route-decision.txt`: `ROUTE_RATIONALE=forced by GHSLICE_BACKEND=github`): fmt `EXIT:0`, clippy `EXIT:0` (0 warnings), unit **12 passed** `EXIT:0`, package build `EXIT:0`, e2e **PASS + `EXIT:0`**, inverted SELFTEST **FAIL + `EXIT:1`** (`FAIL: selftest: white cloud glass dropped 1, expected nothing (must FAIL)`). Its e2e PASS line records `instrument=harp,note=1` over orange cloud glass (stone control `basedrum`), the eye overlay at orange distance 150.8 vs off 219.5, and the beacon beam red-blue 57.7 vs vanilla glass -12.7 / air -11.9. No red/green pair was run: no product byte changed, so there is no red run and no new green run id - re-running identical bytes would redo verified work.

**Package.** Unchanged and delivered: **62,342 B**, SHA-256 `8b21c75aa48eaf5dd76f8948758ca5cfe48c53d43315026e1b3c4e6ce3dbc9e8`, version 0.2.3, `native-1/7ec3f5b…/e59da909…`. No rebuild (two-build byte-identity was proven in Slice 4; the bytes are identical now).

**Harness pre-edit inspection (owner ruling 2026-12-19).** `ports/cloudglass/tools/e2e.sh` already captures in the default leg: `--offscreen` at line 125, `ctl screenshot` at 483 (tint) and 560 (beacon), `SHOT_DIR` copies at 525-527 and 576. Nothing was added or edited because no in-game leg ran this slice.

**Final gates on the unchanged bytes (all exit 0).**

| gate | result |
|---|---|
| `check-slice.py cloudglass --strict --shots` | `ok cloudglass: pin, ladder, both verdicts, notes, shots`; `problems=0` |
| `check-e2e-logs.py cloudglass --strict --shots` | `logs=10 ok=10 missing-exit=0 bad-exit=0 shot-problems=0` |
| `check-skills.py --notes ports/cloudglass --strict` | PASS |
| `check-skills.py --vision`/`--ci` on this section | PASS |
| `verify-sdk-package.py cloudglass` | `1/1 package(s) verified` |

Visual: headless (pin-gated evidence-only slice: no in-game leg ran - the pin has no `instrument` field and no product byte could change; the harness supports `--offscreen`/`ctl screenshot`/`SHOT_DIR` (tools/e2e.sh:125,483,525-527,560,576) but frames cannot be produced without a new run of identical bytes, and the standing run 49686291110's frames were verified and deleted in Slice 4), no frames, no visual claim

CI: backend=github (adopted standing run 49686291110; ROUTE_DECISION backend=github kind=full run=49686291110; ROUTE_RATIONALE=forced by GHSLICE_BACKEND=github); single backend: no other backend tried

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices (loaded; no Rust change)

### Next slice (proposal)

The note-block *state* display stays `blocked(content-schema)` until a **pin move** (owner ruling + repin audit) - the 2026-12-22 assessment recommends `c666da0`, where `BlockProperties` gains `instrument`. Once the pin is adopted, the display-only slice is: add the instrument field to the sixteen declarations (`data/cloudglass/horizon/block/*.json`, exact key/value spelling re-verified at that pin - the tip's serde spelling is `"HAT"`), bump 0.2.3 -> 0.2.4, rebuild hosted, and assert in game that after a tune-click on a note block placed on `cloudglass:orange_cloud_glass`, the interact reply's `.block.state` reads `minecraft:note_block[instrument=hat,note=1,powered=false]` (today `instrument=harp,note=1`) while the stone control stays `instrument=basedrum,note=1`, and keep the played-hat phase green. Fix the packed README's stale 0.2.2 Contents row in the same rebuild. Tier `data`; otherwise the port is complete.

## Slice 40 - top-up re-gate at `7ec3f5b` (2026-12-22): pin-gated instrument/map/tab rows unchanged, no version

**Gate (first, before any edit).** The dispatch is the next re-gate pass after Slice 39: re-run the pin-gated instrument/map/tab checks at the campaign pin and record a new slice section; no product change is expected. The campaign pin is still **`7ec3f5b`** (`AGENTS.md` campaign pin, `ARCHITECTURE.md` §5); the 2026-12-22 repin assessment (`var/migration/repin-assessment-20261222.md`) recommends SDK cut `c666da0` but leaves adoption to an owner ruling, and no such ruling exists in the tree (`var/autopilot/NEXT.md` still names `7ec3f5b`), so no pin move is licensed in this slice.

- Live-owner check: `opencode api GET /api/session/active` joined with `/api/session?limit=500` titles - 52 active sessions; the only active cloudglass-titled session is this dispatch (`ses_d62d6270fffetVknI1ak9OdqS8`, "cloudglass topup slice"); no other live writer owns `ports/cloudglass`.
- Licence: `licence-gate.py cloudglass` -> `cloudglass: MIT  status=ported -> dispatchable`, `LICENCE_EXIT:0` (MIT, rank 0).
- Dispatch: `dispatch-gate.py cloudglass` -> `cloudglass: licence -> MIT: ok` / `cloudglass: registry -> OURS on main (status=ported): publish an Update, never an Add`, `DISPATCH_EXIT:0`; `precheck-mod.py cloudglass` -> `PRECHECK_EXIT:3` (already ported - continuation only).
- Registry / PR state: `mods/cloudglass.toml` on `horizon-rust/horizon-mods` `main` (head `425252cb27f602ac1dd994aa6e85395e482e1713` this pass) heads at **0.2.3** (ours, `kind = "native-mod"`, `name = "Cloud Glass"`, `owners = ["AdLf0208"]`, `source = https://github.com/AdLf0208/cloud_glass`; version list 0.2.3/0.2.0/0.2.1/0.2.2 read via `gh api contents`); `gh pr list -R horizon-rust/horizon-mods --state open --search cloudglass` -> `[]`; PR **#2446** `Update cloudglass 0.2.3` is **MERGED** (`gh pr view --json state,mergedAt,title`: 2026-12-16T01:32:56Z). Next patch 0.2.4 is unused; nothing bumps.
- Manifest / delivered package re-measured: `horizon-mod.toml` `version = "0.2.3"`, `[native] horizon = 7ec3f5b46c2cd06bff377e8080bffef3e7edff19`, `mixins = e59da9094f0c2fdda6c627fe9eff22dec6a906f0`; `cloudglass.hmod` **62,342 B**, SHA-256 `8b21c75aa48eaf5dd76f8948758ca5cfe48c53d43315026e1b3c4e6ce3dbc9e8`, **165 entries**, packed manifest 0.2.3 with the same pins (matches the brief's gate). The packed `README.md` Contents row still says 0.2.2 (line 56) and "10 tests" (line 58; stale text, no behaviour, corrected by the next product rebuild).
- Jar census re-derived: `CloudGlass-1.21.1-1.1.0.jar` (`ports/_shared/licence-cache/`, 83,371 B) -> **208 files**, 92 under `assets/cloudglass`; the sixteen blocks and their recipes/loot/lang are the whole carried set (no panes), as `FINDINGS.md` records (upstream sets `instrument(NoteBlockInstrument.HAT)`, `FINDINGS.md:56`).
- Declarations carry no instrument: `ports/cloudglass/data/cloudglass/horizon/block/` has **16** files and `grep -l instrument` finds **0**.

**The pin-gated instrument/map/tab rows, re-gated at `7ec3f5b` (exact symbols; evidence `../_shared/evidence/cloudglass-topup/regate-7ec3f5b-slice40.txt`).**

- **Note-block state instrument**: `ports/_shared/pins/horizon-7ec3f5b/crates/horizon-mod-package/src/content.rs:131` `pub struct BlockProperties` - line 130 `#[serde(deny_unknown_fields)]`, 13 fields (hardness, explosion_resistance, light, dynamic_light, requires_tool, friction, map_color, sounds, random_ticks, render_shape, push_reaction, occludes, destroy_overlay), `grep -ci instrument` = **0**: no content field overrides the template-derived instrument, and a declaration carrying `"instrument"` would be **refused**, not ignored. `crates/horizon-mod-vocab/src/hooks/note_block_play.rs:25` `instrument: &mut NoteInstrument` is the **played sound**, not the state. `crates/horizon-mod-vocab/src/hooks/native_note_block_change.rs` - `contract = "cancel"` (:11), `out = "cancel"` (:12), `cancellable = true` (:14); it documents `context` and a settable `new_note` - it can change the note, never the instrument. `crates/horizon-world/src/level/shapes.rs:1242` `note_block_instrument` reads `facts(above_state/below_state).instrument` (:1244/:1248) and writes the note block's `instrument` state property - the state display is the facts row of the block above/below. `grep -rn 'fn .*instrument' crates/horizon-mod-vocab/src` -> **none (exit 1)**: no `BlockPart` method answers instrument. Verdict: **`blocked(content-schema)`** - unchanged.
- **Map colour (visual)** (Gaps 5): `crates/horizon-mod-vocab/src/host/block_states.rs:158` `block_state_map_color` exists as a host read, but `horizon-ctl` has no map-colour readout: `crates/horizon-client/src/game/runtime/blockctl.rs` replies with the state text only for `setblock` (:107) and `getblock` (:131), and `fill` (:126) returns `{"ok": true, "count": N}` - no reply carries a map colour (`grep -ci map_color` = 0). Verdict: **`blocked(no-ctl-map-readout)`** - unchanged; the declaration data is carried and unit-pinned.
- **Creative-tab order** (Gaps 6): `crates/horizon-mod-vocab/src/hooks/build_creative_mode_tab_contents.rs:18-19` - `contract = "collect"`, `out = "items"`: the hook adds stacks to **existing** tabs (`minecraft:ingredients` or another mod's `<mod id>:<name>`); it cannot create a tab or reorder the tab list. Verdict: **`blocked(content-tab-order)`** - unchanged.
- **Beacon beam tint / note played sound**: landed in Slice 4 (`support.rs` sets `NoteInstrument::Hat`; `beacon_color_multiplier` part; `runtime.rs` 12 tests) - no work.

**Pin watch (read-only; informs the next ruling, changes nothing here).** `check-pin-updates.py` timed out on the network this pass (200 s, `PIN_CHECK_EXIT:124`), so the reading is direct: `gh api repos/horizon-rust/horizon/commits/main` -> `9ea3654cd1fc39859c780332ae3423782fe2a14e` (mixins `4b21053b4915`), `gh api repos/horizon-rust/horizon/compare/7ec3f5b46c2c...9ea3654cd1fc` -> `ahead_by 2373, behind_by 0`. The tip still carries `BlockProperties.instrument` (`content.rs:204-205`, `Option<NoteInstrument>` via `deserialize_note_instrument` at `:319`; `NoteInstrument` is serde `SCREAMING_SNAKE_CASE` at `:222`, so the declaration spelling at the tip is `"HAT"`, not the dispatch's `"hat"` - re-verify at an adopted pin). Evidence: `../_shared/evidence/cloudglass-topup/tip-9ea3654cd1fc-instrument-slice40.txt` (and the older tip files). Adoption is a **pin move** (owner ruling + repin audit), which this dispatch does not carry.

**Coverage (no row changed from Slice 39).**

| row | pin surface at `7ec3f5b` | verdict |
|---|---|---|
| note-block state instrument | `BlockProperties` has no `instrument`; `note_block_change` sets `new_note`/cancel only | `blocked(content-schema)` - unchanged |
| note-block played sound | `note_block_play` mutable `NoteInstrument`; the hook sets Hat | landed (Slice 4), no work |
| beacon beam tint | `BlockPart::beacon_color_multiplier` | landed (Slice 4), no work |
| map colour (visual) | host read exists, no `horizon-ctl` map readout | `blocked(no-ctl-map-readout)` - unchanged |
| creative-tab order | `build_creative_mode_tab_contents` adds stacks only | `blocked(content-tab-order)` - unchanged |

**Runs (adopted standing run, no new dispatch).** Run **49686291110** on `test/github-actions-cloudglass` (re-verified this pass: `gh run view 49686291110 -R AdLf0208/cloud_glass --json status,conclusion,headBranch,headSha,createdAt,workflowName` -> `completed`/`success`, `test-pipeline`, branch `test/github-actions-cloudglass`, head sha `d240b75d3781c7e4c8eb4f5f8c415f028b5361fa`, created 2026-12-16T00:44:51Z), `ROUTE_DECISION backend=github kind=full` (`route-decision.txt`: `ROUTE_RATIONALE=forced by GHSLICE_BACKEND=github`): fmt `EXIT:0`, clippy `EXIT:0` (0 warnings), unit **12 passed** `EXIT:0`, package build `EXIT:0`, e2e **PASS + `EXIT:0`**, inverted SELFTEST **FAIL + `EXIT:1`** (`FAIL: selftest: white cloud glass dropped 1, expected nothing (must FAIL)`). Its e2e PASS line records `instrument=harp,note=1` over orange cloud glass (stone control `basedrum`), the eye overlay at orange distance 150.8 vs off 219.5, and the beacon beam red-blue 57.7 vs vanilla glass -12.7 / air -11.9. No red/green pair was run: no product byte changed, so there is no red run and no new green run id - re-running identical bytes would redo verified work.

**Package.** Unchanged and delivered: **62,342 B**, SHA-256 `8b21c75aa48eaf5dd76f8948758ca5cfe48c53d43315026e1b3c4e6ce3dbc9e8`, version 0.2.3, `native-1/7ec3f5b…/e59da909…`. No rebuild (two-build byte-identity was proven in Slice 4; the bytes are identical now).

**Harness pre-edit inspection (owner ruling 2026-12-19).** `ports/cloudglass/tools/e2e.sh` already captures in the default leg: `--offscreen` at line 125, `ctl screenshot` at 483 (tint) and 560 (beacon), `SHOT_DIR` copies at 525-527 and 576. Nothing was added or edited because no in-game leg ran this slice.

**Final gates on the unchanged bytes (all exit 0).**

| gate | result |
|---|---|
| `check-slice.py cloudglass --strict --shots` | `ok cloudglass: pin, ladder, both verdicts, notes, shots`; `problems=0`, exit 0 |
| `check-e2e-logs.py cloudglass --strict --shots` | `logs=10 ok=10 missing-exit=0 bad-exit=0 shot-problems=0`, exit 0 |
| `check-skills.py --notes ports/cloudglass --strict` | `SKILLS GATE: PASS`, exit 0 |
| `check-skills.py --vision`/`--ci` on this section | both `SKILLS GATE: PASS`, exit 0 |
| `verify-sdk-package.py cloudglass` | `1/1 package(s) verified`, exit 0 (its log names are historical: `sdk-test.log` shows 10 tests and `fits-0a875da.log` the retired pin; the current runtime suite is 12 per Slice 4) |

Visual: headless (pin-gated evidence-only slice: no in-game leg ran - the pin has no `instrument` field and no product byte could change; the harness supports `--offscreen`/`ctl screenshot`/`SHOT_DIR` (tools/e2e.sh:125,483,525-527,560,576) but frames cannot be produced without a new run of identical bytes, and the standing run 49686291110's frames were verified and deleted in Slice 4), no frames, no visual claim

CI: backend=github (adopted standing run 49686291110; ROUTE_DECISION backend=github kind=full run=49686291110; ROUTE_RATIONALE=forced by GHSLICE_BACKEND=github); single backend: no other backend tried

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices (loaded; no Rust change)

### Next slice (proposal)

The note-block *state* display stays `blocked(content-schema)` until a **pin move** (owner ruling + repin audit) - the 2026-12-22 assessment recommends `c666da0`, where `BlockProperties` gains `instrument`. Once the pin is adopted, the display-only slice is: add the instrument field to the sixteen declarations (`data/cloudglass/horizon/block/*.json`, exact key/value spelling re-verified at that pin - the tip's serde spelling is `"HAT"`), bump 0.2.3 -> 0.2.4, rebuild hosted, and assert in game that after a tune-click on a note block placed on `cloudglass:orange_cloud_glass`, the interact reply's `.block.state` reads `minecraft:note_block[instrument=hat,note=1,powered=false]` (today `instrument=harp,note=1`) while the stone control stays `instrument=basedrum,note=1`, and keep the played-hat phase green. Fix the packed README's stale 0.2.2 Contents row in the same rebuild. Tier `data`; otherwise the port is complete.

## Slice 41 - top-up re-gate at `7ec3f5b` (2026-12-22): pin-gated instrument/map/tab rows unchanged, no version

**Gate (first, before any edit).** The dispatch is the next re-gate pass after Slice 40: re-run the pin-gated instrument/map/tab checks at the campaign pin and record a new slice section; no product change is expected. The campaign pin is still **`7ec3f5b`** (`AGENTS.md` campaign pin, `ARCHITECTURE.md` §5); the 2026-12-22 repin assessment (`var/migration/repin-assessment-20261222.md`) recommends SDK cut `c666da0` but leaves adoption to an owner ruling, and no such ruling exists in the tree (`var/autopilot/NEXT.md` still names `7ec3f5b`), so no pin move is licensed in this slice.

- Live-owner check: `opencode api GET /api/session/active` joined with `/api/session?limit=500` titles - 52 active sessions; the only active cloudglass-titled session is this dispatch (`ses_d62cc5f84ffewo0GSQWaQO68Jz`, "cloudglass topup slice"); no other live writer owns `ports/cloudglass`.
- Licence: `licence-gate.py cloudglass` -> `cloudglass: MIT  status=ported -> dispatchable`, `LICENCE_EXIT:0` (MIT, rank 0).
- Dispatch: `dispatch-gate.py cloudglass` -> `cloudglass: licence -> MIT: ok` / `cloudglass: registry -> OURS on main (status=ported): publish an Update, never an Add`, `DISPATCH_EXIT:0`; `precheck-mod.py cloudglass` -> `PRECHECK_EXIT:3` (already ported - continuation only).
- Registry / PR state: `mods/cloudglass.toml` on `horizon-rust/horizon-mods` `main` (head `6c040b607041505c4e51db7a39fa727c511ae574` this pass) heads at **0.2.3** (ours, `kind = "native-mod"`, `name = "Cloud Glass"`, `owners = ["AdLf0208"]`, `source = https://github.com/AdLf0208/cloud_glass`; version list 0.2.3/0.2.0/0.2.1/0.2.2 read via `gh api contents`); `gh pr list -R horizon-rust/horizon-mods --state open --search cloudglass --json number,title,state` -> `[]`; PR **#2446** `Update cloudglass 0.2.3` is **MERGED** (`gh pr view --json state,mergedAt,title`: 2026-12-16T01:32:56Z). Next patch 0.2.4 is unused; nothing bumps.
- Manifest / delivered package re-measured: `horizon-mod.toml` `version = "0.2.3"`, `[native] horizon = 7ec3f5b46c2cd06bff377e8080bffef3e7edff19`, `mixins = e59da9094f0c2fdda6c627fe9eff22dec6a906f0`; `cloudglass.hmod` **62,342 B**, SHA-256 `8b21c75aa48eaf5dd76f8948758ca5cfe48c53d43315026e1b3c4e6ce3dbc9e8`, **165 entries**, packed manifest 0.2.3 with the same pins (matches the brief's gate). The packed `README.md` Contents row still says 0.2.2 (line 56) and "10 tests" (line 58; stale text, no behaviour, corrected by the next product rebuild).
- Jar census re-derived: `CloudGlass-1.21.1-1.1.0.jar` (`ports/_shared/licence-cache/`, 83,371 B) -> **208 files**, 92 under `assets/cloudglass`; the sixteen blocks and their recipes/loot/lang are the whole carried set (no panes), as `FINDINGS.md` records (upstream sets `instrument(NoteBlockInstrument.HAT)`, `FINDINGS.md:56`).
- Declarations carry no instrument: `ports/cloudglass/data/cloudglass/horizon/block/` has **16** files and `grep -l instrument` finds **0**.

**The pin-gated instrument/map/tab rows, re-gated at `7ec3f5b` (exact symbols; evidence `../_shared/evidence/cloudglass-topup/regate-7ec3f5b-slice41.txt`).**

- **Note-block state instrument**: `ports/_shared/pins/horizon-7ec3f5b/crates/horizon-mod-package/src/content.rs:131` `pub struct BlockProperties` - line 130 `#[serde(deny_unknown_fields)]`, 13 fields (hardness, explosion_resistance, light, dynamic_light, requires_tool, friction, map_color, sounds, random_ticks, render_shape, push_reaction, occludes, destroy_overlay), `grep -ci instrument` = **0**: no content field overrides the template-derived instrument, and a declaration carrying `"instrument"` would be **refused**, not ignored. `crates/horizon-mod-vocab/src/hooks/note_block_play.rs:25` `instrument: &mut NoteInstrument` is the **played sound**, not the state. `crates/horizon-mod-vocab/src/hooks/native_note_block_change.rs` - `contract = "cancel"` (:11), `out = "cancel"` (:12), `cancellable = true` (:14); it documents `context` and a settable `new_note` - it can change the note, never the instrument. `crates/horizon-world/src/level/shapes.rs:1242` `note_block_instrument` reads `facts(above_state/below_state).instrument` (:1244/:1248) and writes the note block's `instrument` state property - the state display is the facts row of the block above/below. `grep -rn 'fn .*instrument' crates/horizon-mod-vocab/src` -> **none (exit 1)**: no `BlockPart` method answers instrument. Verdict: **`blocked(content-schema)`** - unchanged.
- **Map colour (visual)** (Gaps 5): `crates/horizon-mod-vocab/src/host/block_states.rs:158` `block_state_map_color` exists as a host read, but `horizon-ctl` has no map-colour readout: `crates/horizon-client/src/game/runtime/blockctl.rs` replies with the state text only for `setblock` (:107) and `getblock` (:131), and `fill` (:126) returns `{"ok": true, "count": N}` - no reply carries a map colour (`grep -ci map_color` = 0). Verdict: **`blocked(no-ctl-map-readout)`** - unchanged; the declaration data is carried and unit-pinned.
- **Creative-tab order** (Gaps 6): `crates/horizon-mod-vocab/src/hooks/build_creative_mode_tab_contents.rs:18-19` - `contract = "collect"`, `out = "items"`: the hook adds stacks to **existing** tabs (`minecraft:ingredients` or another mod's `<mod id>:<name>`); it cannot create a tab or reorder the tab list. Verdict: **`blocked(content-tab-order)`** - unchanged.
- **Beacon beam tint / note played sound**: landed in Slice 4 (`support.rs` sets `NoteInstrument::Hat`; `beacon_color_multiplier` part; `runtime.rs` 12 tests) - no work.

**Pin watch (read-only; informs the next ruling, changes nothing here).** `gh api repos/horizon-rust/horizon/commits/main` -> `2f4abdc0a36b6c0612b4c2151015dece77f49b90` (mixins `4b21053b4915`), `gh api repos/horizon-rust/horizon/compare/7ec3f5b46c2c...2f4abdc0a36b` -> `ahead_by 2380, behind_by 0`. The tip still carries `BlockProperties.instrument` (`content.rs:204-205`, `Option<NoteInstrument>` via `deserialize_note_instrument` at `:319`; `NoteInstrument` is serde `SCREAMING_SNAKE_CASE` at `:222`, so the declaration spelling at the tip is `"HAT"`, not the dispatch's `"hat"` - re-verify at an adopted pin). Evidence: `../_shared/evidence/cloudglass-topup/tip-2f4abdc0a36-instrument-slice41.txt`. Adoption is a **pin move** (owner ruling + repin audit), which this dispatch does not carry.

**Coverage (no row changed from Slice 40).**

| row | pin surface at `7ec3f5b` | verdict |
|---|---|---|
| note-block state instrument | `BlockProperties` has no `instrument`; `note_block_change` sets `new_note`/cancel only | `blocked(content-schema)` - unchanged |
| note-block played sound | `note_block_play` mutable `NoteInstrument`; the hook sets Hat | landed (Slice 4), no work |
| beacon beam tint | `BlockPart::beacon_color_multiplier` | landed (Slice 4), no work |
| map colour (visual) | host read exists, no `horizon-ctl` map readout | `blocked(no-ctl-map-readout)` - unchanged |
| creative-tab order | `build_creative_mode_tab_contents` adds stacks only | `blocked(content-tab-order)` - unchanged |

**Runs (adopted standing run, no new dispatch).** Run **49686291110** on `test/github-actions-cloudglass` (re-verified this pass: `gh run view 49686291110 -R AdLf0208/cloud_glass --json status,conclusion,headBranch,headSha,createdAt,workflowName` -> `completed`/`success`, `test-pipeline`, branch `test/github-actions-cloudglass`, head sha `d240b75d3781c7e4c8eb4f5f8c415f028b5361fa`, created 2026-12-16T00:44:51Z), `ROUTE_DECISION backend=github kind=full` (`route-decision.txt`: `ROUTE_RATIONALE=forced by GHSLICE_BACKEND=github`): fmt `EXIT:0`, clippy `EXIT:0` (0 warnings), unit **12 passed** `EXIT:0`, package build `EXIT:0`, e2e **PASS + `EXIT:0`**, inverted SELFTEST **FAIL + `EXIT:1`** (`FAIL: selftest: white cloud glass dropped 1, expected nothing (must FAIL)`). Its e2e PASS line records `instrument=harp,note=1` over orange cloud glass (stone control `basedrum`), the eye overlay at orange distance 150.8 vs off 219.5, and the beacon beam red-blue 57.7 vs vanilla glass -12.7 / air -11.9. No red/green pair was run: no product byte changed, so there is no red run and no new green run id - re-running identical bytes would redo verified work.

**Package.** Unchanged and delivered: **62,342 B**, SHA-256 `8b21c75aa48eaf5dd76f8948758ca5cfe48c53d43315026e1b3c4e6ce3dbc9e8`, version 0.2.3, `native-1/7ec3f5b…/e59da909…`. No rebuild (two-build byte-identity was proven in Slice 4; the bytes are identical now).

**Harness pre-edit inspection (owner ruling 2026-12-19).** `ports/cloudglass/tools/e2e.sh` already captures in the default leg: `--offscreen` at line 125, `ctl screenshot` at 483 (tint) and 560 (beacon), `SHOT_DIR` copies at 525-527 and 576. Nothing was added or edited because no in-game leg ran this slice.

**Final gates on the unchanged bytes (all exit 0).**

| gate | result |
|---|---|
| `check-slice.py cloudglass --strict --shots` | `ok cloudglass: pin, ladder, both verdicts, notes, shots`; `problems=0`, exit 0 |
| `check-e2e-logs.py cloudglass --strict --shots` | `logs=10 ok=10 missing-exit=0 bad-exit=0 shot-problems=0`, exit 0 |
| `check-skills.py --notes ports/cloudglass --strict` | `SKILLS GATE: PASS`, exit 0 |
| `check-skills.py --vision`/`--ci` on this section | both `SKILLS GATE: PASS`, exit 0 |
| `verify-sdk-package.py cloudglass` | `1/1 package(s) verified`, exit 0 (its log names are historical: `sdk-test.log` shows 10 tests and `fits-0a875da.log` the retired pin; the current runtime suite is 12 per Slice 4) |

Visual: headless (pin-gated evidence-only slice: no in-game leg ran - the pin has no `instrument` field and no product byte could change; the harness supports `--offscreen`/`ctl screenshot`/`SHOT_DIR` (tools/e2e.sh:125,483,525-527,560,576) but frames cannot be produced without a new run of identical bytes, and the standing run 49686291110's frames were verified and deleted in Slice 4), no frames, no visual claim

CI: backend=github (adopted standing run 49686291110; ROUTE_DECISION backend=github kind=full run=49686291110; ROUTE_RATIONALE=forced by GHSLICE_BACKEND=github); single backend: no other backend tried

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices (loaded; no Rust change)

### Next slice (proposal)

The note-block *state* display stays `blocked(content-schema)` until a **pin move** (owner ruling + repin audit) - the 2026-12-22 assessment recommends `c666da0`, where `BlockProperties` gains `instrument`. Once the pin is adopted, the display-only slice is: add the instrument field to the sixteen declarations (`data/cloudglass/horizon/block/*.json`, exact key/value spelling re-verified at that pin - the tip's serde spelling is `"HAT"`), bump 0.2.3 -> 0.2.4, rebuild hosted, and assert in game that after a tune-click on a note block placed on `cloudglass:orange_cloud_glass`, the interact reply's `.block.state` reads `minecraft:note_block[instrument=hat,note=1,powered=false]` (today `instrument=harp,note=1`) while the stone control stays `instrument=basedrum,note=1`, and keep the played-hat phase green. Fix the packed README's stale 0.2.2 Contents row in the same rebuild. Tier `data`; otherwise the port is complete.

## Slice 42 - top-up re-gate at `7ec3f5b` (2026-12-22): pin-gated instrument/map/tab rows unchanged, no version

**Gate (first, before any edit).** The dispatch is the next re-gate pass after Slice 41: re-run the pin-gated instrument/map/tab checks at the campaign pin and record a new slice section; no product change is expected. The campaign pin is still **`7ec3f5b`** (`AGENTS.md` campaign pin, `ARCHITECTURE.md` §5); the 2026-12-22 repin assessment (`var/migration/repin-assessment-20261222.md`) recommends SDK cut `c666da0` but leaves adoption to an owner ruling, and no such ruling exists in the tree (`var/autopilot/NEXT.md` still names `7ec3f5b`), so no pin move is licensed in this slice.

- Live-owner check: `opencode api GET /api/session/active` joined with `/api/session?limit=500` titles - 57 active sessions; the only active cloudglass-titled session is this dispatch (`ses_d62c585b3ffekDM720MtidJmmK`, "cloudglass topup slice"); no other live writer owns `ports/cloudglass`.
- Licence: `licence-gate.py cloudglass` -> `cloudglass: MIT  status=ported -> dispatchable`, `LICENCE_EXIT:0` (MIT, rank 0).
- Dispatch: `dispatch-gate.py cloudglass` -> `cloudglass: licence -> MIT: ok` / `cloudglass: registry -> OURS on main (status=ported): publish an Update, never an Add`, `DISPATCH_EXIT:0`; `precheck-mod.py cloudglass` -> `PRECHECK_EXIT:3` (already ported - continuation only).
- Registry / PR state: `mods/cloudglass.toml` on `horizon-rust/horizon-mods` `main` (head `c4fb0f29e47010558606b6e8eead23cfa8c3687a` this pass) heads at **0.2.3** (ours, `kind = "native-mod"`, `name = "Cloud Glass"`, `owners = ["AdLf0208"]`, `source = https://github.com/AdLf0208/cloud_glass`; version list 0.2.3/0.2.0/0.2.1/0.2.2 read via `gh api contents`); `gh pr list -R horizon-rust/horizon-mods --state open --search cloudglass --json number,title,state` -> `[]`; PR **#2446** `Update cloudglass 0.2.3` is **MERGED** (`gh pr view --json state,mergedAt,title`: 2026-12-16T01:32:56Z). Next patch 0.2.4 is unused; nothing bumps.
- Manifest / delivered package re-measured: `horizon-mod.toml` `version = "0.2.3"`, `[native] horizon = 7ec3f5b46c2cd06bff377e8080bffef3e7edff19`, `mixins = e59da9094f0c2fdda6c627fe9eff22dec6a906f0`; `cloudglass.hmod` **62,342 B**, SHA-256 `8b21c75aa48eaf5dd76f8948758ca5cfe48c53d43315026e1b3c4e6ce3dbc9e8`, **165 entries**, packed manifest 0.2.3 with the same pins and `uses.json` `made_for: 7ec3f5b46c…` (matches the brief's gate). The packed `README.md` Contents row still says 0.2.2 (line 56) and "10 tests" (line 58; stale text, no behaviour, corrected by the next product rebuild).
- Jar census re-derived: `CloudGlass-1.21.1-1.1.0.jar` (`ports/_shared/licence-cache/`, 83,371 B) -> **208 files**, 92 under `assets/cloudglass`; the sixteen blocks and their recipes/loot/lang are the whole carried set (no panes), as `FINDINGS.md` records (upstream sets `instrument(NoteBlockInstrument.HAT)`, `FINDINGS.md:56`).
- Declarations carry no instrument: `ports/cloudglass/data/cloudglass/horizon/block/` has **16** files and `grep -l instrument` finds **0**.

**The pin-gated instrument/map/tab rows, re-gated at `7ec3f5b` (exact symbols; evidence `../_shared/evidence/cloudglass-topup/regate-7ec3f5b-slice42.txt`).**

- **Note-block state instrument**: `ports/_shared/pins/horizon-7ec3f5b/crates/horizon-mod-package/src/content.rs:131` `pub struct BlockProperties` - line 130 `#[serde(deny_unknown_fields)]`, 13 fields (hardness, explosion_resistance, light, dynamic_light, requires_tool, friction, map_color, sounds, random_ticks, render_shape, push_reaction, occludes, destroy_overlay), `grep -ci instrument` = **0**: no content field overrides the template-derived instrument, and a declaration carrying `"instrument"` would be **refused**, not ignored. `crates/horizon-mod-vocab/src/hooks/note_block_play.rs:25` `instrument: &mut NoteInstrument` is the **played sound**, not the state. `crates/horizon-mod-vocab/src/hooks/native_note_block_change.rs` - `contract = "cancel"` (:11), `out = "cancel"` (:12), `cancellable = true` (:14); it documents `context` and a settable `new_note` - it can change the note, never the instrument. `crates/horizon-world/src/level/shapes.rs:1242` `note_block_instrument` reads `facts(above_state/below_state).instrument` (:1244/:1248) and writes the note block's `instrument` state property - the state display is the facts row of the block above/below. `grep -rn 'fn .*instrument' crates/horizon-mod-vocab/src` -> **none (exit 1)**: no `BlockPart` method answers instrument. Verdict: **`blocked(content-schema)`** - unchanged.
- **Map colour (visual)** (Gaps 5): `crates/horizon-mod-vocab/src/host/block_states.rs:158` `block_state_map_color` exists as a host read, but `horizon-ctl` has no map-colour readout: `crates/horizon-client/src/game/runtime/blockctl.rs` replies with the state text only for `setblock` (:107) and `getblock` (:131), and `fill` returns a count - no reply carries a map colour (`grep -ci map_color` = 0). Verdict: **`blocked(no-ctl-map-readout)`** - unchanged; the declaration data is carried and unit-pinned.
- **Creative-tab order** (Gaps 6): `crates/horizon-mod-vocab/src/hooks/build_creative_mode_tab_contents.rs:18-19` - `contract = "collect"`, `out = "items"`: the hook adds stacks to **existing** tabs (`minecraft:ingredients` or another mod's `<mod id>:<name>`); it cannot create a tab or reorder the tab list. Verdict: **`blocked(content-tab-order)`** - unchanged.
- **Beacon beam tint / note played sound**: landed in Slice 4 (`support.rs` sets `NoteInstrument::Hat`; `beacon_color_multiplier` part; `runtime.rs` 12 tests) - no work.

**Pin watch (read-only; informs the next ruling, changes nothing here).** `gh api repos/horizon-rust/horizon/commits/main` -> `c4da5917c468c4a151335c330309c846441d2d71` (mixins `4b21053b4915`), `gh api repos/horizon-rust/horizon/compare/7ec3f5b46c2c...c4da5917c468` -> `ahead_by 2393, behind_by 0`; `check-pin-updates.py` (the network-bound run completed after the direct read) -> `PIN MOVED: 2388 commit(s) ahead` (`horizon latest c69d93b21bd5`, `mixins latest 4b21053b4915`), `PIN_CHECK_EXIT:2`, with its own warning `hook/worldgen files changed - run the repin audit before dispatching` and `hooks/helpers: not measurable (no native-hooks.json at one end)` - the tip moved between the two reads. The tip still carries `BlockProperties.instrument` (`content.rs:204-205`, `Option<NoteInstrument>` via `deserialize_note_instrument` at `:319`; `NoteInstrument` is serde `SCREAMING_SNAKE_CASE` at `:222`, so the declaration spelling at the tip is `"HAT"`, not the dispatch's `"hat"` - re-verify at an adopted pin). Evidence: `../_shared/evidence/cloudglass-topup/tip-c4da5917c468-instrument-slice42.txt`. Adoption is a **pin move** (owner ruling + repin audit), which this dispatch does not carry.

**Coverage (no row changed from Slice 41).**

| row | pin surface at `7ec3f5b` | verdict |
|---|---|---|
| note-block state instrument | `BlockProperties` has no `instrument`; `note_block_change` sets `new_note`/cancel only | `blocked(content-schema)` - unchanged |
| note-block played sound | `note_block_play` mutable `NoteInstrument`; the hook sets Hat | landed (Slice 4), no work |
| beacon beam tint | `BlockPart::beacon_color_multiplier` | landed (Slice 4), no work |
| map colour (visual) | host read exists, no `horizon-ctl` map readout | `blocked(no-ctl-map-readout)` - unchanged |
| creative-tab order | `build_creative_mode_tab_contents` adds stacks only | `blocked(content-tab-order)` - unchanged |

**Runs (adopted standing run, no new dispatch).** Run **49686291110** on `test/github-actions-cloudglass` (re-verified this pass: `gh run view 49686291110 -R AdLf0208/cloud_glass --json status,conclusion,headBranch,headSha,createdAt,workflowName` -> `completed`/`success`, `test-pipeline`, branch `test/github-actions-cloudglass`, head sha `d240b75d3781c7e4c8eb4f5f8c415f028b5361fa`, created 2026-12-16T00:44:51Z), `ROUTE_DECISION backend=github kind=full` (`route-decision.txt`: `ROUTE_RATIONALE=forced by GHSLICE_BACKEND=github`): fmt `EXIT:0`, clippy `EXIT:0` (0 warnings), unit **12 passed** `EXIT:0`, package build `EXIT:0`, e2e **PASS + `EXIT:0`**, inverted SELFTEST **FAIL + `EXIT:1`** (`FAIL: selftest: white cloud glass dropped 1, expected nothing (must FAIL)`). Its e2e PASS line records `instrument=harp,note=1` over orange cloud glass (stone control `basedrum`), the eye overlay at orange distance 150.8 vs off 219.5, and the beacon beam red-blue 57.7 vs vanilla glass -12.7 / air -11.9. No red/green pair was run: no product byte changed, so there is no red run and no new green run id - re-running identical bytes would redo verified work.

**Package.** Unchanged and delivered: **62,342 B**, SHA-256 `8b21c75aa48eaf5dd76f8948758ca5cfe48c53d43315026e1b3c4e6ce3dbc9e8`, version 0.2.3, `native-1/7ec3f5b…/e59da909…`. No rebuild (two-build byte-identity was proven in Slice 4; the bytes are identical now).

**Harness pre-edit inspection (owner ruling 2026-12-19).** `ports/cloudglass/tools/e2e.sh` already captures in the default leg: `--offscreen` at line 125, `ctl screenshot` at 483 (tint) and 560 (beacon), `SHOT_DIR` copies at 525-528 and 576. Nothing was added or edited because no in-game leg ran this slice.

**Final gates on the unchanged bytes (all exit 0).**

| gate | result |
|---|---|
| `check-slice.py cloudglass --strict --shots` | `ok cloudglass: pin, ladder, both verdicts, notes, shots`; `problems=0`, exit 0 |
| `check-e2e-logs.py cloudglass --strict --shots` | `logs=10 ok=10 missing-exit=0 bad-exit=0 shot-problems=0`, exit 0 |
| `check-skills.py --notes ports/cloudglass --strict` | `SKILLS GATE: PASS`, exit 0 |
| `check-skills.py --vision`/`--ci` on this section | both `SKILLS GATE: PASS`, exit 0 |
| `verify-sdk-package.py cloudglass` | `1/1 package(s) verified`, exit 0 (its log names are historical: `sdk-test.log` shows 10 tests and `fits-0a875da.log` the retired pin; the current runtime suite is 12 per Slice 4) |

Visual: headless (pin-gated evidence-only slice: no in-game leg ran - the pin has no `instrument` field and no product byte could change; the harness supports `--offscreen`/`ctl screenshot`/`SHOT_DIR` (tools/e2e.sh:125,483,525-528,560,576) but frames cannot be produced without a new run of identical bytes, and the standing run 49686291110's frames were verified and deleted in Slice 4), no frames, no visual claim

CI: backend=github (adopted standing run 49686291110; ROUTE_DECISION backend=github kind=full run=49686291110; ROUTE_RATIONALE=forced by GHSLICE_BACKEND=github); single backend: no other backend tried

Skills: superpowers/using-superpowers,writing-plans,verification-before-completion; BeautifulRust/rust-best-practices (loaded; no Rust change)

### Next slice (proposal)

The note-block *state* display stays `blocked(content-schema)` until a **pin move** (owner ruling + repin audit) - the 2026-12-22 assessment recommends `c666da0`, where `BlockProperties` gains `instrument`. Once the pin is adopted, the display-only slice is: add the instrument field to the sixteen declarations (`data/cloudglass/horizon/block/*.json`, exact key/value spelling re-verified at that pin - the tip's serde spelling is `"HAT"`), bump 0.2.3 -> 0.2.4, rebuild hosted, and assert in game that after a tune-click on a note block placed on `cloudglass:orange_cloud_glass`, the interact reply's `.block.state` reads `minecraft:note_block[instrument=hat,note=1,powered=false]` (today `instrument=harp,note=1`) while the stone control stays `instrument=basedrum,note=1`, and keep the played-hat phase green. Fix the packed README's stale 0.2.2 Contents row in the same rebuild. Tier `data`; otherwise the port is complete.

## Slice 43 - top-up re-gate at `7ec3f5b` (2026-12-22): pin-gated instrument/map/tab rows unchanged, no version

**Gate (first, before any edit).** The dispatch is the next re-gate pass after Slice 42: re-run the pin-gated instrument/map/tab checks at the campaign pin and record a new slice section; no product change is expected. The campaign pin is still **`7ec3f5b`** (`AGENTS.md` campaign pin, `ARCHITECTURE.md` §5); the 2026-12-22 repin assessment (`var/migration/repin-assessment-20261222.md`) recommends SDK cut `c666da0` but leaves adoption to an owner ruling, and no such ruling exists in the tree (`var/autopilot/NEXT.md` still names `7ec3f5b`), so no pin move is licensed in this slice.

- Live-owner check: `opencode api GET /api/session/active` joined with `/api/session?limit=500` titles - 64 active sessions; the only ACTIVE cloudglass-titled session is this dispatch (`ses_d62b10600ffe1d8mtUBhKlxiIC`, "cloudglass topup slice"); no other live writer owns `ports/cloudglass`.
- Licence: `licence-gate.py cloudglass` -> `cloudglass: MIT  status=ported -> dispatchable`, `LICENCE_EXIT:0` (MIT, rank 0).
- Dispatch: `dispatch-gate.py cloudglass` -> `cloudglass: licence -> MIT: ok` / `cloudglass: registry -> OURS on main (status=ported): publish an Update, never an Add`, `DISPATCH_EXIT:0`; `precheck-mod.py cloudglass` -> `PRECHECK_EXIT:3` (already ported - continuation only).
- Registry / PR state: `mods/cloudglass.toml` on `horizon-rust/horizon-mods` `main` (head `312c47040b301b75ccc39c359676674da1fdb710` this pass) heads at **0.2.3** (ours, `kind = "native-mod"`, `name = "Cloud Glass"`, `owners = ["AdLf0208"]`, `source = https://github.com/AdLf0208/cloud_glass`; version list 0.2.3/0.2.0/0.2.1/0.2.2 read via `gh api contents`); PR **#2446** `Update cloudglass 0.2.3` is **MERGED** (`gh pr view --json state,mergedAt,title`: 2026-12-16T01:32:56Z); `gh pr list -R horizon-rust/horizon-mods --state open --search cloudglass --json number,title,state` -> `[]`. Next patch 0.2.4 is unused; nothing bumps.
- Manifest / delivered package re-measured: `horizon-mod.toml` `version = "0.2.3"`, `[native] horizon = 7ec3f5b46c2cd06bff377e8080bffef3e7edff19`, `mixins = e59da9094f0c2fdda6c627fe9eff22dec6a906f0`; `cloudglass.hmod` **62,342 B**, SHA-256 `8b21c75aa48eaf5dd76f8948758ca5cfe48c53d43315026e1b3c4e6ce3dbc9e8`, **165 entries**, packed manifest 0.2.3 with the same pins (matches the brief's gate). The packed `README.md` Contents row still says 0.2.2 (line 56) and "10 tests" (line 58; stale text, no behaviour, corrected by the next product rebuild).
- Jar census re-derived: `CloudGlass-1.21.1-1.1.0.jar` (`ports/_shared/licence-cache/`, 83,371 B) -> **208 files**, 92 under `assets/cloudglass`; the sixteen blocks and their recipes/loot/lang are the whole carried set (no panes), as `FINDINGS.md` records (upstream sets `instrument(NoteBlockInstrument.HAT)`, `FINDINGS.md:56`).
- Declarations carry no instrument: `ports/cloudglass/data/cloudglass/horizon/block/` has **16** files and `grep -l instrument` finds **0**.

**The pin-gated instrument/map/tab rows, re-gated at `7ec3f5b` (exact symbols; evidence `../_shared/evidence/cloudglass-topup/regate-7ec3f5b-slice43.txt`).**

- **Note-block state instrument**: `ports/_shared/pins/horizon-7ec3f5b/crates/horizon-mod-package/src/content.rs:131` `pub struct BlockProperties` - line 130 `#[serde(deny_unknown_fields)]`, 13 fields (hardness, explosion_resistance, light, dynamic_light, requires_tool, friction, map_color, sounds, random_ticks, render_shape, push_reaction, occludes, destroy_overlay), `grep -ci instrument` = **0**: no content field overrides the template-derived instrument, and a declaration carrying `"instrument"` would be **refused**, not ignored. `crates/horizon-mod-vocab/src/hooks/note_block_play.rs:25` `instrument: &mut NoteInstrument` is the **played sound**, not the state. `crates/horizon-mod-vocab/src/hooks/native_note_block_change.rs` - `contract = "cancel"` (:11), `out = "cancel"` (:12), `cancellable = true` (:14); it documents `context` and a settable `new_note` - it can change the note, never the instrument. `crates/horizon-world/src/level/shapes.rs:1242` `note_block_instrument` reads `facts(above_state/below_state).instrument` (:1244/:1248) and writes the note block's `instrument` state property - the state display is the facts row of the block above/below. `grep -rn 'fn .*instrument' crates/horizon-mod-vocab/src` -> **none (exit 1)**: no `BlockPart` method answers instrument. Verdict: **`blocked(content-schema)`** - unchanged.
- **Map colour (visual)** (Gaps 5): `crates/horizon-mod-vocab/src/host/block_states.rs:158` `block_state_map_color` exists as a host read, but `horizon-ctl` has no map-colour readout: `crates/horizon-client/src/game/runtime/blockctl.rs` replies with the state text only for `setblock` (:107) and `getblock` (:131), and `fill` (:126) returns `{"ok": true, "count": N}` - no reply carries a map colour (`grep -ci map_color` = 0). Verdict: **`blocked(no-ctl-map-readout)`** - unchanged; the declaration data is carried and unit-pinned.
- **Creative-tab order** (Gaps 6): `crates/horizon-mod-vocab/src/hooks/build_creative_mode_tab_contents.rs:18-19` - `contract = "collect"`, `out = "items"`: the hook adds stacks to **existing** tabs (`minecraft:ingredients` or another mod's `<mod id>:<name>`); it cannot create a tab or reorder the tab list. Verdict: **`blocked(content-tab-order)`** - unchanged.
- **Beacon beam tint / note played sound**: landed in Slice 4 (`support.rs` sets `NoteInstrument::Hat`; `beacon_color_multiplier` part; `runtime.rs` 12 tests) - no work.

**Pin watch (read-only; informs the next ruling, changes nothing here).** `check-pin-updates.py` -> `PIN MOVED: 2395 commit(s) ahead` (`horizon pin 7ec3f5b46c2c` -> `latest 27bb7135e5be`; `mixins pin e59da9094f0c` -> `latest 4b21053b4915`), `PIN_CHECK_EXIT:2` (the tool's contract exit for a moved pin), with its own warning `hook/worldgen files changed - run the repin audit before dispatching` and `hooks/helpers: not measurable (no native-hooks.json at one end)`. The tip still carries `BlockProperties.instrument` (`content.rs:203-205`, `Option<NoteInstrument>` via `deserialize_note_instrument` at `:319`; `NoteInstrument` is serde `SCREAMING_SNAKE_CASE` at `:222`, so the declaration spelling at the tip is `"HAT"`, not the dispatch's `"hat"` - re-verify at an adopted pin). Evidence: `../_shared/evidence/cloudglass-topup/tip-27bb7135e5be-instrument-slice43.txt`. Adoption is a **pin move** (owner ruling + repin audit), which this dispatch does not carry.

**Coverage (no row changed from Slice 42).**

| row | pin surface at `7ec3f5b` | verdict |
|---|---|---|
| note-block state instrument | `BlockProperties` has no `instrument`; `note_block_change` sets `new_note`/cancel only | `blocked(content-schema)` - unchanged |
| note-block played sound | `note_block_play` mutable `NoteInstrument`; the hook sets Hat | landed (Slice 4), no work |
| beacon beam tint | `BlockPart::beacon_color_multiplier` | landed (Slice 4), no work |
| map colour (visual) | host read exists, no `horizon-ctl` map readout | `blocked(no-ctl-map-readout)` - unchanged |
| creative-tab order | `build_creative_mode_tab_contents` adds stacks only | `blocked(content-tab-order)` - unchanged |

**Runs (adopted standing run, no new dispatch).** Run **49686291110** on `test/github-actions-cloudglass` (re-verified this pass: `gh run view 49686291110 -R AdLf0208/cloud_glass --json status,conclusion,headBranch,headSha,createdAt,workflowName` -> `completed`/`success`, `test-pipeline`, branch `test/github-actions-cloudglass`, head sha `d240b75d3781c7e4c8eb4f5f8c415f028b5361fa`, created 2026-12-16T00:44:51Z), `ROUTE_DECISION backend=github kind=full` (`route-decision.txt`: `ROUTE_RATIONALE=forced by GHSLICE_BACKEND=github`): fmt `EXIT:0`, clippy `EXIT:0` (0 warnings), unit **12 passed** `EXIT:0`, package build `EXIT:0`, e2e **PASS + `EXIT:0`**, inverted SELFTEST **FAIL + `EXIT:1`** (`FAIL: selftest: white cloud glass dropped 1, expected nothing (must FAIL)`). Its e2e PASS line records `instrument=harp,note=1` over orange cloud glass (stone control `basedrum`), the eye overlay at orange distance 150.8 vs off 219.5, and the beacon beam red-blue 57.7 vs vanilla glass -12.7 / air -11.9. No red/green pair was run: no product byte changed, so there is no red run and no new green run id - re-running identical bytes would redo verified work.

**Package.** Unchanged and delivered: **62,342 B**, SHA-256 `8b21c75aa48eaf5dd76f8948758ca5cfe48c53d43315026e1b3c4e6ce3dbc9e8`, version 0.2.3, `native-1/7ec3f5b…/e59da909…`. No rebuild (two-build byte-identity was proven in Slice 4; the bytes are identical now).

**Harness pre-edit inspection (owner ruling 2026-12-19).** `ports/cloudglass/tools/e2e.sh` already captures in the default leg: `--offscreen` at line 125, `ctl screenshot` at 483 (tint) and 560 (beacon), `SHOT_DIR` copies at 525-528 and 576. Nothing was added or edited because no in-game leg ran this slice.

**Final gates on the unchanged bytes (all exit 0).**

| gate | result |
|---|---|
| `check-slice.py cloudglass --strict --shots` | `ok cloudglass: pin, ladder, both verdicts, notes, shots`; `checked=1 problems=0`, exit 0 |
| `check-e2e-logs.py cloudglass --strict --shots` | `logs=10 ok=10 missing-exit=0 bad-exit=0 shot-problems=0`, exit 0 |
| `check-skills.py --notes ports/cloudglass --strict` | `SKILLS GATE: PASS`, exit 0 |
| `check-skills.py --vision`/`--ci` on this section | both `SKILLS GATE: PASS`, exit 0 (re-run on the final text) |
| `verify-sdk-package.py cloudglass` | `1/1 package(s) verified`, exit 0 (its log names are historical: `sdk-test.log` shows 10 tests and `fits-0a875da.log` the retired pin; the current runtime suite is 12 per Slice 4) |

Visual: headless (pin-gated evidence-only slice: no in-game leg ran - the pin has no `instrument` field and no product byte could change; the harness supports `--offscreen`/`ctl screenshot`/`SHOT_DIR` (tools/e2e.sh:125,483,525-528,560,576) but frames cannot be produced without a new run of identical bytes, and the standing run 49686291110's frames were verified and deleted in Slice 4), no frames, no visual claim

CI: backend=github (adopted standing run 49686291110; ROUTE_DECISION backend=github kind=full run=49686291110; ROUTE_RATIONALE=forced by GHSLICE_BACKEND=github); single backend: no other backend tried

Skills: superpowers/using-superpowers,writing-plans,verification-before-completion; BeautifulRust/rust-best-practices (loaded; no Rust change)

### Next slice (proposal)

The note-block *state* display stays `blocked(content-schema)` until a **pin move** (owner ruling + repin audit) - the 2026-12-22 assessment recommends `c666da0`, where `BlockProperties` gains `instrument`. Once the pin is adopted, the display-only slice is: add the instrument field to the sixteen declarations (`data/cloudglass/horizon/block/*.json`, exact key/value spelling re-verified at that pin - the tip's serde spelling is `"HAT"`), bump 0.2.3 -> 0.2.4, rebuild hosted, and assert in game that after a tune-click on a note block placed on `cloudglass:orange_cloud_glass`, the interact reply's `.block.state` reads `minecraft:note_block[instrument=hat,note=1,powered=false]` (today `instrument=harp,note=1`) while the stone control stays `instrument=basedrum,note=1`, and keep the played-hat phase green. Fix the packed README's stale 0.2.2 Contents row in the same rebuild. Tier `data`; otherwise the port is complete.

## Slice 44 - top-up re-gate at `7ec3f5b` (2026-12-23): pin-gated instrument/map/tab rows unchanged, no version

**Gate (first, before any edit).** The dispatch is the next re-gate pass after Slice 43: re-run the pin-gated instrument/map/tab checks at the campaign pin and record a new slice section; no product change is expected. The campaign pin is still **`7ec3f5b`** (`AGENTS.md` campaign pin, `ARCHITECTURE.md` §5); `var/migration/repin-assessment-20261222.md` recommends SDK cut `c666da0` but leaves adoption to an owner ruling, and no such ruling exists in the tree (`var/autopilot/NEXT.md` still names `7ec3f5b`; cloudglass is listed audit-closed, pin-blocked), so no pin move is licensed in this slice.

- Live-owner check: `opencode api GET /api/session/active` (43 active) joined with `/api/session?limit=500` titles - the only ACTIVE cloudglass-titled session is this dispatch (`ses_d5f345dcdffeKAmfN4Tb3vLWDT`, "cloudglass topup slice"); the other eleven cloudglass-titled sessions are idle; no other live writer owns `ports/cloudglass`.
- Licence: `licence-gate.py cloudglass` -> `cloudglass: MIT  status=ported -> dispatchable`, `LICENCE_EXIT:0` (MIT, rank 0).
- Dispatch: `dispatch-gate.py cloudglass` -> `cloudglass: licence -> MIT: ok` / `cloudglass: registry -> OURS on main (status=ported): publish an Update, never an Add`, `DISPATCH_EXIT:0`; `precheck-mod.py cloudglass` -> `PRECHECK_EXIT:3` (already ported - continuation only).
- Registry / PR state: `mods/cloudglass.toml` on `horizon-rust/horizon-mods` `main` heads at **0.2.3** (ours, `kind = "native-mod"`, `name = "Cloud Glass"`, `owners = ["AdLf0208"]`, `source = https://github.com/AdLf0208/cloud_glass`; version list starting 0.2.3 read via `gh api`); PR **#2446** `Update cloudglass 0.2.3` is **MERGED** (`gh pr view --json state,mergedAt,title`: 2026-12-16T01:32:56Z); `gh pr list -R horizon-rust/horizon-mods --state open --search cloudglass --json number,title,state` -> `[]`. Next patch 0.2.4 is unused; nothing bumps.
- Manifest / delivered package re-measured: `horizon-mod.toml` `version = "0.2.3"`, `[native] horizon = 7ec3f5b46c2cd06bff377e8080bffef3e7edff19`, `mixins = e59da9094f0c2fdda6c627fe9eff22dec6a906f0`; `cloudglass.hmod` **62,342 B**, SHA-256 `8b21c75aa48eaf5dd76f8948758ca5cfe48c53d43315026e1b3c4e6ce3dbc9e8`, **165 entries**, packed manifest 0.2.3, `uses.json made_for 7ec3f5b46c…` (matches the brief's gate). The packed `README.md` Contents row still says 0.2.2 (line 56) and "10 tests" (line 58; stale text, no behaviour, corrected by the next product rebuild).
- Jar census re-derived: `CloudGlass-1.21.1-1.1.0.jar` (`ports/_shared/licence-cache/`, 83,371 B) -> **208 files**, 92 under `assets/cloudglass`; the sixteen blocks and their recipes/loot/lang are the whole carried set (no panes), as `FINDINGS.md` records (upstream sets `instrument(NoteBlockInstrument.HAT)`, `FINDINGS.md:56`).
- Declarations carry no instrument: `ports/cloudglass/data/cloudglass/horizon/block/` has **16** files and `grep -l instrument` finds **0** (orange: template `minecraft:cobweb`, hardness 0.3, explosion_resistance 0.3, map_color 15, requires_tool false, sounds `minecraft:glass`, item true).

**The pin-gated instrument/map/tab rows, re-gated at `7ec3f5b` (exact symbols; evidence `../_shared/evidence/cloudglass-topup/regate-7ec3f5b-slice44.txt`).**

- **Note-block state instrument**: `ports/_shared/pins/horizon-7ec3f5b/crates/horizon-mod-package/src/content.rs:131` `pub struct BlockProperties` - line 130 `#[serde(deny_unknown_fields)]`, 13 fields (hardness, explosion_resistance, light, dynamic_light, requires_tool, friction, map_color, sounds, random_ticks, render_shape, push_reaction, occludes, destroy_overlay), `grep -ci instrument` = **0 (exit 1)**: no content field overrides the template-derived instrument, and a declaration carrying `"instrument"` would be **refused**, not ignored. `crates/horizon-mod-vocab/src/hooks/note_block_play.rs:25` `instrument: &mut NoteInstrument` is the **played sound**, not the state. `crates/horizon-mod-vocab/src/hooks/native_note_block_change.rs` - `contract = "cancel"` (:11), `out = "cancel"` (:12), `cancellable = true` (:14); it documents `context` and a settable `new_note` - it can change the note, never the instrument. `crates/horizon-world/src/level/shapes.rs:1242` `note_block_instrument` reads `facts(above_state/below_state).instrument` (:1244/:1248) and writes the note block's `instrument` state property - the state display is the facts row of the block above/below. `grep -rn 'fn .*instrument' crates/horizon-mod-vocab/src` -> **none (exit 1)**: no `BlockPart` method answers instrument. Verdict: **`blocked(content-schema)`** - unchanged.
- **Map colour (visual)** (Gaps 5): `crates/horizon-mod-vocab/src/host/block_states.rs:158` `block_state_map_color` exists as a host read, but `horizon-ctl` has no map-colour readout: `crates/horizon-client/src/game/runtime/blockctl.rs` replies with the state text only for `setblock` (:107) and `getblock` (:131), and `fill` (:126) returns `{"ok": true, "count": N}` - no reply carries a map colour (`grep -ci map_color` = 0, exit 1). Verdict: **`blocked(no-ctl-map-readout)`** - unchanged; the declaration data is carried (`map_color: 15` for orange) and unit-pinned (`runtime.rs` colour-table tests).
- **Creative-tab order** (Gaps 6): `crates/horizon-mod-vocab/src/hooks/build_creative_mode_tab_contents.rs:18-19` - `contract = "collect"`, `out = "items"`: the hook adds stacks to **existing** tabs (`minecraft:ingredients` or another mod's `<mod id>:<name>`); it cannot create a tab or reorder the tab list. Verdict: **`blocked(content-tab-order)`** - unchanged.
- **Beacon beam tint / note played sound**: landed in Slice 4 (`support.rs` sets `NoteInstrument::Hat`; `beacon_color_multiplier` part; `runtime.rs` 12 tests) - no work.

**Pin watch (read-only; informs the next ruling, changes nothing here).** `check-pin-updates.py` -> `PIN MOVED: 2687 commit(s) ahead` (`horizon pin 7ec3f5b46c2c` -> `latest eba617d5c637`; `mixins pin e59da9094f0c` -> `latest 4b21053b4915`), `PIN_CHECK_EXIT:2` (the tool's contract exit for a moved pin), with its own warning `hook/worldgen files changed - run the repin audit before dispatching` and `hooks/helpers: not measurable (no native-hooks.json at one end)`. The tip moved 292 commits since Slice 43 (`27bb7135e5be` -> `eba617d5c637`) and still carries `BlockProperties.instrument` (`content.rs:203-205`, `Option<NoteInstrument>` via `deserialize_note_instrument` at `:319`; `NoteInstrument` is serde `SCREAMING_SNAKE_CASE` at `:223`, so the declaration spelling at the tip is `"HAT"`, not the dispatch's `"hat"` - re-verify at an adopted pin). Evidence: `../_shared/evidence/cloudglass-topup/tip-eba617d5c637-instrument-slice44.txt` (and the older tip files). Adoption is a **pin move** (owner ruling + repin audit), which this dispatch does not carry.

**Coverage (no row changed from Slice 43).**

| row | pin surface at `7ec3f5b` | verdict |
|---|---|---|
| note-block state instrument | `BlockProperties` has no `instrument`; `note_block_change` sets `new_note`/cancel only | `blocked(content-schema)` - unchanged |
| note-block played sound | `note_block_play` mutable `NoteInstrument`; the hook sets Hat | landed (Slice 4), no work |
| beacon beam tint | `BlockPart::beacon_color_multiplier` | landed (Slice 4), no work |
| map colour (visual) | host read exists, no `horizon-ctl` map readout | `blocked(no-ctl-map-readout)` - unchanged |
| creative-tab order | `build_creative_mode_tab_contents` adds stacks only | `blocked(content-tab-order)` - unchanged |

**Runs (adopted standing run, no new dispatch).** Run **49686291110** on `test/github-actions-cloudglass` (re-verified this pass: `gh run view 49686291110 -R AdLf0208/cloud_glass --json status,conclusion,headBranch,headSha,createdAt,workflowName` -> `completed`/`success`, `test-pipeline`, branch `test/github-actions-cloudglass`, head sha `d240b75d3781`, created 2026-12-16T00:44:51Z), `ROUTE_DECISION backend=github kind=full` (`route-decision.txt`: `ROUTE_RATIONALE=forced by GHSLICE_BACKEND=github`): fmt `EXIT:0`, clippy `EXIT:0` (0 warnings), unit **12 passed** `EXIT:0`, package build `EXIT:0`, e2e **PASS + `EXIT:0`**, inverted SELFTEST **FAIL + `EXIT:1`** (`FAIL: selftest: white cloud glass dropped 1, expected nothing (must FAIL)`). Its e2e PASS line records `instrument=harp,note=1` over orange cloud glass (stone control `basedrum`), the eye overlay at orange distance 150.8 vs off 219.5, and the beacon beam red-blue 57.7 vs vanilla glass -12.7 / air -11.9. No red/green pair was run: no product byte changed, so there is no red run and no new green run id - re-running identical bytes would redo verified work.

**Package.** Unchanged and delivered: **62,342 B**, SHA-256 `8b21c75aa48eaf5dd76f8948758ca5cfe48c53d43315026e1b3c4e6ce3dbc9e8`, version 0.2.3, `native-1/7ec3f5b…/e59da909…`. No rebuild (two-build byte-identity was proven in Slice 4; the bytes are identical now).

**Harness pre-edit inspection (owner ruling 2026-12-19).** `ports/cloudglass/tools/e2e.sh` already captures in the default leg: `--offscreen` at line 125, `ctl screenshot` at 483 (tint) and 560 (beacon), `SHOT_DIR` copies at 525-528 and 576. Nothing was added or edited because no in-game leg ran this slice.

**Final gates on the unchanged bytes (all exit 0).**

| gate | result |
|---|---|
| `check-slice.py cloudglass --strict --shots` | `ok cloudglass: pin, ladder, both verdicts, notes, shots`; `checked=1 problems=0` |
| `check-e2e-logs.py cloudglass --strict --shots` | `logs=10 ok=10 missing-exit=0 bad-exit=0 shot-problems=0` |
| `check-skills.py --notes ports/cloudglass --strict` | `SKILLS GATE: PASS` |
| `check-skills.py --vision`/`--ci` on this section | both `SKILLS GATE: PASS` |
| `verify-sdk-package.py cloudglass` | `1/1 package(s) verified` (its log names are historical: `sdk-test.log` shows 10 tests and `fits-0a875da.log` the retired pin; the current runtime suite is 12 per Slice 4) |

Visual: headless (pin-gated evidence-only slice: no in-game leg ran - the pin has no `instrument` field and no product byte could change; the harness supports `--offscreen`/`ctl screenshot`/`SHOT_DIR` (tools/e2e.sh:125,483,525-528,560,576) but frames cannot be produced without a new run of identical bytes, and the standing run 49686291110's frames were verified and deleted in Slice 4), no frames, no visual claim

CI: backend=github (adopted standing run 49686291110; ROUTE_DECISION backend=github kind=full run=49686291110; ROUTE_RATIONALE=forced by GHSLICE_BACKEND=github); single backend: no other backend tried

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices (loaded; no Rust change)

### Next slice (proposal)

The note-block *state* display stays `blocked(content-schema)` until a **pin move** (owner ruling + repin audit) - the 2026-12-22 assessment recommends `c666da0`, where `BlockProperties` gains `instrument`. Once the pin is adopted, the display-only slice is: add the instrument field to the sixteen declarations (`data/cloudglass/horizon/block/*.json`, exact key/value spelling re-verified at that pin - the tip's serde spelling is `"HAT"`), bump 0.2.3 -> 0.2.4, rebuild hosted, and assert in game that after a tune-click on a note block placed on `cloudglass:orange_cloud_glass`, the interact reply's `.block.state` reads `minecraft:note_block[instrument=hat,note=1,powered=false]` (today `instrument=harp,note=1`) while the stone control stays `instrument=basedrum,note=1`, and keep the played-hat phase green. Fix the packed README's stale 0.2.2 Contents row in the same rebuild. Tier `data`; otherwise the port is complete.

## Slice 45 - re-pin to `c666da0` (2026-12-23): instrument declarations, ordered creative-tab edits + readback, map-colour command (0.2.4)

**The slice.** The owner adopted the campaign pin **Horizon `c666da0ce8ba97d5542e9d321d40f9df10455e29` + horizon-mixins `4b21053b491513f3991272cca1898e39889de06c`** (launcher 0.2.114, game 26.3; 2026-12-23 ruling, `ARCHITECTURE.md` §5) and this dispatch re-cut the port to it and implemented the three rows the previous slices recorded as pin-gated: the note-block **state** instrument, the **ordered creative-tab** edits with a catalog readback, and a **map-colour** readback command. Tier stays `data` for the content; the new code is readback/declaration glue, no new mechanic.

**Gate (before any flip).** `licence-gate.py cloudglass` -> `cloudglass: MIT  status=ported -> dispatchable` (LICENCE_EXIT:0); `dispatch-gate.py cloudglass` -> licence ok / `registry -> OURS on main (status=ported): publish an Update, never an Add` (DISPATCH_EXIT:0); `precheck-mod.py` -> 3 (already ported, continuation only). Registry `mods/cloudglass.toml` on `horizon-rust/horizon-mods` `main` heads at **0.2.3** (ours, `kind = "native-mod"`, `owners = ["AdLf0208"]`, `source = https://github.com/AdLf0208/cloud_glass`); `gh pr list -R horizon-rust/horizon-mods --state open --search cloudglass` -> `[]`; PR #2446 `Update cloudglass 0.2.3` is MERGED. Next patch **0.2.4** was unused. Manifest/package re-measured at the gate: `horizon-mod.toml` 0.2.3 at `7ec3f5b`/`e59da909`, `cloudglass.hmod` **62,342 B** sha256 `8b21c75a…3dbc9e8` - both re-cut by this slice.

**Re-cut.** `ports/tools/repin-port.sh cloudglass --apply` (gate green, `mixins 4b21053b (from e59da909)`), then `--bump patch --apply` after the product change: `[native] horizon = c666da0…`, `mixins = 4b21053b…`, `.horizon/sdk/` staged from `ports/_shared/sdk/c666da0/`, manifest and `Cargo.toml` **0.2.4**. `tools/e2e.sh`'s `CTL` default was re-pointed from the retired `ports/_shared/bin/horizon-7ec3f5b/` to `ports/_shared/bin/horizon-c666da0/`; the hosted workflow overrides CTL/GAME anyway.

**The three rows, re-verified at `c666da0` (exact symbols).**
- **Note-block state instrument - now implemented.** The package parser has `pub instrument: Option<NoteInstrument>` on `BlockProperties` (`horizon-mod-package/src/content.rs:188-190`, `#[serde(default, deserialize_with = "deserialize_note_instrument")]`), and its `NoteInstrument` is `#[serde(rename_all = "SCREAMING_SNAKE_CASE")]` (`:221`), whose `name()` spells **`"HAT"`** (`:290`). The SDK draft mirrors it (`horizon-mod-vocab/src/content/content_declarations.rs:44`), and the pin's book says `instrument` takes any uppercase `NoteBlockInstrument` constant (`docs/modding/src/how-to/content-mods.md:312`). `horizon-world/src/level/shapes.rs:1265` `note_block_instrument` reads `facts(above/below).instrument` and writes the note block's state property (`instrument_works_above` is index >= 20, `level/data.rs:1351`, so HAT is read from **below**). The sixteen declarations now carry `"instrument": "HAT"` (and `tools/gen_content.py` writes it), the pure model pins `runtime::NOTE_INSTRUMENT`, and the unit test `every_block_declaration_carries_the_hat_instrument` reads all sixteen JSONs.
- **Creative-tab order - now implemented through the ordered edit lane.** `Hooks::edit_creative_mode_tab_contents` (`hooks/edit_creative_mode_tab_contents.rs:10`, side both, contract collect, out `edits`) hands a `&mut Vec<CreativeTabEdit>`; `CreativeTabEdit` is `Append` / `InsertBefore` / `InsertAfter` / `Remove` (`item/creative_tabs.rs:92`) and `CreativeModeTabs::{tab,tabs_showing}` reads the catalog (`:7`). `horizon-client/src/creative.rs:128` applies each edit **in order** (`Before`/`After` insert only when the anchor exists and the stack is not already present; `Remove` drops every exact match). `support::on_edit_creative_tab` moves black to the front (`Remove` + `InsertBefore` white) and white to the end (`Remove` + `InsertAfter` red) of our own `cloudglass:cloudglass` tab, so both insert kinds run. `/cloudglass tabs` reads `host.built_creative_tabs()` (the catalog with code-hook edits), finds the tab and prints `first`, `last`, the full order and the runtime verdict.
- **Map colour - now readable in game.** `Hooks::map_color`/`BlockPart::map_color` exist (`hooks/map_color.rs:30`), and `BlockStates::map_color(state)` (`block/block_states.rs:439`, `BlockState.getMapColor`) plus `map_color_rgba(packed)` (`:446`, `MapColor.getColorFromPackedId`) are the reads `horizon-ctl` still lacks. `/cloudglass map <pos>` reads the state at the position, resolves its `MapColor` id and decodes the packed pixel at shade 0 (`runtime::packed_map_pixel`). No `map_color` part is attached: the declaration's colour is already the state's own answer, so the command is the honest readback.

**TDD red, hosted.** Run **51344507422** on `test/github-actions-cloudglass` (head `0441d0e`), `ROUTE_DECISION backend=github kind=full`: fmt `EXIT:0`, `every_block_declaration_carries_the_hat_instrument ... FAILED`, `test result: FAILED. 12 passed; 1 failed`, unit `EXIT:101`; the e2e job was skipped by the `needs: ladder` gate. (A first push, run 51343498215, failed on `fmt --check` only - not a red; it was fixed before this run.)

**TDD green, hosted.** Run **51349085364** on `test/github-actions-cloudglass` (head `6a1da8df6e9b8ca30b224ef345bb5945c7cac2c9`), `ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04`, dispatched with `selftest_name=instrument`: fmt `EXIT:0`, clippy `EXIT:0` (0 warnings), unit **15 passed** `EXIT:0`, package build x2 `BUILD_CMP=identical` `EXIT:0`, `cargo horizon-mod check` `cloudglass 0.2.4 (native-mod, format native-1/c666da0…/4b21053b…, for 26.3)` `EXIT:0`, `fits` `c666da0 made for` `EXIT:0`, e2e **PASS + `EXIT:0`**, inverted SELFTEST **FAIL + `EXIT:1`**: `FAIL: selftest: instrument: expected the cloud-glass note block to read instrument=harp (selftest: must fail), got 'minecraft:note_block[instrument=hat,note=1,powered=false] | sensor=minecraft:sculk_sensor'`.

The e2e PASS line now records: the note block on cloud glass reads `minecraft:note_block[instrument=hat,note=1,powered=false]` while the stone control stays `instrument=basedrum`, `CLOUDGLASS_TABS count=16 first=cloudglass:black_cloud_glass last=cloudglass:white_cloud_glass verdict=ok order=cloudglass:black_cloud_glass,cloudglass:orange_cloud_glass,…,cloudglass:red_cloud_glass,cloudglass:white_cloud_glass`, and `CLOUDGLASS_MAP` orange `id=15 rgba=152,89,36,255`, white `id=8 rgba=180,180,180,255`, stone `id=11 rgba=79,79,79,255` (the differential) - plus the unchanged content, recipe, tint and beacon phases.

**Coverage.**

| row | surface at `c666da0` | verdict |
|---|---|---|
| note-block state instrument | `BlockProperties.instrument` (package `content.rs:188-190`, spelling `"HAT"`); `shapes.rs:1265` writes the state | **tested** (e2e note phase: hat over cloud glass, basedrum over stone; `SELFTEST=instrument` inverts and fails the run) |
| note-block played sound | `note_block_play` mutable instrument; the hook sets Hat | tested (Slice 4), unchanged |
| beacon beam tint | `BlockPart::beacon_color_multiplier` | tested (screenshot differential, 7 frames read-open), unchanged |
| map colour (visual) | `BlockStates::map_color` + `map_color_rgba`; no ctl readout | **tested** via `/cloudglass map` (orange/white/stone); `SELFTEST=map` inverts |
| creative-tab order | `edit_creative_mode_tab_contents` + ordered `CreativeTabEdit`; `CreativeModeTabs` read | **tested** via `/cloudglass tabs` readback; `SELFTEST=taborder` inverts |

**Package.** Delivered by `gh-slice.sh mirror` from run 51349085364: `ports/cloudglass/cloudglass.hmod` **69,035 B**, SHA-256 `c1f7fff9c5a188a17d51417b29d49e38e7dc58e06140f3d2b057e917a7542a88`, two builds byte-identical, version **0.2.4**, `native-1/c666da0…/4b21053b…`, `CHECK_EXIT=0`, `FITS_EXIT=0`.

**Harness pre-edit inspection (owner ruling 2026-12-19).** `tools/e2e.sh` already captured in the default leg (`--offscreen` at the launch, `ctl screenshot` in the tint and beacon phases, `SHOT_DIR` copies); no capture call was needed. The new note/tab/map phases add no screenshot claim of their own; the run's seven frames (tint x4, beacon x3) were read-open, verdict recorded in `../_shared/evidence/cloudglass/shots-51349085364-verdict.txt`, and the PNGs deleted.

**Files changed.** `horizon-mod.toml`, `Cargo.toml` (0.2.4, pin), `.horizon/sdk/` (staged), `src/{lib,support,runtime}.rs`, `data/cloudglass/horizon/block/*.json` (16), `tools/{gen_content,e2e}.sh`, `README.md` (Contents rows 0.2.4 / 15 tests), this file, `var/migration/slice-cloudglass-topup.md`.

**Gaps.** The three pin-gated rows are closed. The remaining recorded deviations are unchanged and not this slice's: two template facts (`dampening` 1, `skylight_down` false, pistons pop), the `c:` tags invisible to `/execute if` tag parsing, the recipe-book index, and the unused upstream textures.

**Final gates (all exit 0).**

| gate | result |
|---|---|
| `check-slice.py cloudglass --strict --shots` | `ok cloudglass: pin, ladder, both verdicts, notes, shots`; `checked=1 problems=0`, exit 0 |
| `check-e2e-logs.py cloudglass --strict --shots` | `logs=12 ok=12 missing-exit=0 bad-exit=0 shot-problems=0`, exit 0 |
| `check-skills.py --notes ports/cloudglass --strict` | `SKILLS GATE: PASS`, exit 0 |
| `check-skills.py --vision` / `--ci` on this section and the report | both `SKILLS GATE: PASS`, exit 0 |
| `verify-sdk-package.py cloudglass` | `1/1 package(s) verified`, exit 0 |

Visual: screenshots read-open 7 frame(s), sha256 1bbbd6f9aa28879c03b2efa634a1704186581f2bd1a45d612c335faf6c3ccf21,426a78b086d572e1f57214b1591ac9e3b47f1ec96900564373ea4f7d06b0a802,f3c1a02678267b323760ac2ca49aee581ae21ae3676bfd127f6ce8fe7969b250,dd52e337bfd3eff084f26a85ce6047e8045ca8c955f5418b53ac4e1011b6c23a,ba83ec1d8ace890c2dab9f58a1f5178157268a3a270899d06704598c41453cce,8a72146ee0cb4769ed798b92bb15721375ff991c09b8e00df3f4dd5b0a2b58b1,d22cecfc605e3c4a686958e7a27d1d50d3379d3157e94ac226e217be3f097c2e, verdict recorded (tint-eye orange wash vs tint-off/glass/feet clear; beacon-cloud orange beam vs glass/air white), PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04 run=51349085364); single backend: no other backend tried (an earlier attempt, run 51346424749, was the same GitHub Actions workflow routed to a Sengi-managed runner and failed on fmt --check, a product formatting failure, not a different CI backend)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

### Next slice (proposal)

The port is complete for the three rows this dispatch named; the remaining recorded deviations are pin limitations (`c:` tags in `/execute if`, the recipe-book index) or cosmetic template facts. If the owner wants the per-position `map_color` part attached (a custom colour at a position, not the state's own), attach `BlockPart::map_color` to `CloudGlassPart` and prove it with this slice's readback: one colour answers a distinct id (e.g. 61), `/cloudglass map <pos>` prints `id=61 rgba=…` for it while stone keeps `id=11 rgba=79,79,79,255`, and `SELFTEST=map` still ends FAIL + EXIT:1. Nothing in the jar needs it today.

## Slice 46 - the `map_color` part on `CloudGlassPart` (2026-12-23, `c666da0`, version 0.2.5)

**The slice.** Brief goal: attach a `BlockPart::map_color` to `CloudGlassPart` so a distinct colour answers a distinct map id, exercising the per-position part rather than only the block-state fallback, and prove it with `/cloudglass map <pos>`; the in-game contract: orange reads `id=61` while stone keeps `id=11 rgba=79,79,79,255`, and `SELFTEST=map` inverts and ends FAIL `EXIT:1`.

**Gate (first, before any edit).**
- `licence-gate.py cloudglass` -> `cloudglass: MIT  status=ported -> dispatchable`, `LICENCE_EXIT:0` (MIT, rank 0).
- `dispatch-gate.py cloudglass` -> `cloudglass: licence -> MIT: ok` / `cloudglass: registry -> OURS on main (status=ported): publish an Update, never an Add`, `DISPATCH_EXIT:0`; `precheck-mod.py` is continuation-only (exit 3).
- Registry `mods/cloudglass.toml` on `horizon-rust/horizon-mods` `main` heads at **0.2.4** (ours, `kind = "native-mod"`; PR #3747 merged); `gh pr list --state open --search cloudglass` -> `[]`; next patch **0.2.5** unused.
- Manifest already at the campaign pin (`horizon = c666da0…`, `mixins = 4b21053b…`, game 26.3): no re-cut needed. Delivered 0.2.4 package re-measured: **69,035 B**, SHA-256 `c1f7fff9…2a88`.

**The pin surface, re-derived at `c666da0` (exact symbols).** `BlockPart::map_color(host: &dyn Host, event: &mut MapColorEvent)` (`horizon-mod-vocab/generated/mod_api_generated.rs:11292`, trait default); `MapColorEvent { dimension: LevelDimension, pos: BlockPos, state: BlockState, color: u8 }` (`:20535-20542`); the game's own dispatcher `#[doc(hidden)] pub fn dispatch_map_color(host, dimension, pos, state, color: &mut u8)` (`:20544`, dispatched from `MapItem.update`); `BlockStates::map_color` / `map_color_rgba` (`block/block_states.rs:439,446`); surface handles `LevelKey::parse` and `LevelDimension::of_level`. `BlockPos` is the struct `{x,y,z}` (`horizon-core/src/position.rs:6`), not `[i32; 3]` - the first compile failed on exactly that (`E0308`), fixed with `BlockPos::new`.

**Implementation.**
- `src/runtime.rs`: `MAP_COLOR_OVERRIDE_COLOUR = "orange"`, `MAP_COLOR_OVERRIDE = 61` and `map_color_override(block) -> Option<u8>`; the override differs from orange's state id 15 so a readback can tell the part from the fallback. One new test (**16 total**).
- `src/support.rs`: `CloudGlassPart::map_color` sets `event.color` from that rule; `/cloudglass map` now prints the state's own colour (`state=`) and the id after `mod_api::dispatch_map_color` (`id=`), i.e. the same parts a `MapItem.update` runs at that position, with the dimension from the invocation's `DimensionKey` -> `LevelKey` -> `LevelDimension`.
- `tools/e2e.sh`: the map phase asserts `state=15 id=61` for orange, `state=8 id=8` for white and `state=11 id=11 rgba=79,79,79,255` for stone; `SELFTEST=map` now inverts the part claim (orange must read its state fallback id 15).

**TDD red, hosted.** Run **51404723091** (`test-pipeline map`, `ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04`): fmt `EXIT:0`, unit `EXIT:101` - `error[E0432]: unresolved imports super::MAP_COLOR_OVERRIDE, super::MAP_COLOR_OVERRIDE_COLOUR, super::map_color_override`, `could not compile mod-cloudglass (lib test)`; the e2e job was skipped by the `needs: ladder` gate. (A first push, run 51399707206, failed on `fmt --check` only - a use-list wrap; not a red.)

**Green, hosted.** Run **51408167341** (push twin of head `3039b938`, `ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04`): fmt `EXIT:0`, clippy `EXIT:0` (0 warnings), unit **16 passed** `EXIT:0`, package build x2 `BUILD_CMP=identical` `EXIT:0`, `cargo horizon-mod check` `cloudglass 0.2.5 (native-mod, format native-1/c666da0…/4b21053b…, for 26.3)` `CHECK_EXIT=0`, `fits` `c666da0  made for` `FITS_EXIT=0`, e2e **PASS + `EXIT:0`**, inverted SELFTEST=1 **FAIL + `EXIT:1`**, `SHOT_GATE=PASS` frames=7.
Two earlier green attempts were product failures, fixed and re-run: 51406404459 (`E0308` BlockPos) and 51407515885 (clippy `assertions_on_constants` on the new test's constant assert).

**The map inversion, hosted.** Run **51410887237** (`workflow_dispatch`, `selftest_name=map`; dispatched manually because the helper reuses the push twin for a sha and the twin always runs `SELFTEST=1`): default leg PASS `EXIT:0`, then the inverted leg ends
`FAIL: selftest: map: expected orange cloud glass to read its state fallback id=15 (selftest: must fail), got 'CLOUDGLASS_MAP x=0 y=80 z=-2 block=cloudglass:orange_cloud_glass state=15 id=61 rgba=89,117,105,255'`
`EXIT:1`; `SHOT_GATE=PASS` frames=7.

**In-game evidence (run 51408167341).**
```
map orange: CLOUDGLASS_MAP x=0 y=80 z=-2 block=cloudglass:orange_cloud_glass state=15 id=61 rgba=89,117,105,255
map white:  CLOUDGLASS_MAP x=1 y=80 z=-2 block=cloudglass:white_cloud_glass state=8 id=8 rgba=180,180,180,255
map stone:  CLOUDGLASS_MAP x=2 y=80 z=-2 block=minecraft:stone state=11 id=11 rgba=79,79,79,255
```
`state` is the block-state fallback and `id` the answer after the parts: orange `61 != 15` proves the part ran; white and stone keep their own ids.

**Package.** Deployed by `gh-slice.sh mirror` from run 51408167341: `ports/cloudglass/cloudglass.hmod` **70,101 B**, SHA-256 `22df8c366324a075171fc4e02a7912355981dbb23fb230955cf3c95e2af557f3`, two hosted builds byte-identical (`BUILD1_SHA256 = BUILD2_SHA256`), version **0.2.5**, `native-1/c666da0…/4b21053b…`, 165 entries, packed `src/runtime.rs` byte-identical to the tree (`706063d9…`), `CHECK_EXIT=0`, `FITS_EXIT=0`.

**Coverage (supersedes the map-colour row of Slice 45).**

| row | surface at `c666da0` | verdict |
|---|---|---|
| map colour (visual) | `BlockStates::map_color` + `map_color_rgba`; `BlockPart::map_color` via the game's `dispatch_map_color` | **tested** - `/cloudglass map` reads orange `state=15 id=61` (part override), white `id=8`, stone `id=11 rgba=79,79,79,255`; `SELFTEST=map` inverts the part claim and fails the run |

**Files changed.** `src/runtime.rs`, `src/support.rs`, `tools/e2e.sh`, `horizon-mod.toml`, `Cargo.toml` (0.2.5), `README.md` (0.2.5, 16 tests), this file, `var/migration/slice-cloudglass-topup.md`.

**Final gates (all exit 0).**

| gate | result |
|---|---|
| `check-slice.py cloudglass --strict --shots` | `ok cloudglass: pin, ladder, both verdicts, notes, shots`; `problems=0` |
| `check-e2e-logs.py cloudglass --strict --shots` | `logs=12 ok=12 missing-exit=0 bad-exit=0 shot-problems=0` |
| `check-skills.py --notes ports/cloudglass --strict` | PASS |
| `check-skills.py --vision` / `--ci` on this section and the report | PASS |
| `verify-sdk-package.py cloudglass` | `1/1 package(s) verified` |

Visual: screenshots read-open 14 frame(s) across runs 51408167341 and 51410887237, sha256 b7556fc55d609580f2ec5f0f91d97eb9781a62ab566d204aec0c903502c1267b,9636e4d3a7d3b8f4297d701de2a06a808c53404e9fc7b89fb0c0d616757b6c56,a7207c42ef01268621902ad3a26abbe32c9b134eb1c34d95b9741830b39d17ad,2777831d0d05ce5b51bbf14a286213c44a73357d4c2eb09e400f2ce5324f6495,3a801f4f4bb95b9150f40f5c25e6da2f075108ca0b1223e3951b5611dd757050,85129d246fd463db242de15dcecbf52e4e37df8e889b8cc8ef372407d29ac114,df8beddac6694430a65d798613b16db560cdf78de4d9f9c604631ca27d64c5ef,0340467ec505bbbbbbf5cf82589773bb799a7c4cfc3a831dd0b5bee785d80f71,fe889f412fbc02ecfc8f6d379311c796f3526a662ccecb2d3cee04e964784c9e,b9fa7453bb9f2ce68b90510dd7fbf6bc83ceccf183b4444d808152d23a7e5d92,5358535681a6546d526cc70759c6973f74319457c52e3de9084a405d522216ec,eb1ba90484ba5053ed50eb4283385b1754dff883448d82cebc99cb436357ffca,1c3299dcb0a8bb2167e060e9667c25bd9be80d8867beb319fa6068b4fb9faa26,a1ae570d0a6a08f1f1ce659377a47dffb9e2898ccf32b4943f9cc5fe58ba85f7, verdict recorded (both runs: tint-eye orange wash vs tint-off/glass/feet clear; beacon-cloud orange beam vs glass/air white), PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04 runs=51408167341,51410887237); single backend: no other backend tried

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

### Next slice (proposal)

The port's recorded families are all tested again; the remaining deviations are pin limitations or cosmetic template facts. The only untested surface this slice adds is the real map renderer path: `dispatch_map_color` was proven from the command, not by opening a map. A next slice would give a filled map, place orange cloud glass in its column and assert the map's pixel at that column equals id 61's decoded colour (today `blocked(no-ctl-map-readout)` is closed for ids but the map pixels themselves are not read), reading the 128x128 colour bytes through the map host read; tier `data`, readback-only.

## Slice 47 - real filled map pixel readout for the `map_color` part (2026-12-24, `ee172b7`, version 0.2.6)

**The slice.** Brief goal: open a real filled map, place `cloudglass:orange_cloud_glass` in the mapped column and assert the map pixel at that column decodes to id **61** while a stone column stays **11**, read through the map data host read (128x128 colour bytes) and a new `/cloudglass map` pixel readout. In-game contract: the real map's pixel at the orange column decodes to id 61 (its state alone is 15), white to id 8 and stone to id 11, read through the map data host read by explicit id and by the held filled map, agreeing with `/cloudglass map`'s part answer; `SELFTEST=map` inverts the pixel id and fails `EXIT:1`; frames read-open.

**Gate (before any edit).** `licence-gate.py cloudglass` -> `cloudglass: MIT  status=ported -> dispatchable` (`LICENCE_EXIT:0`, MIT rank 0); `dispatch-gate.py cloudglass` -> `cloudglass: licence -> MIT: ok` / `cloudglass: registry -> OURS on main (status=ported): publish an Update, never an Add` (`DISPATCH_EXIT:0`); `precheck-mod.py` -> continuation-only (exit 3). Registry `mods/cloudglass.toml` on `horizon-rust/horizon-mods` `main` heads at **0.2.5** (ours, `kind = "native-mod"`); no open PR for cloudglass; next patch **0.2.6** was unused and already bumped once for this slice.

**Pin change and re-cut.** The campaign pin moved to Horizon **`ee172b7b26ebc080a62d0914363e5e3c4de68c84`** + horizon-mixins **`4b21053b491513f3991272cca1898e39889de06c`** (launcher 0.2.123, game **26.4.1**) by owner ruling 2026-12-24. `ports/tools/repin-port.sh cloudglass --apply` re-cut the already-0.2.6 manifest to `[native] horizon = ee172b7…`, `game = 26.4.1`, mixins unchanged, and staged `.horizon/sdk/` from `ports/_shared/sdk/ee172b7/`; no double bump. `tools/e2e.sh` defaults were re-pointed from `ports/_shared/bin/horizon-c666da0/` + `26.3` to `ports/_shared/bin/horizon-ee172b7/` + `26.4.1` (the hosted workflow supplies CTL/GAME/RES anyway).

**The pin surface, re-derived at `ee172b7` (exact symbols).** `MapState` (`horizon-mod-vocab/src/world/types.rs:1359`) carries `center: [i32; 2]`, `scale: u8`, `colors: Vec<u8>` (128x128 packed pixels row by row `x + z * 128`; bits 2..7 are the 62-entry palette id, bits 0..1 the shade); the host read is `LevelRef::map_data(&dyn Host, id: i32) -> Option<MapState>` (`generated/mod_api_generated_host.rs:2908`, trait `client_view.rs:144`); the optional command argument is read with `CommandInvocation::argument` (`horizon-mod-vocab/src/command/mod.rs:238`) as `CommandArgumentValue::Integer`; optional command syntax is `[map_id:integer]` (no inner angle brackets).

**Implementation.**
- `src/runtime.rs`: pure map-pixel helpers `packed_map_pixel(map_colour, shade) = (id << 2) | (shade & 3)`, `MAP_IMAGE_SIDE = 128`, `map_pixel_index(pos, center, scale) -> Option<usize>` (the block column's pixel, honouring `1 << scale` and returning `None` off the 128x128 image), `map_pixel_id(packed)` and `map_pixel_shade(packed)`. Three map-pixel unit tests (pack, column-to-index incl. scale and off-image, decode all 62 ids x 4 shades); suite now **18 tests**.
- `src/support.rs`: command registration `cloudglass map <pos:block_pos> [map_id:integer]`. `/cloudglass map <pos> [<map_id>]` keeps the block-state fallback `state=` and the part-dispatched answer `id=`/`rgba=`, and appends the map half: with an explicit `map_id`, reads `level.map_data(host, id)` (`source=arg`); without it, reads the executing player's held filled map from the selected/off-hand slot's `minecraft:map_id` component (`source=held slot=<n>`). It indexes `map.colors` with `runtime::map_pixel_index(pos, map.center, map.scale)`, decodes `pixel_id = map_pixel_id(packed)` and `pixel_rgba = map_color_rgba(packed)`; failures print `map=- reason=…` (with present map ids for a missing explicit id).
- `tools/e2e.sh`: new real-filled-map phase in the same default leg: give `minecraft:map`, use it to create a filled map, select `minecraft:filled_map`, assert the inventory holds both map items, then query the placed columns through the explicit route (`/cloudglass map 0 80 -2 0`, `1 80 -2 0`, `2 80 -2 0`) and assert `pixel_id` 61 / 8 / 11 and `pixel=-` absent, then the held route (`/cloudglass map 0 80 -2`) asserting `source=held` and `pixel_id=61`; captures `map-screen.png` into `SHOT_DIR`; `SELFTEST=map` inverts the orange pixel claim to the state fallback id 15. `wait_reply`/`wait_reply_new` now select the newest chat line (`head -1`, because `ctl messages` is newest-first) and skip the earlier map-colour reply.
- `horizon-mod.toml` / `Cargo.toml`: version **0.2.6**, pin `ee172b7…`, game 26.4.1; `README.md` updated (0.2.6, 18 tests).

**TDD red and intermediate failures, hosted.**
- Run **51431375659** (pre-re-cut TDD red): fmt `EXIT:0`; unit `EXIT:101` - `error[E0425]: cannot find function map_pixel_index in module runtime`, `cannot find function map_pixel_id`, `error[E0432]: unresolved imports super::map_pixel_id, super::map_pixel_index, super::map_pixel_shade`; e2e skipped by `needs: ladder`.
- 51428968882 and 51448447325 were fmt-only failures (use-list wrap; command usage line wrap), not reds.
- 51434047505 / 51439848977 / 51450625332 / 51453915529 were ladder-green e2e failures while the map phase was being wired: `map=-` / `no-map-in-hand selected=0 slots=0` / blank stale reply. 51453915529 built at the old `c666da0` pin (package 73,423 B sha256 `e95056ab…`); the explicit-map-id route and fresh-reply selection were added after it.
- After re-cut, run **51608162106** (ee172b7, head `2e158ce7`): ladder green (18 passed), e2e failed because `wait_reply_new` still took `tail -1` (oldest chat line) and compared the stale reply to itself, returning empty; fixed to `head -1`.

**Green, hosted (run 51611514508, head `f50ee73d`, `ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04`).** fmt `EXIT:0`, clippy `EXIT:0` (0 warnings), unit **18 passed** `EXIT:0`, package build x2 `BUILD_CMP=identical` `EXIT:0`, `cargo horizon-mod check` `cloudglass 0.2.6 (native-mod, format native-1/ee172b7…/4b21053b…, for 26.4.1)` `CHECK_EXIT=0`, `fits` `ee172b7  made for` `FITS_EXIT=0`, e2e **PASS + `EXIT:0`**, inverted `SELFTEST=1` drop leg **FAIL + `EXIT:1`**, `SHOT_GATE=PASS` frames=8.

**The map inversion, hosted (run 51614682209, `workflow_dispatch` `selftest_name=map`, same head).** Default leg PASS `EXIT:0`; inverted `SELFTEST=map` leg ends
`FAIL: selftest: map: expected the orange map pixel to read its state fallback id=15 (selftest: must fail), got 'CLOUDGLASS_MAP x=0 y=80 z=-2 block=cloudglass:orange_cloud_glass state=15 id=61 rgba=89,117,105,255 map=0 source=arg slot=- scale=0 center=0,0 pixel=246 pixel_id=61 pixel_rgba=127,167,150,255'`
`EXIT:1`; `SHOT_GATE=PASS` frames=8.

**In-game evidence (run 51611514508, parsed replies).**
```
inventory at the map readout: {"minecraft:filled_map":1,"minecraft:map":1}
map pixel orange: CLOUDGLASS_MAP x=0 y=80 z=-2 block=cloudglass:orange_cloud_glass state=15 id=61 rgba=89,117,105,255 map=0 source=arg slot=- scale=0 center=0,0 pixel=246 pixel_id=61 pixel_rgba=127,167,150,255
map pixel white:  CLOUDGLASS_MAP x=1 y=80 z=-2 block=cloudglass:white_cloud_glass state=8 id=8 rgba=180,180,180,255 map=0 source=arg slot=- scale=0 center=0,0 pixel=34 pixel_id=8 pixel_rgba=255,255,255,255
map pixel stone:  CLOUDGLASS_MAP x=2 y=80 z=-2 block=minecraft:stone state=11 id=11 rgba=79,79,79,255 map=0 source=arg slot=- scale=0 center=0,0 pixel=46 pixel_id=11 pixel_rgba=112,112,112,255
map pixel held:   CLOUDGLASS_MAP x=0 y=80 z=-2 block=cloudglass:orange_cloud_glass state=15 id=61 rgba=89,117,105,255 map=0 source=held slot=1 scale=0 center=0,0 pixel=246 pixel_id=61 pixel_rgba=127,167,150,255
```
The orange pixel decodes to id 61 (packed 246) while its state alone is 15 and stone stays id 11 (packed 46, rgba 112,112,112,255); the held filled map agrees with the explicit-id read.

**Package.** Deployed by `gh-slice.sh mirror` from run 51611514508: `ports/cloudglass/cloudglass.hmod` **73,423 B**, SHA-256 `457b913c12a9be0bca51096c4410f492223cac0a6bb4adf9cf01c616d2dffb90`, two hosted builds byte-identical (`BUILD1_SHA256 = BUILD2_SHA256`, `BUILD_CMP=identical`), version **0.2.6**, `native-1/ee172b7…/4b21053b…`, 165 entries, packed `src/runtime.rs` byte-identical to the tree (`a50e3ce0…`), `CHECK_EXIT=0`, `FITS_EXIT=0`.

**Harness pre-edit inspection (owner ruling 2026-12-19).** `tools/e2e.sh` already launched with `--offscreen` and captured via `ctl screenshot`/`SHOT_DIR`; the new map phase adds `map-screen.png` in the same default leg. Both runs' 8 frames each were read-open, verdicts recorded in `../_shared/evidence/cloudglass/shots-51611514508-verdict.txt` and `shots-51614682209-verdict.txt` with sha256 hashes, and the PNGs deleted locally.

**Coverage (supersedes the map row of Slice 46).**

| row | surface at `ee172b7` | verdict |
|---|---|---|
| map colour (visual) | `BlockStates::map_color` + `map_color_rgba`; `BlockPart::map_color` via `dispatch_map_color` | **tested** - `/cloudglass map` reads orange `state=15 id=61`, white `id=8`, stone `id=11 rgba=79,79,79,255`; `SELFTEST=map` inverts |
| real filled map pixels | `LevelRef::map_data` (`MapState.colors` 128x128 packed bytes), `map_pixel_index`/`map_pixel_id`, `MapItem.update` painting columns | **tested** - explicit id and held filled map both read orange `pixel=246 pixel_id=61 pixel_rgba=127,167,150,255`, white `pixel_id=8`, stone `pixel_id=11`; `SELFTEST=map` inverts the pixel claim and fails `EXIT:1`; `map-screen.png` frame read-open |

All earlier rows unchanged and green in the same run (states, items, tab readback, drops, 31 recipes, tags, walk differential, tint and beacon frames, note instrument).

**Files changed.** `src/runtime.rs`, `src/support.rs`, `tools/e2e.sh`, `horizon-mod.toml` (0.2.6, pin `ee172b7…`, game 26.4.1), `Cargo.toml` (0.2.6), `.horizon/sdk/` (staged ee172b7), `README.md` (0.2.6, 18 tests), `cloudglass.hmod` (deployed), this file, `var/migration/slice-cloudglass-topup.md`.

**Gaps.** No new gap; the real-map readback is now tested. Remaining recorded deviations are unchanged and not this slice's: two template facts (`dampening` 1, `skylight_down` false, pistons pop), the `c:` tags invisible to `/execute if` tag parsing, the recipe-book index, and the unused upstream textures. The `map-screen.png` frame shows the held filled map in-world plus the parsed chat readouts; the fullscreen held-map GUI did not open in that frame, so the proof is the map data pixel readout plus the held-map render, not a fullscreen map UI capture.

**Final gates (all exit 0).**

| gate | result |
|---|---|
| `check-slice.py cloudglass --strict --shots` | `ok cloudglass: pin, ladder, both verdicts, notes, shots`; `checked=1 problems=0`, exit 0 |
| `check-e2e-logs.py cloudglass --strict --shots` | all logs ok, exit 0 |
| `check-skills.py --notes ports/cloudglass --strict` | `SKILLS GATE: PASS`, exit 0 |
| `check-skills.py --vision` / `--ci` on this section and the report | both `SKILLS GATE: PASS`, exit 0 |
| `verify-sdk-package.py cloudglass` | `1/1 package(s) verified`, exit 0 |

Visual: screenshots read-open 16 frame(s), sha256 801e6d96e495ad0d1327816154ab072f2501b1b509d57a7421d26a59da070b6a,f39c6a62cd0c58868e09bd04985679fc581d0c15b0f10887c4c94727b030d7be,fe30f4d14f15b6509e839f1869125a2c4e3a7b0699e5333c98ae00a33edfc041,df398996dac08c38280cf9141f7f3ef9edb88679e5b0c96687306f832be013f5,fc435e9430451e76333965cd7f0ca17f97ffc4a318a801286aa72b0657096886,bf54cef51b79f8521aa38c5cfcb62ed75db821e1d25b0ddc0366ffacc2b92e1f,a39fc291587a86b3551574e6dc638655bb7d2aa3410779b47fc9828c3515a75b,ebf0ec7a5d6aff6c815078a4262f0c2aa76231eb778c6a3fc2ff333f83f3d5b6,602a11d99e44094cbbbafa4f263d8483d36ffeb376336abeeab1d3d6567290e2,f6dcd2d9624b57b669b1a31b793426511a3f2d5376d72ed9c1427f1d464c3b1d,6414c09de9de7c457d202d5a7dc72ec3ae974cd700c6c038804e74379342c6d8,4607db32a083bb55a9c20e8dec27024d30c3cb855dea5aef4d0bcf2b3f83a86a,541cfc35d38c5514df698263b91dd04166e49d3bc13a2fcd4249180a034b8992,357bb8cb243a22487afce941f304051e9e7b286c866a66bea95a257aee0960a9,6b92eced18aba7613a68ee99200750c29b363b5daa8fc3180a578ef849b71730,7e8a752753e8b8545989a9fa2d158e9bed743683d1d311906d08fafd7b90725d, verdict recorded (both runs: tint-eye orange wash vs tint-off/glass/feet clear; beacon-cloud orange beam vs glass/air white; map-screen held filled map + parsed orange/white/stone pixel readouts), PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04 runs=51611514508,51614682209); single backend: no other backend tried

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

### Next slice (proposal)

The map-pixel readback is now tested for blocks placed before the map is created. The next untested surface is a **dynamic map repaint**: create a filled map centred at `0,0`, read `/cloudglass map 0 80 -2 <map_id>` on a stone column (`pixel_id=11`), then place `cloudglass:orange_cloud_glass` at `0 80 -2`, tick the map update, and assert the same readout flips to `pixel_id=61` (packed 246), then break the block and assert it returns to `pixel_id=11`; `SELFTEST=mapupdate` inverts the flip and ends FAIL `EXIT:1`. Tier `data`, readback-only; concrete `ctl` assertion: `/cloudglass map 0 80 -2 <map_id>` prints `pixel_id=61` after placement and `pixel_id=11` after breaking it.
