use std::fmt::Display;

use advent_of_code_2020::shared::{PartSolution, Parts};

advent_of_code_2020::solution!(2406_usize, 2149_usize);

#[derive(PartialEq, Eq)]
struct Board {
    number_of_rows: usize,
    number_of_cols: usize,
    v_now: Vec<Vec<Thing>>,
    v_next: Vec<Vec<Thing>>,
}

impl Board {
    fn new(cells: Vec<Vec<Thing>>) -> Self {
        Self {
            number_of_rows: cells.len(),
            number_of_cols: cells.first().map_or_default(Vec::len),
            v_now: cells.clone(),
            v_next: cells,
        }
    }
}

fn parse_lines(lines: &[&str]) -> Board {
    let mut cells = Vec::new();
    for line in lines {
        let mut row = Vec::new();

        for char in line.chars() {
            row.push(char.into());
        }

        cells.push(row);
    }

    Board::new(cells)
}

#[derive(Copy, Clone, Eq, PartialEq)]
enum Thing {
    Floor,
    EmptySeat,
    OccupiedSeat,
}

impl Display for Thing {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            Thing::Floor => write!(f, "."),
            Thing::EmptySeat => write!(f, "L"),
            Thing::OccupiedSeat => write!(f, "#"),
        }
    }
}

impl From<Thing> for char {
    fn from(t: Thing) -> Self {
        match t {
            Thing::Floor => '.',
            Thing::EmptySeat => 'L',
            Thing::OccupiedSeat => '#',
        }
    }
}
impl From<char> for Thing {
    fn from(c: char) -> Self {
        match c {
            '.' => Thing::Floor,
            'L' => Thing::EmptySeat,
            '#' => Thing::OccupiedSeat,
            _ => unreachable!(),
        }
    }
}

fn count_occupied(board: &Board) -> usize {
    board
        .v_now
        .iter()
        .map(|row| row.iter().filter(|&&v| v == Thing::OccupiedSeat).count())
        .sum()
}

fn flip_board_until_stable_part_1(mut board: Board) -> usize {
    while flip_board_part_1(&mut board) {}

    count_occupied(&board)
}

fn flip_board_until_stable_part_2(mut board: Board) -> usize {
    while flip_board_part_2(&mut board) {}

    count_occupied(&board)
}
fn flip_board_part_1(board: &mut Board) -> bool {
    let mut any_cell_changed = false;

    for row_index in 0..board.number_of_rows {
        for col_index in 0..board.number_of_cols {
            let (cell, changed) = get_seat_next_state(board, row_index, col_index);

            board.v_next[row_index][col_index] = cell;

            if changed {
                any_cell_changed = true;
            }
        }
    }

    std::mem::swap(&mut board.v_next, &mut board.v_now);

    any_cell_changed
}
struct NeighborIteratorPart1<'a> {
    start_row_index: usize,
    start_col_index: usize,
    board: &'a Board,
    directions_to_go: Vec<Direction>,
}

impl<'a> NeighborIteratorPart1<'a> {
    fn new(board: &'a Board, row_index: usize, col_index: usize) -> Self {
        Self {
            board,
            start_row_index: row_index,
            start_col_index: col_index,
            directions_to_go: vec![
                Direction::LeftTop,
                Direction::Top,
                Direction::TopRight,
                Direction::Right,
                Direction::BottomRight,
                Direction::Bottom,
                Direction::BottomLeft,
                Direction::Left,
            ],
        }
    }
}

enum Direction {
    Left,
    LeftTop,
    Top,
    TopRight,
    Right,
    BottomRight,
    Bottom,
    BottomLeft,
}

