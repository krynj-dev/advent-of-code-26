pub struct CharGrid {
    pub chars: Vec<Vec<char>>,
}

impl CharGrid {
    pub fn xlen(&self) -> usize {
        self.chars.get(0usize).unwrap_or(&Vec::new()).len()
    }
    pub fn ylen(&self) -> usize {
        self.chars.len()
    }

    pub fn get(&self, x: usize, y: usize) -> Option<&char> {
        if y < self.ylen() {
            return self.chars.get(y).unwrap().get(x);
        } else {
            None
        }
    }
}
