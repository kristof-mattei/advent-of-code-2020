use advent_of_code_2020::shared::{PartSolution, Parts};

advent_of_code_2020::solution!(191_u32, 1_478_615_040_u32);

fn descent_and_go_right(
    lines: &[String],
    row: usize,
    col: usize,
    mut trees: u32,
    down: usize,
    right: usize,
) -> u32 {
    match lines.get(row) {
        Some(line) => {
            if line.chars().nth(col) == Some('#') {
                trees += 1;
            }

            descent_and_go_right(
                lines,
                row + down,
                (col + right) % line.len(),
                trees,
                down,
                right,
            )
        },
        None => trees,
    }
}

impl Parts for Solution {
    fn part_1(&self, input: &str) -> PartSolution {
        let lines: Vec<String> = input.lines().map(Into::into).collect();

        PartSolution::U32(descent_and_go_right(&lines, 0, 0, 0, 1, 3))
    }

    fn part_2(&self, input: &str) -> PartSolution {
        let lines: Vec<String> = input.lines().map(Into::into).collect();

        let result1 = descent_and_go_right(&lines, 0, 0, 0, 1, 1);
        let result2 = descent_and_go_right(&lines, 0, 0, 0, 1, 3);
        let result3 = descent_and_go_right(&lines, 0, 0, 0, 1, 5);
        let result4 = descent_and_go_right(&lines, 0, 0, 0, 1, 7);
        let result5 = descent_and_go_right(&lines, 0, 0, 0, 2, 1);

        PartSolution::U32(result1 * result2 * result3 * result4 * result5)
    }
}

#[cfg(test)]
mod tests {
    mod part_1 {

        use advent_of_code_2020::test_part_1;

        #[test]
        fn outcome() {
            test_part_1!(191_u32);
        }
    }
    mod part_2 {

        use advent_of_code_2020::test_part_2;

        #[test]
        fn outcome() {
            test_part_2!(1_478_615_040_u32);
        }
    }
}
