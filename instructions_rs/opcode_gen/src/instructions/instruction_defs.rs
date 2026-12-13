//! Definitions for all implemented instructions

use crate::action::Action::*;
use crate::instructions::defs::*;
use crate::instructions::instruction::{Instruction, OverrideBehavior};
use crate::instructions::istr_utils::{
    InstructionImpl, InstructionTemplate, VramInstructionTemplate,
};
use crate::instructions::register_defs::*;

#[derive(Debug, PartialEq, Hash, Eq, Clone)]
pub enum InstructionType {
    MoveWordReg {
        dest: Register,
        origin: Register,
    },

    MoveWordImm(Register),

    MathReg {
        math_type: MathIstrTypes,
        lhs: Register,
        rhs: Register,
    },
    MathImm {
        math_type: MathIstrTypes,
        reg: Register,
        imm_lhs: bool,
    },

    Not(Register),
    NotReg {
        dest: Register,
        origin: Register,
    },

    PushReg(Register),
    PushAddrReg(AddressRegister),
    PushByte,
    PushAddr,

    PopReg(Register),
    PopAddrReg(AddressRegister),

    LdaImmAddr(AddressRegister),

    MoveAddrReg {
        dest: AddressRegister,
        origin: AddressRegister,
    },

    VramWrite {
        origin: Register,
        addr: AddressRegister,
    },

    VramRead {
        dest: Register,
        addr: AddressRegister,
    },

    ShiftLeft(Register),
    ShiftRight(Register),

    LoadWordReg {
        dest: Register,
        addr: AddressRegister,
    },

    LoadWordRegImmAddr {
        dest: Register,
        scratch_addr_reg: AddressRegister,
    },

    StoreWordReg {
        origin: Register,
        dest: AddressRegister,
    },

    StoreWordRegImmAddr {
        origin: Register,
        scratch_addr_reg: AddressRegister,
    },

    JnzReg {
        origin: Register,
        addr: AddressRegister,
    },

    Jmp {
        flag: OutputFlags,
        addr: AddressRegister,
    },

    JmpImmAddr {
        flag: OutputFlags,
        scrath_addr_reg: AddressRegister,
    },

    // decrement/increment addr regs
    Dec(AddressRegister),
    Inc(AddressRegister),
    Halt,
    Breakpoint,
    Error,
    Nop,
}

#[derive(Hash, PartialEq, Debug, Clone, Copy, Eq)]
pub enum ArgumentType {
    Reg(Register),
    AddrReg(AddressRegister),
    Byte,
    Addr,
    GenericImm,
}

#[derive(Hash, PartialEq, Debug, Clone, Copy, Eq)]
pub enum ArgumentValue {
    Reg(Register),
    AddrReg(AddressRegister),
    Byte(u8),
    Addr(u16),
    GenericImm,
}

impl ArgumentType {
    /// makes imm's into generic imm to allow loopkup without knowing the exact imm type
    pub fn to_generic(self) -> Self {
        match self {
            ArgumentType::Byte => ArgumentType::GenericImm,
            ArgumentType::Addr => ArgumentType::GenericImm,
            other => other,
        }
    }
}

/// a way to identify an instruction by how it gets called
/// Should be unique per instruction
#[derive(Hash, PartialEq, Debug, Clone, Eq)]
pub struct InstructionSignature {
    name: String,
    arguments: Vec<ArgumentType>,
}

impl InstructionSignature {
    pub fn new(name: String, arguments: Vec<ArgumentType>) -> Self {
        InstructionSignature { name, arguments }
    }

    /// returns a signature where all imm types get changed to be generic
    /// makes lookup possible without knowing the type of imm
    pub fn to_generic(self) -> Self {
        let arguments: Vec<_> = self
            .arguments
            .into_iter()
            .map(ArgumentType::to_generic)
            .collect();

        InstructionSignature::new(self.name.clone(), arguments)
    }

    pub fn arguments(&self) -> &Vec<ArgumentType> {
        &self.arguments
    }
}

impl InstructionType {
    /// get associated instruction name for instruction
    pub fn istr_name(&self) -> &str {
        match self {
            InstructionType::MoveWordReg { .. } | InstructionType::MoveWordImm(_) => "mv",
            InstructionType::MathReg { math_type, .. }
            | InstructionType::MathImm { math_type, .. } => math_type.istr_name(),
            InstructionType::Not(..) | InstructionType::NotReg { .. } => "not",
            InstructionType::PushReg(..)
            | InstructionType::PushAddrReg(..)
            | InstructionType::PushByte => "push",
            InstructionType::PushAddr => "pusha",
            InstructionType::PopReg(..) | InstructionType::PopAddrReg(..) => "pop",
            InstructionType::LdaImmAddr(..) => "lda",
            InstructionType::MoveAddrReg { .. } => "mva",
            InstructionType::ShiftLeft(_) => "shl",
            InstructionType::ShiftRight(_) => "shr",

            // lw
            InstructionType::LoadWordReg { .. } | InstructionType::LoadWordRegImmAddr { .. } => {
                "lw"
            }

            InstructionType::VramRead { .. } => "lw_vram",

            // sw
            InstructionType::StoreWordReg { .. } | InstructionType::StoreWordRegImmAddr { .. } => {
                "sw"
            }

            InstructionType::VramWrite { .. } => "sw_vram",

            InstructionType::JnzReg { .. } => "jnz",
            InstructionType::Jmp { flag, .. } | InstructionType::JmpImmAddr { flag, .. } => {
                flag.get_jump_name()
            }
            InstructionType::Dec(_) => "dec",
            InstructionType::Inc(_) => "inc",
            InstructionType::Breakpoint => "breakpoint",
            InstructionType::Halt => "halt",
            InstructionType::Error => "error",
            InstructionType::Nop => "nop",
        }
    }

