//! Hands the Luau scripts of Open All Interiors (AvixWinner, GPL-3.0-or-later) to VISE.
use vise_bridge::{GenericViseMod, ViseBridgeSpec};
struct Spec;
impl ViseBridgeSpec for Spec {
    const NAME: &'static str = "open-all-interiors";
}
pengvin_mod::declare_mod!(GenericViseMod<Spec>);
