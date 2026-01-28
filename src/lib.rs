pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

pub mod cli;

#[cfg(test)]
mod tests {
    use super::add;

    #[test]
    fn add_works() {
        assert_eq!(add(2, 3), 5);
    }
}