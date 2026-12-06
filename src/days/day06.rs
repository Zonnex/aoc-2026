//! --- Day 6: Obscured Airfield ---
//!
//! The input lists which lights are neighbours in a grid.
//! A light with 2 neighbours is a corner, 3 is on the border, 4 is inside.
//! Find a corner, then traverse the border to a corner to find the first row.
//! After that, each row is the neighbours below the previous one, so every next row is fixed.
//! Width and height are odd, there is always a center light.
//! Therefore, the middle light is the same under any rotation or mirror:
//! For Part 1 the starting corner and direction don't matter.
//!
//! For Part 2 the orientation matters. To decide the orientation (and offset), we're given expected coordinates of ids 1, 2, and 3.
//! We place the grid onto the alignment coordinates. The steps from light 1 to lights 2 and 3 determine one of the 8 rotations and mirrors; light 1 then gives the offset.
//! Then we can get the coordinate of the light in question.

use std::ops::{Add, Sub};

struct AdjacencyMap {
    map: Vec<Vec<usize>>
}

impl AdjacencyMap {
    fn parse(input: &str) -> Self {
        let mut map: Vec<Vec<usize>> = Vec::new();
        for line in input.lines() {
            let (left, right) = line.split_once('-').unwrap();
            let a = left.parse::<usize>().unwrap();
            for b in right.split(',').map(|s| s.parse::<usize>().unwrap()) {
                let max = a.max(b);
                if map.len() <= max {
                    map.resize(max + 1, Vec::new());
                }
                map[a].push(b);
                map[b].push(a);
            }
        }
        Self { map }
    }

    fn neighbors(&self, light: usize) -> &[usize] {
        &self.map[light]
    }

    fn is_corner(&self, light: usize) -> bool {
        self.neighbors(light).len() == 2
    }

    /// Corners count as border too.
    fn is_border(&self, light: usize) -> bool {
        self.neighbors(light).len() < 4
    }

    fn find_corner(&self) -> usize {
        (0..self.map.len())
            .find(|&i| self.is_corner(i))
            .expect("No corner found")
    }

    /// Unused indices (0 and gaps in the numbering) have no neighbours.
    fn light_count(&self) -> usize {
        self.map
            .iter()
            .filter(|n| !n.is_empty())
            .count()
    }

    fn remove(&mut self, light: usize) {
        for n in std::mem::take(&mut self.map[light]) {
            self.map[n].retain(|&x| x != light);
        }
    }
}

// Placement stored as a transformation from the original orientation.
struct Grid {
    width: usize,
    lights: Vec<usize>,
    placement: Placement,
}

impl From<AdjacencyMap> for Grid {
    fn from(mut adj: AdjacencyMap) -> Self {
        let mut row = Self::walk_border(&adj);
        let width = row.len();
        let height = adj.light_count() / width;
        let mut lights = Vec::with_capacity(width * height);
        for _ in 1..height {
            lights.extend(&row);
            row = Self::next_row(&mut adj, &row);
        }
        lights.extend(row);
        Self { width, lights, placement: Placement::IDENTITY }
    }
}

/// Building steps for `Grid::from`.
impl Grid {
    /// Walks the border from a corner to the next corner: this becomes the grid's first row.
    /// Needs the original neighbour counts, so call it before removing any lights.
    fn walk_border(adj: &AdjacencyMap) -> Vec<usize> {
        let corner = adj.find_corner();
        let mut row = vec![corner];
        let (mut prev, mut cur) = (corner, adj.neighbors(corner)[0]);
        loop {
            row.push(cur);
            if adj.is_corner(cur) {
                return row;
            }
            let next = *adj.neighbors(cur)
                .iter()
                .filter(|&&n| n != prev)
                .find(|&&n| adj.is_border(n))
                .expect("Border light without a next border light");
            (prev, cur) = (cur, next);
        }
    }

    /// Returns the row below `row` and removes `row` from the map, so the next call sees it as
    /// the top row.
    fn next_row(adj: &mut AdjacencyMap, row: &[usize]) -> Vec<usize> {
        // With the rows above removed, a light's neighbours are left, right and below:
        // the one below is the only one outside its own row.
        let below = row.iter()
            .map(|&light| {
                *adj.neighbors(light)
                    .iter()
                    .find(|n| !row.contains(n))
                    .expect("Light without a neighbour below")
            })
            .collect();
        row.iter().for_each(|&light| adj.remove(light));
        below
    }
}

impl Grid {
    fn height(&self) -> usize {
        self.lights.len() / self.width
    }

    /// Lights are stored row-major.
    fn get(&self, r: usize, c: usize) -> usize {
        self.lights[r * self.width + c]
    }

    fn middle(&self) -> usize {
        self.get(self.height() / 2, self.width / 2)
    }

