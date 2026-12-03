use advent_of_code::prelude::*;

fn transpose(d: IPos) -> IPos {
    IPos(IRow(d.1.0), ICol(-d.0.0))
}

fn square(map: &Grid<bool>, pos: Pos, d: IPos) -> bool {
    let pos = pos.i();

    let a = pos;
    let b = pos + d;
    let c = pos + transpose(d);
    let d = pos + d + transpose(d);

    if !map.in_bounds(a)
        || !map.in_bounds(b)
        || !map.in_bounds(c)
        || !map.in_bounds(d)
    {
        return false;
    }

    map[a.u()] && map[b.u()] && map[c.u()] && map[d.u()]
}

pub fn parse(fh: File) -> Result<Grid<bool>> {
    Ok(parse::bool_grid(parse::raw_lines(fh), b'#', b'.'))
}

pub fn part1(map: Grid<bool>) -> Result<i64> {
    Ok(map
        .par_indexed_cells()
        .filter(|(_, b)| **b)
        .map(|(pos, _)| {
            (1..((map.rows() - pos.0).0).min((map.cols() - pos.1).0))
                .filter(|d| square(&map, pos, Pos(Row(0), Col(*d)).i()))
                .count()
        })
        .sum::<usize>()
        .try_into()
        .unwrap())
}

pub fn part2(map: Grid<bool>) -> Result<i64> {
    Ok(map
        .par_indexed_cells()
        .filter(|(_, b)| **b)
        .map(|(pos, _)| {
            map.par_indexed_cells()
                .filter(|(pos2, b)| {
                    **b && pos.0 < pos2.0
                        && pos.1 <= pos2.1
                        && square(&map, pos, pos2.i() - pos.i())
                })
                .count()
        })
        .sum::<usize>()
        .try_into()
        .unwrap())
}

#[test]
fn test() {
    assert_eq!(
        part1(parse(parse::data(2026, 3).unwrap()).unwrap()).unwrap(),
        357
    );
    assert_eq!(
        part2(parse(parse::data(2026, 3).unwrap()).unwrap()).unwrap(),
        1588
    );
}
