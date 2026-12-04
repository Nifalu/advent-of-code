fn main() {
    part1();
    part2();
}

#[repr(align(32))]
struct Table([u8; 32]);

static TABLE: Table = {
    let mut t = [0u8; 32];
    t[(b'r' & 31) as usize] = 0;
    t[(b'o' & 31) as usize] = 1;
    t[(b'y' & 31) as usize] = 2;
    t[(b'g' & 31) as usize] = 3;
    t[(b'b' & 31) as usize] = 4;
    t[(b'v' & 31) as usize] = 5;
    Table(t)
};

#[inline(always)]
fn idx(c: char) -> usize {
    TABLE.0[(c as usize) & 31] as usize
}

#[inline(always)]
fn forward(from: usize, to: usize) -> usize {
    let d = to.wrapping_sub(from);
    if to > from { d } else { d.wrapping_add(6) }
}

fn part1() {
    let input = include_str!("../../inputs/day02.txt");
    let mut prev_idx: usize = 0;
    let mut curr_idx: usize = 0;
    let mut distance: usize = 0;

    // measure distance from that red
    input.chars().for_each(|c| {
        curr_idx = idx(c);
        distance += forward(prev_idx, curr_idx);
        prev_idx = curr_idx;
    });

    println!("Total distance is {}", distance);
}

fn part2() {
    let input = include_str!("../../inputs/day02.txt");
    let mut occurrences = [0, 0, 0, 0, 0, 0, 0];
    input.chars().for_each(|c| {
        occurrences[idx(c)] += 1;
    });

    occurrences[6] = occurrences[0];

    println!("Total occurrences {:?}", occurrences);

    let mut distance = 0;
    let mut step_to_next_furthest_char = 6;
    for i in (1..7).rev() {
        if occurrences[i] == 0 {
            step_to_next_furthest_char -= 1;
            continue;
        }
        println!("distance {}: adding {} plus {}x {}", distance, step_to_next_furthest_char, occurrences[i]-1, 6);
        distance += step_to_next_furthest_char;
        distance += ((occurrences[i]-1) * 6);
        step_to_next_furthest_char = 5; // we're at a new char, so distance resets
    }

    // rybryb
    // 2*r = +6 +6

    println!("Total distance is {}", distance);

}