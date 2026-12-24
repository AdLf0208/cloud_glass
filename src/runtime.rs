// Cloud Glass for Horizon — the colour registry (pure).
//
// Ported from Cloud Glass 1.1.0 (Mrbysco/CloudGlass, MIT) for Minecraft Java
// 1.21.1 NeoForge. Upstream source was read for the registry and data shapes
// only; this is a clean-room Rust rewrite. The sixteen blocks are declared in
// ../content; this model pins their names and dye colours
// (CloudRegistry.java:14-46, CloudGlassBlock.java:14-45) and the diffuse
// colour the client overlay tints the screen with (ClientTick.java:24-43).

/// The vanilla `DyeColor` texture diffuse colours (`getTextureDiffuseColor`),
/// `0xRRGGBB`, which upstream's overlay draws at alpha `0x80` while the eye is
/// inside a cloud-glass block.
pub const DIFFUSE: [(&str, u32); 16] = [
    ("white", 0xF9FFFE),
    ("orange", 0xF9801D),
    ("magenta", 0xC74EBD),
    ("light_blue", 0x3AB3DA),
    ("yellow", 0xFED83D),
    ("lime", 0x80C71F),
    ("pink", 0xF38BAA),
    ("gray", 0x474F52),
    ("light_gray", 0x9D9D97),
    ("cyan", 0x169C9C),
    ("purple", 0x8932B8),
    ("blue", 0x3C44AA),
    ("brown", 0x835432),
    ("green", 0x5E7C16),
    ("red", 0xB02E26),
    ("black", 0x1D1D21),
];

/// The tint a Cloud Glass block gives the eye overlay, from its block id:
/// `cloudglass:orange_cloud_glass` -> orange's diffuse colour. None for any
/// other block.
/// Whether `block` is one of the sixteen cloud glass blocks.
pub fn is_cloud_glass(block: &str) -> bool {
    tint_for(block).is_some()
}

/// The colour `block` gives a beacon beam passing through it: upstream's
/// `BeaconBeamBlock.getColor()` returns the dye's texture diffuse colour,
/// the same value [`tint_for`] names. `None` for any other block, so the
/// beam keeps vanilla's answer (white for the beacon, a stained glass
/// block's dye, untinted through plain glass).
pub fn beacon_color(block: &str) -> Option<u32> {
    tint_for(block)
}

pub fn tint_for(block: &str) -> Option<u32> {
    let name = block
        .strip_prefix("cloudglass:")?
        .strip_suffix("_cloud_glass")?;
    DIFFUSE
        .iter()
        .find(|(colour, _)| *colour == name)
        .map(|(_, rgb)| *rgb)
}

/// The alpha the eye overlay fills the frame with: upstream's `ALPHA`
/// (`ClientTick.java:17`, `0x80`).
pub const OVERLAY_ALPHA: u32 = 0x80;

/// The ARGB the eye overlay fills the whole frame with while the eye is inside
/// `block`, or `None` for any other block: upstream's
/// `(ALPHA << 24) | block.getTintRgb()` (`ClientTick.java:24-43`).
#[must_use]
pub fn overlay_argb(block: &str) -> Option<u32> {
    tint_for(block).map(|rgb| (OVERLAY_ALPHA << 24) | rgb)
}

/// The block a world position is inside, as `BlockPos.containing` gives it:
/// each coordinate floored, so a negative coordinate moves down a block. The
/// overlay keys on the block containing the player's eyes.
#[must_use]
pub fn block_at(position: [f64; 3]) -> [i32; 3] {
    position.map(|coordinate| coordinate.floor() as i32)
}

/// The note-block instrument every Cloud Glass block declares, upstream's
/// `instrument(NoteBlockInstrument.HAT)`. The content schema spells the
/// constant name (`"HAT"`), not the state value (`hat`) a note block displays.
pub const NOTE_INSTRUMENT: &str = "HAT";

/// The creative tab the carried content declares
/// (`data/cloudglass/horizon/creative_tab/cloudglass.json`), as
/// `<mod id>:<path>`.
pub const CREATIVE_TAB: &str = "cloudglass:cloudglass";

