//! The app's side of waypoints: keeps the world's list in step with Spawn and Home, and turns the ones on the map into
//! the plain pins the map draws. The rules (what a waypoint is, how it is saved) are in `orvale_core::waypoint`.
use crate::map::draw::{Pin, PinShape};
use orvale_core::waypoint::{Icon, Waypoints};

impl super::App {
    /// Puts Spawn (the plaza at the seed's first landmark) and Home (if set) into the world's list. Called when a world
    /// opens and when home changes; the player's own waypoints are left as they are.
    pub(super) fn refresh_builtin_waypoints(&mut self) {
        let plan = terrane_core::plan::WorldPlan::new(self.seed);
        let plaza = &plan.landmarks[0];
        let spawn = [
            plaza.x as f32 + 0.5,
            plaza.ground + 1.0,
            plaza.z as f32 + 0.5,
        ];
        self.waypoints.set_builtins(spawn, self.home);
    }
}

/// The pins for every waypoint that is on the map.
pub fn pins_for(list: &Waypoints) -> Vec<Pin> {
    list.all()
        .iter()
        .filter(|w| w.on_map)
        .map(|w| {
            let [r, g, b] = w.rgb();
            Pin {
                x: w.at[0],
                z: w.at[2],
                color: egui::Color32::from_rgb(r, g, b),
                shape: shape_for(w.icon),
                label: w.name.clone(),
            }
        })
        .collect()
}

/// The map shape that stands for each icon. The fuller icon art is drawn in the world and the Hearthbook; on the map a
/// shape is enough to tell them apart.
pub fn shape_for(icon: Icon) -> PinShape {
    match icon {
        Icon::Pin | Icon::Cairn | Icon::Tree => PinShape::Diamond,
        Icon::House | Icon::Anvil | Icon::Chest | Icon::Bridge => PinShape::Square,
        Icon::Tent | Icon::Mountain => PinShape::Triangle,
        Icon::Star => PinShape::Star,
        Icon::Flag => PinShape::Flag,
        Icon::Skull => PinShape::Ring,
    }
}
