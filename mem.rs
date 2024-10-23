use crate::mem::Memory;
pub struct Memory {
    data: Vec<u8>,
}

impl Memory {
    pub fn new(size: usize) -> Self {
        Memory {
            data: vec![0; size],
        }
    }

    pub fn read_byte(&self, addr: usize) -> u8 {
        self.data[addr]
    }

    pub fn write_byte(&mut self, addr: usize, value: u8) {
        self.data[addr] = value;
    }

    pub fn read_word(&self, addr: usize) -> u32 {
        let mut word = 0;
        for i in 0..4 {
            word |= (self.data[addr + i] as u32) << (i * 8);
        }
        word
    }

    pub fn write_word(&mut self, addr: usize, value: u32) {
        for i in 0..4 {
            self.data[addr + i] = (value >> (i * 8)) as u8;
        }
    }
}
