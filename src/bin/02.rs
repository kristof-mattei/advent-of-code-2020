use advent_of_code_2020::shared::{PartSolution, Parts};
use hashbrown::HashMap;

advent_of_code_2020::solution!(620_usize, 727_usize);

struct RuleWithPasswordPart1 {
    min: u32,
    max: u32,
    character: char,
    password: String,
}

impl RuleWithPasswordPart1 {
    fn is_valid(&self) -> bool {
        let mut counts = HashMap::new();

        self.password.chars().for_each(|c| {
            counts.entry(c).and_modify(|v| *v += 1).or_insert(1);
        });

        match counts.get(&self.character) {
            None => false,
            Some(t) => (self.min <= *t) && (*t <= self.max),
        }
    }
}

struct RuleWithPasswordPart2 {
    first_position: usize,
    second_position: usize,
    character: char,
    password: String,
}

impl RuleWithPasswordPart2 {
    fn is_valid(&self) -> bool {
        let p1_valid = self.password.chars().nth(self.first_position - 1) == Some(self.character);
        let p2_valid = self.password.chars().nth(self.second_position - 1) == Some(self.character);

        p1_valid ^ p2_valid
    }
}

fn parse_line(line: &str) -> (usize, usize, char, String) {
    // grammar:
    // <min>-<max> char: <password>
    let pieces: Vec<&str> = line.split(' ').collect();

    let min_max_vec: Vec<usize> = pieces[0]
        .split('-')
        .map(|s| s.parse::<usize>().unwrap())
        .collect();

    let char_with_colon_piece = pieces[1];
    let password = pieces[2];

    (
        *min_max_vec.first().unwrap(),
        *min_max_vec.get(1).unwrap(),
        char_with_colon_piece.chars().next().unwrap(),
        password.into(),
    )
}

impl Parts for Solution {
    fn part_1(&self, input: &str) -> PartSolution {
        let lines = input;

        let valid_passwords = lines
            .lines()
            .map(parse_line)
            .map(|(min, max, character, password)| RuleWithPasswordPart1 {
                min: u32::try_from(min).unwrap(),
                max: u32::try_from(max).unwrap(),
                character,
                password,
            })
            .filter(RuleWithPasswordPart1::is_valid)
            .count();

        PartSolution::USize(valid_passwords)
    }

    fn part_2(&self, input: &str) -> PartSolution {
        let lines = input;

        let valid_passwords = lines
            .lines()
            .map(parse_line)
            .map(
                |(first_position, second_position, character, password)| RuleWithPasswordPart2 {
                    first_position,
                    second_position,
                    character,
                    password,
                },
            )
            .filter(RuleWithPasswordPart2::is_valid)
            .count();

        PartSolution::USize(valid_passwords)
    }
}

#[cfg(test)]
mod tests {
    mod part_1 {

        use advent_of_code_2020::test_part_1;

        #[test]
        fn outcome() {
            test_part_1!(620_usize);
        }
    }

    mod part_2 {

        use advent_of_code_2020::test_part_2;

        #[test]
        fn outcome() {
            test_part_2!(727_usize);
        }
    }
}
