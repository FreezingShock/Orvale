//! The F1 hide move: each HUD piece slides toward its own screen edge as the move plays, and back again.
//!
//! The pieces are egui layers the HUD already paints (the hotbar, the FPS plate, the time label, the button
//! sidebar, the item title and the minimap). Each one is moved after its shapes are laid out, with egui's layer
//! transform, so no piece's own drawing code changes. The move's progress comes from the app's shared `Tween`.

use egui::emath::TSTransform;
use egui::{Context, Id, LayerId, Order, Vec2};
use terrane_ui::motion::smooth;

/// One HUD piece: the egui layer it paints to, and the unit direction it slides toward when hidden.
struct Piece {
    layer: LayerId,
    dir: Vec2,
}

fn pieces() -> Vec<Piece> {
    let mut v = vec![
        // The hotbar is an egui area, so its layer is the area's (Middle order, same id).
        Piece {
            layer: LayerId::new(Order::Middle, Id::unique("hud_hotbar")),
            dir: Vec2::new(0.0, 1.0),
        },
        Piece {
            layer: LayerId::new(Order::Foreground, Id::unique("item-title")),
            dir: Vec2::new(0.0, 1.0),
        },
        Piece {
            layer: LayerId::new(Order::Foreground, Id::unique("readout")),
            dir: Vec2::new(-1.0, -1.0),
        },
        Piece {
            layer: LayerId::new(Order::Foreground, Id::unique("sky-hud")),
            dir: Vec2::new(0.0, -1.0),
        },
        Piece {
            layer: LayerId::new(Order::Background, Id::unique("button-line")),
            dir: Vec2::new(0.0, 1.0),
        },
        Piece {
            layer: LayerId::new(Order::Background, Id::unique("button-side-bg")),
            dir: Vec2::new(1.0, 0.0),
        },
        Piece {
            layer: LayerId::new(Order::Foreground, Id::unique("button-side")),
            dir: Vec2::new(1.0, 0.0),
        },
        // The info sidebar sits under the minimap and leaves toward the right edge.
        Piece {
            layer: LayerId::new(Order::Foreground, Id::unique("info-side")),
            dir: Vec2::new(1.0, 0.0),
        },
        // The minimap sits top right.
        Piece {
            layer: LayerId::new(Order::Background, Id::unique("world_map_mini")),
            dir: Vec2::new(0.0, -1.0),
        },
    ];
    // The vitals row (health, armour and the rest) above the hotbar: an area of its own.
    v.push(Piece {
        layer: LayerId::new(Order::Middle, Id::unique("hud_vitals")),
        dir: Vec2::new(0.0, 1.0),
    });
    v.push(Piece {
        layer: LayerId::new(Order::Middle, Id::unique("hud_breath")),
        dir: Vec2::new(0.0, 1.0),
    });
    // The six bottom-right buttons (map, book, Pack, pause, mode, conjure) are six areas, each with its own id.
    for i in 0..6usize {
        v.push(Piece {
            layer: LayerId::new(Order::Middle, Id::unique(("hud_button", i))),
            dir: Vec2::new(0.0, 1.0),
        });
    }
    v
}

/// The glass slide for a group of HUD pieces this frame, in points: `dir` times the screen span it moves across.
pub fn glass_offset(screen: egui::Rect, dir: Vec2, shown: f32) -> Vec2 {
    let away = away(shown);
    let span = if dir.x != 0.0 {
        screen.width()
    } else {
        screen.height()
    };
    dir * span * away
}

/// How far a piece has slid, as a share of its full move: 0 when shown, 1 when hidden.
pub fn away(shown: f32) -> f32 {
    1.0 - smooth(shown)
}

/// Slides every HUD piece for this frame. `shown` is the move's linear progress: 1 with the HUD up, 0 with it hidden.
/// Call it after the HUD is laid out in the frame, so each piece's shapes are already in its layer.
pub fn apply(ctx: &Context, shown: f32) {
    let away = away(shown);
    if away <= 0.0005 {
        return;
    }
    let screen = ctx.content_rect();
    for piece in pieces() {
        // A piece moves its own span: a horizontal piece its width of the screen, a vertical one its height.
        let span = if piece.dir.x != 0.0 {
            screen.width()
        } else {
            screen.height()
        };
        let offset = piece.dir * span * away;
        ctx.transform_layer_shapes(piece.layer, TSTransform::from_translation(offset));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shown_is_still_and_hidden_is_fully_away() {
        assert_eq!(away(1.0), 0.0);
        assert_eq!(away(0.0), 1.0);
    }

    #[test]
    fn the_move_is_monotonic() {
        let mut last = 0.0;
        for i in 0..=10 {
            let a = away(1.0 - i as f32 / 10.0);
            assert!(a >= last - 1e-6);
            last = a;
        }
    }
}
