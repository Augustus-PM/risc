use crate::bus::Bus;

pub struct CPU {
    registers: [u32; 32],
    pc: u32,
    bus: Bus,
}

impl CPU {
    pub fn new(bus: Bus) -> Self {
        CPU {
            registers: [0; 32],
            pc: 0,
            bus,
        }
    }

    pub fn execute(&mut self) {
        loop {
            let instruction = self.bus.read_word(self.pc as usize);
            self.pc += 4;
            self.execute_instruction(instruction);
        }
    }

    fn execute_instruction(&mut self, instruction: u32) {
        let opcode = instruction & 0x7f;
        match opcode {
            0x33 => self.execute_r_type(instruction),
            0x13 => self.execute_i_type(instruction),
            0x03 => self.execute_load(instruction),
            0x23 => self.execute_store(instruction),
            0x63 => self.execute_branch(instruction),
            0x37 => self.execute_lui(instruction),
            0x17 => self.execute_auipc(instruction),
            0x6f => self.execute_jal(instruction),
            0x67 => self.execute_jalr(instruction),
            _ => panic!("Unknown opcode: {:x}", opcode),
        }
    }

    fn execute_r_type(&mut self, instruction: u32) {
        let funct3 = (instruction >> 12) & 0x7;
        let funct7 = (instruction >> 25) & 0x7f;
        let rd = ((instruction >> 7) & 0x1f) as usize;
        let rs1 = ((instruction >> 15) & 0x1f) as usize;
        let rs2 = ((instruction >> 20) & 0x1f) as usize;

        match (funct3, funct7) {
            (0x0, 0x00) => self.registers[rd] = self.registers[rs1].wrapping_add(self.registers[rs2]), // ADD
            (0x0, 0x20) => self.registers[rd] = self.registers[rs1].wrapping_sub(self.registers[rs2]), // SUB
            (0x1, 0x00) => self.registers[rd] = self.registers[rs1].wrapping_mul(self.registers[rs2]), // MUL
            (0x4, 0x00) => self.registers[rd] = self.registers[rs1] ^ self.registers[rs2], // XOR
            (0x6, 0x00) => self.registers[rd] = self.registers[rs1] | self.registers[rs2], // OR
            (0x7, 0x00) => self.registers[rd] = self.registers[rs1] & self.registers[rs2], // AND
            _ => panic!("Unknown R-type instruction: {:x}", instruction),
        }
    }

    fn execute_i_type(&mut self, instruction: u32) {
        let funct3 = (instruction >> 12) & 0x7;
        let rd = ((instruction >> 7) & 0x1f) as usize;
        let rs1 = ((instruction >> 15) & 0x1f) as usize;
        let imm = ((instruction as i32) >> 20) as u32;

        match funct3 {
            0x0 => self.registers[rd] = self.registers[rs1].wrapping_add(imm), // ADDI
            0x4 => self.registers[rd] = self.registers[rs1] ^ imm, // XORI
            0x6 => self.registers[rd] = self.registers[rs1] | imm, // ORI
            0x7 => self.registers[rd] = self.registers[rs1] & imm, // ANDI
            _ => panic!("Unknown I-type instruction: {:x}", instruction),
        }
    }

    fn execute_load(&mut self, instruction: u32) {
        let funct3 = (instruction >> 12) & 0x7;
        let rd = ((instruction >> 7) & 0x1f) as usize;
        let rs1 = ((instruction >> 15) & 0x1f) as usize;
        let imm = ((instruction as i32) >> 20) as u32;

        let addr = self.registers[rs1].wrapping_add(imm) as usize;
        match funct3 {
            0x0 => self.registers[rd] = self.bus.read_byte(addr) as u32, // LB
            0x1 => self.registers[rd] = self.bus.read_word(addr), // LW
            _ => panic!("Unknown load instruction: {:x}", instruction),
        }
    }

    fn execute_store(&mut self, instruction: u32) {
        let funct3 = (instruction >> 12) & 0x7;
        let rs1 = ((instruction >> 15) & 0x1f) as usize;
        let rs2 = ((instruction >> 20) & 0x1f) as usize;
        let imm = (((instruction >> 7) & 0x1f) | ((instruction >> 25) << 5)) as u32;

        let addr = self.registers[rs1].wrapping_add(imm) as usize;
        match funct3 {
            0x0 => self.bus.write_byte(addr, self.registers[rs2] as u8), // SB
            0x1 => self.bus.write_word(addr, self.registers[rs2]), // SW
            _ => panic!("Unknown store instruction: {:x}", instruction),
        }
    }

    fn execute_branch(&mut self, instruction: u32) {
        let funct3 = (instruction >> 12) & 0x7;
        let rs1 = ((instruction >> 15) & 0x1f) as usize;
        let rs2 = ((instruction >> 20) & 0x1f) as usize;
        let imm = (((instruction >> 7) & 0x1e) | ((instruction >> 25) << 5) | ((instruction & 0x80) << 4) | (((instruction as u32) >> 31) << 12)) as u32;

        let addr = self.registers[rs1].wrapping_add(imm) as usize;
        match funct3 {
            0x0 => if self.registers[rs1] == self.registers[rs2] { self.pc = addr as u32 }, // BEQ
            0x1 => if self.registers[rs1] != self.registers[rs2] { self.pc = addr as u32 }, // BNE
            _ => panic!("Unknown branch instruction: {:x}", instruction),
        }
    }

    fn execute_lui(&mut self, instruction: u32) {
        let rd = ((instruction >> 7) & 0x1f) as usize;
        let imm = instruction & 0xfffff000;
        self.registers[rd] = imm;
    }

    fn execute_auipc(&mut self, instruction: u32) {
        let rd = ((instruction >> 7) & 0x1f) as usize;
        let imm = instruction & 0xfffff000;
        self.registers[rd] = self.pc.wrapping_add(imm);
    }

    fn execute_jal(&mut self, instruction: u32) {
        let rd = ((instruction >> 7) & 0x1f) as usize;
        let imm = (((instruction >> 12) & 0xff) | ((instruction >> 20) & 0x1) << 8 | ((instruction >> 21) & 0x3ff) << 9 | (((instruction as u32) >> 31) << 19)) as u32;
        self.registers[rd] = self.pc.wrapping_add(4);
        self.pc = self.pc.wrapping_add(imm);
    }

    fn execute_jalr(&mut self, instruction: u32) {
        let rd = ((instruction >> 7) & 0x1f) as usize;
        let rs1 = ((instruction >> 15) & 0x1f) as usize;
        let imm = ((instruction as i32) >> 20) as u32;
        self.registers[rd] = self.pc.wrapping_add(4);
        self.pc = self.registers[rs1].wrapping_add(imm) & !1;
    }
}
