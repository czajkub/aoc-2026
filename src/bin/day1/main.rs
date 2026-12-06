use std::collections::HashMap;
use std::str::FromStr;


fn main() {
    let mut counts: HashMap<u16, u16> = HashMap::new();

    let input = include_str!("input.txt");
    for line in input.lines() {
        // println!("{}", line);
        let value = u16::from_str(line.trim()).unwrap_or(0);
        match counts.contains_key(&value) {
            true => { 
                let count = counts.get_mut(&value).unwrap();
                *count = *count + (1 as u16);
            }
            false => { counts.insert(value, 1); }
        }
    }

    
    let mut vec: Vec<(&u16, &u16)> = counts.iter().collect();
    vec.sort_by(|a, b| b.1.cmp(a.1));

    for i in 0..5 {
        let first = vec.get(i).unwrap();
        let (first_k, first_v) = (first.0, first.1);
        println!("Number {i} most common - {first_k}: {first_v}")
    }

    let mut product: u32 = 1;
    for i in 0..=2 {
        product = product * (*vec.get(i).unwrap().0 as u32);
    }
    println!("product of 3 most common is {product}");
    

    vec.sort_by(|a, b| a.1.cmp(b.1));
    for i in 0..5 {
        let first = vec.get(i).unwrap();
        let (first_k, first_v) = (first.0, first.1);
        println!("Number {i} least common - {first_k}: {first_v}")
    }

    let mut product: u32 = 1;
    for i in 0..=2 {
        product = product * (*vec.get(i).unwrap().0 as u32);
    }
    println!("product of 3 least common is {product}");
    
}   