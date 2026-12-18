pub struct SaveData {
    pub current_level: u8,
    pub completed_levels: Vec<u8>,
}

impl SaveData {
    pub fn new() -> SaveData {
        SaveData {
            current_level: 1,
            completed_levels: Vec::new(),
        }
    }

    pub fn is_done(&self, level: u8) -> bool {
        self.completed_levels.contains(&level)
    }

    pub fn is_unlocked(&self, level: u8) -> bool {
        level == 1 || self.is_done(level - 1)
    }

    pub fn mark_done(&mut self, level: u8) {
        if !self.is_done(level) {
            self.completed_levels.push(level);
        }
    }
}
