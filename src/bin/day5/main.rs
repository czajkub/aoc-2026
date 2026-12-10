use itertools::Itertools;
use strum::IntoEnumIterator;
use strum_macros::EnumIter;
use std::collections::{HashSet, VecDeque};
use std::iter::repeat_n;

#[derive(Debug, Clone, Copy, PartialEq, EnumIter)]
enum Operation {
    TimesSix,
    Four,
    Oct,
    Seven,
    Bksp,
    TimesNine,
    OneToNine,
    DivideByTwo,
    ZeroToNine,
}

fn apply(number: &u64, operation: &Operation) -> u64 {
    use Operation::*;
    match operation {
        TimesSix => { number * 6 },
        TimesNine => { number * 9 },
        Four  => { number * 10 + 4 },
        Seven => { number * 10 + 7 },
        DivideByTwo => { number / 2 },
        Bksp => { 
            let mut number_str = number.to_string();
            number_str.pop();
            number_str.parse().unwrap_or(0)
        },
        OneToNine => {
            let number_str = number.to_string();
            number_str.replace("1", "9").parse().unwrap_or(0)
        }
        ZeroToNine => {
            let number_str = number.to_string();
            number_str.replace("0", "9").parse().unwrap_or(0)
        }
        Oct => {
            let octal = format!("{number:o}");
            octal.parse().unwrap_or(0)
        }
    }
}

fn main() {
    let mut seen_numbers: HashSet<u64> = HashSet::new();
    let operations: Vec<Operation> = Operation::iter().collect();

    let mut total_sum: u64 = 0;

    let sequences = (1..=3)
        .flat_map(|k| repeat_n(operations.iter(), k)
        .multi_cartesian_product());

    for seq in sequences {
        let mut number: u64 = 0;
        for operation in seq {
            number = apply(&number, operation);
        }

        if !seen_numbers.contains(&number) {
            seen_numbers.insert(number);
            total_sum += number;
        }
    }

    println!("Total sum of all combinations is {total_sum}");


    // [part 2]
    let mut reachable: HashSet<u64> = HashSet::from([0]);
    let mut queue: VecDeque<u64> = VecDeque::from([0]);

    while let Some(number) = queue.pop_front() {
        for operation in &operations {
            let next = apply(&number, operation);
            if next <= 9999 && reachable.insert(next) {
                queue.push_back(next);
            }
        }
    }

    let max_possible_sum: u64 = reachable.iter().sum();
    println!("Max total sum of possible combinations is {max_possible_sum}");
}

/*
    let next_operation: &Operation = match last_operation {
        Some(operation) => { 
            let pos = operations.iter().position(|&x| x == *operation).unwrap();
            if pos + 1 < operations.len() {
                operations.get(pos + 1).unwrap()
            } else {
                continue // i dont think this should be continue
            }
        },
        None => { 
            first_op_index += 1;
            let next_first = operations.get(first_op_index - 1);
            match next_first {
                Some(next) => { next }
                None => { break }
            }
        }
    };
*/