    /// list of arguments (in order from left to right) that the instruction takes
    pub fn arguments(&self) -> Vec<ArgumentType> {
        match self {
            // istr reg, reg
            InstructionType::MoveWordReg {
                dest: lhs,
                origin: rhs,
            }
            | InstructionType::NotReg {
                dest: lhs,
                origin: rhs,
            }
            | InstructionType::MathReg { lhs, rhs, .. } => {
                vec![ArgumentType::Reg(*lhs), ArgumentType::Reg(*rhs)]
            }

            // istr reg, imm8
            InstructionType::MoveWordImm(reg) => vec![ArgumentType::Reg(*reg), ArgumentType::Byte],

            // istr reg, imm8 or istr imm8, reg
            InstructionType::MathImm { reg, imm_lhs, .. } => {
                if *imm_lhs {
                    vec![ArgumentType::Byte, ArgumentType::Reg(*reg)]
                } else {
                    vec![ArgumentType::Reg(*reg), ArgumentType::Byte]
                }
            }

            // istr reg
            InstructionType::Not(reg)
            | InstructionType::PushReg(reg)
            | InstructionType::ShiftLeft(reg)
            | InstructionType::ShiftRight(reg)
            | InstructionType::PopReg(reg) => vec![ArgumentType::Reg(*reg)],

            // istr byte
            InstructionType::PushByte => vec![ArgumentType::Byte],

            // istr addr_reg, imm_addr
            InstructionType::LdaImmAddr(addr_reg) => {
                vec![ArgumentType::AddrReg(*addr_reg), ArgumentType::Addr]
            }

            // istr addr_reg, addr_reg
            InstructionType::MoveAddrReg { dest, origin } => {
                vec![ArgumentType::AddrReg(*dest), ArgumentType::AddrReg(*origin)]
            }

            // istr reg, addr_reg
            InstructionType::JnzReg {
                origin: reg,
                addr: addr_reg,
            }
            | InstructionType::LoadWordReg {
                dest: reg,
                addr: addr_reg,
            }
            | InstructionType::VramRead {
                dest: reg,
                addr: addr_reg,
            }
            | InstructionType::StoreWordReg {
                origin: reg,
                dest: addr_reg,
            }
            | InstructionType::VramWrite {
                origin: reg,
                addr: addr_reg,
            } => vec![ArgumentType::Reg(*reg), ArgumentType::AddrReg(*addr_reg)],

            // istr reg, imm_addr, addr_reg
            InstructionType::LoadWordRegImmAddr {
                dest: reg,
                scratch_addr_reg: addr_reg,
            }
            | InstructionType::StoreWordRegImmAddr {
                origin: reg,
                scratch_addr_reg: addr_reg,
            } => vec![
                ArgumentType::Reg(*reg),
                ArgumentType::Addr,
                ArgumentType::AddrReg(*addr_reg),
            ],

            // istr addr_reg
            InstructionType::PopAddrReg(addr_reg)
            | InstructionType::PushAddrReg(addr_reg)
            | InstructionType::Jmp { addr: addr_reg, .. }
            | InstructionType::Dec(addr_reg)
            | InstructionType::Inc(addr_reg) => vec![ArgumentType::AddrReg(*addr_reg)],

            // istr imm_addr, addr_reg
            InstructionType::JmpImmAddr {
                scrath_addr_reg: addr_reg,
                ..
            } => {
                vec![ArgumentType::Addr, ArgumentType::AddrReg(*addr_reg)]
            }

            // istr imm_addr
            InstructionType::PushAddr => {
                vec![ArgumentType::Addr]
            }

            // istr (no arguments)
            InstructionType::Halt
            | InstructionType::Error
            | InstructionType::Nop
            | InstructionType::Breakpoint => vec![],
        }
    }

    pub fn get_signature(&self) -> InstructionSignature {
        InstructionSignature::new(self.istr_name().to_string(), self.arguments())
    }

    /// returns size in bytes imm takes up according to all imm instruction params
    pub fn get_imm_byte_size(&self) -> usize {
        self.arguments()
            .iter()
            .map(|e| match e {
                ArgumentType::Reg(_) | ArgumentType::AddrReg(_) => 0,
                ArgumentType::Byte => 1,
                ArgumentType::Addr => 2,
                // should not occur since arguments are constructed non-generically
                ArgumentType::GenericImm => unreachable!(),
            })
            .sum()
    }

    /// returns size in bytes imm takes up according to all imm instruction params
    pub fn get_imm_bytes(&self, arg_values: Vec<ArgumentValue>) -> Vec<u8> {
        // TODO: add errors for incompatible arg values
        self.arguments()
            .iter()
            .zip(arg_values)
            .filter(|(e, _)| matches!(e, ArgumentType::Byte | ArgumentType::Addr))
            .flat_map(|(e, value)| match e {
                ArgumentType::Byte => {
                    if let ArgumentValue::Byte(byte) = value {
                        vec![byte]
                    } else {
                        panic!()
                    }
                }
                ArgumentType::Addr => {
                    assert!(matches!(value, ArgumentValue::Addr(_)));
                    if let ArgumentValue::Addr(addr) = value {
                        // msb first - big endian
                        vec![((addr >> 8) & 0xff) as u8, (addr & 0xff) as u8]
                    } else {
                        panic!()
                    }
                }
                // should not occur since arguments are constructed non-generically
                _ => unreachable!(),
            })
            .collect()
    }
}

// move register to register (reg0 = reg1)
pub fn move_word_reg_instructions() -> Vec<Instruction> {
    let mut result = Vec::new();

    let base_template = vec![
        [Reg1Bout, Reg0Write, PC.cnt, Reset].into(), // read from reg1 to reg0, pc cnt
    ];

    for reg0 in Register::write_iterator() {
        // excludes PC, avoids duplicates
        let rhs = Register::read_iterator()
            .filter(|e| !matches!(e, Register::PcLo | Register::PcHi))
            .filter(|&e| e != reg0);
        for reg1 in rhs {
            let mut current = base_template.clone();

            // if writing to PC then don't increment
            if matches!(reg0, Register::PcLo | Register::PcHi) {
                replace_action(&mut current, PC.cnt, Nop);
            }

            reg0.fill_reg0(&mut current);
            reg1.fill_reg1(&mut current);

            assert!(all_regs_filled(&current));

            result.push(Instruction::new(
                InstructionType::MoveWordReg {
                    dest: *reg0,
                    origin: *reg1,
                },
                format!("mv {}, {}", reg0.name(), reg1.name()),
                InstructionImpl::Simple(InstructionTemplate(current)),
            ));
        }
    }
    result
}

// move imm8 to register (reg0 = imm8)
pub fn move_word_imm_instructions() -> Vec<Instruction> {
    let mut result = Vec::new();

    let base_template = vec![
        [PC.cnt, MEM.bout, PC.addr, Reg0Write].into(), // PC++ -> write immediate to reg0
        [PC.cnt, Reset].into(),                        // pc cnt
    ];

    // writes to A first to be able to then write to reg0
    let base_template_pc = vec![
        [PC.cnt, MEM.bout, PC.addr, A.write].into(), // PC++ -> write immediate to A
        [A.bout, Reg0Write, Reset].into(),           // write A contents to PC reg
    ];

    for reg in Register::write_iterator() {
        let mut current = {
            if matches!(reg, Register::PcLo | Register::PcHi) {
                &base_template_pc
            } else {
                &base_template
            }
        }
        .clone();

        reg.fill_reg0(&mut current);
        assert!(all_regs_filled(&current));

        result.push(Instruction::new(
            InstructionType::MoveWordImm(*reg),
            format!("mv {}, imm8", reg.name()),
            InstructionImpl::Simple(InstructionTemplate(current)),
        ));
    }

    result
}

