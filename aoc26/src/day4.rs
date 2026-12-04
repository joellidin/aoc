pub fn generator(input: &str) -> Vec<&str> {
    input.lines().collect()
}

/// Whether `barcode` repeats every `period` characters. Cut the barcode into
/// rows of `period`; it repeats if each column has at most one letter apart
/// from `?`, because `?` matches anything.
fn has_period(barcode: &[u8], period: usize, scratch: &mut [u8]) -> bool {
    let expected = &mut scratch[..period];
    expected.copy_from_slice(&barcode[..period]);
    barcode[period..].chunks(period).all(|row| {
        row.iter().zip(expected.iter_mut()).all(|(&c, e)| {
            if *e == b'?' {
                *e = c;
            }
            c == b'?' || c == *e
        })
    })
}

/// The length of the shortest repeating pattern in `barcode`. The whole
/// barcode always repeats with its own length, so that is the fallback.
fn shortest_period(barcode: &[u8]) -> u32 {
    let mut scratch = vec![0; barcode.len()];
    (1..barcode.len())
        .find(|&period| has_period(barcode, period, &mut scratch))
        .unwrap_or(barcode.len()) as u32
}

pub fn part_1(input: &[&str]) -> u32 {
    input
        .iter()
        .map(|barcode| shortest_period(barcode.as_bytes()))
        .sum()
}

pub fn part_2(input: &[&str]) -> u32 {
    shortest_period(input.concat().as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT1: &str = r#"rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
"#;

    const INPUT2: &str = r#"rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r
"#;
    #[test]
    fn part_1_test() {
        let generator_output = generator(INPUT1);
        let result = part_1(&generator_output);
        assert_eq!(result, 16);
    }

    #[test]
    fn part_2_test() {
        let generator_output = generator(INPUT2);
        let result = part_2(&generator_output);
        assert_eq!(result, 16);
    }
}
