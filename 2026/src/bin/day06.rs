use std::collections::VecDeque;

const GRID_SIZE: usize = 2027;
const INPUT: &str = include_str!("../../inputs/day06.txt");

#[repr(C)]
#[derive(Clone, Copy, Default, Debug)]
struct Light {
    len: u8,            // number of neighbors
    flag: bool,         // flag to mark a light
    x: Option<u16>,     // "storage" for coords and distances in part 2
    y: Option<u16>,     // "storage" for coords and distances in part 2
    data: [u16; 4],     // the actual neighbors
}

impl Light {
    fn as_slice(&self) -> &[u16] {
        &self.data[..self.len as usize]
    }

    /// Adds `v` if it isn't already present. Panics if all 4 slots are used.
    fn insert(&mut self, v: u16) -> bool {
        if self.as_slice().contains(&v) {
            return false;
        }
        self.data[self.len as usize] = v;
        self.len += 1;
        true
    }

    /// Removes `v` if present. Does not preserve order.
    fn remove(&mut self, v: u16) -> bool {
        match self.as_slice().iter().position(|&x| x == v) {
            Some(i) => {
                self.len -= 1;
                self.data[i] = self.data[self.len as usize];
                true
            }
            None => false,
        }
    }
}


fn main() {
    part1();
    part2();
}

fn part1() -> usize {
    let mut grid = untangle_the_lights();

    let mut flagged: usize = 0;

    while flagged < GRID_SIZE - 2 {

        // 1. Find all non-flagged outer lamps (less than 4 neighbors)
        for light in grid.iter_mut() {
            if !light.flag && light.len != 4 {
                light.flag = true;
                flagged += 1;
            }
        }

        // 2. Remove flagged neighbors
        for i in 0..grid.len() {
            for neighbor in grid[i].data {
                if grid[neighbor as usize].flag {
                    grid[i].remove(neighbor);
                }
            }
        }
    }

    for (i, light) in grid.iter().enumerate() {
        if !light.flag {
            println!("{}", i);
        }
    }
    0
}


fn untangle_the_lights() -> [Light; GRID_SIZE] {
    let mut grid = [Light::default(); GRID_SIZE];

    let mut light: u16 = 0;
    let mut first_light: usize = 0;

    for b in INPUT.bytes() {
        // Build the light ID on the go
        if b.is_ascii_digit() {
            light = light * 10 + (b - b'0') as u16;
            continue;
        }

        // If this is 0, then we're reading a new line and this is the first light ID
        if first_light == 0 {
            first_light = light as usize;
        } else {
            // Else, we're reading a neighbor, and we add the mapping bi-directionally.
            grid[first_light].insert(light);                    // insert light as neighbor of first light
            grid[light as usize].insert(first_light as u16);    // insert first light as neighbor of light
        }

        // Reset the current light
        light = 0;

        // Reset the first light for each new line
        if b == b'\n' {
            first_light = 0;
        }
    }

    grid
}

/**
General Idea: First build an "arbitrary" internal coordinate system and
calculate where the target `light` is located compared to the three
`anchor` lights known from the riddle. Then do the same computation with
the actual coordinates from the riddle.
*/
fn part2() {
    let mut grid = untangle_the_lights();

    // 1. Find the four corners
    let mut corner_lights: Vec<usize> = Vec::new();
    for i in 0..grid.len() {
        if grid[i].len == 2 {
            corner_lights.push(i);
        }
    }

    // 2. Compute distances for each light from the first corner
    let mut queue: VecDeque<usize> = VecDeque::new();
    grid[corner_lights[0]].x = Some(0);
    queue.push_back(corner_lights[0]);

    while let Some(light) = queue.pop_front() {
        grid[light].flag = true; // mark which entries are part of the grid
        let d = grid[light].x.unwrap_or(0);
        let current = grid[light];

        // add the neighbors to the queue
        for n in current.as_slice() {
            // neighbor already seen
            if grid[*n as usize].x.is_some() {
                continue;
            }
            // neighbor added to queue
            grid[*n as usize].x = Some(d + 1);
            queue.push_back(*n as usize);
        }
    }

    // 3. Choose a second corner that is not diagonally from the first.
    // If this is a tie, the diagonal one would be corner_lights[3].
    let c2 = if grid[corner_lights[1]].x.unwrap() > grid[corner_lights[2]].x.unwrap() {
        corner_lights[2]
    } else {
        corner_lights[1]
    };

    // 4. Compute distances for each light from the second corner
    let mut queue: VecDeque<usize> = VecDeque::new();
    grid[c2].y = Some(0);
    queue.push_back(c2);


    while let Some(light) = queue.pop_front() {
        let d = grid[light].y.unwrap_or(0);
        let current = grid[light];

        // add the neighbors to the queue
        for n in current.as_slice() {
            // neighbor already seen
            if grid[*n as usize].y.is_some() {
                continue;
            }
            // neighbor added to queue
            grid[*n as usize].y = Some(d + 1);
            queue.push_back(*n as usize);
        }
    }

    // 5. Compute the size of the grid, corner to corner distance
    let w = grid[c2].x.unwrap();

    // 6. Compute the "internal" coordinates of the grid
    for light in grid.iter_mut() {
        if light.flag {
            let d1 = light.x.unwrap();
            let d2 = light.y.unwrap();
            light.x = Some((d1 + d2 - w) / 2);
            light.y = Some((d1 + w - d2) / 2);
        }
    }

    // 7. Anchors / Known true coordinates from the riddle
    let (xa, ya) = (47, 30);
    let (xb, yb) = (29, 59);
    let (xc, yc) = (56, 35);

    const TARGET: usize = 2026;

    // 8. Conversion to true coordinates
    // 8a. extract the internal coords
    let (anchor1x, anchor1y) = (grid[1].x.unwrap() as i32, grid[1].y.unwrap() as i32);
    let (anchor2x, anchor2y) = (grid[2].x.unwrap() as i32, grid[2].y.unwrap() as i32);
    let (anchor3x, anchor3y) = (grid[3].x.unwrap() as i32, grid[3].y.unwrap() as i32);
    let (targetx, targety) = (grid[TARGET].x.unwrap() as i32, grid[TARGET].y.unwrap() as i32);

    // 8b. distance from anchor 1 to the others
    let (ax, ay) = (anchor1x - anchor2x, anchor1y - anchor2y); // distance from anchor a -> b
    let (bx, by) = (anchor1x - anchor3x, anchor1y - anchor3y); // distance from anchor a -> c
    let (tx, ty) = (anchor1x - targetx, anchor1y - targety); // distance from anchor a -> target

    // 8c. how much of each step is needed to reach the target
    let det   = ax * by - ay * bx;        // 0 means the anchors are collinear
    let u_num = tx * by - ty * bx;        // amount of step a->b (times det)
    let v_num = ax * ty - ay * tx;        // amount of step a->c (times det)

    // 8d. replay the steps with the true coordinates
    let x = xa + (u_num * (xb - xa) + v_num * (xc - xa)) / det;
    let y = ya + (u_num * (yb - ya) + v_num * (yc - ya)) / det;

    println!("({},{})", x, y);
}