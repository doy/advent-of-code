use advent_of_code::prelude::*;

#[derive(Debug, Clone, Copy)]
pub enum Button {
    Num(i64),
    Mul(i64),
    Div(i64),
    Replace(i64, i64),
    Oct,
    Bksp,
}

impl std::fmt::Display for Button {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Button::Num(n) => write!(f, "[{n}]"),
            Button::Mul(n) => write!(f, "[*{n}]"),
            Button::Div(n) => write!(f, "[/{n}]"),
            Button::Replace(from, to) => write!(f, "[{from}->{to}]"),
            Button::Oct => write!(f, "[oct]"),
            Button::Bksp => write!(f, "[bksp]"),
        }
    }
}

impl std::str::FromStr for Button {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let bs = s.as_bytes();
        assert!(bs.len() > 2);
        assert!(bs[0] == b'[');
        assert!(bs[bs.len() - 1] == b']');
        match bs[1] {
            b'0'..=b'9' => {
                if let Some(i) = bs.iter().position(|c| *c == b'-') {
                    assert!(bs.len() >= i + 4); // '-', '>', n, ']'
                    assert!(bs[i] == b'-');
                    assert!(bs[i + 1] == b'>');
                    let from =
                        str::from_utf8(&bs[1..i]).unwrap().parse().unwrap();
                    let to = str::from_utf8(&bs[i + 2..bs.len() - 1])
                        .unwrap()
                        .parse()
                        .unwrap();
                    Ok(Button::Replace(from, to))
                } else {
                    let n = str::from_utf8(&bs[1..bs.len() - 1])
                        .unwrap()
                        .parse()
                        .unwrap();
                    Ok(Button::Num(n))
                }
            }
            b'*' => {
                let n = str::from_utf8(&bs[2..bs.len() - 1])
                    .unwrap()
                    .parse()
                    .unwrap();
                Ok(Button::Mul(n))
            }
            b'/' => {
                let n = str::from_utf8(&bs[2..bs.len() - 1])
                    .unwrap()
                    .parse()
                    .unwrap();
                Ok(Button::Div(n))
            }
            b'o' => {
                assert_eq!(bs, b"[oct]");
                Ok(Button::Oct)
            }
            b'b' => {
                assert_eq!(bs, b"[bksp]");
                Ok(Button::Bksp)
            }
            _ => panic!("failed to parse '{s}'"),
        }
    }
}

impl Button {
    fn press(self, display: i64) -> i64 {
        let ret = match self {
            Button::Num(n) => display * 10 + n,
            Button::Mul(n) => display * n,
            Button::Div(n) => display / n,
            Button::Replace(from, to) => {
                if display == 0 && from == 0 {
                    to
                } else {
                    let mut rest = display;
                    let mut ret = 0;
                    let mut i = 0;
                    while rest > 0 {
                        let digit = rest % 10;
                        rest /= 10;
                        let digit = if digit == from { to } else { digit };
                        ret += digit * 10i64.pow(i);
                        i += 1;
                    }
                    ret
                }
            }
            Button::Oct => {
                let mut rest = display;
                let mut ret = 0;
                let mut i = 0;
                while rest > 0 {
                    let digit = rest % 8;
                    rest /= 8;
                    ret += digit * 10i64.pow(i);
                    i += 1;
                }
                ret
            }
            Button::Bksp => display / 10,
        };
        if ret > 9999 { display } else { ret }
    }
}

pub fn parse(fh: File) -> Result<Vec<Button>> {
    Ok(parse::split(fh, b' ').collect())
}

pub fn part1(buttons: Vec<Button>) -> Result<i64> {
    let mut nums = HashSet::new();
    for a in &buttons {
        nums.insert(a.press(0));
        for b in &buttons {
            nums.insert(b.press(a.press(0)));
            for c in &buttons {
                nums.insert(c.press(b.press(a.press(0))));
            }
        }
    }
    Ok(nums.into_iter().sum())
}

pub fn part2(buttons: Vec<Button>) -> Result<i64> {
    let mut nums = HashSet::new();
    nums.insert(0);
    loop {
        let prev = nums.len();
        let new: Vec<_> = nums
            .iter()
            .copied()
            .flat_map(|n| buttons.iter().map(move |button| button.press(n)))
            .collect();
        nums.extend(new);
        if nums.len() == prev {
            break;
        }
    }
    Ok(nums.into_iter().sum())
}

#[test]
fn test() {
    assert_eq!(
        part1(parse(parse::data(2026, 5).unwrap()).unwrap()).unwrap(),
        29137
    );
    assert_eq!(
        part2(parse(parse::data(2026, 5).unwrap()).unwrap()).unwrap(),
        39690633
    );
}
