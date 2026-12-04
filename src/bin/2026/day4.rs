use advent_of_code::prelude::*;

fn has_instructions_with_len(barcode: &[u8], cycle_len: usize) -> bool {
    let mut entries = vec![None; cycle_len];
    for (i, c) in barcode.iter().copied().enumerate() {
        if c == b'?' {
            continue;
        }
        let i = i % cycle_len;
        if let Some(existing) = entries[i]
            && existing != c
        {
            return false;
        }
        entries[i] = Some(c);
    }
    true
}

fn instructions(barcode: Vec<u8>) -> usize {
    if barcode.is_empty() {
        return 1;
    }
    (1..=barcode.len())
        .find(|i| has_instructions_with_len(&barcode, *i))
        .unwrap()
}

pub fn parse(fh: File) -> Result<Vec<Vec<u8>>> {
    Ok(parse::raw_lines(fh)
        .map(|line| line.as_bytes().to_vec())
        .collect())
}

pub fn part1(barcodes: Vec<Vec<u8>>) -> Result<i64> {
    Ok(barcodes
        .into_iter()
        .map(instructions)
        .sum::<usize>()
        .try_into()
        .unwrap())
}

pub fn part2(barcodes: Vec<Vec<u8>>) -> Result<i64> {
    Ok(
        instructions(barcodes.into_iter().flatten().collect::<Vec<_>>())
            .try_into()
            .unwrap(),
    )
}

#[test]
fn test() {
    assert_eq!(
        part1(parse(parse::data(2026, 4).unwrap()).unwrap()).unwrap(),
        8066
    );
    assert_eq!(
        part2(parse(parse::data(2026, 4).unwrap()).unwrap()).unwrap(),
        1959
    );
}