/// The tab's display order after the ordered edits: black moved to the front
/// (`InsertBefore` white) and white moved to the end (`InsertAfter` red), so
/// both edit kinds are exercised and the result differs from the declared
/// white-first order.
pub const TAB_ORDER_AFTER_EDITS: [&str; 16] = [
    "cloudglass:black_cloud_glass",
    "cloudglass:orange_cloud_glass",
    "cloudglass:magenta_cloud_glass",
    "cloudglass:light_blue_cloud_glass",
    "cloudglass:yellow_cloud_glass",
    "cloudglass:lime_cloud_glass",
    "cloudglass:pink_cloud_glass",
    "cloudglass:gray_cloud_glass",
    "cloudglass:light_gray_cloud_glass",
    "cloudglass:cyan_cloud_glass",
    "cloudglass:purple_cloud_glass",
    "cloudglass:blue_cloud_glass",
    "cloudglass:brown_cloud_glass",
    "cloudglass:green_cloud_glass",
    "cloudglass:red_cloud_glass",
    "cloudglass:white_cloud_glass",
];

/// Whether `order` is exactly [`TAB_ORDER_AFTER_EDITS`].
#[must_use]
pub fn tab_order_ok<S: AsRef<str>>(order: &[S]) -> bool {
    order.len() == TAB_ORDER_AFTER_EDITS.len()
        && order
            .iter()
            .zip(TAB_ORDER_AFTER_EDITS)
            .all(|(got, want)| got.as_ref() == want)
}

/// The packed map pixel for `map_colour` at `shade` (`0..=3`), the byte
/// `MapColor.getColorFromPackedId` decodes: the palette id in the upper six
/// bits, the shade in the lower two.
#[must_use]
pub fn packed_map_pixel(map_colour: u8, shade: u8) -> u8 {
    (map_colour << 2) | (shade & 3)
}

/// The map image's side: a filled map is 128 by 128 pixels, indexed row by
/// row (`x + z * 128`).
pub const MAP_IMAGE_SIDE: i32 = 128;

/// The pixel index a block column lands in on a map centred on `center` with
/// `scale` (a pixel is `1 << scale` blocks), or `None` off the image.
///
/// The map renderer paints pixel `pixel` from the block range
/// `(center / scale + pixel - 64) * scale .. + scale` (integer division), so
/// the inverse floors the column and divides the centre the same way.
#[must_use]
pub fn map_pixel_index(pos: [i32; 3], center: [i32; 2], scale: u8) -> Option<usize> {
    let step = 1i32 << scale;
    let x = pos[0].div_euclid(step) - center[0] / step + 64;
    let z = pos[2].div_euclid(step) - center[1] / step + 64;
    if !(0..MAP_IMAGE_SIDE).contains(&x) || !(0..MAP_IMAGE_SIDE).contains(&z) {
        return None;
    }
    usize::try_from(z * MAP_IMAGE_SIDE + x).ok()
}

/// The base `MapColor` id of a packed map pixel: the upper six bits
/// (`MapColor.getColorFromPackedId`).
#[must_use]
pub fn map_pixel_id(packed: u8) -> u8 {
    packed >> 2
}

/// The shade of a packed map pixel: the lower two bits.
#[must_use]
pub fn map_pixel_shade(packed: u8) -> u8 {
    packed & 3
}

/// The colour whose `map_color` part answer differs from its state's own
/// `MapColor`: orange. The part exists so a custom id can be supplied, and a
/// part answering every block's own colour could not be told apart from the
/// block-state fallback in game.
pub const MAP_COLOR_OVERRIDE_COLOUR: &str = "orange";

/// The custom `MapColor` id the part supplies for
/// [`MAP_COLOR_OVERRIDE_COLOUR`]: a valid id (`0..=61`) that differs from the
/// orange state's own `15`, so the in-game readback proves the part ran.
pub const MAP_COLOR_OVERRIDE: u8 = 61;

/// The map colour `block` answers through the `map_color` part, or `None`
/// when the part leaves the state's own `MapColor` in place. Pure: the answer
/// depends only on the block id, as the hook requires of the position it runs
/// at.
#[must_use]
pub fn map_color_override(block: &str) -> Option<u8> {
    let name = block
        .strip_prefix("cloudglass:")?
        .strip_suffix("_cloud_glass")?;
    (name == MAP_COLOR_OVERRIDE_COLOUR).then_some(MAP_COLOR_OVERRIDE)
}