// reg = [mar]
pub fn lw_template_addr_reg_instructions() -> Vec<(Instruction, AddressRegister)> {
    let mut result = Vec::new();

    // NOTE: must work if pc cnt is removed (fine here since no pc mem access)
    let base_template = vec![
        [MEM.bout, Addr0Out, Reg0Write, PC.cnt, Reset].into(), // read from addr mar into register, pc cnt
    ];

    // write to A to be able to write to addr reg
    let base_template_conflict = vec![
        [MEM.bout, Addr0Out, A.write, PC.cnt].into(), // read from addr mar into register, pc cnt
        [A.bout, Reg0Write, Reset].into(),            // read from addr mar into register, pc cnt
    ];

    for addr_reg in AddressRegister::iterator() {
        for reg in Register::write_iterator() {
            let conflict = match addr_reg.to_reg_impl() {
                AddressRegisterImpl::Mar(_) => matches!(reg, Register::MarLo | Register::MarHi),
                AddressRegisterImpl::Sp(_) => matches!(reg, Register::SpLo | Register::SpHi),
            };

            let mut current = if conflict {
                &base_template_conflict
            } else {
                &base_template
            }
            .clone();

            // if writing to PC then don't increment
            if matches!(reg, Register::PcLo | Register::PcHi) {
                replace_action(&mut current, PC.cnt, Nop);
            }

            addr_reg.fill_addr_reg0(&mut current);
            reg.fill_reg0(&mut current);

            assert!(all_regs_filled(&current));
            assert!(addr_reg_filled(&current));

            result.push((
                Instruction::new(
                    InstructionType::LoadWordReg {
                        dest: *reg,
                        addr: *addr_reg,
                    },
                    format!("lw {}, {}", reg.name(), addr_reg.name()),
                    InstructionImpl::Simple(InstructionTemplate(current)),
                ),
                *addr_reg,
            ));
        }
    }

    result
}

// reg = [imm16]
pub fn lw_template_imm16_instructions() -> Vec<(Instruction, AddressRegister)> {
    let mut result = Vec::new();

    let base_template = vec![
        IMM_TO_ADDR_REG[0],
        IMM_TO_ADDR_REG[1],
        [MEM.bout, Addr0Out, Reg0Write, PC.cnt, Reset].into(), // read from addr mar into register, pc cnt
    ];

    // does not include the pc.cnt since PC is getting written to
    let base_template_pc = vec![
        IMM_TO_ADDR_REG[0],
        IMM_TO_ADDR_REG[1],
        [MEM.bout, Addr0Out, Reg0Write, Reset].into(), // read from addr mar into register
    ];

    // write to A to be able to write to addr reg
    let base_template_conflict = vec![
        IMM_TO_ADDR_REG[0],
        IMM_TO_ADDR_REG[1],
        [MEM.bout, Addr0Out, A.write, PC.cnt].into(), // read from addr mar into register, pc cnt
        [A.bout, Reg0Write, Reset].into(),            // read from addr mar into register, pc cnt
    ];

    for addr_reg in AddressRegister::iterator() {
        for reg in Register::write_iterator() {
            let conflict = match addr_reg.to_reg_impl() {
                AddressRegisterImpl::Mar(_) => matches!(reg, Register::MarLo | Register::MarHi),
                AddressRegisterImpl::Sp(_) => matches!(reg, Register::SpLo | Register::SpHi),
            };

            let mut current = {
                if matches!(reg, Register::PcLo | Register::PcHi) {
                    &base_template_pc
                } else if conflict {
                    &base_template_conflict
                } else {
                    &base_template
                }
            }
            .clone();

            addr_reg.fill_addr_reg0(&mut current);
            reg.fill_reg0(&mut current);

            assert!(all_regs_filled(&current));
            assert!(addr_reg_filled(&current));

            result.push((
                Instruction::new(
                    InstructionType::LoadWordRegImmAddr {
                        dest: *reg,
                        scratch_addr_reg: *addr_reg,
                    },
                    format!("lw {}, imm16, {}", reg.name(), addr_reg.name()),
                    InstructionImpl::Simple(InstructionTemplate(current)),
                ),
                *addr_reg,
            ));
        }
    }

    result
}

pub fn sw_instructions() -> Vec<(Instruction, AddressRegister)> {
    let mut result = Vec::new();

    // mem[mar] = reg
    let sw = vec![[MEM.write, Addr0Out, Reg0Bout, PC.cnt, Reset].into()];

    // writes to a first to avoid addr bus conflicts
    let sw_addr_reg = vec![
        [A.write, Reg0Bout].into(),
        [MEM.write, Addr0Out, A.bout, PC.cnt, Reset].into(),
    ];

    // mem[imm16] = reg
    let sw_imm = vec![
        IMM_TO_ADDR_REG[0],
        IMM_TO_ADDR_REG[1],
        [MEM.write, Addr0Out, Reg0Bout, PC.cnt, Reset].into(), // read from addr mar into register, pc cnt
    ];

    // writes to a first to avoid bus conflicts
    let sw_imm_addr_reg = vec![
        IMM_TO_ADDR_REG[0],
        IMM_TO_ADDR_REG[1],
        [A.write, Reg0Bout].into(),
        [MEM.write, Addr0Out, A.bout, PC.cnt, Reset].into(),
    ];

    for imm in [false, true] {
        for addr_reg in AddressRegister::iterator() {
            for reg in Register::read_iterator()
                // excluded PC (useless op, can be replaced with imm8)
                .filter(|e| !matches!(e, Register::PcLo | Register::PcHi))
            {
                let addr_bus_conflict = matches!(
                    reg,
                    Register::MarLo | Register::MarHi | Register::SpLo | Register::SpHi
                );

                let conflict_template = if imm { &sw_imm_addr_reg } else { &sw_addr_reg };
                let base_template = if imm { &sw_imm } else { &sw };

                let mut current = {
                    if addr_bus_conflict {
                        conflict_template
                    } else {
                        base_template
                    }
                }
                .clone();

                addr_reg.fill_addr_reg0(&mut current);
                reg.fill_reg0(&mut current);

                assert!(all_regs_filled(&current));
                assert!(addr_reg_filled(&current));

                if imm {
                    result.push((
                        Instruction::new(
                            InstructionType::StoreWordRegImmAddr {
                                origin: *reg,
                                scratch_addr_reg: *addr_reg,
                            },
                            format!("sw {}, imm16, {}", reg.name(), addr_reg.name()),
                            InstructionImpl::Simple(InstructionTemplate(current)),
                        ),
                        *addr_reg,
                    ));
                } else {
                    result.push((
                        Instruction::new(
                            InstructionType::StoreWordReg {
                                origin: *reg,
                                dest: *addr_reg,
                            },
                            format!("sw {}, {}", reg.name(), addr_reg.name()),
                            InstructionImpl::Simple(InstructionTemplate(current)),
                        ),
                        *addr_reg,
                    ));
                }
            }
        }
    }
    result
}

