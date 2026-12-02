use advent_of_code::prelude::*;

pub fn parse(fh: File) -> Result<Vec<i64>> {
    Ok(parse::bytes(fh)
        .take_while(|c| *c != b'\n')
        .map(|c| match c {
            b'r' => 0,
            b'o' => 1,
            b'y' => 2,
            b'g' => 3,
            b'b' => 4,
            b'v' => 5,
            _ => panic!("{c}"),
        })
        .collect())
}

pub fn part1(prog: Vec<i64>) -> Result<i64> {
    Ok(prog
        .into_iter()
        .fold(0, |a, c| a + (c - (a.rem_euclid(6)) - 1).rem_euclid(6) + 1))
}

pub fn part2(mut prog: Vec<i64>) -> Result<i64> {
    prog.sort_unstable_by_key(|c| 6 - (c + 5).rem_euclid(6));
    Ok(prog
        .into_iter()
        .fold(0, |a, c| a + (c - (a.rem_euclid(6)) - 1).rem_euclid(6) + 1))
}

#[test]
fn test() {
    assert_eq!(
        part1(parse(parse::data(2026, 2).unwrap()).unwrap()).unwrap(),
        3856
    );
    assert_eq!(
        part2(parse(parse::data(2026, 2).unwrap()).unwrap()).unwrap(),
        6415
    );
}
