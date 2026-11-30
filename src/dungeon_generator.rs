use std::fmt::self;

use rand::RngExt;
use rand_distr::{Distribution, Normal};

// Dimensions for overall dungeon
const DUNGEON_HEIGHT: usize = 25;
const DUNGEON_WIDTH: usize = 45;

// Max number of rooms the algorithm attempts to generate before stopping
// It is possible the actual number of rooms generated is lower if the algorithm fails to generate rooms enough times
const MAX_ROOMS: usize = 10;
const MAX_ROOM_AREA: usize = 25;
const MIN_ROOM_AREA: usize = 4;

// Maximum number of times to attempt to generate a room that doesn't overlap and existing room before the algorithm stops
const MAX_FAILED_ATTEMPTS: usize = 100;

// Struct to represent the different types of tiles
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tile {
    Wall,
    Floor,
}

// Render usable display output for
impl fmt::Display for Tile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Floor => write!(f, " "),
            Self::Wall => write!(f, ".")
        }
    }
}

pub fn generate_dungeon() -> [[Tile; DUNGEON_WIDTH]; DUNGEON_HEIGHT] {
    let mut grid = [[Tile::Wall; DUNGEON_WIDTH]; DUNGEON_HEIGHT];

    // Create the rooms in the dungeon, placed randomly
    let rooms = make_rooms(&mut grid);

    // Create hallways to connect the rooms together
    connect_rooms(&mut grid, &rooms);
    grid
}

// Modifies the grid passed in to have rooms
// First choose a random room length & random room height
// Next, choose a random coordinate for the top-left corner of the room
// the coord should be at least 1 tile away from the top edge & the left edge
// and > the room height from the bottom edge and > the room width from the right edge

// Returns a vector with the center of each room cord for connecting the rooms together easily

// TODO: Completely replace this guess and check algorithm with something way more efficient
fn make_rooms(grid: &mut [[Tile; DUNGEON_WIDTH]; DUNGEON_HEIGHT]) -> Vec<(usize, usize)> {
    // Store coords for room center to return them bc the algorithm to connec the rooms together needs them

    let mut rooms = Vec::new();
    let mut failed_attempts = 0;

    // Determine room dimensions
    let mean = ((MIN_ROOM_AREA + MAX_ROOM_AREA) as f64 / 2.0).sqrt();
    // Controls how much variation there is in room dimensions.
    let distribution = Normal::new(mean, 0.75).unwrap();

    let mut rng = rand::rng();

    let min_side = (MIN_ROOM_AREA as f64).sqrt().ceil();
    let max_side = (MAX_ROOM_AREA as f64).sqrt().floor();
    loop {
        let room_width = distribution
            .sample(&mut rng)
            .round()
            .clamp(min_side, max_side) as usize;

        let room_height = distribution
            .sample(&mut rng)
            .round()
            .clamp(min_side, max_side) as usize;
        
        // Determine room cordinates
        // Get random coords for top-left corner of room, making sure the room doesn't exceed the boundaries of the dungeon
        let row = rng.random_range(1..(grid.len() - room_height));
        let col = rng.random_range(1..(grid[0].len() - room_width));

        // Check if room would intersect with other rooms

        // Very simple algorithm that just checks each coord in room and makes sure it doesn't intersect other rooms
        let overlaps = grid[(row - 1)..(row + room_height + 1)]
            .iter()
            .any(|a| {
                a[(col - 1)..(col + room_width + 1)].contains(&Tile::Floor)
            });
        
        if overlaps {
            failed_attempts += 1;
            if failed_attempts >= MAX_FAILED_ATTEMPTS {
                break;
            }

            continue;
        }

        // Create room
        for r in row..(row + room_height) {
            for c in col..(col + room_width) {
                grid[r][c] = Tile::Floor;
            }
        }

        // Add room center to vec
        rooms.push((row + room_height / 2, col + room_width / 2));

        if rooms.len() == MAX_ROOMS {
            break;
        }

        // Reset failed attempts bc just got a success
        failed_attempts = 0;
    }
    rooms
}

// Implementation of Prim's algorithm to connect the closest rooms to each other instead of the naive algorithm before
fn connect_rooms(grid: &mut [[Tile; DUNGEON_WIDTH]; DUNGEON_HEIGHT], rooms: &[(usize, usize)]) {
    // Stores which rooms are already connected
    let mut in_tree = vec![false; rooms.len()];
    // Stores the smallest distance from each room to the other rooms
    let mut best_dist = vec![usize::MAX; rooms.len()];
    // Stores room that is the closest to the other rooms
    let mut parent = vec![None; rooms.len()];

    // Start with first room
    best_dist[0] = 0;

    // Loop through each room to connect them together
    for _ in 0..rooms.len() {
        // Find next unconnected room with smallest distance
        let next_room = (0..rooms.len())
            .filter(|&a| !in_tree[a]) // Only get non-connected elements
            .min_by_key(|&a| best_dist[a]) // Get closest room
            .expect("Couldn't find another unconnected room!");

        // This room is gonna be connected now
        in_tree[next_room] = true;

        // Connect room to closest other room (parent) if it's not the 1st room made
        if let Some(parent_index) = parent[next_room] {
            make_hallway(grid, rooms[parent_index], rooms[next_room])
        }

        // Look at other rooms to find new best dist
        for c in 0..rooms.len() {
            // Skip rooms already connected
            if in_tree[c] {
                continue;
            }

            let d = dist_between(rooms[next_room], rooms[c]);

            // Update smallest distance between rooms
            if d < best_dist[c] {
                best_dist[c] = d;
                parent[c] = Some(next_room);
            }
        }
    }
}

// Finds the manhattan distance between two points
// Basically abs(x coord difference) + abs(y coord difference)
// Manhattan distance is used instead of Euclidean distance bc we can't do a straight line between rooms, we need to go in an L shape
fn dist_between(a: (usize, usize), b: (usize, usize)) -> usize {
    // Manhattan dist is the dist between each coord added together
    a.0.abs_diff(b.0) + a.1.abs_diff(b.1)
}

// Connect 2 points with an L-shape
fn make_hallway(grid: &mut [[Tile; DUNGEON_WIDTH]; DUNGEON_HEIGHT], a: (usize, usize), b: (usize, usize)) {
    let (r1, c1) = a;
    let (r2, c2) = b;

    // Fill horizontally to connect rooms going from min col to max col
    for c in c1.min(c2)..=c1.max(c2) {
        grid[r1][c] = Tile::Floor;
    }

    // Fill vertically to connect rooms going from min row to max row
    for r in r1.min(r2)..=r1.max(r2) {
        grid[r][c2] = Tile::Floor;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Todo: make this test actually test something
    #[test]
    fn dungeon_test() {
        let dungeon = generate_dungeon();
    }
}