impl Iterator for NeighborIteratorPart1<'_> {
    type Item = (usize, usize);

    fn next(&mut self) -> Option<Self::Item> {
        while let Some(direction) = self.directions_to_go.pop() {
            // find the first non-floor tile in the direction
            match direction {
                Direction::LeftTop => {
                    if let (Some(r_i), Some(c_i)) = (
                        self.start_row_index.checked_sub(1),
                        self.start_col_index.checked_sub(1),
                    ) && self.board.v_now[r_i][c_i] != Thing::Floor
                    {
                        return Some((r_i, c_i));
                    }
                },
                Direction::Top => {
                    if let Some(r_i) = self.start_row_index.checked_sub(1)
                        && self.board.v_now[r_i][self.start_col_index] != Thing::Floor
                    {
                        return Some((r_i, self.start_col_index));
                    }
                },
                Direction::TopRight => {
                    if let (Some(r_i), Some(c_i)) = (
                        self.start_row_index.checked_sub(1),
                        (self.start_col_index + 1 < self.board.number_of_cols)
                            .then_some(self.start_col_index + 1),
                    ) && self.board.v_now[r_i][c_i] != Thing::Floor
                    {
                        return Some((r_i, c_i));
                    }
                },
                Direction::Right => {
                    if let Some(c_i) = (self.start_col_index + 1 < self.board.number_of_cols)
                        .then_some(self.start_col_index + 1)
                        && self.board.v_now[self.start_row_index][c_i] != Thing::Floor
                    {
                        return Some((self.start_row_index, c_i));
                    }
                },

                Direction::BottomRight => {
                    if let (Some(r_i), Some(c_i)) = (
                        (self.start_row_index + 1 < self.board.number_of_rows)
                            .then_some(self.start_row_index + 1),
                        (self.start_col_index + 1 < self.board.number_of_cols)
                            .then_some(self.start_col_index + 1),
                    ) && self.board.v_now[r_i][c_i] != Thing::Floor
                    {
                        return Some((r_i, c_i));
                    }
                },
                Direction::Bottom => {
                    if let Some(r_i) = (self.start_row_index + 1 < self.board.number_of_rows)
                        .then_some(self.start_row_index + 1)
                        && self.board.v_now[r_i][self.start_col_index] != Thing::Floor
                    {
                        return Some((r_i, self.start_col_index));
                    }
                },
                Direction::BottomLeft => {
                    if let (Some(r_i), Some(c_i)) = (
                        (self.start_row_index + 1 < self.board.number_of_rows)
                            .then_some(self.start_row_index + 1),
                        self.start_col_index.checked_sub(1),
                    ) && self.board.v_now[r_i][c_i] != Thing::Floor
                    {
                        return Some((r_i, c_i));
                    }
                },
                Direction::Left => {
                    if let Some(c_i) = self.start_col_index.checked_sub(1)
                        && self.board.v_now[self.start_row_index][c_i] != Thing::Floor
                    {
                        return Some((self.start_row_index, c_i));
                    }
                },
            }
        }

        None
    }
}

fn get_seat_next_state(board: &Board, row_index: usize, col_index: usize) -> (Thing, bool) {
    match board
        .v_now
        .get(row_index)
        .and_then(|row| row.get(col_index))
    {
        Some(&Thing::Floor) => (Thing::Floor, false),
        Some(&Thing::EmptySeat) => {
            // empty seat with no occupied seats becomes occupied
            // meaning if at least one of the seats is occupied we remain empty
            for (n_row_index, n_col_index) in
                NeighborIteratorPart1::new(board, row_index, col_index)
            {
                if board.v_now[n_row_index][n_col_index] == Thing::OccupiedSeat {
                    return (Thing::EmptySeat, false);
                }
            }

            (Thing::OccupiedSeat, true)
        },
        Some(&Thing::OccupiedSeat) => {
            // occupied seat with >=4 neighbors occupied becomes empty

            let mut occupied = 0_u32;

            for (n_row_index, n_col_index) in
                NeighborIteratorPart1::new(board, row_index, col_index)
            {
                if board.v_now[n_row_index][n_col_index] == Thing::OccupiedSeat {
                    occupied += 1;
                }

                if occupied >= 4 {
                    return (Thing::EmptySeat, true);
                }
            }

            (Thing::OccupiedSeat, false)
        },
        None => {
            panic!("Whut?")
        },
    }
}

fn flip_board_part_2(board: &mut Board) -> bool {
    let mut any_cell_changed = false;

    for row_index in 0..board.number_of_rows {
        for col_index in 0..board.number_of_cols {
            let (cell, changed) = get_seat_next_state_part_2(board, row_index, col_index);

            board.v_next[row_index][col_index] = cell;

            if changed {
                any_cell_changed = true;
            }
        }
    }

    std::mem::swap(&mut board.v_next, &mut board.v_now);

    any_cell_changed
}

struct NeighborIteratorPart2<'a> {
    start_row_index: usize,
    start_col_index: usize,
    board: &'a Board,
    directions_to_go: Vec<Direction>,
}

impl<'a> NeighborIteratorPart2<'a> {
    fn new(board: &'a Board, row_index: usize, col_index: usize) -> Self {
        Self {
            board,
            start_row_index: row_index,
            start_col_index: col_index,
            directions_to_go: vec![
                Direction::LeftTop,
                Direction::Top,
                Direction::TopRight,
                Direction::Right,
                Direction::BottomRight,
                Direction::Bottom,
                Direction::BottomLeft,
                Direction::Left,
            ],
        }
    }
}

