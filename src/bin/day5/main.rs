use itertools::Itertools;
use strum::IntoEnumIterator;
use strum_macros::EnumIter;
use std::collections::HashSet;
use std::iter::repeat_n;

#[derive(Debug, Clone, Copy, EnumIter)]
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
            use Operation::*;
            number = match operation {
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

        if !seen_numbers.contains(&number) {
            seen_numbers.insert(number);
            total_sum += number;
        }
    }

    println!("Total sum of all combinations is {total_sum}");


    // [part 2]
    let mut max_possible_sum: u64 = 0;
    let mut seen_numbers: HashSet<u64> = HashSet::new();

    let mut current_number: u64 = 0;
    let mut previous_number: u64 = 0;
    let mut operation_chain: Vec<Operation> = vec![];

    for first_operation in operations {
        let current_operation = first_operation;
        loop {
            
        }
    }    

}