// [sp--] = reg
pub fn push_reg_instructions() -> Vec<Instruction> {
    let mut result = Vec::new();

    // NOTE: sp dec uses bout so it must be before Reg0Bout in all cases!

    let base_template = vec![
        [PC.cnt, SP.dec].into(),                      // PC++, SP--
        [MEM.write, SP.addr, Reg0Bout, Reset].into(), // mem[SP] = reg
    ];

    // have to write to A first to avoid addr bus contention
    let base_template_addr_reg = vec![
        [PC.cnt, SP.dec].into(),                    // PC++, SP--
        [A.write, Reg0Bout].into(),                 // A = reg
        [MEM.write, SP.addr, A.bout, Reset].into(), // mem[SP] = A
    ];

    for reg in Register::read_iterator().filter(|e| !matches!(e, Register::PcLo | Register::PcHi)) {
        let addr_bus_conflict = matches!(
            reg,
            Register::MarLo | Register::MarHi | Register::SpLo | Register::SpHi
        );

        let mut current = {
            if addr_bus_conflict {
                &base_template_addr_reg
            } else {
                &base_template
            }
        }
        .clone();

        reg.fill_reg0(&mut current);

        assert!(all_regs_filled(&current));

        result.push(Instruction::new(
            InstructionType::PushReg(*reg),
            format!("push {}", reg.name()),
            InstructionImpl::Simple(InstructionTemplate(current)),
        ));
    }
    result
}

pub fn push_addr_reg_instructions() -> Vec<Instruction> {
    let mut result = Vec::new();

    // NOTE: pushes hi then lo
    let push_mar = vec![
        [SP.dec, PC.cnt].into(),                    // SP--, PC.cnt
        [MAR.hi.bout, A.write].into(),              // A = MAR.hi
        [MEM.write, SP.addr, A.bout].into(),        // mem[SP] = A
        [SP.dec].into(),                            // SP--
        [MAR.lo.bout, A.write].into(),              // A = MAR.lo
        [MEM.write, SP.addr, A.bout, Reset].into(), // mem[SP] = A
    ];

    result.push(
        Instruction::new(
            InstructionType::PushAddrReg(AddressRegister::Mar),
            "push MAR".to_string(),
            InstructionImpl::Simple(InstructionTemplate(push_mar)),
        )
        .with_overrides(vec![OverrideBehavior::A]),
    );

    // NOTE: pushes lo then hi since pop order is hi then lo
    let push_sp = vec![
        [SP.dec, PC.cnt].into(),                    // SP--, PC.cnt
        [SP.hi.bout, A.write].into(),               // A = SP.hi
        [MEM.write, SP.addr, A.bout].into(),        // mem[SP] = A
        [SP.dec].into(),                            // SP--
        [SP.lo.bout, A.write].into(),               // A = SP.lo
        [MEM.write, SP.addr, A.bout, Reset].into(), // mem[SP] = A
    ];

    result.push(
        Instruction::new(
            InstructionType::PushAddrReg(AddressRegister::Sp),
            "push SP".to_string(),
            InstructionImpl::Simple(InstructionTemplate(push_sp)),
        )
        .with_overrides(vec![OverrideBehavior::A]),
    );

    result
}

// [sp--] = imm8, overrides a reg
pub fn push_imm8_instructions() -> Vec<Instruction> {
    let mut result = Vec::new();

    let push_byte = vec![
        [PC.cnt, SP.dec].into(), // decrement before pushing value
        [MEM.bout, PC.addr, A.write].into(),
        [MEM.write, SP.addr, A.bout, PC.cnt, Reset].into(), // read from ir2 into [sp], pc cnt
    ];

    result.push(
        Instruction::new(
            InstructionType::PushByte,
            "push imm8".to_string(),
            InstructionImpl::Simple(InstructionTemplate(push_byte)),
        )
        .with_overrides(vec![OverrideBehavior::A]),
    );

    let push_addr = vec![
        [PC.cnt, SP.dec].into(),                            // SP--, PC++
        [MEM.bout, PC.addr, A.write].into(),                // A = mem[PC]  ; hi byte
        [MEM.write, SP.addr, A.bout].into(),                // mem[SP] = A
        [PC.cnt, SP.dec].into(),                            // SP--, PC++
        [MEM.bout, PC.addr, A.write].into(),                // A = mem[PC]  ; lo byte
        [MEM.write, SP.addr, A.bout, PC.cnt, Reset].into(), // mem[SP] = A, PC++
    ];

    result.push(
        Instruction::new(
            InstructionType::PushAddr,
            "push imm16".to_string(),
            InstructionImpl::Simple(InstructionTemplate(push_addr)),
        )
        .with_overrides(vec![OverrideBehavior::A]),
    );

    result
}

// Reg0 = [sp++]
pub fn pop_reg_instructions() -> Vec<Instruction> {
    let mut result = Vec::new();

    // NOTE: sp inc uses bout so it must be after Reg0Write in all cases!

    let base_template = vec![
        [MEM.bout, SP.addr, Reg0Write, PC.cnt].into(), // write from [sp] into Reg0, pc cnt
        [SP.inc].into(),                               // cnt after popping value
        [Reset].into(),                                // reset and sp inc conflict
    ];

    // have to write to A first to avoid addr bus contention
    let base_template_addr_reg = vec![
        [MEM.bout, SP.addr, A.write, PC.cnt].into(), // write from [sp] into A, pc cnt
        [A.bout, Reg0Write].into(),                  // cnt after popping value
        [SP.inc].into(),                             // cnt after popping value
        [Reset].into(),                              // reset and sp inc conflict
    ];

    // excluded PC and SP (pop addr makes more sense in that context)
    for reg in Register::write_iterator().filter(|e| {
        !matches!(
            e,
            Register::PcLo | Register::PcHi | Register::SpLo | Register::SpHi
        )
    }) {
        let addr_bus_conflict = matches!(reg, Register::MarLo | Register::MarHi);

        let mut current = {
            if addr_bus_conflict {
                &base_template_addr_reg
            } else {
                &base_template
            }
        }
        .clone();

        reg.fill_reg0(&mut current);

        assert!(all_regs_filled(&current));

        let istr = Instruction::new(
            InstructionType::PopReg(*reg),
            format!("pop {}", reg.name()),
            InstructionImpl::Simple(InstructionTemplate(current)),
        );

        result.push(if addr_bus_conflict {
            istr.with_overrides(vec![OverrideBehavior::A])
        } else {
            istr
        });
    }

    result
}

