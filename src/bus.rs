use crate::mem::Memory;
pub struct Bus {
    memory: Memory,
}

impl Bus {
    pub fn new(memory_size: usize) -> Self {
        Bus {
            memory: Memory::new(memory_size),
        }
    }

    pub fn read_byte(&self, addr: usize) -> u8 {
        self.memory.read_byte(addr)
    }

    pub fn write_byte(&mut self, addr: usize, value: u8) {
        self.memory.write_byte(addr, value);
    }

    pub fn read_word(&self, addr: usize) -> u32 {
        self.memory.read_word(addr)
    }

    pub fn write_word(&mut self, addr: usize, value: u32) {
        self.memory.write_word(addr, value);
    }
}
