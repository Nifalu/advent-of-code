use std::collections::HashSet;
use indexmap::IndexSet;

fn main() {
    const INPUT: &str = include_str!("../../inputs/day05.txt");
    println!("\nPart 1: {}", part1(INPUT));
    println!("Part 2: {}", part2(INPUT));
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

/// Naive approach of just pressing all combinations of buttons...
fn part1(input: &str) -> usize {

    let microwave = FancyMicrowave::new(input);
    let mut result_set: HashSet<usize> = HashSet::new();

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

/// `IndexSet` keeps the insertion order. We iterate over the set of found numbers,
/// adding newly computed numbers at the end until we do not find any new numbers.
fn part2(input: &str) -> usize {

    let microwave = FancyMicrowave::new(input);
    let mut found_numbers: IndexSet<usize> = IndexSet::new();
    let mut result: usize = 0;

    found_numbers.insert(0);

    let mut i: usize = 0;
    while i < found_numbers.len() {
        let number = found_numbers[i];
        for button in &microwave.buttons {
            let new_number = button.press(number);

            // second condition never computes if first is false
            if new_number < 10_000 && found_numbers.insert(new_number) {
                    result += new_number;
            }
        }
        i += 1;
    }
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