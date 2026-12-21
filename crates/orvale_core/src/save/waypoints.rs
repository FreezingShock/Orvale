//! A world's waypoints on disk: `saves/seed_<n>/waypoints.txt`, beside the player save and `home.txt`. The format and the
//! rules are in `crate::waypoint`. Every write goes through `store::write_atomic`, so a crash keeps the old file.
use super::store::{read_backed, world_dir, write_atomic};
use crate::waypoint::Waypoints;
use std::{io, path::Path};

/// The file in each world's folder that holds the player's waypoints.
pub const WAYPOINTS_FILE: &str = "waypoints.txt";

/// The waypoints saved for `seed`. A missing or unreadable file gives an empty list, never an error.
pub fn read(root: &Path, seed: u64) -> Waypoints {
    let path = world_dir(root, seed).join(WAYPOINTS_FILE);
    read_backed(&path, "Your waypoints", |t| {
        (!t.trim().is_empty())
            .then(|| Waypoints::from_text(t))
            .ok_or_else(|| "empty".to_owned())
    })
    .value
    .unwrap_or_else(Waypoints::new)
}

/// Writes the waypoints for `seed`, replacing the file.
pub fn write(root: &Path, seed: u64, list: &Waypoints) -> io::Result<()> {
    write_atomic(
        &world_dir(root, seed).join(WAYPOINTS_FILE),
        list.to_text().as_bytes(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use crate::waypoint::Icon;

    #[test]
    fn waypoints_round_trip_per_world() {
        let root = std::env::temp_dir().join(format!("orvale_wp_{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let mut list = Waypoints::new();
        list.add("Camp", Icon::Tent, 2, [1.0, 2.0, 3.0]).unwrap();
        write(&root, 7, &list).unwrap();
        assert_eq!(read(&root, 7).own_count(), 1);
        // Another world has its own list.
        assert_eq!(read(&root, 8).own_count(), 0);
        let _ = fs::remove_dir_all(&root);
    }
}