impl Iterator for NeighborIteratorPart2<'_> {
    type Item = (usize, usize);

    fn next(&mut self) -> Option<Self::Item> {
        while let Some(direction) = self.directions_to_go.pop() {
            // find the first non-floor tile in the direction
            match direction {
                Direction::LeftTop => {
                    let mut row_index = self.start_row_index;
                    let mut col_index = self.start_col_index;

                    while let (Some(r_i), Some(c_i)) =
                        (row_index.checked_sub(1), col_index.checked_sub(1))
                    {
                        row_index = r_i;
                        col_index = c_i;

                        if self.board.v_now[row_index][col_index] != Thing::Floor {
                            return Some((row_index, col_index));
                        }
                    }
                },
                Direction::Top => {
                    let mut row_index = self.start_row_index;

                    while let Some(r_i) = row_index.checked_sub(1) {
                        row_index = r_i;

                        if self.board.v_now[row_index][self.start_col_index] != Thing::Floor {
                            return Some((row_index, self.start_col_index));
                        }
                    }
                },
                Direction::TopRight => {
                    let mut row_index = self.start_row_index;
                    let mut col_index = self.start_col_index;

                    while let (Some(r_i), Some(c_i)) = (
                        row_index.checked_sub(1),
                        (col_index + 1 < self.board.number_of_cols).then_some(col_index + 1),
                    ) {
                        row_index = r_i;
                        col_index = c_i;

                        if self.board.v_now[row_index][col_index] != Thing::Floor {
                            return Some((row_index, col_index));
                        }
                    }
                },
                Direction::Right => {
                    let mut col_index = self.start_col_index;

                    while let Some(c_i) =
                        (col_index + 1 < self.board.number_of_cols).then_some(col_index + 1)
                    {
                        col_index = c_i;

                        if self.board.v_now[self.start_row_index][col_index] != Thing::Floor {
                            return Some((self.start_row_index, col_index));
                        }
                    }
                },

                Direction::BottomRight => {
                    let mut row_index = self.start_row_index;
                    let mut col_index = self.start_col_index;

                    while let (Some(r_i), Some(c_i)) = (
                        (row_index + 1 < self.board.number_of_rows).then_some(row_index + 1),
                        (col_index + 1 < self.board.number_of_cols).then_some(col_index + 1),
                    ) {
                        row_index = r_i;
                        col_index = c_i;

                        if self.board.v_now[row_index][col_index] != Thing::Floor {
                            return Some((row_index, col_index));
                        }
                    }
                },
                Direction::Bottom => {
                    let mut row_index = self.start_row_index;

                    while let Some(r_i) =
                        (row_index + 1 < self.board.number_of_rows).then_some(row_index + 1)
                    {
                        row_index = r_i;

                        if self.board.v_now[row_index][self.start_col_index] != Thing::Floor {
                            return Some((row_index, self.start_col_index));
                        }
                    }
                },
                Direction::BottomLeft => {
                    let mut row_index = self.start_row_index;
                    let mut col_index = self.start_col_index;

                    while let (Some(r_i), Some(c_i)) = (
                        (row_index + 1 < self.board.number_of_rows).then_some(row_index + 1),
                        col_index.checked_sub(1),
                    ) {
                        row_index = r_i;
                        col_index = c_i;

                        if self.board.v_now[row_index][col_index] != Thing::Floor {
                            return Some((row_index, col_index));
                        }
                    }
                },
                Direction::Left => {
                    let mut col_index = self.start_col_index;

                    while let Some(c_i) = col_index.checked_sub(1) {
                        col_index = c_i;

                        if self.board.v_now[self.start_row_index][col_index] != Thing::Floor {
                            return Some((self.start_row_index, col_index));
                        }
                    }
                },
            }
        }

        None
    }
}

fn get_seat_next_state_part_2(board: &Board, row_index: usize, col_index: usize) -> (Thing, bool) {
    match board
        .v_now
        .get(row_index)
        .and_then(|row| row.get(col_index))
    {
        Some(&Thing::Floor) => (Thing::Floor, false),
        Some(&Thing::EmptySeat) => {
            // empty seat with no occupied seats becomes occupied
            // meaning if at least one of the seats is occupied we remain empty
            for (n_row_index, n_col_index) in
                NeighborIteratorPart2::new(board, row_index, col_index)
            {
                if board.v_now[n_row_index][n_col_index] == Thing::OccupiedSeat {
                    return (Thing::EmptySeat, false);
                }
            }

            (Thing::OccupiedSeat, true)
        },
        Some(&Thing::OccupiedSeat) => {
            // occupied seat with >=5 neighbors occupied becomes empty

            let mut occupied: u32 = 0;

            for (n_row_index, n_col_index) in
                NeighborIteratorPart2::new(board, row_index, col_index)
            {
                if board.v_now[n_row_index][n_col_index] == Thing::OccupiedSeat {
                    occupied += 1;
                }

                if occupied >= 5 {
                    return (Thing::EmptySeat, true);
                }
            }

            (Thing::OccupiedSeat, false)
        },
        None => {
            panic!("Whut?")
        },
    }
}