// AddrReg = mem[SP], SP += 2
pub fn pop_addr_reg_instructions() -> Vec<Instruction> {
    let mut result = Vec::new();

    // NOTE: pop lo then hi since push puts hi then lo
    let sp_to_mar = vec![
        [MEM.bout, SP.addr, MAR.lo.write, PC.cnt].into(), // MAR.lo = mem[SP]
        [SP.inc].into(),                                  // SP++
        [MEM.bout, SP.addr, MAR.hi.write].into(),         // MAR.hi = mem[SP]
        [SP.inc].into(),                                  // SP++
        [Reset].into(),                                   // reset
    ];

    result.push(Instruction::new(
        InstructionType::PopAddrReg(AddressRegister::Mar),
        "pop MAR".to_string(),
        InstructionImpl::Simple(InstructionTemplate(sp_to_mar)),
    ));

    // NOTE: pop lo then hi since push puts hi then lo
    let sp_to_sp_through_mar = vec![
        [MEM.bout, SP.addr, MAR.lo.write, PC.cnt].into(), // MAR.lo = mem[SP], PC++
        [SP.inc].into(),                                  // SP++
        [MEM.bout, SP.addr, MAR.hi.write].into(),         // MAR.hi = mem[SP]
        [MAR.lo.bout, SP.lo.write].into(),                // SP.lo = MAR.lo
        [MAR.hi.bout, SP.hi.write].into(),                // SP.hi = MAR.hi
        [SP.inc].into(),                                  // SP++
        [Reset].into(),                                   // Reset
    ];

    result.push(
        Instruction::new(
            InstructionType::PopAddrReg(AddressRegister::Sp),
            "pop SP, MAR".to_string(),
            InstructionImpl::Simple(InstructionTemplate(sp_to_sp_through_mar)),
        )
        .with_overrides(vec![OverrideBehavior::Mar]),
    );

    // TODO: need to encode AB somehow in argument type to have a different istr signature
    // let sp_to_sp_through_ab = vec![
    //     [MEM.bout, SP.addr, B.write, PC.cnt].into(),
    //     [SP.inc].into(),
    //     [MEM.bout, SP.addr, A.write].into(),
    //     [B.bout, SP.hi.write].into(),
    //     [A.bout, SP.lo.write].into(),
    //     [SP.inc, Reset].into(),
    // ];

    // result.push(
    //     Instruction::new(
    //         InstructionType::PopAddrReg(AddressRegister::Sp),
    //
    //         "pop SP, AB".to_string(),
    //         InstructionImpl::Simple(InstructionTemplate(sp_to_sp_through_ab)),
    //     )
    //     .with_overrides(vec![OverrideBehavior::A, OverrideBehavior::B]),
    // );

    result
}

// mar/sp = imm16
pub fn lda_imm16_instructions() -> Vec<Instruction> {
    let mut result = Vec::new();

    let base_template = vec![
        IMM_TO_ADDR_REG[0],
        IMM_TO_ADDR_REG[1],
        [PC.cnt, Reset].into(), // pc cnt
    ];

    for addr_reg in AddressRegister::iterator() {
        let mut current = base_template.clone();

        addr_reg.fill_addr_reg0(&mut current);

        assert!(addr_reg_filled(&current));

        result.push(Instruction::new(
            InstructionType::LdaImmAddr(*addr_reg),
            format!("lda {}, imm16", addr_reg.name()),
            InstructionImpl::Simple(InstructionTemplate(current)),
        ));
    }

    result
}

// mar/sp = imm16
pub fn mv_addr_reg_instructions() -> Vec<Instruction> {
    let mut result = Vec::new();

    let base_template = vec![
        [MEM.bout, Addr1Out, Addr0HiWrite, PC.cnt].into(), // first byte has msb
        [MEM.bout, Addr1Out, Addr0LoWrite].into(),         // second byte has lsb
        [PC.cnt, Reset].into(),                            // pc cnt
    ];

    for addr_reg0 in AddressRegister::iterator() {
        for addr_reg1 in AddressRegister::iterator().filter(|&e| e != addr_reg0) {
            let mut current = base_template.clone();

            addr_reg0.fill_addr_reg0(&mut current);
            addr_reg1.fill_addr_reg1(&mut current);

            assert!(addr_reg_filled(&current));

            result.push(Instruction::new(
                InstructionType::MoveAddrReg {
                    dest: *addr_reg0,
                    origin: *addr_reg1,
                },
                format!("mva {}, {}", addr_reg0.name(), addr_reg1.name()),
                InstructionImpl::Simple(InstructionTemplate(current)),
            ));
        }
    }
    result
}

pub fn misc_instructions() -> Vec<Instruction> {
    let mut result = Vec::new();

    // sp dec
    let sp_dec = vec![[PC.cnt, SP.dec].into(), [Reset].into()];

    result.push(Instruction::new(
        InstructionType::Dec(AddressRegister::Sp),
        "dec SP".to_string(),
        InstructionImpl::Simple(InstructionTemplate(sp_dec)),
    ));

    // sp cnt
    let sp_inc = vec![[PC.cnt, SP.inc].into(), [Reset].into()];

    result.push(Instruction::new(
        InstructionType::Inc(AddressRegister::Sp),
        "inc SP".to_string(),
        InstructionImpl::Simple(InstructionTemplate(sp_inc)),
    ));

    // mar cnt
    let mar_inc = vec![
        [PC.cnt, MAR.cnt, Reset].into(), // increment mar
    ];

    result.push(Instruction::new(
        InstructionType::Inc(AddressRegister::Mar),
        "inc MAR".to_string(),
        InstructionImpl::Simple(InstructionTemplate(mar_inc)),
    ));

    result
}

// equivalent to halt in function, but distinct opcode to distinguish between them
pub fn error_instruction() -> Instruction {
    let error = vec![[Halt].into()];

    Instruction::new(
        InstructionType::Error,
        "error".to_string(),
        InstructionImpl::Simple(InstructionTemplate(error)),
    )
}

pub fn halt_instruction() -> Instruction {
    let halt = vec![[Halt].into()];

    Instruction::new(
        InstructionType::Halt,
        "halt".to_string(),
        InstructionImpl::Simple(InstructionTemplate(halt)),
    )
}
pub fn breakpoint_instruction() -> Instruction {
    // count up before halting, allows continuing program by resetting opcode registers and step counter
    let breakpoint = vec![[PcCnt, Halt].into()];

    Instruction::new(
        InstructionType::Breakpoint,
        "breakpoint".to_string(),
        InstructionImpl::Simple(InstructionTemplate(breakpoint)),
    )
}

pub fn nop_instruction() -> Instruction {
    // 2 instruction nop
    let nop = vec![[PC.cnt, Reset].into()];

    Instruction::new(
        InstructionType::Nop,
        "nop".to_string(),
        InstructionImpl::Simple(InstructionTemplate(nop)),
    )
}

