// Precomputed powers of 10 for fast lookup
const POW10: [u64; 20] = {
    let mut arr = [1u64; 20];
    let mut i = 1;
    while i < 20 {
        arr[i] = arr[i - 1] * 10;
        i += 1;
    }
    arr
};

// Precomputed multipliers for repeating patterns
// MULTIPLIERS[k][r] = multiplier to repeat a k-digit number r times
// e.g., MULTIPLIERS[2][3] = 10101 because 12 * 10101 = 121212
const MULTIPLIERS: [[u64; 20]; 11] = {
    let mut arr = [[0u64; 20]; 11];
    let mut k = 1;
    while k <= 10 {
        let mut r = 2;
        while r <= 19 / k {
            arr[k][r] = (POW10[k * r] - 1) / (POW10[k] - 1);
            r += 1;
        }
        k += 1;
    }
    arr
};

fn main() {
    let input = include_str!("../../inputs/day02.txt");
    println!("part 1: {}", part1(input));
    println!("part 2: {}", part2(input));
}

// Part 1: Find IDs that are a pattern repeated exactly twice (e.g., 1212, 123123)
// Uses arithmetic series formula to sum all valid bases in O(1) per range
fn part1(input: &str) -> u64 {
    let mut result: u64 = 0;

    input.split(',').for_each(|id_range| {
        let (start, end) = id_range.split_once('-').unwrap();

        let lower = get_lower_bound(start);
        let upper = get_upper_bound(end);

        if lower <= upper {
            // All bases have same digit count, so same multiplier m = 10^n + 1
            // Sum = m * (lower + lower+1 + ... + upper) = m * count * (lower + upper) / 2
            let n = lower.ilog10() + 1;
            let m = POW10[n as usize] + 1;
            let count = upper - lower + 1;
            result += m * count * (lower + upper) / 2;
        }
    });

    result
}

// Part 2: Find IDs that are a pattern repeated 2+ times (e.g., 123123, 123123123)
// For each (k=base length, r=repetitions), find valid bases via division
fn part2(input: &str) -> u64 {
    let mut result: u64 = 0;

    input.split(',').for_each(|id_range| {
        let (start_str, end_str) = id_range.split_once('-').unwrap();
        let start: u64 = start_str.parse().unwrap();
        let end: u64 = end_str.parse().unwrap();

        for k in 1u32..=10 {
            let min_base = if k == 1 { 1 } else { POW10[(k - 1) as usize] };
            let max_base = POW10[k as usize] - 1;

            for r in 2u32..=19 / k {
                let m = MULTIPLIERS[k as usize][r as usize];

                // Find bases b where: start <= b*m <= end
                // Equivalent to: ceil(start/m) <= b <= floor(end/m)
                let b_start = start.div_ceil(m).max(min_base);
                let b_end = (end / m).min(max_base);

                for b in b_start..=b_end {
                    // Only count primitive bases to avoid double-counting
                    // e.g., 1111 = "1"*4, don't also count it as "11"*2
                    if is_primitive(b, k) {
                        result += b * m;
                    }
                }
            }
        }
    });

    result
}

// Check if base b is primitive (not itself a repeating pattern)
// e.g., 11 is not primitive (it's "1" repeated), but 12 is primitive
#[inline(always)]
fn is_primitive(b: u64, k: u32) -> bool {
    for d in 1..k {
        if k % d == 0 {
            // Check if b could be a d-digit pattern repeated k/d times
            let m = MULTIPLIERS[d as usize][(k / d) as usize];
            if b % m == 0 {
                let base = b / m;
                let min_base = if d == 1 { 1 } else { POW10[(d - 1) as usize] };
                if base >= min_base && base <= POW10[d as usize] - 1 {
                    return false;
                }
            }
        }
    }
    true
}

// Find smallest base whose doubled form >= start
// Adjusts for odd-length inputs (must round up to next even length)
#[inline(always)]
fn get_lower_bound(s: &str) -> u64 {
    let val = s.parse::<u64>().unwrap();
    let mut n = s.len() as u64;

    let odd = n % 2;
    let even = 1 - odd;
    let start = (odd * POW10[n as usize] + even * val).max(10);
    n = (n + odd).max(2);

    let first = start / POW10[(n / 2) as usize];
    let second = start % POW10[(n / 2) as usize];

    // If second half > first half, need to bump first half up by 1
    first + (second > first) as u64
}

// Find largest base whose doubled form <= end
// Adjusts for odd-length inputs (must round down to previous even length)
#[inline(always)]
fn get_upper_bound(s: &str) -> u64 {
    let val: u64 = s.parse().unwrap();
    let mut n = s.len() as u64;

    let odd = n % 2;
    let even = 1 - odd;
    n = (n - odd).max(2);
    let end = (odd * (POW10[n as usize] - 1) + even * val).max(10);

    let first = end / POW10[(n / 2) as usize];
    let second = end % POW10[(n / 2) as usize];

    // If first half > second half, need to reduce first half by 1
    (first - (first > second) as u64).max(1)
}