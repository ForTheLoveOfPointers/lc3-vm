const MEM_SIZE: usize = usize::pow(2, 16);

pub struct Memory {
    internal: [u8; MEM_SIZE],
}

impl Memory {
    pub fn new() -> Self {
        Memory {
            internal: [0; MEM_SIZE],
        }
    }

    pub fn get_byte(&self, i: usize) -> u8 {
        self.internal[i]
    }
}
