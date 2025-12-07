
fn main() {
    let input = include_str!("../../inputs/day02.txt");
    println!("part 1: {}", part1(input));
    println!("part 2: {}", part2(input));
}

fn part1(input: &str) -> u64 {

    let mut result: u64 = 0;
    input.split(',').for_each(|id_range| {
        let (start, end) = id_range.split_once('-').unwrap();

        let lower = get_lower_bound(start);
        let upper = get_upper_bound(end);

        // lower and upper make up exactly the bounds for all invalid ids
        // so we iterate over, "duplicate" the value:  12 => 1212, 421 => 421421
        // and add it all up.
        for i in lower..upper+1 {
            let n = i.ilog10() + 1;
            let v = i * 10_u64.pow(n) + i;
            result += v;
        }
    });

    result
}


fn part2(input: &str) -> u64 {
    let mut result: u64 = 0;

    input.split(',').for_each(|id_range| {
        let (start_str, end_str) = id_range.split_once('-').unwrap();
        let start: u64 = start_str.parse().unwrap();
        let end: u64 = end_str.parse().unwrap();

        for k in 1u32..=10 {
            for r in 2u32..=19 / k {
                let m = multiplier(k, r);

                let min_base = if k == 1 { 1 } else { 10u64.pow(k - 1) };
                let max_base = 10u64.pow(k) - 1;

                let b_start = start.div_ceil(m).max(min_base);
                let b_end = (end / m).min(max_base);

                for b in b_start..=b_end {
                    if is_primitive(b, k) {
                        result += b * m;
                    }
                }
            }
        }
    });

    result
}

fn multiplier(k: u32, r: u32) -> u64 {
    (10u64.pow(k * r) - 1) / (10u64.pow(k) - 1)
}

fn is_primitive(b: u64, k: u32) -> bool {
    let s = b.to_string();
    for d in 1..k as usize {
        if (k as usize) % d == 0 {
            let pattern = &s[..d];
            if pattern.repeat(k as usize / d) == s {
                return false;
            }
        }
    }
    true
}


#[inline(always)]
fn get_lower_bound(s: &str) -> u64 {
    // keep the number if s.len() is even, go to the next larger power of 10 if odd
    let val = s.parse::<u64>().unwrap();
    let mut n = s.len() as u64;

    // Branchless way of increasing the number depending on if its length is odd or even
    let odd = n % 2;
    let even = 1 - odd;
    let start = (odd * 10_u64.pow(n as u32) + even * val).max(10);
    n = (n + odd).max(2); // if we go to the next larger power of 10, we have to increase n+1

    // split the number (string) in two halves
    let first = start.to_string()[..(n as usize/2)].parse::<u64>().unwrap();
    let second = start.to_string()[(n as usize/2)..].parse::<u64>().unwrap();

    // if the second half of the lower bound is greater than the first half,
    // we increase the first half by 1 so that two times the first half is greater
    // than the lower bound.
    first + (second > first) as u64
}

#[inline(always)]
fn get_upper_bound(s: &str) -> u64 {
    // keep the number if s.len() is even, go to the next smaller power of 10 if odd
    let val: u64 = s.parse().unwrap();
    let mut n = s.len() as u64;

    // Branchless way of decreasing the number depending on if its length is odd or even
    let odd = n % 2;
    let even = 1 - odd;
    n = (n - odd).max(2); // if we go to the next smaller power of 10, we have to decrease n-1
    let end = (odd * (10_u64.pow(n as u32) - 1) + even * val).max(10);

    // split the number (string) in two halves
    let first = end.to_string()[..(n as usize/2)].parse::<u64>().unwrap();
    let second = end.to_string()[(n as usize/2)..].parse::<u64>().unwrap();

    // Vice versa on the upper bound. If the first half is greater than the second half,
    // we decrease the first half by 1 so that two times the first half is smaller
    // than the upper bound
    (first - (first > second) as u64).max(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let input = "1-12";
        assert_eq!(part1(input), 11);

        let input = "12-12";
        assert_eq!(part1(input), 0);

        let input = "11-11";
        assert_eq!(part1(input), 11);

        let input = "111-11";
        assert_eq!(part1(input), 0);

        let input = "1000-1020";
        assert_eq!(part1(input), 1010);

        let input = "95-1020";
        assert_eq!(part1(input), 99 + 1010);

        let input = "100-1020";
        assert_eq!(part1(input), 1010);

        let input = "72969293-73018196";
        assert_eq!(part1(input), 364986495);
    }
}
