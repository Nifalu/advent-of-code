use std::collections::HashMap;

fn main() {
    part1();
    part2();
}

fn part1() {
    let input = include_str!("../../inputs/day01.txt");

    let mut occurrences_of = [0usize; 1000];
    let mut top_indexes = [0usize; 3];

    input.lines().for_each(|line| {
        let num = line.parse::<usize>().unwrap();
        occurrences_of[num] += 1;

        if !top_indexes.contains(&num) && occurrences_of[num] > occurrences_of[top_indexes[0]] {
            top_indexes[0] = num;
        }
        top_indexes.sort_by(|a, b| occurrences_of[*a].cmp(&occurrences_of[*b]));
    });

    let result = top_indexes[0] * top_indexes[1] * top_indexes[2];
    println!("top occurrences {:?}", top_indexes);
    println!("The answer to part 1 is {}", result);
}

fn part2() {
    let input = include_str!("../../inputs/day01.txt");

    let mut occurrences: HashMap<usize, usize> = HashMap::new();
    input.lines().for_each(|line| {
        let num = line.parse::<usize>().unwrap();
        *occurrences.entry(num).or_insert(0) += 1;
    });

    let mut pairs: Vec<(usize, usize)> = occurrences.into_iter().collect();
    pairs.select_nth_unstable_by_key(2, |&(n, c)| (c, n));
    pairs.truncate(3);
    let result: usize = pairs.iter().map(|&(a, _)| a).product();


    println!("pairs {:?}", pairs);
    println!("result = {}", result);
}