pub struct Fib {
    pub prev: u64,
    pub curr: u64,
}

impl Iterator for Fib {
    type Item = u64;

    fn next(&mut self) -> Option<Self::Item> {
        let result = self.curr;
        (self.prev, self.curr) = (self.curr, self.curr.checked_add(self.prev)?);
        Some(result)
    }
}
