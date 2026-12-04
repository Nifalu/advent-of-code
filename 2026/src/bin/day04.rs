use std::cmp::max;
use std::io::Write;

const INPUT: &str = include_str!("../../inputs/day04.txt");

fn main() {
    part1();
    //part2();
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


fn part1() {

    let mut num_of_instructions: usize = 0;

    let mut barcode: Vec<char> = Vec::new();
    let mut instr_idx: usize = 0;
    let mut pattern_idx: usize = 0;
    let mut pattern_end_idx: usize = 1;

    INPUT.chars().for_each(|c| {
        // reset on new line
        if c == '\n' || c == ' ' {
            num_of_instructions += pattern_end_idx;
            barcode.clear();
            instr_idx = 0;
            pattern_idx = 0;
            pattern_end_idx = 1;
            return;
        }

        barcode.push(c);
        println!("\n===     reading {}   ===", c);
        println!("=== current pattern ===");
        println!("{:?}", &barcode[0..pattern_end_idx]);
        println!();
        print_state(&barcode, 0, pattern_end_idx, pattern_idx, instr_idx);

        if barcode.get(pattern_idx).is_some_and(|instr| instr == &c) {
            // Pattern intact
            pattern_idx = (pattern_idx + 1) % pattern_end_idx;
        } else {
            // pattern broke => needs to be extended
            pattern_end_idx = instr_idx+1;
            pattern_idx = 0;
        }
        instr_idx += 1;
    });


    println!("Part 1: {} instructions", num_of_instructions);
}





fn part2() {

}