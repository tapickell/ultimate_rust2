#[inline]
pub fn sploosh(x: i32, y: i32, z: i32) -> i32 {
    match (x, y, z) {
        (x, _, _) if x < 0 => 99,
        (1, 2, 3) => 4,
        (5, 6, 7) => 3,
        (x, y, z) => x + y - z,
    }
}

pub fn splish(a: i32, b: i32) -> i32 {
    -a + 3 * b
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn sploosh_match_1_2_3() {
        assert_eq!(sploosh(1, 2, 3), 4)
    }

    #[test]
    fn sploosh_match_5_6_7() {
        assert_ne!(sploosh(5, 6, 7), 4)
    }

    #[test]
    fn sploosh_negative() {
        assert_eq!(sploosh(-42, 0, 0), 99)
    }

    #[test]
    fn splish_returns_negative() {
        assert!(splish(100, 10) < 0)
    }

    #[test]
    fn splish_returns_positive() {
        assert!(splish(40, 20) > 0)
    }

    #[test]
    fn splish_returns_zero() {
        assert_eq!(splish(9, 3), 0)
    }
}

// Challenge: Create a benchmark that measures the speed of sploosh(8, 9, 10)
// - Speed up the implementation of sploosh(8, 9, 10) without breaking the other tests.
// - Hint: See Cargo.toml to get you started
