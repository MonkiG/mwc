#[derive(Debug)]
pub struct WordCounter {
    pub count: usize,
    pub lines: usize,
    pub bytes: usize
}

impl WordCounter {
    pub fn new() -> Self {
        Self { 
            count: 0, 
            lines: 0, 
            bytes: 0 
        }
    }
}