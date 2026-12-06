use std::collections::HashMap;

fn main() {
    let input = include_str!("input.txt");
    let pattern = "roygbv";
    let mut current_waypoint = 'r';

    let mut waypoint_costs: HashMap<(char, char), u8> = HashMap::new();

    for start in pattern.chars() {
        for end in pattern.chars() {
            let start_idx = pattern.find(start).unwrap();
            let end_idx = pattern.find(end).unwrap();
            let diff: i8 = (end_idx as i8) - (start_idx as i8);

            let cost: u8 = match diff {
                diff if diff > 0 => { diff as u8 }
                _ if diff == 0 => { pattern.len() as u8 }
                diff if diff < 0 => { (6 + diff) as u8 }
                _ => { 0 }
            };

            waypoint_costs.insert((start, end), cost);
        }
    }

    let mut reverse: String = "roygbv".chars().rev().collect();
    reverse.push_str(reverse.clone().as_str());
    

    let mut new_input = String::new();
    let mut input_copy = input.trim().to_string();
    while input_copy.len() > 0 {
        let idx = reverse.find(current_waypoint).unwrap();
        let order = &reverse[idx..idx+6];
        for c in order.chars() {
            let path_idx = input_copy.find(c);
            if let Some(idx) = path_idx {
                new_input.push(c);
                current_waypoint = c;
                input_copy.remove(idx);
                break;
            }
            let len = input_copy.len();
            println!("Input len - {len}, failed lookup for {c}");
            println!("Remaining input - {input_copy}")
        }

    }

    current_waypoint = 'r';

    println!("New path - {new_input}");
    let new_len = new_input.len();
    let old_len = input.len();
    println!("new len - {new_len}, old len - {old_len}");

    let mut total_cost: u32 = 0;
    for waypoint in new_input.chars() {
        if pattern.find(waypoint).is_none() {
            break;
        }
        // println!("Current waypoint: {current_waypoint}, target: {waypoint}");
        let cost = waypoint_costs.get(&(current_waypoint, waypoint)).unwrap();
        total_cost = total_cost + (*cost as u32);
        current_waypoint = waypoint;
    }

    println!("Total cost = {total_cost}")


}   