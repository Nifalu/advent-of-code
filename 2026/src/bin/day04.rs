use std::io::Write;

const INPUT: &str = include_str!("../../inputs/day04.txt");

fn main() {
    //part1();
    part2();
}

fn print_state(v: &[char], lo: usize, hi: usize, cur: usize, caret: usize) {
    let n = v.len();
    // column of the character of element i; None if i is beyond one-past-the-end
    let col = |i: usize| (i <= n).then(|| 5 * i + 2);

    let mut top = vec![' '; 5 * n + 4];
    let mut put = |column: Option<usize>, ch: char| {
        if let Some(slot) = column.and_then(|c| top.get_mut(c)) {
            *slot = ch;
        }
    };
    put(col(lo).map(|c| c - 1), '[');
    if hi > lo {
        put(col(hi - 1).map(|c| c + 1), ']'); // hi is exclusive
    }
    put(lo.checked_add(cur).and_then(col), 'v');

    let top: String = top.into_iter().collect();
    let bottom = match col(caret) {
        Some(c) => format!("{:>w$}", '^', w = c + 1),
        None => String::new(),
    };

    let mut out = std::io::stdout().lock();
    let _ = writeln!(out, "{}\n{:?}\n{}", top.trim_end(), v, bottom);
}

fn check_pattern(
    barcode: &mut [char],
    instr_cursor: usize,
    pattern_cursor: &mut usize,
    pattern_length: &mut usize,
    used_illegible_positions: &mut Vec<usize>
) {

    //println!("We're checking");
    let mut tmp = String::new();
    //let _ = std::io::stdin().read_line(&mut tmp);
    if instr_cursor >= barcode.len() || pattern_length >= &mut barcode.len() {
        //println!("Can't go any deeper");
        return;
    }

    //print_state(&barcode, 0, *pattern_length, *pattern_cursor, instr_cursor);

    let instr_char = barcode[instr_cursor];
    let pattern_char = barcode[*pattern_cursor];

    //println!("Comparing pattern {} with instr {}", pattern_char, instr_char);

    if instr_char == pattern_char || instr_char == '?' || pattern_char == '?' {

        if pattern_char == '?' {
            used_illegible_positions.push(*pattern_cursor);
            barcode[*pattern_cursor] = instr_char;
            //println!("illegible match (pattern is illegible)");
        } else if instr_char == '?' {
            //println!("illegible match (instruction is illegible)");
        } else {
            //println!("Direct match");
        }

        // pattern intact
        *pattern_cursor = (*pattern_cursor + 1) % *pattern_length;
        let next_instr_cursor = instr_cursor + 1;
        //println!("Adjusting cursors: pat_cur {} and instr_cur {}", pattern_cursor, next_instr_cursor);
        if next_instr_cursor >= barcode.len() {
            return;
        }
        check_pattern(barcode, next_instr_cursor, pattern_cursor, pattern_length, used_illegible_positions);
    } else {
        // pattern broken
        if used_illegible_positions.is_empty() && !barcode[0..*pattern_length].contains(&'?') {
            let z = barcode[0..*pattern_length].to_vec();
            //println!("LOL {:?}", z);
            //println!("No illegible positions to try >>> fast forward");
            let next_illegible_position = barcode[0..instr_cursor].iter().position(|c| *c == '?');
            if next_illegible_position.is_some() {
                *pattern_length = next_illegible_position.unwrap() + 1;
                //println!("  widened pattern to next illegible position {}", *pattern_length);
            } else {
                *pattern_length = instr_cursor+1;
                //println!("  to next instruction at position {}", *pattern_length);
            }
        } else {
            //println!("Pattern is broken, increasing pattern length and resetting illegible positions");
            // new pattern length so we have to recalculate from there
            for &pos in used_illegible_positions.iter() {
                barcode[pos] = '?'
            }
            used_illegible_positions.clear();


            // extend pattern until the instr can be or is represented in the pattern
            let mut x: usize;

            loop {
                *pattern_length += 1;
                x = instr_cursor % (*pattern_length);
                //println!("in loop: x = {} => instr_cur {} modulo pat_len = {}, does instr {} match '?' or {} ?", x, instr_cursor, *pattern_length-1, barcode[x], instr_char);
                if barcode[x] == '?' || barcode[x] == instr_char {
                    //println!("yes");
                    break
                }
            }

            // if it's a question mark, we replace it with the instruction
            if barcode[x] == '?' {
                //println!("illegible match, replacing the '?' at pos {}", x);
                used_illegible_positions.push(x); // keep track of what we've changed
                barcode[x] = instr_char;
            }

            //println!("Re-Checking with pattern len {}, and first instr at {}", *pattern_length, *pattern_length);
        }

        *pattern_cursor = 0;

        check_pattern(barcode,
                      *pattern_length, // check from the first non-pattern instruction
                      pattern_cursor,
                      pattern_length,
                      used_illegible_positions);
    }

}


fn part1() {

    let mut num_of_instructions: usize = 0;

    let mut barcode: Vec<char> = Vec::new();
    let mut used_illegible_positions: Vec<usize> = Vec::new();
    let mut instr_cursor: usize = 0;
    let mut pattern_cursor: usize = 0;
    let mut pattern_length: usize = 1;

    INPUT.chars().for_each(|c| {
        // reset on new line
        if c == '\n' || c == ' ' {
            num_of_instructions += pattern_length;
            barcode.clear();
            used_illegible_positions.clear();
            instr_cursor = 0;
            pattern_cursor = 0;
            pattern_length = 1;
            return;
        }

        barcode.push(c);
        // println!("\n=== reading {} at pos {} ===", c, instr_cursor);
        // println!("=== current pattern ===");
        // println!("{:?}", &barcode[0..pattern_length]);
        // println!();

        check_pattern(
            &mut barcode,
            instr_cursor,
            &mut pattern_cursor,
            &mut pattern_length,
            &mut used_illegible_positions,
        );

        instr_cursor += 1;
    });


    println!("Part 1: {} instructions", num_of_instructions);
}





fn part2() {
    let mut num_of_instructions: usize = 0;

    let mut barcode: Vec<char> = Vec::new();
    let mut used_illegible_positions: Vec<usize> = Vec::new();
    let mut instr_cursor: usize = 0;
    let mut pattern_cursor: usize = 0;
    let mut pattern_length: usize = 1;

    INPUT.chars().for_each(|c| {
        // reset on new line
        if c == '\n' || c == ' ' {
            return
        }

        barcode.push(c);
        // println!("\n=== reading {} at pos {} ===", c, instr_cursor);
        // println!("=== current pattern ===");
        // println!("{:?}", &barcode[0..pattern_length]);
        // println!();

        check_pattern(
            &mut barcode,
            instr_cursor,
            &mut pattern_cursor,
            &mut pattern_length,
            &mut used_illegible_positions,
        );

        instr_cursor += 1;
    });


    println!("Part 2: {} instructions", pattern_length);
}