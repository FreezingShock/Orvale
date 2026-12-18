//! The underside of the island: how deep and what shape the ground goes below the top layer.
use super::*;

pub(super) fn bottom_for(top: i32, inside_by: f64) -> i32 {
    top - 6 - (inside_by / 3.0).clamp(0.0, 30.0) as i32
}
