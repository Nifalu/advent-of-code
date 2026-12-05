use std::io::Write;

const INPUT: &str = include_str!("../../inputs/day04.txt");

struct Barcode {
    colors: Vec<char>,
    pattern_cursor: usize,
    pattern_length: usize,
    used_illegible_positions: Vec<usize>,
}

impl Barcode {
    fn new() -> Self {
        Self {
            colors: Vec::new(),
            pattern_cursor: 0,
            pattern_length: 1,
            used_illegible_positions: Vec::new(),
        }
    }

    fn push(&mut self, c: char) {
        self.colors.push(c);
        self.find_shortest_pattern(self.colors.len() - 1);
    }

    fn find_shortest_pattern(&mut self, instr_cursor: usize) {

        if instr_cursor >= self.colors.len() || self.pattern_length >= self.colors.len() {
            return; // recursion exit condition
        }

        // the two chars we're comparing
        let instr_char = self.colors[instr_cursor];
        let pattern_char = self.colors[self.pattern_cursor];

        // CASE I: The pattern does not break if the instruction char matches the pattern
        // or at least one of them is an illegible '?' char.
        if instr_char == pattern_char || instr_char == '?' || pattern_char == '?' {

            // if the pattern has a '?' but the instruction does not, we want to make it concrete.
            if pattern_char == '?' && instr_char != '?' {
                self.used_illegible_positions.push(self.pattern_cursor);
                self.colors[self.pattern_cursor] = instr_char;
            }

            // Compute the position of the next char in the pattern
            self.pattern_cursor = (self.pattern_cursor + 1) % self.pattern_length;

            // Recursive call / next iteration
            self.find_shortest_pattern(instr_cursor + 1);

        // CASE II: The pattern does break, but we have no illegible '?' in the pattern
        // so we must extend the pattern.
        } else if self.used_illegible_positions.is_empty() && !self.colors[0..self.pattern_length].contains(&'?') {

            // CASE II-a: There is a '?' somewhere between the pattern and the current instruction
            // extend the pattern to include that first '?'
            let next_illegible_position = self.colors[0..instr_cursor].iter().position(|c| *c == '?');
            if next_illegible_position.is_some() {
                self.pattern_length = next_illegible_position.unwrap() + 1;

            // CASE II-b: There is no '?' at all, so we have to extend the pattern to include
            // the current, mismatching instruction.
            } else {
                self.pattern_length = instr_cursor+1;
            }

            // New Pattern, so we start at 0 again and have to re-validate the pattern from the
            // first instruction after the pattern.
            self.pattern_cursor = 0;
            self.find_shortest_pattern(self.pattern_length);

        // CASE III: The pattern does break, but we have at least one illegible '?'
        // within the pattern.
        } else {
            // Reset the illegible characters
            for &pos in self.used_illegible_positions.iter() {
                self.colors[pos] = '?'
            }
            self.used_illegible_positions.clear();

            // store the position within the pattern that would have to match
            // with the current instruction if we increase the pattern.
            // Increase the pattern length until it matches.
            let mut matching_pos: usize;
            loop {
                self.pattern_length += 1;
                matching_pos = instr_cursor % (self.pattern_length);
                if self.colors[matching_pos] == '?' || self.colors[matching_pos] == instr_char {
                    break
                }
            }

            // if we matched on an illegible position, make it concrete
            if self.colors[matching_pos] == '?' {
                self.used_illegible_positions.push(matching_pos); // keep track of what we've changed
                self.colors[matching_pos] = instr_char;
            }

        // New Pattern, so we start at 0 again and have to re-validate the pattern from the
        // first instruction after the pattern.
        self.pattern_cursor = 0;
        self.find_shortest_pattern(self.pattern_length);
        }
    }
}


fn part1() {

    let mut barcode = Barcode::new();
    let mut num_of_instructions: usize = 0;

    for c in INPUT.chars() {
        // Reset on each new barcode
        if c == '\n' || c == ' ' {
            num_of_instructions += barcode.pattern_length;
            barcode = Barcode::new();
            continue;
        }
        barcode.push(c);
    }

    println!("Part 1: {} instructions", num_of_instructions);
}


fn part2() {

    let mut barcode = Barcode::new();
    // Don't reset but skip the new line chars
    for c in INPUT.chars() {
        if c == '\n' || c == ' ' {
            continue;
        }
        barcode.push(c);
    }

    println!("Part 2: {} instructions", barcode.pattern_length);
}

fn main() {
    part1();
    part2();
}

/**
Helper function to visualize the current state
```text
 [     v     ]
['r', 'g', 'b', 'r', 'g', 'b', 'b', 'g']
                                     ^
```
The first row shows the current pattern `[ ]` and an "iterator" `v` that keeps
track of where we are inside the pattern.

Second row shows the current `barcode`.

Third row has another "iterator" `^` that keeps track of what instruction we're at.

*/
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