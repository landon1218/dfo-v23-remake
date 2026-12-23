//! Where the doors between the rooms of a dungeon work.

use crate::Ground;

/// How near counts as touching a door, across and in depth, for those to the left and right and for those up and down.
/// Guesses, but with doors much deeper than this one could not walk past the upper one of a room in White Night, and with
/// shallower ones some could not be touched (`crates/dfo-sim/tests/rooms.rs`).
pub const DOOR_REACH: [[f32; 2]; 2] = [[45.0, 35.0], [45.0, 20.0]];

/// Half as wide and deep as players are.
const WHO: [f32; 2] = [20.0, 5.0];
/// Steps are up to 2 px deep, so one can come to a stop that much before the end of the floor.
const SPARE: f32 = 4.0;

/// Where the doors work: where the map says, but at least so near that whoever walks straight at one touches it.
/// The floor ends a few pixels short of many, and of the left one of `draconiantower/(3,2)e1823.map` far from it.
pub fn doorsteps(ground: &Ground, mut gates: [[f32; 2]; 4]) -> [[f32; 2]; 4] {
    for (side, gate) in gates.iter_mut().enumerate() {
        let reach = DOOR_REACH[side / 2];
        let stands = |off: [f32; 2]| ground.fits([gate[0] + off[0], gate[1] + off[1]], WHO, false);
        // Into the room from here.
        let (axis, inward) = (side / 2, if side % 2 == 0 { 1.0 } else { -1.0 });
        let ahead = |n: i32| if axis == 0 { [n as f32 * inward, 0.0] } else { [0.0, n as f32 * inward] };
        if let Some(n) = (0..=60).find(|n| stands(ahead(*n))) {
            gate[axis] += (n as f32 + SPARE - reach[axis]).max(0.0) * inward;
            continue;
        }
        let spots = (-60..=60).flat_map(|x| (-60..=60).map(move |y| [x as f32 * 3.0, y as f32 * 3.0]));
        // How far off as a share of what is near enough.
        let far = |off: &[f32; 2]| (off[0] / reach[0]).hypot(off[1] / reach[1]);
        let Some(off) = spots.filter(|o| stands(*o)).min_by(|a, b| far(a).total_cmp(&far(b))) else { continue };
        if (0..2).any(|i| off[i].abs() > reach[i]) {
            *gate = [gate[0] + off[0], gate[1] + off[1]];
        }
    }
    gates
}
