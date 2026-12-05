use std::collections::HashSet;
use indexmap::IndexSet;
use std::time::{Instant};

fn main() {
    const INPUT: &str = include_str!("../../inputs/day05.txt");
    //println!("\nPart 1: {}", part1(INPUT));
    println!("Part 2: {}", part2(INPUT, false));
    println!("Part 2: {}", part2(INPUT, true));

}

#[derive(Debug, Clone, Copy)]
enum MicrowaveButton {
    Append(usize),
    Mul(usize),
    Div(usize),
    Replace(usize, usize),
    Oct,
    Bksp,
}

impl MicrowaveButton {
    fn press(self, x: usize) -> usize {
        match self {
            MicrowaveButton::Append(n) => x*10 + n,
            MicrowaveButton::Mul(n) => x*n,
            MicrowaveButton::Div(n) => x/n,
            MicrowaveButton::Replace(from, to) => x.to_string().replace(&from.to_string(), &to.to_string()).parse().unwrap(),
            MicrowaveButton::Oct => format!("{:o}", x).parse().unwrap(),
            MicrowaveButton::Bksp => x/10
        }
    }
}

struct FancyMicrowave {
    starters: Vec<usize>,
    buttons: Vec<MicrowaveButton>,
}

impl FancyMicrowave {
    fn new(instructions: &str) -> Self {
        let mut starters = Vec::new();
        let mut buttons = Vec::new();

        for btn in instructions.split(' ') {
            let ch = |i: usize| btn.chars().nth(i).unwrap();
            let digit = |i: usize| ch(i).to_digit(10).unwrap() as usize;

            match btn.len() {
                3 => {
                    let val = digit(1);
                    buttons.push(MicrowaveButton::Append(val));
                    starters.push(val);
                }
                4 => {
                    let val = digit(2);
                    match ch(1) {
                        '*' => buttons.push(MicrowaveButton::Mul(val)),
                        '/' => buttons.push(MicrowaveButton::Div(val)),
                        _ => {}
                    }
                }
                5 => buttons.push(MicrowaveButton::Oct),
                6 => {
                    if ch(1).is_ascii_digit() {
                        let (from, to) = (digit(1), digit(4));
                        buttons.push(MicrowaveButton::Replace(from, to));
                        if from == 0 {
                            starters.push(to);
                        }
                    } else {
                        buttons.push(MicrowaveButton::Bksp);
                    }
                }
                _ => panic!("Did not expect such a button {}", btn),
            }
        }

        Self { starters, buttons }
    }
}

fn part1(input: &str) -> usize {

    let microwave = FancyMicrowave::new(input);
    let mut result_set: HashSet<usize> = HashSet::new();

    // naive approach of just pressing all combinations of buttons...
    for start_value in microwave.starters {
        result_set.insert(start_value);
        for second_button in &microwave.buttons {
            let second_value = second_button.press(start_value);
            result_set.insert(second_value);
            for third_button in &microwave.buttons {
                result_set.insert(third_button.press(second_value));
            }
        }
    }

    let result: usize = result_set.iter().sum();
    result
}

fn part2(input: &str, optimized: bool) -> usize {

    let microwave = FancyMicrowave::new(input);
    let mut found_numbers: IndexSet<usize> = IndexSet::new(); // insertion order
    let mut first_new_number_idx: usize = 0;

    found_numbers.insert(0);

    if optimized {
        println!("== OPTIMIZED ==")
    } else {
        println!("== NOT OPTIMIZED ==")
    }
    // we apply all buttons on all new numbers.
    let mut found_new_number: bool;
    let total_start = Instant::now();
    loop {
        //let iter_start = Instant::now();
        found_new_number = false;
        let result_set_length = found_numbers.len();

        // We actually only need to press the buttons on any "new" number.
        if !optimized {
            first_new_number_idx = 0
        }

        // index based so we can alter the result set during the iteration.
        for i in first_new_number_idx..result_set_length {
            let number = found_numbers[i];

            // try every button on the number
            for button in &microwave.buttons {
                let new_number = button.press(number);

                // display too smol
                if new_number > 9999 {
                    continue;
                }

                // if we found the first new number, remember the index and update exit condition
                let success = found_numbers.insert(button.press(number));
                if success && !found_new_number {
                    first_new_number_idx = i;
                    found_new_number = true
                }
            }
        }
        //let iter_duration = iter_start.elapsed();
        //println!("iteration took {:.5}s", iter_duration.as_secs_f64());
        if !found_new_number {
            break;
        }
    }
    let total_duration = total_start.elapsed();
    println!("Took {:.5}s", total_duration.as_secs_f64());
    let result: usize = found_numbers.iter().sum();
    result
}


#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn test_part1() {
        assert_eq!(part1(TEST_INPUT), 4268);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(TEST_INPUT), 35332647);
    }
}