fn get_divisors(n: usize) -> Vec<usize> {
    let mut divisors = Vec::new();
    let mut i = 1;
    while i * i <= n {
        if n % i == 0 {
            divisors.push(i);
            if i * i != n {
                divisors.push(n / i);
            }
        }
        i += 1;
    }
    divisors.sort();
    divisors
}   

fn main() {
    let input = include_str!("input.txt");

    for barcode in input.lines() {
        let mut solution: String = String::new();

        for (mut i, char) in barcode.chars().enumerate() {
            if char == '?' { continue }
            i += 1;

            let divisors = get_divisors(i);
            for divisor in divisors {
                if solution.len() < divisor { break }
            }
        }
    }    

}
