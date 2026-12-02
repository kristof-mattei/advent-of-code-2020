use advent_of_code_2020::shared::{PartSolution, Parts};

advent_of_code_2020::solution!(119_usize, 1_106_724_616_194_525_usize);

fn parse_lines_part_1(lines: &[&str]) -> (usize, Vec<usize>) {
    let time = lines[0].parse::<usize>().unwrap();

    let buses = lines[1]
        .split(',')
        .filter(|&v| v != "x")
        .map(|v| v.parse::<usize>().unwrap())
        .collect::<Vec<_>>();

    (time, buses)
}

fn parse_lines_part_2(lines: &[&str]) -> Vec<(usize, usize)> {
    let buses = lines[1]
        .split(',')
        .enumerate()
        .filter(|&(_, v)| v != "x")
        .map(|(i, v)| (i, v.parse::<usize>().unwrap()))
        .collect::<Vec<_>>();

    buses
}
fn find_closest(time: usize, buses: Vec<usize>) -> usize {
    let mut lowest_wait_time = usize::MAX;
    let mut lowest_wait_time_bus = 0;
    for bus in buses {
        let wait_time = bus - (time % bus);

        if wait_time < lowest_wait_time {
            lowest_wait_time = wait_time;
            lowest_wait_time_bus = bus;
        }
    }

    lowest_wait_time * lowest_wait_time_bus
}

fn find_one_minute_apart(mut buses: Vec<(usize, usize)>) -> usize {
    buses.sort_by_key(|b| b.0);

    // example starts with 7
    let mut step_size = buses.first().unwrap().1;
    let mut time = 0;

    buses.iter().skip(1).for_each(|&(offset, bus)| {
        while (time + offset) % bus != 0 {
            time += step_size;
        }

        step_size *= bus;
    });

    time
}

impl Parts for Solution {
    fn part_1(&self, input: &str) -> PartSolution {
        let lines: Vec<&str> = input.lines().collect();

        let (time, buses) = parse_lines_part_1(&lines);

        let score = find_closest(time, buses);

        score.into()
    }

    fn part_2(&self, input: &str) -> PartSolution {
        let lines: Vec<&str> = input.lines().collect();

        let buses = parse_lines_part_2(&lines);

        let score = find_one_minute_apart(buses);

        score.into()
    }
}

#[cfg(test)]
mod test {
    use std::sync::LazyLock;

    use advent_of_code_2020::shared::solution::read_file_examples;

    use crate::DAY;

    fn get_example() -> Vec<&'static str> {
        static EXAMPLE: LazyLock<String> = LazyLock::new(|| read_file_examples(&DAY));

        EXAMPLE.lines().collect()
    }

    mod part_1 {

        use advent_of_code_2020::test_part_1;
        use pretty_assertions::assert_eq;

        use crate::test::get_example;
        use crate::{find_closest, parse_lines_part_1};

        #[test]
        fn outcome() {
            test_part_1!(119_usize);
        }

        #[test]
        fn example() {
            let lines: Vec<&str> = get_example();

            let (time, buses) = parse_lines_part_1(&lines);

            let score = find_closest(time, buses);

            assert_eq!(score, 295);
        }
    }

    mod part_2 {

        use advent_of_code_2020::test_part_2;
        use pretty_assertions::assert_eq;

        use crate::test::get_example;
        use crate::{find_one_minute_apart, parse_lines_part_2};

        #[test]
        fn outcome() {
            test_part_2!(1_106_724_616_194_525_usize);
        }

        #[test]
        fn example() {
            let lines: Vec<&str> = get_example();

            let buses = parse_lines_part_2(&lines);

            let score = find_one_minute_apart(buses);

            assert_eq!(score, 1_068_781);
        }
    }
}