pub fn vram_read_instructions() -> Vec<(Instruction, Register)> {
    let mut result = Vec::new();

    let vram_read_template_odd = vec![
        [VramRead, Addr0Out, Reg0Write].into(),
        [Nop].into(),
        [PC.cnt, Reset].into(),
    ];

    let vram_read_template_even = vec![
        [Nop].into(),
        [VramRead, Addr0Out, Reg0Write].into(),
        [PC.cnt, Reset].into(),
    ];

    let vram_read_template_odd_conflict = vec![
        [VramRead, Addr0Out, A.write].into(),
        [A.bout, Reg0Write].into(),
        [PC.cnt, Reset].into(),
    ];

    let vram_read_template_even_conflict = vec![
        [Nop].into(),
        [VramRead, Addr0Out, A.write].into(),
        [A.bout, Reg0Write].into(),
        [PC.cnt, Reset].into(),
    ];

    for addr_reg in AddressRegister::iterator() {
        for reg in Register::write_iterator()
            // exclude PC
            .filter(|e| !matches!(e, Register::PcLo | Register::PcHi))
        {
            let conflict = match addr_reg.to_reg_impl() {
                AddressRegisterImpl::Mar(_) => matches!(reg, Register::MarLo | Register::MarHi),
                AddressRegisterImpl::Sp(_) => matches!(reg, Register::SpLo | Register::SpHi),
            };

            let mut odd_current = {
                if conflict {
                    &vram_read_template_odd_conflict
                } else {
                    &vram_read_template_odd
                }
            }
            .clone();

            let mut even_current = {
                if conflict {
                    &vram_read_template_even_conflict
                } else {
                    &vram_read_template_even
                }
            }
            .clone();

            reg.fill_reg0(&mut odd_current);
            reg.fill_reg0(&mut even_current);

            addr_reg.fill_addr_reg0(&mut odd_current);
            addr_reg.fill_addr_reg0(&mut even_current);

            assert!(all_regs_filled(&odd_current));
            assert!(all_regs_filled(&even_current));

            result.push((
                Instruction::new(
                    InstructionType::VramRead {
                        dest: *reg,
                        addr: *addr_reg,
                    },
                    format!("lw_vram {}, {}", reg.name(), addr_reg.name()),
                    InstructionImpl::Vram(VramInstructionTemplate {
                        active_odd: InstructionTemplate(odd_current),
                        active_even: InstructionTemplate(even_current),
                    }),
                ),
                *reg,
            ));
        }
    }
    result
}

pub fn vram_write_instructions() -> Vec<Instruction> {
    let mut result = Vec::new();

    let vram_write_template = vec![
        [VramWrite, Addr0Out, Reg0Bout].into(),
        [VramWrite, Addr0Out, Reg0Bout].into(),
        [PC.cnt, Reset].into(),
    ];

    let vram_write_template_conflict = vec![
        [Reg0Bout, A.write].into(),
        [VramWrite, Addr0Out, A.bout].into(),
        [VramWrite, Addr0Out, A.bout].into(),
        [PC.cnt, Reset].into(),
    ];

    for addr_reg in AddressRegister::iterator() {
        for reg in Register::read_iterator()
            // exclude PC
            .filter(|e| !matches!(e, Register::PcLo | Register::PcHi))
        {
            let addr_bus_conflict = matches!(
                reg,
                Register::MarLo | Register::MarHi | Register::SpLo | Register::SpHi
            );

            let mut current = {
                if addr_bus_conflict {
                    &vram_write_template_conflict
                } else {
                    &vram_write_template
                }
            }
            .clone();

            reg.fill_reg0(&mut current);
            addr_reg.fill_addr_reg0(&mut current);

            assert!(all_regs_filled(&current));

            result.push(Instruction::new(
                InstructionType::VramWrite {
                    origin: *reg,
                    addr: *addr_reg,
                },
                format!("sw_vram {}, {}", reg.name(), addr_reg.name()),
                InstructionImpl::Simple(InstructionTemplate(current)),
            ));
        }
    }
    result
}

pub fn not_instructions() -> Vec<(Instruction, MathIstrTypes)> {
    let mut result = Vec::new();

    // Reg0 = ~Reg0
    let not = vec![
        [Reg0Bout, A.write, PC.cnt].into(), // load Reg0 into a, pc cnt
        [FAluBout, FlagWriteAlu, Reg0Write].into(), // do math op, save to Reg0, writes to flag reg
        [Reset].into(), // must reset on separate instruction since it shares bits with flag write
    ];

    // no need to write to a since we are opping directly on A
    let not_a = vec![
        [FAluBout, FlagWriteAlu, Reg0Write, PC.cnt].into(), // do math op, save to Reg0, writes to flag reg
        [Reset].into(), // must reset on separate instruction since it shares bits with flag write
    ];

    for reg in Register::write_iterator().filter(|e| !matches!(e, Register::PcLo | Register::PcHi))
    {
        let mut current = if matches!(reg, Register::A) {
            &not_a
        } else {
            &not
        }
        .clone();

        reg.fill_reg0(&mut current);

        assert!(all_regs_filled(&current));

        result.push((
            Instruction::new(
                InstructionType::Not(*reg),
                format!("not {}", reg.name()),
                InstructionImpl::Simple(InstructionTemplate(current)),
            )
            .with_overrides(vec![OverrideBehavior::Flag]),
            MathIstrTypes::Not,
        ));
    }
    result
}

pub fn not_reg_instructions() -> Vec<(Instruction, MathIstrTypes)> {
    let mut result = Vec::new();

    // Reg0 = ~Reg1
    let base_template = vec![
        [Reg1Bout, A.write, PC.cnt].into(),         // load Reg1 into a
        [FAluBout, FlagWriteAlu, Reg0Write].into(), // do math op, save to Reg1, writes to flag reg
        [Reset].into(), // must reset on separate instruction since it shares bits with flag write
    ];

    // a = reg1, so no need to load reg1 into a
    let base_template_reg1_a = vec![
        [FAluBout, FlagWriteAlu, Reg0Write, PC.cnt].into(), // do math op, save to Reg1, writes to flag reg
        [Reset].into(), // must reset on separate instruction since it shares bits with flag write
    ];

    // PC excluded
    for reg0 in Register::write_iterator().filter(|e| !matches!(e, Register::PcLo | Register::PcHi))
    {
        // excludes PC, avoids duplicates
        let rhs = Register::read_iterator()
            .filter(|e| !matches!(e, Register::PcLo | Register::PcHi))
            .filter(|&e| e != reg0);
        for reg1 in rhs {
            // avoid duplicates
            let mut current = {
                if matches!(reg1, Register::A) {
                    &base_template_reg1_a
                } else {
                    &base_template
                }
            }
            .clone();

            reg0.fill_reg0(&mut current);
            reg1.fill_reg1(&mut current);

            assert!(all_regs_filled(&current));

            result.push((
                Instruction::new(
                    InstructionType::NotReg {
                        dest: *reg0,
                        origin: *reg1,
                    },
                    format!("not {}, {}", reg0.name(), reg1.name()),
                    InstructionImpl::Simple(InstructionTemplate(current)),
                )
                .with_overrides(vec![OverrideBehavior::Flag]),
                MathIstrTypes::Not,
            ));
        }
    }
    result
}

