use advent_of_code::prelude::*;

#[derive(Debug)]
pub struct Connection {
    from: usize,
    to: Vec<usize>,
}

impl std::str::FromStr for Connection {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut parts = s.split('-');
        let from = parts.next().unwrap().parse().unwrap();
        let to = parts.next().unwrap();
        let to = to.split(',').map(|s| s.parse().unwrap()).collect();
        Ok(Self { from, to })
    }
}

fn make_conn_map(conns: &[Connection]) -> HashMap<usize, HashSet<usize>> {
    let mut conn_map: HashMap<usize, HashSet<usize>> = HashMap::new();
    for connection in conns {
        conn_map
            .entry(connection.from)
            .or_default()
            .extend(&connection.to);
        for to in &connection.to {
            conn_map.entry(*to).or_default().insert(connection.from);
        }
    }
    conn_map
}

fn layout_grid(conn_map: &HashMap<usize, HashSet<usize>>) -> Grid<usize> {
    let side_len = conn_map.len().isqrt();
    assert_eq!(side_len * side_len, conn_map.len());
    assert_eq!(side_len % 2, 1);
    let size = Size(Row(side_len), Col(side_len));

    let mut grid: Grid<usize> = Grid::default();
    grid.grow(size);

    let corner = Pos::default();
    grid[corner] = find_corner(conn_map);
    let mut used = HashSet::new();
    used.insert(grid[corner]);
    let mut to_fill: Vec<_> = grid.adjacent(corner, false).collect();
    while let Some(pos) = to_fill.pop() {
        let expected_connections = if is_corner(pos, size) {
            2
        } else if is_side(pos, size) {
            3
        } else {
            4
        };

        let Some(next) = grid
            .adjacent(pos, false)
            .map(|pos| grid[pos])
            .filter(|light| *light != 0)
            .map(|light| conn_map[&light].clone())
            .reduce(|a, b| a.intersection(&b).copied().collect())
            .unwrap()
            .into_iter()
            .find(|light| {
                !used.contains(light)
                    && conn_map[light].len() == expected_connections
            })
        else {
            break;
        };
        grid[pos] = next;
        used.insert(next);
        to_fill
            .extend(grid.adjacent(pos, false).filter(|pos| grid[*pos] == 0));
    }
    grid
}

fn is_corner(pos: Pos, size: Size) -> bool {
    pos == Pos(Row(0), Col(0))
        || pos == Pos(size.0 - 1, size.1 - 1)
        || pos == Pos(Row(0), size.1 - 1)
        || pos == Pos(size.0 - 1, Col(0))
}

fn is_side(pos: Pos, size: Size) -> bool {
    !is_corner(pos, size)
        && (pos.0 == Row(0)
            || pos.1 == Col(0)
            || pos.0 == size.0 - 1
            || pos.1 == size.1 - 1)
}

fn find_corner(conn_map: &HashMap<usize, HashSet<usize>>) -> usize {
    conn_map
        .iter()
        .find(|(_, to)| to.len() == 2)
        .map(|(from, _)| from)
        .copied()
        .unwrap()
}

pub fn parse(fh: File) -> Result<Vec<Connection>> {
    Ok(parse::lines(fh).collect())
}

pub fn part1(conns: Vec<Connection>) -> Result<i64> {
    let conn_map = make_conn_map(&conns);
    let grid = layout_grid(&conn_map);

    Ok(grid[Pos(grid.size().0 / 2, grid.size().1 / 2)]
        .try_into()
        .unwrap())
}

pub fn part2(conns: Vec<Connection>) -> Result<i64> {
    let conn_map = make_conn_map(&conns);
    let grid = layout_grid(&conn_map);

    let pos_1 = grid
        .indexed_cells()
        .find(|(_, light)| **light == 1)
        .unwrap()
        .0
        .i();
    let pos_2 = grid
        .indexed_cells()
        .find(|(_, light)| **light == 2)
        .unwrap()
        .0
        .i();
    let pos_3 = grid
        .indexed_cells()
        .find(|(_, light)| **light == 3)
        .unwrap()
        .0
        .i();
    let pos_2026 = grid
        .indexed_cells()
        .find(|(_, light)| **light == 2026)
        .unwrap()
        .0
        .i();
    let expected_pos_1 = IPos(IRow(47), ICol(30));
    let expected_pos_2 = IPos(IRow(29), ICol(59));
    let expected_pos_3 = IPos(IRow(56), ICol(35));

    let orientations = [
        |pos: IPos| IPos(IRow(pos.0.0), ICol(pos.1.0)),
        |pos: IPos| IPos(IRow(-pos.0.0), ICol(pos.1.0)),
        |pos: IPos| IPos(IRow(pos.0.0), ICol(-pos.1.0)),
        |pos: IPos| IPos(IRow(-pos.0.0), ICol(-pos.1.0)),
        |pos: IPos| IPos(IRow(pos.1.0), ICol(pos.0.0)),
        |pos: IPos| IPos(IRow(-pos.1.0), ICol(pos.0.0)),
        |pos: IPos| IPos(IRow(pos.1.0), ICol(-pos.0.0)),
        |pos: IPos| IPos(IRow(-pos.1.0), ICol(-pos.0.0)),
    ];

    for orientation in orientations {
        let pos_1 = orientation(pos_1);
        let pos_2 = orientation(pos_2);
        let pos_3 = orientation(pos_3);
        let shifted_pos_1 = expected_pos_1;
        let shifted_pos_2 = pos_2 + expected_pos_1 - pos_1;
        let shifted_pos_3 = pos_3 + expected_pos_1 - pos_1;
        if shifted_pos_1 == expected_pos_1
            && shifted_pos_2 == expected_pos_2
            && shifted_pos_3 == expected_pos_3
        {
            let pos_2026 = orientation(pos_2026);
            let shifted_pos_2026 = pos_2026 + expected_pos_1 - pos_1;

            // the website wants the string, so submit this manually
            println!("{},{}", shifted_pos_2026.0.0, shifted_pos_2026.1.0);
            return Ok((shifted_pos_2026.0.0 * shifted_pos_2026.1.0)
                .try_into()
                .unwrap());
        }
    }
    panic!("failed to find orientation");
}

#[test]
fn test() {
    assert_eq!(
        part1(parse(parse::data(2026, 6).unwrap()).unwrap()).unwrap(),
        1582
    );
    assert_eq!(
        part2(parse(parse::data(2026, 6).unwrap()).unwrap()).unwrap(),
        45 * 38
    );
}
