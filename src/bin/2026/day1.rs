use advent_of_code::prelude::*;

pub fn parse(fh: File) -> Result<Vec<u64>> {
    Ok(parse::lines(fh).collect())
}

pub fn part1(ns: Vec<u64>) -> Result<i64> {
    let counts =
        ns.into_iter().fold(HashMap::<_, u64>::new(), |mut map, n| {
            *map.entry(n).or_default() += 1;
            map
        });
    let counts: std::collections::BTreeMap<_, _> = counts
        .into_iter()
        .map(|(n, count)| ((count, n), n))
        .collect();
    Ok(i64::try_from(
        counts
            .into_iter()
            .rev()
            .take(3)
            .map(|(_, n)| n)
            .product::<u64>(),
    )
    .unwrap())
}

pub fn part2(ns: Vec<u64>) -> Result<i64> {
    let counts =
        ns.into_iter().fold(HashMap::<_, u64>::new(), |mut map, n| {
            *map.entry(n).or_default() += 1;
            map
        });
    let counts: std::collections::BTreeMap<_, _> = counts
        .into_iter()
        .map(|(n, count)| ((count, n), n))
        .collect();
    Ok(i64::try_from(
        counts.into_iter().take(3).map(|(_, n)| n).product::<u64>(),
    )
    .unwrap())
}

#[test]
fn test() {
    assert_eq!(
        part1(parse(parse::data(2026, 1).unwrap()).unwrap()).unwrap(),
        134626765
    );
    assert_eq!(
        part2(parse(parse::data(2026, 1).unwrap()).unwrap()).unwrap(),
        220355787
    );
}