pub fn math_imm_instructions() -> Vec<(Instruction, MathIstrTypes)> {
    let mut result = Vec::new();

    // Reg0 = Reg0 op imm
    let math_imm = vec![
        [Reg0Bout, A.write, PC.cnt].into(),  // load Reg0 into A, pc cnt
        [MEM.bout, PC.addr, B.write].into(), // load imm into B
        [FAluBout, FlagWriteAlu, Reg0Write, OutputFlagsSelector].into(), // save f to Reg0, writes to flag reg
        [PC.cnt, Reset].into(), // must reset on separate instruction since it shares bits with flag write
    ];

    // Reg0 = imm op Reg0
    let math_imm_reverse = vec![
        [Reg0Bout, B.write, PC.cnt].into(),  // load Reg0 into B, pc cnt
        [MEM.bout, PC.addr, A.write].into(), // load imm into A
        [FAluBout, FlagWriteAlu, Reg0Write, OutputFlagsSelector].into(), // save f to Reg0, writes to flag reg
        [PC.cnt, Reset].into(), // must reset on separate instruction since it shares bits with flag write
    ];

    // edge cases where register gets loaded to itself
    // all other cases have good register overwrite order
    let math_imm_a = vec![
        [PC.cnt, MEM.bout, PC.addr, B.write].into(), // PC++ -> load imm into B
        [FAluBout, FlagWriteAlu, A.write, OutputFlagsSelector].into(), // save f to Reg0, writes to flag reg
        [PC.cnt, Reset].into(), // must reset on separate instruction since it shares bits with flag write
    ];

    let math_imm_b_reverse = vec![
        [PC.cnt, MEM.bout, PC.addr, A.write].into(), // PC++ -> load imm into A
        [FAluBout, FlagWriteAlu, B.write, OutputFlagsSelector].into(), // save f to B, writes to flag reg
        [PC.cnt, Reset].into(), // must reset on separate instruction since it shares bits with flag write
    ];

    for math_type in MathIstrTypes::iterator().filter(|e| !matches!(e, MathIstrTypes::Not)) {
        for imm_lhs in [false, true] {
            for reg in
                Register::write_iterator().filter(|e| !matches!(e, Register::PcLo | Register::PcHi))
            {
                let mut current = {
                    if matches!(reg, Register::A) && !imm_lhs {
                        &math_imm_a
                    } else if matches!(reg, Register::B) && imm_lhs {
                        &math_imm_b_reverse
                    } else {
                        if imm_lhs {
                            &math_imm_reverse
                        } else {
                            &math_imm
                        }
                    }
                }
                .clone();

                if matches!(math_type, MathIstrTypes::Cmp) {
                    // on cmp, replace writing actions to nothing
                    replace_action(&mut current, Reg0Write, Nop);
                    replace_action(&mut current, FAluBout, Nop);

                    // special edge cases perform writes manually
                    if matches!(reg, Register::A) && !imm_lhs {
                        replace_action(&mut current, A.write, Nop);
                    } else if matches!(reg, Register::B) && imm_lhs {
                        replace_action(&mut current, B.write, Nop);
                    }
                }

                // Sp regs are async load, so bus cannot change at any point while loading
                if matches!(reg, Register::SpLo | Register::SpHi)
                    && math_type.as_action() != FlagDirect
                {
                    // push last again since we are extending by one instruction
                    current.push(*current.last().unwrap());
                    let len = current.len();
                    // this becomes where the bus write happens
                    current[len - 3] = [FAluBout, Reg0Write, OutputFlagsSelector].into();
                    // this becomes where the flag update happens
                    current[len - 2] = [FlagWriteAlu, OutputFlagsSelector].into();
                }

                reg.fill_reg0(&mut current);

                fill_flag_select(&mut current, math_type.as_action());

                assert!(all_regs_filled(&current));
                assert!(flag_select_filled(&current));

                let name = if imm_lhs {
                    format!("{} imm8, {}", math_type, reg.name())
                } else {
                    format!("{} {}, imm8", math_type, reg.name())
                };

                result.push((
                    Instruction::new(
                        InstructionType::MathImm {
                            math_type: *math_type,
                            reg: *reg,
                            imm_lhs,
                        },
                        name,
                        InstructionImpl::Simple(InstructionTemplate(current)),
                    )
                    .with_overrides(vec![OverrideBehavior::Flag]),
                    *math_type,
                ));
            }
        }
    }
    result
}

pub fn math_reg_instructions() -> Vec<(Instruction, MathIstrTypes)> {
    let mut result = Vec::new();

    // possible edge cases:
    // reg0 = A, reg1 = ? -> remove a load step
    // reg0 = ?, reg1 = B -> remove b load step
    // reg0 = A, reg1 = B -> remove both load steps
    // reg0 = B, reg1 = A -> impossible

    // NOTE: all istrs here must be able to work if no pc.cnt happens

    // Reg0 = Reg0 op Reg1
    let math_reg = vec![
        [Reg0Bout, A.write, PC.cnt].into(), // load Reg0 into a
        [Reg1Bout, B.write].into(),         // load Reg1 into b
        [FAluBout, FlagWriteAlu, Reg0Write, OutputFlagsSelector].into(), // do math op, save to Reg0, writes to flag reg
        [Reset].into(),
    ];

    // a and b already loaded
    let math_reg_a_b = vec![
        [FAluBout, FlagWriteAlu, A.write, OutputFlagsSelector].into(), // do math op, save to Reg0, writes to flag reg
        [Reset, PC.cnt].into(),
    ];

    let math_reg_a = vec![
        [Reg1Bout, B.write, PC.cnt].into(), // load Reg1 into b
        [FAluBout, FlagWriteAlu, Reg0Write, OutputFlagsSelector].into(), // do math op, save to Reg0, writes to flag reg
        [Reset].into(),
    ];

    let math_reg_b = vec![
        [Reg0Bout, A.write, PC.cnt].into(), // load Reg0 into a
        [FAluBout, FlagWriteAlu, Reg0Write, OutputFlagsSelector].into(), // do math op, save to Reg0, writes to flag reg
        [Reset].into(),
    ];

    for math_type in MathIstrTypes::iterator().filter(|e| !matches!(e, MathIstrTypes::Not)) {
        for reg0 in Register::write_iterator() {
            // excludes PC
            for reg1 in
                Register::read_iterator().filter(|e| !matches!(e, Register::PcLo | Register::PcHi))
            {
                // impossible case
                if matches!(reg1, Register::A) && matches!(reg0, Register::B) {
                    continue;
                }

                let mut current = {
                    let reg0_a = matches!(reg0, Register::A);
                    let reg1_b = matches!(reg1, Register::B);

                    if reg0_a && reg1_b {
                        &math_reg_a_b
                    } else if reg0_a {
                        &math_reg_a
                    } else if reg1_b {
                        &math_reg_b
                    } else {
                        &math_reg
                    }
                }
                .clone();

                if matches!(math_type, MathIstrTypes::Cmp) {
                    // on cmp, replace writing actions to nothing
                    replace_action(&mut current, Reg0Write, Nop);
                    replace_action(&mut current, FAluBout, Nop);
                } else {
                    if matches!(reg0, Register::PcLo | Register::PcHi) {
                        // here we are writing to PC (since not cmp), so avoid pc.cnt
                        replace_action(&mut current, PC.cnt, Nop);
                    }

                    // Sp regs are async load, so bus cannot change at any point while loading
                    if matches!(reg0, Register::SpLo | Register::SpHi)
                        && math_type.as_action() != FlagDirect
                    {
                        // push last again since we are extending by one instruction
                        current.push(*current.last().unwrap());
                        let len = current.len();
                        // this becomes where the bus write happens
                        current[len - 3] = [FAluBout, Reg0Write, OutputFlagsSelector].into();
                        // this becomes where the flag update happens
                        current[len - 2] = [FlagWriteAlu, OutputFlagsSelector].into();
                    }
                }

                reg0.fill_reg0(&mut current);
                reg1.fill_reg1(&mut current);
                fill_flag_select(&mut current, math_type.as_action());

                assert!(all_regs_filled(&current));
                assert!(flag_select_filled(&current));

                result.push((
                    Instruction::new(
                        InstructionType::MathReg {
                            math_type: *math_type,
                            lhs: *reg0,
                            rhs: *reg1,
                        },
                        format!("{} {}, {}", math_type, reg0.name(), reg1.name()),
                        InstructionImpl::Simple(InstructionTemplate(current)),
                    )
                    .with_overrides(vec![OverrideBehavior::Flag]),
                    *math_type,
                ));
            }
        }
    }
    result
}