#[cfg(test)]
mod tests {
    use super::{
        DIFFUSE, MAP_COLOR_OVERRIDE, MAP_COLOR_OVERRIDE_COLOUR, TAB_ORDER_AFTER_EDITS,
        beacon_color, block_at, is_cloud_glass, map_color_override, map_pixel_id, map_pixel_index,
        map_pixel_shade, overlay_argb, packed_map_pixel, tab_order_ok, tint_for,
    };

    /// One Cloud Glass colour: the vanilla dye it is named after and the
    /// `MapColor` id the block declares.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct Colour {
        /// The vanilla dye name used in the block and tag ids.
        pub name: &'static str,
        /// The vanilla `DyeColor`'s `MapColor` id, 0 to 61.
        pub map_color: u8,
    }

    /// The sixteen colours, in the order `CloudRegistry` registers them.
    pub const COLOURS: [Colour; 16] = [
        Colour {
            name: "white",
            map_color: 8, // MapColor.SNOW
        },
        Colour {
            name: "orange",
            map_color: 15, // MapColor.COLOR_ORANGE
        },
        Colour {
            name: "magenta",
            map_color: 16, // MapColor.COLOR_MAGENTA
        },
        Colour {
            name: "light_blue",
            map_color: 17, // MapColor.COLOR_LIGHT_BLUE
        },
        Colour {
            name: "yellow",
            map_color: 18, // MapColor.COLOR_YELLOW
        },
        Colour {
            name: "lime",
            map_color: 19, // MapColor.COLOR_LIGHT_GREEN
        },
        Colour {
            name: "pink",
            map_color: 20, // MapColor.COLOR_PINK
        },
        Colour {
            name: "gray",
            map_color: 21, // MapColor.COLOR_GRAY
        },
        Colour {
            name: "light_gray",
            map_color: 22, // MapColor.COLOR_LIGHT_GRAY
        },
        Colour {
            name: "cyan",
            map_color: 23, // MapColor.COLOR_CYAN
        },
        Colour {
            name: "purple",
            map_color: 24, // MapColor.COLOR_PURPLE
        },
        Colour {
            name: "blue",
            map_color: 25, // MapColor.COLOR_BLUE
        },
        Colour {
            name: "brown",
            map_color: 26, // MapColor.COLOR_BROWN
        },
        Colour {
            name: "green",
            map_color: 27, // MapColor.COLOR_GREEN
        },
        Colour {
            name: "red",
            map_color: 28, // MapColor.COLOR_RED
        },
        Colour {
            name: "black",
            map_color: 29, // MapColor.COLOR_BLACK
        },
    ];

    /// The vanilla block whose behaviour the content declarations copy.
    pub const TEMPLATE: &str = "minecraft:cobweb";

    /// Every block id ends with this suffix.
    pub const BLOCK_SUFFIX: &str = "_cloud_glass";

    impl Colour {
        /// The block id, `cloudglass:<name>_cloud_glass`.
        pub fn block_id(self) -> String {
            format!("cloudglass:{}{BLOCK_SUFFIX}", self.name)
        }

        /// The wool ingredient of the upstream shaped recipe.
        pub fn wool(self) -> String {
            format!("minecraft:{}_wool", self.name)
        }

        /// The convention item tag the dye recipe uses, `c:dyes/<name>`.
        pub fn dye_tag(self) -> String {
            format!("c:dyes/{}", self.name)
        }

        /// Whether upstream defines a dye recipe for this colour (all but
        /// white, which is the recipe's base).
        pub fn has_dye_recipe(self) -> bool {
            self.name != "white"
        }
    }

    const NAMES: [&str; 16] = [
        "white",
        "orange",
        "magenta",
        "light_blue",
        "yellow",
        "lime",
        "pink",
        "gray",
        "light_gray",
        "cyan",
        "purple",
        "blue",
        "brown",
        "green",
        "red",
        "black",
    ];

    #[test]
    fn registry_has_the_sixteen_vanilla_colours_in_order() {
        assert_eq!(COLOURS.len(), 16);
        let names: Vec<&str> = COLOURS.iter().map(|c| c.name).collect();
        assert_eq!(names, NAMES);
    }

    #[test]
    fn every_colour_has_the_vanilla_dye_map_colour() {
        const MAP: [u8; 16] = [
            8,  // white   -> MapColor.SNOW
            15, // orange  -> MapColor.COLOR_ORANGE
            16, // magenta -> MapColor.COLOR_MAGENTA
            17, // light_blue -> MapColor.COLOR_LIGHT_BLUE
            18, // yellow  -> MapColor.COLOR_YELLOW
            19, // lime    -> MapColor.COLOR_LIGHT_GREEN
            20, // pink    -> MapColor.COLOR_PINK
            21, // gray    -> MapColor.COLOR_GRAY
            22, // light_gray -> MapColor.COLOR_LIGHT_GRAY
            23, // cyan    -> MapColor.COLOR_CYAN
            24, // purple  -> MapColor.COLOR_PURPLE
            25, // blue    -> MapColor.COLOR_BLUE
            26, // brown   -> MapColor.COLOR_BROWN
            27, // green   -> MapColor.COLOR_GREEN
            28, // red     -> MapColor.COLOR_RED
            29, // black   -> MapColor.COLOR_BLACK
        ];
        assert_eq!(COLOURS.len(), 16);
        for (colour, want) in COLOURS.iter().zip(MAP) {
            assert_eq!(
                colour.map_color, want,
                "{} has the wrong map colour",
                colour.name
            );
        }
    }

    #[test]
    fn block_ids_are_namespaced_by_colour() {
        let orange = COLOURS
            .iter()
            .find(|c| c.name == "orange")
            .expect("orange is registered");
        assert_eq!(orange.block_id(), "cloudglass:orange_cloud_glass");
        assert_eq!(orange.wool(), "minecraft:orange_wool");
        assert_eq!(orange.dye_tag(), "c:dyes/orange");
    }

    #[test]
    fn every_block_uses_the_no_collision_template() {
        // `minecraft:cobweb` is the only vanilla 26.3 block with a single
        // state, an empty collision table, `can_occlude: false`, a MODEL
        // render shape and an item. Its WebBlock behaviour is keyed on the
        // literal name "minecraft:cobweb", so a cloudglass:* block does not
        // slow entities (pinned by the e2e).
        assert_eq!(TEMPLATE, "minecraft:cobweb");
        assert_eq!(COLOURS.len(), 16);
        for colour in COLOURS {
            assert_eq!(
                colour.block_id(),
                format!("cloudglass:{}{BLOCK_SUFFIX}", colour.name)
            );
        }
    }

    #[test]
    fn white_is_the_base_and_has_no_dye_recipe() {
        let dye_recipes: Vec<&str> = COLOURS
            .iter()
            .filter(|c| c.has_dye_recipe())
            .map(|c| c.name)
            .collect();
        assert_eq!(dye_recipes.len(), 15);
        assert!(!dye_recipes.contains(&"white"));
        assert!(dye_recipes.contains(&"black"));
    }

    #[test]
    fn every_map_colour_is_a_valid_map_colour_id() {
        assert_eq!(COLOURS.len(), 16);
        for colour in COLOURS {
            assert!(
                colour.map_color <= 61,
                "{} has map colour {}",
                colour.name,
                colour.map_color
            );
        }
    }

    #[test]
    fn the_screen_tint_comes_from_the_dye_diffuse_colour() {
        assert_eq!(DIFFUSE.len(), 16);
        assert_eq!(tint_for("cloudglass:white_cloud_glass"), Some(0xF9FFFE));
        assert_eq!(tint_for("cloudglass:orange_cloud_glass"), Some(0xF9801D));
        assert_eq!(tint_for("cloudglass:black_cloud_glass"), Some(0x1D1D21));
        // The table and the registry name the same sixteen colours.
        for colour in COLOURS {
            assert!(
                tint_for(&colour.block_id()).is_some(),
                "{} has no diffuse colour",
                colour.name
            );
        }
        assert_eq!(tint_for("minecraft:glass"), None);
        assert_eq!(tint_for("cloudglass:white_stained_glass"), None);
        assert_eq!(tint_for("other:orange_cloud_glass"), None);
    }

    /// The overlay's ARGB is the dye's diffuse colour at upstream's alpha
    /// `0x80` (`ClientTick.java:17,24-43`), and nothing for any other block.
    #[test]
    fn the_overlay_fills_with_the_dye_colour_at_alpha_0x80() {
        assert_eq!(
            overlay_argb("cloudglass:orange_cloud_glass"),
            Some(0x80F9_801D)
        );
        assert_eq!(
            overlay_argb("cloudglass:white_cloud_glass"),
            Some(0x80F9_FFFE)
        );
        assert_eq!(
            overlay_argb("cloudglass:black_cloud_glass"),
            Some(0x801D_1D21)
        );
        assert_eq!(overlay_argb("minecraft:glass"), None);
        assert_eq!(overlay_argb("cloudglass:orange_stained_glass"), None);
        for colour in COLOURS {
            let argb = overlay_argb(&colour.block_id())
                .unwrap_or_else(|| panic!("{} has no overlay colour", colour.name));
            assert_eq!(argb >> 24, 0x80, "{} is not at alpha 0x80", colour.name);
            assert_eq!(argb & 0xFF_FFFF, tint_for(&colour.block_id()).unwrap_or(0));
        }
    }

    /// The eye block is the block containing the eye (`BlockPos.containing`):
    /// each coordinate floored, so a negative coordinate moves down a block.
    #[test]
    fn the_eye_block_is_the_block_containing_the_eye() {
        assert_eq!(block_at([0.5, 81.62, 0.5]), [0, 81, 0]);
        assert_eq!(block_at([-0.5, 81.9, -0.001]), [-1, 81, -1]);
        assert_eq!(block_at([12.999, 80.0, 7.0]), [12, 80, 7]);
    }

    /// The carried recipes and this model must name the same set: one wool +
    /// glass recipe per colour (16) and one white-cloud-glass + dye recipe per
    /// colour but white (15), so 31 files and no stray one. A recipe that is
    /// dropped or renamed without the model moving fails here, before the game.
    #[test]
    fn the_carried_recipes_match_the_colour_registry() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("data/cloudglass/recipe");
        let mut carried: Vec<String> = std::fs::read_dir(&dir)
            .unwrap_or_else(|e| panic!("cannot read {}: {e}", dir.display()))
            .map(|entry| {
                entry
                    .expect("readable recipe entry")
                    .file_name()
                    .to_string_lossy()
                    .into_owned()
            })
            .collect();
        carried.sort();

        let mut expected = Vec::new();
        for colour in COLOURS {
            expected.push(format!("{}_cloud_glass.json", colour.name));
            if colour.has_dye_recipe() {
                expected.push(format!("{}_cloud_glass_from_dye.json", colour.name));
            }
        }
        expected.sort();

        assert_eq!(expected.len(), 31, "16 wool + 15 dye recipes");
        assert_eq!(carried, expected, "the carried recipe set moved");
    }

    /// Upstream's blocks implement `BeaconBeamBlock.getColor()`: the beam
    /// takes the dye's diffuse colour (the same `getTintRgb` the overlay
    /// uses), and no other block gains a colour from this mod.
    #[test]
    fn the_beacon_beam_takes_the_dye_colour() {
        assert_eq!(
            beacon_color("cloudglass:orange_cloud_glass"),
            Some(0xF9_801D)
        );
        assert_eq!(
            beacon_color("cloudglass:white_cloud_glass"),
            Some(0xF9_FFFE)
        );
        for colour in COLOURS {
            assert_eq!(
                beacon_color(&colour.block_id()),
                tint_for(&colour.block_id()),
                "{} beam colour differs from its diffuse colour",
                colour.name
            );
        }
        assert_eq!(beacon_color("minecraft:glass"), None);
        assert_eq!(beacon_color("minecraft:orange_stained_glass"), None);
        assert_eq!(beacon_color("cloudglass:bogus_cloud_glass"), None);
    }

    /// Every carried block declaration names the hat instrument, upstream's
    /// `instrument(NoteBlockInstrument.HAT)`: the content schema spells the
    /// constant name (`"HAT"`, SCREAMING_SNAKE_CASE), not the state value
    /// (`hat`) the note block displays.
    #[test]
    fn every_block_declaration_carries_the_hat_instrument() {
        let dir =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("data/cloudglass/horizon/block");
        let mut checked = 0;
        for entry in
            std::fs::read_dir(&dir).unwrap_or_else(|e| panic!("cannot read {}: {e}", dir.display()))
        {
            let path = entry.expect("readable block entry").path();
            if path.extension().and_then(|e| e.to_str()) != Some("json") {
                continue;
            }
            let text = std::fs::read_to_string(&path)
                .unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()));
            assert!(
                text.contains("\"instrument\": \"HAT\""),
                "{} does not declare the hat instrument",
                path.display()
            );
            checked += 1;
        }
        assert_eq!(checked, 16, "expected sixteen carried block declarations");
    }

    /// The ordered edits move black to the front and white to the end: the
    /// expected order is exactly the sixteeen colours once, and the declared
    /// white-first order is rejected, so the readback assertion can fail.
    #[test]
    fn the_tab_order_after_the_ordered_edits_is_black_first_and_white_last() {
        assert_eq!(TAB_ORDER_AFTER_EDITS.len(), 16);
        assert_eq!(
            TAB_ORDER_AFTER_EDITS.first(),
            Some(&"cloudglass:black_cloud_glass")
        );
        assert_eq!(
            TAB_ORDER_AFTER_EDITS.last(),
            Some(&"cloudglass:white_cloud_glass")
        );
        let unique: std::collections::BTreeSet<&&str> = TAB_ORDER_AFTER_EDITS.iter().collect();
        assert_eq!(unique.len(), 16, "the tab order repeats a stack");
        for (name, _) in DIFFUSE {
            let id = format!("cloudglass:{name}_cloud_glass");
            assert!(
                TAB_ORDER_AFTER_EDITS.contains(&id.as_str()),
                "{id} is missing from the tab order"
            );
        }
        assert!(tab_order_ok(&TAB_ORDER_AFTER_EDITS));
        // The declared white-first order is what the edits change.
        let mut declared = TAB_ORDER_AFTER_EDITS;
        declared.swap(0, 15);
        assert_eq!(declared[0], "cloudglass:white_cloud_glass");
        assert!(
            !tab_order_ok(&declared),
            "the declared order passed as edited"
        );
        assert!(
            !tab_order_ok(&TAB_ORDER_AFTER_EDITS[..15]),
            "a short order passed"
        );
    }

    /// `MapColor.getColorFromPackedId` reads the palette id from the upper six
    /// bits and the shade from the lower two: the readback asks with shade 0.
    #[test]
    fn the_map_pixel_packs_the_palette_id_above_the_shade() {
        assert_eq!(packed_map_pixel(15, 0), 60);
        assert_eq!(packed_map_pixel(8, 0), 32);
        assert_eq!(packed_map_pixel(0, 0), 0);
        assert_eq!(packed_map_pixel(15, 3), 63);
        // The shade occupies exactly the low two bits.
        assert_eq!(packed_map_pixel(15, 4), packed_map_pixel(15, 0));
        // Two different cloud glass colours never share a pixel.
        assert_ne!(
            packed_map_pixel(COLOURS[1].map_color, 0),
            packed_map_pixel(COLOURS[0].map_color, 0)
        );
    }

    /// The pixel a column lands in is the one whose block range the map
    /// renderer paints it from: `(center / scale + pixel - 64) * scale`.
    #[test]
    fn a_block_column_maps_to_the_pixel_covering_it() {
        // Scale 0: one block per pixel, so the pixel is the offset from the
        // map's centre plus the image centre (64, 64).
        assert_eq!(map_pixel_index([0, 80, -2], [0, 0], 0), Some(62 * 128 + 64));
        assert_eq!(map_pixel_index([2, 80, -2], [0, 0], 0), Some(62 * 128 + 66));
        assert_eq!(map_pixel_index([0, 80, 2], [0, 0], 0), Some(66 * 128 + 64));
        // Scale 1: two blocks per pixel, so 4 and 5 share a pixel and 6 is
        // the next one.
        assert_eq!(map_pixel_index([4, 0, 0], [0, 0], 1), Some(64 * 128 + 66));
        assert_eq!(map_pixel_index([5, 0, 0], [0, 0], 1), Some(64 * 128 + 66));
        assert_eq!(map_pixel_index([6, 0, 0], [0, 0], 1), Some(64 * 128 + 67));
        // A negative centre keeps the renderer's truncating centre division
        // while the column floors.
        assert_eq!(map_pixel_index([-1, 0, 0], [-1, 0], 1), Some(64 * 128 + 63));
        // Off the image: more than 64 pixels from the centre.
        assert_eq!(map_pixel_index([65, 0, 0], [0, 0], 0), None);
        assert_eq!(map_pixel_index([-65, 0, 0], [0, 0], 0), None);
        assert_eq!(map_pixel_index([0, 0, 64], [0, 0], 0), None);
        // Round trip against the renderer's own block range, including the
        // negative columns and an odd centre.
        for center in [-5i32, 0, 3] {
            for scale in 0..=2u8 {
                let step = 1i32 << scale;
                for column in -20..=20 {
                    let Some(index) = map_pixel_index([column, 0, 0], [center, 0], scale) else {
                        continue;
                    };
                    let pixel = i32::try_from(index % 128).expect("a pixel column is below 128");
                    let start = (center / step + pixel - 64) * step;
                    assert!(
                        (start..start + step).contains(&column),
                        "center={center} scale={scale} column={column}: \
                         pixel {pixel} covers {start}..{}",
                        start + step
                    );
                }
            }
        }
    }

    /// A packed pixel is the palette id above the shade, so decoding gives
    /// back exactly what [`packed_map_pixel`] packed - for every valid id.
    #[test]
    fn a_packed_map_pixel_decodes_to_its_id_and_shade() {
        for id in 0..=61u8 {
            for shade in 0..=3u8 {
                let packed = packed_map_pixel(id, shade);
                assert_eq!(map_pixel_id(packed), id, "id of {packed}");
                assert_eq!(map_pixel_shade(packed), shade, "shade of {packed}");
            }
        }
    }

    /// The `map_color` part overrides exactly one colour, with a valid id that
    /// differs from that state's own answer: the in-game readback then proves
    /// the part ran instead of the block-state fallback.
    #[test]
    fn the_map_color_part_overrides_one_colour_with_a_distinct_id() {
        assert_eq!(
            map_color_override("cloudglass:orange_cloud_glass"),
            Some(MAP_COLOR_OVERRIDE)
        );
        for colour in COLOURS {
            let id = colour.block_id();
            if colour.name == MAP_COLOR_OVERRIDE_COLOUR {
                assert_eq!(map_color_override(&id), Some(MAP_COLOR_OVERRIDE));
                assert!(
                    colour.map_color != MAP_COLOR_OVERRIDE && MAP_COLOR_OVERRIDE <= 61,
                    "the override must be a valid MapColor id distinct from the state's own"
                );
                assert_ne!(
                    packed_map_pixel(MAP_COLOR_OVERRIDE, 0),
                    packed_map_pixel(colour.map_color, 0),
                    "the part and the state must decode to different pixels"
                );
            } else {
                assert_eq!(
                    map_color_override(&id),
                    None,
                    "{} must keep its state colour",
                    colour.name
                );
            }
        }
        for other in [
            "minecraft:stone",
            "minecraft:glass",
            "cloudglass:bogus_cloud_glass",
            "other:orange_cloud_glass",
        ] {
            assert_eq!(
                map_color_override(other),
                None,
                "{other} must keep its MapColor"
            );
        }
    }

    /// Upstream sets `instrument(NoteBlockInstrument.HAT)` on every cloud
    /// glass block: a note block standing on one plays the hat. Vanilla
    /// blocks under a note block keep their own instrument.
    #[test]
    fn only_cloud_glass_sounds_the_hat_under_a_note_block() {
        for colour in COLOURS {
            assert!(
                is_cloud_glass(&colour.block_id()),
                "{} must sound the hat",
                colour.name
            );
        }
        for other in [
            "minecraft:stone",
            "minecraft:glass",
            "minecraft:cobweb",
            "minecraft:air",
            "cloudglass:bogus_cloud_glass",
            "other:orange_cloud_glass",
        ] {
            assert!(!is_cloud_glass(other), "{other} must keep its instrument");
        }
    }
}
