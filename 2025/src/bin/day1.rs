
fn main() {
    part1();
    part2();
}

fn part1() {
    let input = include_str!("../../inputs/day01.txt");

    let mut zeros: usize = 0;
    let mut dial: i64 = 50;

    for line in input.lines() {
        // interpret L as -1 and R as +1
        dial = (dial + ((line.as_bytes()[0] as i64 - 79) / 3) * line[1..].parse::<i64>().unwrap()).rem_euclid(100);
        zeros += (dial == 0) as usize;
    }

    println!("part 1: {}", zeros);
}

fn part2() {
    let input = include_str!("../../inputs/day01.txt");

    let mut zeros: i64 = 0;
    let mut dial: i64 = 50;
    for line in input.lines() {
        // interpret L as -1 and R as +1
        let mut rotation = ((line.as_bytes()[0] as i64 - 79) / 3) * line[1..].parse::<i64>().unwrap();
        // count how many full circles we're doing
        zeros += (rotation.abs() as f64 / 100.0).floor() as i64;
        // subtract full circles
        rotation = rotation % 100;
        // check if the remainder still goes over 0
        zeros += ((dial + rotation > 99 || dial + rotation <= 0) && dial != 0) as i64;
        dial = (dial + rotation).rem_euclid(100);
    }

    println!("part 2: {}", zeros);
}


/*

50 - 150
150 / 100 = 1

50 - 150 <= 0
1

 */