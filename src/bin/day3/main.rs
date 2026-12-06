use itertools::Itertools;

fn main() {
    let input = include_str!("input.txt");

    let map: Vec<Vec<char>> = input
        .lines()
        .map(|line| line.chars().collect())
        .collect();

    let mut squares: usize = 0;

    for (i, line) in input.lines().enumerate() {
        let indices: Vec<_> = line
            .char_indices()
            .filter(|(_, c)| *c == '#' )
            .map(|(i, _)| i)
            .collect();

        for perm in indices.into_iter().combinations(2) {
            let (a, b) = (perm.get(0).unwrap(), perm.get(1).unwrap());
            let dist =  b - a;

            let square_line = map.get(i+dist);
            if square_line.is_none() { continue }

            let square_line = square_line.unwrap();
            if ! (square_line.get(*a) == Some(&'#') && square_line.get(*b) == Some(&'#')) { continue }

            squares += 1;
        }
    }

    println!("Amount of trees: {squares}")

}
