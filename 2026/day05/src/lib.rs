pub mod parsing;
pub mod part1;
pub mod part2;

use parsing::Item;

impl Item {
    fn apply(&self, mut n: usize) -> usize {
        match self {
            Item::Push(x) => n * 10 + x,
            Item::Mul(x) => n * x,
            Item::Div(x) => n / x,
            Item::Replace(a, b) => {
                if n == *a {
                    *b
                } else {
                    let mut i = 0;
                    let mut new_n = 0;
                    while n > 0 {
                        let rem = n % 10;
                        n = n / 10;
                        if rem == *a {
                            new_n += b * 10usize.pow(i);
                        } else {
                            new_n += rem * 10usize.pow(i);
                        }
                        i += 1;
                    }
                    new_n
                }
            }
            Item::Oct => {
                let mut i = 0;
                let mut new_n = 0;
                while n > 0 {
                    let rem = n % 8;
                    n = n / 8;
                    new_n += rem * 10usize.pow(i);
                    i += 1;
                }
                new_n
            }
            Item::Bksp => n / 10,
        }
    }
}
