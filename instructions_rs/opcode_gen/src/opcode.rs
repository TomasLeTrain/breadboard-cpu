use crate::{bit_transform, reverse_bit_transform};

#[derive(Debug, Clone, Copy)]
pub struct Opcode {
    pub step: u8,
    pub ir: u8,
    pub ir2: u8,
    pub not_vram_active: bool,
}

impl Opcode {
    /// byte representing the actual value that ends up stored in ir2
    pub fn ir2_to_physical_value(ir2: u8) -> u8 {
        (bit_transform(ir2 as u32, 0, 0)
            | bit_transform(ir2 as u32, 1, 2)
            | bit_transform(ir2 as u32, 2, 4)
            | bit_transform(ir2 as u32, 3, 6)) as u8
    }

    pub fn ir2_from_physical_value(ir2: u8) -> u8 {
        (reverse_bit_transform(ir2 as u32, 0, 0)
            | reverse_bit_transform(ir2 as u32, 1, 2)
            | reverse_bit_transform(ir2 as u32, 2, 4)
            | reverse_bit_transform(ir2 as u32, 3, 6)) as u8
    }

    pub fn from_addr(addr: u32) -> Self {
        let not_vram_active = bit_transform(addr, 2, 0) != 0;

        let step = (bit_transform(addr, 0, 0)
            | bit_transform(addr, 1, 1)
            | bit_transform(addr, 10, 2)
            | bit_transform(addr, 11, 3)) as u8;

        // lower half
        let ir = (bit_transform(addr, 3, 0)
            | bit_transform(addr, 9, 1)
            | bit_transform(addr, 4, 2)
            | bit_transform(addr, 8, 3)
            | bit_transform(addr, 5, 4)
            | bit_transform(addr, 13, 5)
            | bit_transform(addr, 6, 6)
            | bit_transform(addr, 14, 7)) as u8;

        // let ir2 = (bit_transform(addr, 7, 0)
        //     | bit_transform(addr, 12, 2)
        //     | bit_transform(addr, 15, 4)
        //     | bit_transform(addr, 16, 6)) as u8;
        let ir2 = (bit_transform(addr, 7, 0)
            | bit_transform(addr, 12, 1)
            | bit_transform(addr, 15, 2)
            | bit_transform(addr, 16, 3)) as u8;

        Self {
            step,
            ir,
            ir2,
            not_vram_active,
        }
    }

    pub fn to_addr(&self) -> u32 {
        let mut res = 0;

        res |= reverse_bit_transform(self.not_vram_active as u32, 2, 0);

        res |= reverse_bit_transform(self.step as u32, 0, 0)
            | reverse_bit_transform(self.step as u32, 1, 1)
            | reverse_bit_transform(self.step as u32, 10, 2)
            | reverse_bit_transform(self.step as u32, 11, 3);

        // lower half
        res |= reverse_bit_transform(self.ir as u32, 3, 0)
            | reverse_bit_transform(self.ir as u32, 9, 1)
            | reverse_bit_transform(self.ir as u32, 4, 2)
            | reverse_bit_transform(self.ir as u32, 8, 3)
            | reverse_bit_transform(self.ir as u32, 5, 4)
            | reverse_bit_transform(self.ir as u32, 13, 5)
            | reverse_bit_transform(self.ir as u32, 6, 6)
            | reverse_bit_transform(self.ir as u32, 14, 7);

        // res |= reverse_bit_transform(self.ir2 as u32, 7, 0)
        //     | reverse_bit_transform(self.ir2 as u32, 12, 2)
        //     | reverse_bit_transform(self.ir2 as u32, 15, 4)
        //     | reverse_bit_transform(self.ir2 as u32, 16, 6);
        res |= reverse_bit_transform(self.ir2 as u32, 7, 0)
            | reverse_bit_transform(self.ir2 as u32, 12, 1)
            | reverse_bit_transform(self.ir2 as u32, 15, 2)
            | reverse_bit_transform(self.ir2 as u32, 16, 3);

        res
    }
}

// one instruction opcode per instruction
// ir values can differ from their physical representation
#[derive(Debug)]
pub struct InstructionOpcode {
    pub ir: u8,
    pub ir2: Option<u8>,
}

impl InstructionOpcode {
    /// number of bytes needed to represent opcode in memory
    pub fn byte_size(&self) -> usize {
        if self.ir2.is_some() { 2 } else { 1 }
    }

    pub fn get_opcode_bytes(&self) -> Vec<u8> {
        if let Some(ir2) = self.ir2 {
            vec![self.ir, Opcode::ir2_to_physical_value(ir2)]
        } else {
            vec![self.ir]
        }
    }
}
