pub mod first;
pub mod second;

// #[inline]
// pub fn fibonacci(n: u64) -> u64 {
//     let mut a = 0;
//     let mut b = 1;

//     match n {
//         0 => b,
//         _ => {
//             for _ in 0..n {
//                 let c = a + b;
//                 a = b;
//                 b = c;
//             }
//             b
//         }
//     }
// }

#[cfg(test)]
mod tests {
    use super::{ first, second };

    #[test]
    fn fibonacci_implementations_agree() {
        for (n, expected) in [
            (0, 1),
            (1, 1),
            (2, 2),
            (10, 89),
            (20, 10946),
        ] {
            assert_eq!(first::fibonacci(n), expected);
            assert_eq!(second::fibonacci(n), expected);
        }
    }
}
