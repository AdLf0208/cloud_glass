//! Cloud Glass — the one `impl Hooks` at the crate root, and the pure colour registry.
//!
//! The sixteen semi-transparent, no-collision blocks are **content**, not code: their
//! declarations, models, textures, recipes, loot and tags live in `data/` and `assets/`
//! inside this same `.hmod`, exactly as the retired content package carried them. Nothing
//! is registered from Rust.
//!
//! [`runtime`] is the port's pure model, carried byte-identical from the retired bundle's
//! `runtime.rs`. Its non-test half pins the dye colours upstream's eye overlay tints with, the
//! overlay's ARGB and the eye-block rule; the rest of the module is the registry description
//! and its tests, so `cargo test` checks the carried facts without the game. [`support`] is
//! the glue: the one `gui_layer_pre` moment. Keep game access out of `runtime`.

pub mod runtime;
pub mod support;

/// The mod instance the generated `hooks()` boxes once for the session.
#[derive(Default)]
struct Mod;

#[mod_api::horizon_mod]
impl mod_api::Hooks for Mod {
    /// Attach the beam-tint part to every Cloud Glass block: the part's
    /// `beacon_color_multiplier` answers the dye colour a beacon beam
    /// through that block takes, on both sides.
    fn register(&self, r: &mut dyn mod_api::Registrar, _: &mod_api::RegistrationContext) {
        for (name, _) in runtime::DIFFUSE {
            let key = r.block_key(&format!("cloudglass:{name}_cloud_glass"));
            r.block_part(key, support::CloudGlassPart);
        }
    }

    /// A note block is about to play: over a Cloud Glass block it plays the
    /// hat, upstream's `instrument(HAT)`. [`support::on_note_block_play`]
    /// reads the block below the note block and sets the instrument.
    fn note_block_play(
        &self,
        level: &dyn mod_api::LevelHost,
        event: &mut mod_api::NoteBlockPlayEvent<'_>,
    ) -> mod_api::Flow {
        support::on_note_block_play(level, event);
        mod_api::Flow::Continue
    }

    /// Before the layer above vanilla's camera overlays: the eye overlay
    /// upstream's `ClientTick` registers there. [`support::on_gui_layer_pre`]
    /// reads the block at the player's eye and fills the frame with its dye
    /// colour at alpha `0x80`.
    fn gui_layer_pre(
        &self,
        host: &dyn mod_api::ClientHost,
        event: &mut mod_api::GuiLayerPreEvent<'_>,
    ) -> mod_api::Flow {
        support::on_gui_layer_pre(host, event);
        mod_api::Flow::Continue
    }

    /// The ordered creative-catalog edit: [`support::on_edit_creative_tab`]
    /// moves black to the front and white to the end of this mod's own tab
    /// with `InsertBefore`/`InsertAfter`, so both ordered edit kinds run.
    fn edit_creative_mode_tab_contents(
        &self,
        host: &dyn mod_api::Host,
        event: &mut mod_api::EditCreativeModeTabContentsEvent<'_>,
    ) {
        support::on_edit_creative_tab(host, event);
    }

    /// The two readback commands: `/cloudglass tabs` (the built catalog's tab
    /// order) and `/cloudglass map <pos>` (a state's resolved map colour and
    /// decoded RGBA).
    fn register_commands(
        &self,
        _host: &mut dyn mod_api::ServerHost,
        event: &mut mod_api::RegisterCommandsEvent<'_>,
    ) {
        support::on_register_commands(event);
    }

    /// Run the commands [`Self::register_commands`] added; every other command
    /// continues to the game.
    fn run_mod_command(
        &self,
        host: &mut dyn mod_api::ServerHost,
        event: &mut mod_api::RunModCommandEvent<'_>,
    ) -> mod_api::Flow {
        support::on_run_mod_command(host, event)
    }
}