impl Parts for Solution {
    fn part_1(&self, input: &str) -> PartSolution {
        let lines: Vec<&str> = input.lines().collect();

        let board = parse_lines(&lines);

        let answer = flip_board_until_stable_part_1(board);

        PartSolution::USize(answer)
    }

    fn part_2(&self, input: &str) -> PartSolution {
        let lines: Vec<&str> = input.lines().collect();

        let board = parse_lines(&lines);

        let answer = flip_board_until_stable_part_2(board);

        PartSolution::USize(answer)
    }
}

#[cfg(test)]
mod test {
    use std::sync::LazyLock;

    use advent_of_code_2020::shared::solution::read_file_examples;

    use super::Board;
    use crate::DAY;

    fn get_example() -> Vec<&'static str> {
        static EXAMPLE: LazyLock<String> = LazyLock::new(|| read_file_examples(&DAY));

        EXAMPLE.lines().collect()
    }

    fn pretty_print(board: &Board) -> String {
        let mut lines = Vec::new();
        for row in &board.v_now {
            let mut line = Vec::<char>::new();

            for value in row {
                line.push((*value).into());
            }

            lines.push(line.iter().collect::<String>());
        }

        lines.join("\n")
    }

    mod part_1 {

        use advent_of_code_2020::test_part_1;
        use pretty_assertions::assert_eq;

        use crate::test::{get_example, pretty_print};
        use crate::{flip_board_part_1, parse_lines};

        #[test]
        fn outcome() {
            test_part_1!(2406_usize);
        }

        #[test]
        fn example() {
            let lines = get_example();

            let mut board = parse_lines(&lines);

            flip_board_part_1(&mut board);

            let expected = [
                "#.##.##.##",
                "#######.##",
                "#.#.#..#..",
                "####.##.##",
                "#.##.##.##",
                "#.#####.##",
                "..#.#.....",
                "##########",
                "#.######.#",
                "#.#####.##",
            ]
            .join("\n");

            assert_eq!(expected, pretty_print(&board));

            flip_board_part_1(&mut board);

            let expected = [
                "#.LL.L#.##",
                "#LLLLLL.L#",
                "L.L.L..L..",
                "#LLL.LL.L#",
                "#.LL.LL.LL",
                "#.LLLL#.##",
                "..L.L.....",
                "#LLLLLLLL#",
                "#.LLLLLL.L",
                "#.#LLLL.##",
            ]
            .join("\n");

            assert_eq!(expected, pretty_print(&board));
        }
    }

    mod part_2 {

        use advent_of_code_2020::test_part_2;
        use pretty_assertions::assert_eq;

        use crate::test::{get_example, pretty_print};
        use crate::{flip_board_part_2, parse_lines};

        #[test]
        fn outcome() {
            test_part_2!(2149_usize);
        }

        #[test]
        fn example() {
            let lines = get_example();

            let mut board = parse_lines(&lines);

            flip_board_part_2(&mut board);

            let expected = [
                "#.##.##.##",
                "#######.##",
                "#.#.#..#..",
                "####.##.##",
                "#.##.##.##",
                "#.#####.##",
                "..#.#.....",
                "##########",
                "#.######.#",
                "#.#####.##",
            ]
            .join("\n");

            assert_eq!(expected, pretty_print(&board));

            flip_board_part_2(&mut board);

            // If a seat is empty (L) and there are no occupied seats adjacent to it, the seat becomes occupied.
            // If a seat is occupied (#) and five or more seats adjacent to it are also occupied, the seat becomes empty.
            // Otherwise, the seat's state does not change.

            let expected = [
                "#.LL.LL.L#",
                "#LLLLLL.LL",
                "L.L.L..L..",
                "LLLL.LL.LL",
                "L.LL.LL.LL",
                "L.LLLLL.LL",
                "..L.L.....",
                "LLLLLLLLL#",
                "#.LLLLLL.L",
                "#.LLLLL.L#",
            ]
            .join("\n");

            assert_eq!(expected, pretty_print(&board));
        }
    }
}
