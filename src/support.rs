// The game-facing helpers of this package: the client eye overlay, the
// note-block instrument, the creative-tab ordered edit and the readback
// commands.
//
// Upstream's `ClientTick.java:24-43` registers a GUI layer above vanilla's
// camera overlays and fills the frame with `0x80` + the diffuse colour of the
// dye while the block at the player's eye is a Cloud Glass block. The SDK
// package answers that moment with `Hooks::gui_layer_pre`, which fires before
// each vanilla HUD layer (and before the layer's own drawing, which is where
// upstream's layer sits relative to the crosshair).

use mod_api::{
    BeaconColorMultiplierEvent, BlockPart, ClientHost, Command, CommandArgumentValue,
    CommandInvocation, Compound, CreativeTabEdit, DimensionKey, EditCreativeModeTabContentsEvent,
    Flow, GuiLayerPreEvent, Host, HostBlockStates, Identifier, ItemStack, LevelDimension,
    LevelHost, LevelKey, LevelRef, MapColorEvent, MapState, NoteBlockPlayEvent, NoteInstrument,
    PlayerRef, RegisterCommandsEvent, RunModCommandEvent, ServerHost, Tag, Text,
};

use crate::runtime;

/// The HUD layer the overlay draws beneath, mirroring upstream's
/// `registerAbove(VanillaGuiLayers.CAMERA_OVERLAYS, …)`: the crosshair is the
/// first layer Horizon draws. Vanilla only draws the crosshair in first person
/// (`game.rs:8120`: `camera_type.first_person()`), and a layer F1 hides never
/// fires, so in the other camera modes the hotbar — the next layer that always
/// draws with the HUD — carries the fill instead.
fn under_layer(host: &dyn ClientHost) -> &'static str {
    if host.camera_type().is_first_person() {
        "minecraft:crosshair"
    } else {
        "minecraft:hotbar"
    }
}

/// Before one HUD layer: if the block containing the player's eye is a Cloud
/// Glass block, fill the frame with its diffuse colour at alpha `0x80`, as
/// upstream's layer does. Reads the eye through `Entity.getEyePosition`
/// (`entity_eye_position`), not through the camera: the camera is detached in
/// third person, and upstream keys on the player's eye in every camera mode.
pub fn on_gui_layer_pre(host: &dyn ClientHost, event: &mut GuiLayerPreEvent<'_>) {
    if event.layer != under_layer(host) {
        return;
    }
    let Some(player) = host.local_player() else {
        return;
    };
    let Some(eye) = player.entity().eye_position(host) else {
        return;
    };
    let Some(level) = player.level(host) else {
        return;
    };
    let Some(block) = level.block(host, runtime::block_at(eye)) else {
        return;
    };
    let Some(argb) = runtime::overlay_argb(&block.id(host)) else {
        return;
    };
    let [width, height] = event.draw.size();
    event.draw.fill([0.0, 0.0, width, height], argb);
}

/// A note block about to play: upstream sets
/// `instrument(NoteBlockInstrument.HAT)` on every Cloud Glass block, so a
/// note block standing on one plays the hat. The block below the note block
/// decides (`NoteBlock.getInstrument` reads it); every other base keeps the
/// instrument vanilla picked.
pub fn on_note_block_play(level: &dyn LevelHost, event: &mut NoteBlockPlayEvent<'_>) {
    let below = [event.pos.x, event.pos.y - 1, event.pos.z];
    let Some(state) = level.block_state(below) else {
        return;
    };
    let Some(block) = level.state_block(state) else {
        return;
    };
    if runtime::is_cloud_glass(block) {
        *event.instrument = NoteInstrument::Hat;
    }
}

/// The per-block part attached to every Cloud Glass block: the colour it
/// gives a beacon beam passing through it (`BeaconBeamBlock.getColor()`,
/// the dye's diffuse colour). Asked on both sides; the answer is a pure
/// function of the block id.
pub struct CloudGlassPart;

#[mod_api::horizon_part]
impl BlockPart for CloudGlassPart {
    fn beacon_color_multiplier(&self, host: &dyn Host, event: &mut BeaconColorMultiplierEvent<'_>) {
        let Some(text) = host.block_state_string(event.state) else {
            return;
        };
        let block = text.split('[').next().unwrap_or(&text);
        if let Some(color) = runtime::beacon_color(block) {
            *event.color = Some(color);
        }
    }