    /// Places the grid so that lights 1, 2 and 3 land on the alignment coordinates.
    fn align_with(&mut self, alignment: &AlignmentCoordinates) {
        let [p1, p2, p3] = [1, 2, 3].map(|light| self.local_position(light));
        let [q1, q2, q3] = alignment.0;

        // An offset doesn't change the step between two lights, so the steps alone pick the
        // orientation.
        let orientation = Orientation::all()
            .filter(|orientation| orientation.apply(p2 - p1) == q2 - q1)
            .find(|orientation| orientation.apply(p3 - p1) == q3 - q1)
            .expect("No rotation or mirror matches the steps between lights 1, 2 and 3");

        let offset = q1 - orientation.apply(p1);

        self.placement = Placement { orientation, offset };
    }

    /// Returns the coordinates of a light after applying the grid's placement.
    fn position(&self, light: usize) -> Point {
        self.placement.apply(self.local_position(light))
    }

    /// Position in the grid as built, before any placement: y is the row, x the column.
    fn local_position(&self, light: usize) -> Point {
        let index = self.lights
            .iter()
            .position(|&l| l == light)
            .expect("Light not found");
        let y = (index / self.width) as i64;
        let x = (index % self.width) as i64;
        Point { x, y }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Point {
    x: i64,
    y: i64,
}

impl Add for Point {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Point { x: self.x + other.x, y: self.y + other.y }
    }
}

impl Sub for Point {
    type Output = Self;

    fn sub(self, other: Self) -> Self {
        Point { x: self.x - other.x, y: self.y - other.y }
    }
}

/// One of the 8 rotations and mirrors: maybe swap x and y, then maybe negate each.
#[derive(Clone, Copy)]
struct Orientation {
    swap: bool,
    x_sign: i64,
    y_sign: i64,
}

impl Orientation {
    /// Returns an iterator over all 8 possible orientations: no swap or swap, each with 4 sign combinations.
    fn all() -> impl Iterator<Item = Self> {
        [false, true].into_iter().flat_map(|swap| {
            [(1, 1), (1, -1), (-1, 1), (-1, -1)]
                .map(|(x_sign, y_sign)| Self { swap, x_sign, y_sign })
        })
    }

    /// Applies the orientation to a point: maybe swap x and y, then apply the signs.
    fn apply(self, point: Point) -> Point {
        let point = if self.swap {
            Point { x: point.y, y: point.x }
        } else {
            point
        };
        Point { x: self.x_sign * point.x, y: self.y_sign * point.y }
    }
}

/// Where the grid sits: an orientation, then an offset.
#[derive(Clone, Copy)]
struct Placement {
    orientation: Orientation,
    offset: Point,
}

impl Placement {
    const IDENTITY: Self = Self {
        orientation: Orientation { swap: false, x_sign: 1, y_sign: 1 },
        offset: Point { x: 0, y: 0 },
    };

    fn apply(&self, point: Point) -> Point {
        self.orientation.apply(point) + self.offset
    }
}

/// Target positions of lights 1, 2 and 3.
struct AlignmentCoordinates([Point; 3]);

/// The puzzle lists each coordinate as `y,x`.
const ALIGNMENT: AlignmentCoordinates = AlignmentCoordinates([
    Point { y: 47, x: 30 },
    Point { y: 29, x: 59 },
    Point { y: 56, x: 35 },
]);
const TARGET_LIGHT: usize = 2026;

/// Part 2 is written as `y,x`, the same order as the alignment coordinates.
pub fn solve(input: &str) -> (usize, String) {
    let (p1, p2) = solve_with(input, ALIGNMENT, TARGET_LIGHT);
    (p1, format!("{},{}", p2.y, p2.x))
}

fn solve_with(input: &str, alignment: AlignmentCoordinates, target: usize) -> (usize, Point) {
    let grid = Grid::from(AdjacencyMap::parse(input));
    (p1(&grid), p2(grid, alignment, target))
}

fn p1(grid: &Grid) -> usize {
    grid.middle()
}

fn p2(mut grid: Grid, alignment: AlignmentCoordinates, target: usize) -> Point {
    grid.align_with(&alignment);
    grid.position(target)
}

#[cfg(test)]
mod tests {
    const EXAMPLE: &str = include_str!("../../input/day06/example.txt");

    use super::{AlignmentCoordinates, Point};

    #[test]
    fn example() {
        let alignment = AlignmentCoordinates([
            Point { y: 11, x: 20 },
            Point { y: 10, x: 22 },
            Point { y: 12, x: 20 },
        ]);
        assert_eq!(super::solve_with(EXAMPLE, alignment, 7), (6, Point { y: 12, x: 22 }));
    }
}
