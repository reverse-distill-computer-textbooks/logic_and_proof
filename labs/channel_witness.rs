// Two devices and two channels. Mask bit 2*d+c means d supports c.
fn classify(active: u8, matrix: u8) -> (bool, bool) {
    let devices = (0..2).filter(|&d| active & (1_u8 << d) != 0);
    let works = |d, c| matrix & (1_u8 << (2 * d + c)) != 0_u8;
    let local = devices.clone().all(|d| (0..2).any(|c| works(d, c)));
    let shared = (0..2).any(|c| devices.clone().all(|d| works(d, c)));
    (local, shared)
}

fn reverse_failures() -> Vec<(u8, u8)> {
    (0..4).flat_map(|a| (0..16).map(move |m| (a, m)))
        .filter(|&(a, m)| classify(a, m) == (true, false)).collect()
}

fn main() {
    println!("Reverse implication fails at: {:?}", reverse_failures());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_models_against_row_masks() {
        for active in 0..4 {
            for matrix in 0..16 {
                let mut local = true;
                let mut common = 3;
                for d in 0..2 {
                    if active & (1_u8 << d) != 0 {
                        let row = (matrix >> (2 * d)) & 3;
                        local &= row != 0;
                        common &= row;
                    }
                }
                assert_eq!(classify(active, matrix), (local, common != 0));
            }
        }
    }

    #[test]
    fn converse() { assert_eq!(reverse_failures(), vec![(3, 6), (3, 9)]); }

    #[test]
    fn empty_active() { assert_eq!(classify(0, 0), (true, true)); }
}