    /// The per-position `map_color` part: orange cloud glass supplies the
    /// custom id [`runtime::MAP_COLOR_OVERRIDE`] instead of its state's own
    /// `MapColor`, so a map update - and the `/cloudglass map` readback that
    /// dispatches the same parts - can be shown to consult the part and not
    /// only the block-state fallback.
    fn map_color(&self, host: &dyn Host, event: &mut MapColorEvent) {
        let Some(text) = host.block_state_string(event.state) else {
            return;
        };
        let block = text.split('[').next().unwrap_or(&text);
        if let Some(color) = runtime::map_color_override(block) {
            event.color = color;
        }
    }
}

/// Register the readback commands this package adds: the creative tab order and
/// a block's map colour. Both read the game's own answer (the creative catalog
/// and the block-state tables), so they are the in-game proof the content
/// declarations and the ordered edits landed.
pub fn on_register_commands(event: &mut RegisterCommandsEvent<'_>) {
    event.commands.push(Command::new("cloudglass tabs"));
    event.commands.push(Command::new(
        "cloudglass map <pos:block_pos> [map_id:integer]",
    ));
}

/// Run `/cloudglass tabs` and `/cloudglass map <pos>`; every other command is
/// left to the game.
pub fn on_run_mod_command(host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> Flow {
    let invocation = event.command;
    let mut literals = invocation.literals.iter().map(String::as_str);
    match (literals.next(), literals.next()) {
        (Some("cloudglass"), Some("tabs")) => read_tabs(host),
        (Some("cloudglass"), Some("map")) => read_map(host, invocation),
        _ => Flow::Continue,
    }
}

fn reply(host: &mut dyn ServerHost, line: &str) {
    let _ = host.commands().feedback(Text::literal(line));
}

/// `/cloudglass tabs`: the display order of this mod's creative tab as the
/// built catalog holds it (declarations + every code-hook edit, applied in
/// order), with the runtime's expected order as the verdict.
fn read_tabs(host: &mut dyn ServerHost) -> Flow {
    let tabs = match host.built_creative_tabs() {
        Ok(tabs) => tabs,
        Err(_) => {
            reply(host, "CLOUDGLASS_TABS refused: no built creative catalog");
            return Flow::Cancel;
        }
    };
    let Ok(id) = Identifier::parse(runtime::CREATIVE_TAB) else {
        reply(host, "CLOUDGLASS_TABS refused: bad tab id in the runtime");
        return Flow::Cancel;
    };
    let Some(tab) = tabs.tab(&id) else {
        reply(
            host,
            "CLOUDGLASS_TABS refused: the cloudglass tab is absent",
        );
        return Flow::Cancel;
    };
    let order: Vec<String> = tab
        .display_items
        .iter()
        .map(|stack| stack.item().id(&*host))
        .collect();
    let verdict = if runtime::tab_order_ok(&order) {
        "ok"
    } else {
        "bad"
    };
    reply(
        host,
        &format!(
            "CLOUDGLASS_TABS count={} first={} last={} verdict={verdict} order={}",
            order.len(),
            order.first().map_or("-", String::as_str),
            order.last().map_or("-", String::as_str),
            order.join(",")
        ),
    );
    Flow::Cancel
}

/// `/cloudglass map <pos>`: the resolved `MapColor` id of the block state at
/// `pos` (`BlockState.getMapColor`) and the RGBA the map renderer decodes from
/// its packed pixel at shade 0, as `horizon-ctl` has no map-colour readout.
/// When the executing player holds a filled map, the same answer is read from
/// the map's own saved pixels (`MapItemSavedData`) at the pixel covering
/// `pos`: `pixel_id` is what the real map image holds there, so it can be
/// compared with the part answer `id`.
fn read_map(host: &mut dyn ServerHost, invocation: &CommandInvocation) -> Flow {
    let Some(pos) = block_pos(invocation, "pos") else {
        reply(
            host,
            "CLOUDGLASS_MAP refused: usage /cloudglass map <x> <y> <z>",
        );
        return Flow::Cancel;
    };
    let Some(level) = level(host, &invocation.dimension) else {
        reply(host, "CLOUDGLASS_MAP refused: dimension not loaded");
        return Flow::Cancel;
    };
    let Some(state) = level.block_state(&*host, pos) else {
        reply(
            host,
            "CLOUDGLASS_MAP refused: no block state at that position",
        );
        return Flow::Cancel;
    };
    let Some(state_colour) = host.block_states().map_color(state) else {
        reply(
            host,
            "CLOUDGLASS_MAP refused: block-state tables unavailable",
        );
        return Flow::Cancel;
    };
    // Dispatch the block parts a map update runs at this position, so the
    // answer includes the `map_color` part and not only the state fallback.
    let mut colour = state_colour;
    let dimension = invocation
        .dimension
        .id(host)
        .and_then(|id| LevelKey::parse(&id.to_string()).ok())
        .map_or(LevelDimension::Overworld, LevelDimension::of_level);
    mod_api::dispatch_map_color(
        &*host,
        dimension,
        mod_api::BlockPos::new(pos[0], pos[1], pos[2]),
        state,
        &mut colour,
    );
    let rgba = host
        .block_states()
        .map_color_rgba(runtime::packed_map_pixel(colour, 0));
    let Some([r, g, b, a]) = rgba else {
        reply(host, "CLOUDGLASS_MAP refused: map palette unavailable");
        return Flow::Cancel;
    };
    let block = level
        .block(&*host, pos)
        .map_or_else(|| "unknown".to_owned(), |key| key.id(&*host));
    let explicit = match invocation.argument("map_id") {
        Some(CommandArgumentValue::Integer(id)) => Some(*id),
        _ => None,
    };
    let map_fields = map_readback(host, level, invocation, pos, explicit);
    reply(
        host,
        &format!(
            "CLOUDGLASS_MAP x={} y={} z={} block={block} state={state_colour} id={colour} rgba={r},{g},{b},{a}{map_fields}",
            pos[0], pos[1], pos[2]
        ),
    );
    Flow::Cancel
}

/// The map half of `/cloudglass map <pos> [<map_id>]`: the filled map in the
/// player's hand (or the named map id), its saved data and the pixel covering
/// `pos` (the 128x128 colour bytes a map item renders). ` map=-` with a reason
/// when no map can be read.
fn map_readback(
    host: &mut dyn ServerHost,
    level: LevelRef,
    invocation: &CommandInvocation,
    pos: [i32; 3],
    explicit: Option<i32>,
) -> String {
    let (slot, id, map, source) = match explicit {
        Some(id) => {
            let Some(map) = level.map_data(&*host, id) else {
                return format!(
                    " map=- reason=no-map-data id={id} present={}",
                    present_maps(&*host, level)
                );
            };
            (None, id, map, "arg")
        }
        None => {
            let Some(player) = invocation.player() else {
                return String::from(" map=- reason=no-player");
            };
            let (slot, id, map) = match held_map(host, level, player) {
                Ok(held) => held,
                Err(reason) => return format!(" map=- reason={reason}"),
            };
            (Some(slot), id, map, "held")
        }
    };
    let slot = slot.map_or_else(|| "-".to_owned(), |slot| slot.to_string());
    let pixel = runtime::map_pixel_index(pos, map.center, map.scale)
        .and_then(|index| map.colors.get(index).copied());
    let Some(packed) = pixel else {
        return format!(
            " map={id} source={source} slot={slot} scale={} center={},{} pixel=-",
            map.scale, map.center[0], map.center[1]
        );
    };
    let rgba = host
        .block_states()
        .map_color_rgba(packed)
        .map_or_else(|| "-".to_owned(), rgba_text);
    format!(
        " map={id} source={source} slot={slot} scale={} center={},{} pixel={packed} pixel_id={} pixel_rgba={rgba}",
        map.scale,
        map.center[0],
        map.center[1],
        runtime::map_pixel_id(packed)
    )
}

/// The map ids the world holds in a small range, for a readout that found no
/// map: the id a harness created is named instead of guessed.
fn present_maps(host: &dyn Host, level: LevelRef) -> String {
    let ids: Vec<String> = (0..=16)
        .filter(|id| level.map_data(host, *id).is_some())
        .map(|id| id.to_string())
        .collect();
    if ids.is_empty() {
        String::from("none")
    } else {
        ids.join(",")
    }
}

fn rgba_text([r, g, b, a]: [u8; 4]) -> String {
    format!("{r},{g},{b},{a}")
}

/// The off-hand slot in `Inventory`'s numbering (`player_inventory_slots`).
const OFFHAND_SLOT: u32 = 40;

/// The slot, map id and saved data of the filled map the player holds (main
/// hand first, then off hand), or a short reason for the readback line.
fn held_map(
    host: &mut dyn ServerHost,
    level: LevelRef,
    player: PlayerRef,
) -> Result<(u32, i32, MapState), String> {
    let selected = player.selected_slot(&*host).ok_or("no-selected-slot")?;
    let selected = u32::try_from(selected).map_err(|_| "bad-selected-slot")?;
    let slots = player.inventory_slots(&*host).ok_or("no-inventory")?;
    let (slot, stack) = slots
        .iter()
        .find(|(slot, _)| *slot == selected || *slot == OFFHAND_SLOT)
        .ok_or_else(|| format!("no-map-in-hand selected={selected} slots={}", slots.len()))?;
    let item = stack.item().id(&*host);
    let id = map_id_of(stack).ok_or_else(|| format!("no-map-id slot={slot} item={item}"))?;
    let map = level
        .map_data(&*host, id)
        .ok_or_else(|| format!("no-map-data id={id}"))?;
    Ok((*slot, id, map))
}

/// A stack's `minecraft:map_id` component: `horizon-items` keeps it as an int
/// under the component's id.
fn map_id_of(stack: &ItemStack) -> Option<i32> {
    let patch = stack.components()?.as_nbt();
    match tag(patch, "minecraft:map_id") {
        Some(Tag::Int(id)) => Some(*id),
        _ => None,
    }
}

/// A compound's key for `name`. [`Compound`]'s key type is UTF-16 and the API
/// does not export it, so it is taken from a string tag's own payload (the
/// same conversion a mod's NBT string uses).
fn key_tag(name: &str) -> Tag {
    Tag::String(name.into())
}

fn tag<'a>(nbt: &'a Compound, name: &str) -> Option<&'a Tag> {
    let Tag::String(utf16) = key_tag(name) else {
        return None;
    };
    nbt.get(&utf16)
}

