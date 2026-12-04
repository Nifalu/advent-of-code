
const INPUT: &str = include_str!("../../inputs/day03.txt");

fn main() {
    //part1();
    part2();
}

fn part1() {

    let mut idx_set: Vec<usize> = Vec::new();
    let lines = INPUT.lines().collect::<Vec<&str>>();
    let mut number_of_squares = 0;

    for (curr_line_idx, line) in lines.iter().enumerate() {
        for (top_right, c) in line.chars().enumerate() {

            if c != '#' {
                continue;
            }

            for top_left in idx_set.iter() {
                let distance = top_right - top_left;
                let bottom_row_idx = curr_line_idx + distance;
                if bottom_row_idx >= lines.len() {
                    continue;
                }

                let lower_left = lines[bottom_row_idx].as_bytes()[*top_left];
                let lower_right = lines[bottom_row_idx].as_bytes()[top_right];

                if lower_left == b'#' && lower_right == b'#' {
                    number_of_squares += 1
                }
            }
            idx_set.push(top_right);

        }
        idx_set.clear(); // new row, new indices.
    }

    println!("part1: {}", number_of_squares);
}

fn part2() {
    let mut number_of_squares = 0;

    // retrieve the indices of all trees
    let tree_indices: Vec<Vec<usize>> = INPUT.lines()
        .map(|line| line.char_indices()
            .filter_map(|(i,c)| {
                if c == '#' {
                    return Some(i)
                }
                None
            }).collect())
        .collect();


    for (row_idx, row) in tree_indices.iter().enumerate() {
        // first check for standard squares (part 1)
        if row.len() > 1 { // standard square needs 2 trees on the same row
            for (col_idx, top_left) in row.iter().enumerate() {
                for top_right in row.iter().skip(col_idx) {
                    if top_left == top_right {
                        continue
                    }
                    //println!("looking at {} {} on row {}", top_left, top_right, row_idx);
                    let distance = top_right - top_left;
                    let bottom_row_idx = row_idx + distance;
                    if bottom_row_idx >= tree_indices.len() {
                        continue;
                    }
                    //println!("checking contained in {:?}", tree_indices[bottom_row_idx]);
                    let lower_left = tree_indices[bottom_row_idx].contains(top_left);
                    let lower_right = tree_indices[bottom_row_idx].contains(top_right);
                    if lower_left && lower_right {
                        number_of_squares += 1
                    }
                }
            }
        }


        // Now check for rotations
        for top_left in row.iter() {
            //println!("top left {} on row {}", top_left, row_idx);
            for row_offset in 1..=*top_left {

                let top_right_row_idx = row_idx+row_offset;
                if top_right_row_idx >= tree_indices.len() {
                    continue;
                }

                for top_right in tree_indices[top_right_row_idx].iter() {
                    if top_right <= top_left {
                        continue;
                    }
                    //println!("looking at {} (line {}) and {} (line {})", top_left, row_idx, top_right, row_idx+row_offset);

                    let leftward_offset = top_right_row_idx - row_idx;
                    let downward_offset = top_right - top_left;

                    if top_right_row_idx + downward_offset >= tree_indices.len() {
                        continue;
                    }

                    let lower_left = tree_indices[row_idx + downward_offset].contains(&(top_left-leftward_offset));
                    let lower_right = tree_indices[top_right_row_idx + downward_offset].contains(&(top_right-leftward_offset));

                    //println!("looking for {} in {:?}",top_left-leftward_offset, tree_indices[row_idx + downward_offset] );
                    //println!("    and for {} in {:?}",top_right-leftward_offset, tree_indices[top_right_row_idx + downward_offset] );
                    if lower_left && lower_right {
                        //println!("is a square");
                        number_of_squares += 1
                    }

                    //println!("offsets downwards {} and leftwards {}", downward_offset, leftward_offset);

                }
            }
        }


    }


    println!("part2: {}", number_of_squares);
}