pub fn jnz_reg_instructions() -> Vec<(Instruction, AddressRegister, Register)> {
    let mut result = Vec::new();

    // jnz reg -> pc = mar if reg != 0 else nop
    let jnz_template_reg = vec![
        [A.write, Reg0Bout, PC.cnt].into(), // note: pc cnt happens in case jump doesn't happens
        [FlagWriteAlu].into(),              // write zero result to flag register
        [Addr0HiBout, PC.hi.write, FlagNotZero].into(),
        [Addr0LoBout, PC.lo.write, FlagNotZero, Reset].into(),
    ];

    // can save instruction if a is already loaded
    let jnz_template_reg_a = vec![
        [FlagWriteAlu, PC.cnt].into(), // update flag register
        [Addr0HiBout, PC.hi.write, FlagNotZero].into(),
        [Addr0LoBout, PC.lo.write, FlagNotZero, Reset].into(),
    ];

    for addr_reg in AddressRegister::iterator() {
        for reg in
            Register::read_iterator().filter(|e| !matches!(e, Register::PcLo | Register::PcHi))
        {
            let mut current = {
                if matches!(reg, Register::A) {
                    &jnz_template_reg_a
                } else {
                    &jnz_template_reg
                }
            }
            .clone();

            addr_reg.fill_addr_reg0(&mut current);
            reg.fill_reg0(&mut current);

            assert!(all_regs_filled(&current));
            assert!(addr_reg_filled(&current));

            result.push((
                Instruction::new(
                    InstructionType::JnzReg {
                        origin: *reg,
                        addr: *addr_reg,
                    },
                    format!("jnz {}, {}", reg.name(), addr_reg.name()),
                    InstructionImpl::Simple(InstructionTemplate(current)),
                )
                .with_overrides(vec![OverrideBehavior::Flag]),
                *addr_reg,
                *reg,
            ));
        }
    }
    result
}

pub fn jmp_instructions() -> Vec<(Instruction, AddressRegister)> {
    let mut result = Vec::new();

    // jump if equal flag is carry flag is true
    let jmp_imm16_template = vec![
        IMM_TO_ADDR_REG[0],
        IMM_TO_ADDR_REG[1],
        // note: PC.cnt happens in case jump doesn't happens
        [PC.cnt, Addr0HiBout, PC.hi.write, OutputFlagsSelector].into(), // PC++ -> pc.hi = addr_reg.hi
        [Addr0LoBout, PC.lo.write, OutputFlagsSelector, Reset].into(),  // pc.lo = addr_reg.lo
    ];

    // jump if equal flag is true
    let jmp_addr_reg_template = vec![
        // note: pc cnt in case jump doesn't happen
        [PC.cnt, Addr0HiBout, PC.hi.write, OutputFlagsSelector].into(),
        [Addr0LoBout, PC.lo.write, OutputFlagsSelector, Reset].into(),
    ];

    for imm in [false, true] {
        for addr_reg in AddressRegister::iterator() {
            for flag in OutputFlags::iterator() {
                let mut current = if imm {
                    &jmp_imm16_template
                } else {
                    &jmp_addr_reg_template
                }
                .clone();

                addr_reg.fill_addr_reg0(&mut current);
                fill_flag_select(&mut current, flag.get_action());

                assert!(all_regs_filled(&current));
                assert!(addr_reg_filled(&current));
                assert!(flag_select_filled(&current));

                if imm {
                    result.push((
                        Instruction::new(
                            InstructionType::JmpImmAddr {
                                flag: *flag,
                                scrath_addr_reg: *addr_reg,
                            },
                            format!("{} imm16, {}", flag.get_jump_name(), addr_reg.name()),
                            InstructionImpl::Simple(InstructionTemplate(current)),
                        ),
                        *addr_reg,
                    ));
                } else {
                    result.push((
                        Instruction::new(
                            InstructionType::Jmp {
                                flag: *flag,
                                addr: *addr_reg,
                            },
                            format!("{} {}", flag.get_jump_name(), addr_reg.name()),
                            InstructionImpl::Simple(InstructionTemplate(current)),
                        ),
                        *addr_reg,
                    ));
                };
            }
        }
    }
    result
}

// TODO: add instruction that update flag reg on op
pub fn shift_instructions() -> Vec<Instruction> {
    let mut result = Vec::new();

    // NOTE: Reset and shift actions intersect in misc category
    let shift_left = vec![[X.shift_left, PC.cnt].into(), [Reset].into()];
    let shift_right = vec![[X.shift_right, PC.cnt].into(), [Reset].into()];

    for dir_left in [false, true] {
        for reg in [Register::X, Register::Y] {
            let mut current = if dir_left { &shift_left } else { &shift_right }.clone();

            if matches!(reg, Register::Y) {
                replace_action(&mut current, X.shift_left, Y.shift_left);
                replace_action(&mut current, X.shift_right, Y.shift_right);
            }

            if dir_left {
                result.push(Instruction::new(
                    InstructionType::ShiftLeft(reg),
                    format!("shl {}", reg.name()),
                    InstructionImpl::Simple(InstructionTemplate(current)),
                ));
            } else {
                result.push(Instruction::new(
                    InstructionType::ShiftRight(reg),
                    format!("shr {}", reg.name()),
                    InstructionImpl::Simple(InstructionTemplate(current)),
                ));
            };
        }
    }

    result
}