fn block_pos(invocation: &CommandInvocation, name: &str) -> Option<[i32; 3]> {
    match invocation.argument(name) {
        Some(CommandArgumentValue::BlockPos(pos)) => Some(*pos),
        _ => None,
    }
}

fn level(host: &dyn Host, dimension: &DimensionKey) -> Option<LevelRef> {
    dimension.id(host).and_then(|id| host.level(&id))
}

/// The ordered creative-tab edit: this mod's own tab gets black moved to the
/// front (`Remove` + `InsertBefore` white) and white moved to the end
/// (`Remove` + `InsertAfter` red), exercising every ordered edit kind. The
/// readback command asserts the resulting order.
pub fn on_edit_creative_tab(host: &dyn Host, event: &mut EditCreativeModeTabContentsEvent<'_>) {
    let (namespace, path) = runtime::CREATIVE_TAB.split_once(':').unwrap_or_default();
    if event.tab.namespace() != namespace || event.tab.path() != path {
        return;
    }
    let Some(white) = item_stack(host, "cloudglass:white_cloud_glass") else {
        return;
    };
    let Some(black) = item_stack(host, "cloudglass:black_cloud_glass") else {
        return;
    };
    let Some(red) = item_stack(host, "cloudglass:red_cloud_glass") else {
        return;
    };
    event.edits.push(CreativeTabEdit::Remove {
        stack: black.clone(),
    });
    event.edits.push(CreativeTabEdit::InsertBefore {
        anchor: white.clone(),
        stack: black,
    });
    event.edits.push(CreativeTabEdit::Remove {
        stack: white.clone(),
    });
    event.edits.push(CreativeTabEdit::InsertAfter {
        anchor: red,
        stack: white,
    });
}

fn item_stack(host: &dyn Host, id: &str) -> Option<ItemStack> {
    let id = Identifier::parse(id).ok()?;
    host.item_key(&id).map(ItemStack::of)
}
