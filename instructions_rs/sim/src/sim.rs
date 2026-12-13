use std::{
    cell::RefCell,
    fs::File,
    io::Read,
    rc::Rc,
    sync::{Arc, RwLock},
};

use opcode_gen::{
    action::Action, diagnostic_from_addr, get_instruction_set, instructions::IstrSet,
    opcode::Opcode, output::Output,
};

use crate::{EntryCategory, HardwareState, VideoState, logger::Logger};

enum AluOp {
    Addition, // carry decided independently
    Subtract, // carry decided independently
    And,
    Or,
    Xor,
    Not,
    Compare,
}

impl AluOp {
    fn from_opcode_addr(addr: u32) -> Self {
        let opcode = Opcode::from_addr(addr);
        // higher bits of ir
        let high_bits = (opcode.ir >> 4) & 0b111;

        match high_bits {
            0 => Self::Subtract,
            1 => Self::Compare,
            2 => Self::Addition,
            3 => Self::Addition,
            4 => Self::Not,
            5 => Self::Xor,
            6 => Self::Or,
            7 => Self::And,
            _ => unreachable!(),
        }
    }
}

pub struct Alu {
    a: Option<u8>,
    b: Option<u8>,
    result: Option<u8>,
    flags: Option<u8>,
}

pub enum Flags {
    InvCarry,
    Eq, // TODO: is it inverse???
    InvZero,
    F3,
    F4,
    F5,
    F6,
    F7,
}

impl Flags {
    fn into_bit(self) -> u8 {
        match self {
            Flags::InvCarry => 1,
            Flags::Eq => 2,
            Flags::InvZero => 3,
            Flags::F3 => todo!(),
            Flags::F4 => todo!(),
            Flags::F5 => todo!(),
            Flags::F6 => todo!(),
            Flags::F7 => todo!(),
        }
    }
}

impl Alu {
    fn new() -> Self {
        Self {
            a: None,
            b: None,
            result: None,
            flags: None,
        }
    }

    fn update(
        &mut self,
        opcode_addr: u32,
        flag_select: u8,
        flags: Option<u8>,
        a: Option<u8>,
        b: Option<u8>,
    ) {
        self.a = a;
        self.b = b;
        let op = AluOp::from_opcode_addr(opcode_addr);

        // on if not direct
        let using_carry = flag_select != 0;

        // NOTE: on when 0
        let carry_flag_set = flags.unwrap() & (1 << flag_select) == 0;
        let carry_on = if using_carry { carry_flag_set } else { false };

        let mut result_carried = false;

        if let Some(a) = self.a
            && let Some(b) = self.b
        {
            self.result = Some(match op {
                AluOp::Addition => {
                    let res = a.carrying_add(b, carry_on);
                    result_carried = res.1;
                    res.0
                }
                AluOp::Subtract => {
                    // overflow only matters for final result
                    let res = a.carrying_add(!b, !carry_on);
                    result_carried = res.1;
                    res.0
                }
                AluOp::And => a & b,
                AluOp::Or => a | b,
                AluOp::Xor => a ^ b,
                AluOp::Not => !a,
                // sub mode, no carry
                AluOp::Compare => {
                    let res = a.carrying_add(!b, false);
                    result_carried = res.1;
                    res.0
                }
            });

            let mut flags = 0;

            // flag carry
            if !result_carried {
                flags |= 1 << Flags::InvCarry.into_bit();
            }

            // flag eq
            if let Some(result) = self.result
                && result == 0xff
            {
                flags |= 1 << Flags::Eq.into_bit();
            }

            // flag A not zero
            if let Some(inner) = self.a
                && inner != 0
            {
                flags |= 1 << Flags::InvZero.into_bit();
            }

            self.flags = Some(flags);
        } else {
            self.result = None;
            self.flags = None;
        }
    }

    fn get_flags(&self) -> Option<u8> {
        self.flags
    }

    fn bout(&self) -> Option<u8> {
        self.result
    }
}

pub struct KeyboardRegister {
    state: u8,
}

impl KeyboardRegister {
    pub fn new() -> Self {
        Self { state: 0 }
    }

    fn bout(&self) -> Option<u8> {
        Some(self.state)
    }

    pub fn set_code(&mut self, code: u8) {
        self.state = code
    }
}

impl Default for KeyboardRegister {
    fn default() -> Self {
        Self::new()
    }
}

pub struct AddressRegister {
    state: Option<u16>,
    name: String,
    logger: Rc<RefCell<Logger>>,
}

impl AddressRegister {
    fn new(name: &str, logger: Rc<RefCell<Logger>>) -> Self {
        Self {
            state: None,
            name: name.to_string(),
            logger,
        }
    }

    fn reset(&mut self) {
        self.state = Some(0);
    }

    fn load_high(&mut self, val: u8) {
        self.logger.borrow_mut().add_entry(
            EntryCategory::Debug,
            format!("load {val:x} into high of {}", self.name),
        );
        let new_val = (self.state.unwrap() & 0xff) | ((val as u16) << 8);
        self.state = Some(new_val);
    }

    fn load_low(&mut self, val: u8) {
        self.logger.borrow_mut().add_entry(
            EntryCategory::Debug,
            format!("load {val:x} into low of {}", self.name),
        );
        let new_val = (self.state.unwrap() & !0xff) | (val as u16);
        self.state = Some(new_val);
    }

    fn increment(&mut self) {
        self.logger
            .borrow_mut()
            .add_entry(EntryCategory::Debug, format!("increment {}", self.name));
        if let Some(e) = &mut self.state {
            *e += 1
        }
    }

    fn decrement(&mut self) {
        self.logger
            .borrow_mut()
            .add_entry(EntryCategory::Debug, format!("decrement {}", self.name));
        if let Some(e) = &mut self.state {
            *e -= 1
        }
    }

    fn aout(&self) -> Option<u16> {
        self.logger.borrow_mut().add_entry(
            EntryCategory::Aout,
            format!("aout value {:x?} from {}", self.state, self.name),
        );
        self.state
    }

    pub fn state(&self) -> Option<u16> {
        self.state
    }
}

pub trait DataRegister {
    fn state_as_mut(&mut self) -> &mut Option<u8>;
    fn state(&self) -> Option<u8>;
    fn name(&self) -> &str;
    fn logger(&self) -> &Rc<RefCell<Logger>>;

    fn load(&mut self, val: u8) {
        self.logger().borrow_mut().add_entry(
            EntryCategory::Debug,
            format!("load {val:x} into {}", self.name()),
        );
        *self.state_as_mut() = Some(val);
    }

    fn bout(&self) -> Option<u8> {
        self.logger().borrow_mut().add_entry(
            EntryCategory::Debug,
            format!("bout {:x?} from {}", self.state(), self.name()),
        );
        self.state()
    }

    fn reset(&mut self) {
        self.logger()
            .borrow_mut()
            .add_entry(EntryCategory::Debug, format!("reset {}", self.name()));
        *self.state_as_mut() = Some(0);
    }
}

pub struct Register {
    state: Option<u8>,
    name: String,
    logger: Rc<RefCell<Logger>>,
}

impl Register {
    fn new(name: &str, logger: Rc<RefCell<Logger>>) -> Self {
        Self {
            state: None,
            name: name.to_string(),
            logger,
        }
    }
}

impl DataRegister for Register {
    fn state_as_mut(&mut self) -> &mut Option<u8> {
        &mut self.state
    }

    fn state(&self) -> Option<u8> {
        self.state
    }

    fn name(&self) -> &str {
        self.name.as_str()
    }

    fn logger(&self) -> &Rc<RefCell<Logger>> {
        &self.logger
    }
}

pub struct ShiftRegister {
    state: Option<u8>,
    name: String,
    logger: Rc<RefCell<Logger>>,
}

impl DataRegister for ShiftRegister {
    fn state_as_mut(&mut self) -> &mut Option<u8> {
        &mut self.state
    }

    fn state(&self) -> Option<u8> {
        self.state
    }

    fn name(&self) -> &str {
        self.name.as_str()
    }

    fn logger(&self) -> &Rc<RefCell<Logger>> {
        &self.logger
    }
}

impl ShiftRegister {
    fn new(name: &str, logger: Rc<RefCell<Logger>>) -> Self {
        Self {
            state: None,
            name: name.to_string(),
            logger,
        }
    }

    fn shift_left(&mut self) {
        if let Some(e) = &mut self.state {
            *e <<= 1;
        }
    }

    fn shift_right(&mut self) {
        if let Some(e) = &mut self.state {
            *e >>= 1;
        }
    }
}

pub struct CountRegister {
    state: Option<u8>,
    name: String,
    logger: Rc<RefCell<Logger>>,
}

impl DataRegister for CountRegister {
    fn state_as_mut(&mut self) -> &mut Option<u8> {
        &mut self.state
    }

    fn state(&self) -> Option<u8> {
        self.state
    }

    fn name(&self) -> &str {
        self.name.as_str()
    }

    fn logger(&self) -> &Rc<RefCell<Logger>> {
        &self.logger
    }
}

impl CountRegister {
    fn new(name: &str, logger: Rc<RefCell<Logger>>) -> Self {
        Self {
            state: None,
            name: name.to_string(),
            logger,
        }
    }

    fn increment(&mut self) {
        if let Some(e) = &mut self.state {
            *e += 1
        }
    }
}

pub struct Ram {
    state: Vec<Option<u8>>,
    logger: Rc<RefCell<Logger>>,
}

impl Ram {
    fn new(len: usize, logger: Rc<RefCell<Logger>>) -> Self {
        Self {
            state: vec![None; len],
            logger,
        }
    }

    fn read(&self, addr: u16) -> Option<u8> {
        self.state[addr as usize]
    }

    fn write(&mut self, addr: u16, val: u8) {
        self.logger.borrow_mut().add_entry(
            EntryCategory::Ram,
            format!("writing {val:x} at {addr:x} to ram"),
        );
        self.state[addr as usize] = Some(val);
    }

    pub fn state(&self) -> &[Option<u8>] {
        &self.state
    }
}

pub struct Rom {
    state: Vec<Option<u8>>,
    logger: Rc<RefCell<Logger>>,
}
impl Rom {
    fn new(len: usize, logger: Rc<RefCell<Logger>>) -> Self {
        Self {
            state: vec![None; len],
            logger,
        }
    }

    fn read(&self, addr: u32) -> Option<u8> {
        self.state[addr as usize]
    }

    fn load_image(&mut self, image: Vec<u8>) {
        if self.state.len() < image.len() {
            panic!(
                "image larger than state! - image: {}, state: {}",
                image.len(),
                self.state.len()
            )
        } else if self.state.len() > image.len() {
            panic!(
                "image smaller than state! - image: {}, state: {}",
                image.len(),
                self.state.len()
            )
        }

        self.state = image.into_iter().map(Some).collect()
    }
}

pub struct CpuState {
    pub a: Register,
    pub b: Register,
    pub x: ShiftRegister,
    pub y: ShiftRegister,
    pub z: Register,

    pub flags: Register,

    pub mar: AddressRegister,
    pub pc: AddressRegister,
    pub sp: AddressRegister,

    pub ir: Register,
    pub ir2: Register,

    pub step_counter: CountRegister,

    pub opcode_rom0: Rom,
    pub opcode_rom1: Rom,

    pub opcode_latch0: Register,
    pub opcode_latch1: Register,

    pub data_rom: Rom,
    pub data_ram: Ram,

    pub alu: Alu,

    pub keyboard: KeyboardRegister,

    // disables the first count of step
    pub startup_micro_en: bool,

    pub clk: bool,

    pub halt: bool,

    pub video: Arc<RwLock<VideoState>>,

    pub bus_val: Option<u8>,
    pub addr_val: Option<u16>,

    // used for debugging
    pub istr_set: IstrSet,

    pub logger: Rc<RefCell<Logger>>,
}

impl CpuState {
    pub fn new(logger: Rc<RefCell<Logger>>) -> Self {
        Self {
            a: Register::new("A", Rc::clone(&logger)),
            b: Register::new("B", Rc::clone(&logger)),
            x: ShiftRegister::new("X", Rc::clone(&logger)),
            y: ShiftRegister::new("Y", Rc::clone(&logger)),
            z: Register::new("Z", Rc::clone(&logger)),
            flags: Register::new("FLAGS", Rc::clone(&logger)),

            mar: AddressRegister::new("MAR", Rc::clone(&logger)),
            pc: AddressRegister::new("PC", Rc::clone(&logger)),
            sp: AddressRegister::new("SP", Rc::clone(&logger)),

            ir: Register::new("IR", Rc::clone(&logger)),
            ir2: Register::new("IR2", Rc::clone(&logger)),

            step_counter: CountRegister::new("STEP", Rc::clone(&logger)),
            opcode_rom0: Rom::new(1 << 17, Rc::clone(&logger)),
            opcode_rom1: Rom::new(1 << 17, Rc::clone(&logger)),

            opcode_latch0: Register::new("OPCODE_LATCH1", Rc::clone(&logger)),
            opcode_latch1: Register::new("OPCODE_LATCH2", Rc::clone(&logger)),

            data_rom: Rom::new(1 << 17, Rc::clone(&logger)),
            data_ram: Ram::new(1 << 15, Rc::clone(&logger)),

            video: Arc::new(RwLock::new(VideoState::new(1 << 15))),

            alu: Alu::new(),
            keyboard: KeyboardRegister::new(),

            startup_micro_en: false,
            clk: false,

            halt: false,

            bus_val: None,
            addr_val: None,
            istr_set: get_instruction_set().1,
            logger,
        }
    }

    pub fn get_flag(&self, flag: Flags) -> Option<bool> {
        self.flags.state().map(|e| e & (1 << flag.into_bit()) != 0)
    }

    fn mem_read(&self) -> Option<u8> {
        let addr = self.addr_val.unwrap();

        let masked_addr = addr & !(1 << 15);
        if addr & 1 << 15 != 0 {
            // ram
            let data = self.data_ram.read(masked_addr);
            self.logger.borrow_mut().add_entry(
                EntryCategory::Ram,
                format!("ram read {data:x?} from {masked_addr:x}"),
            );
            data
        } else {
            // rom
            let data = self
                .data_rom
                .read(assembler::asm_to_rom_addr(masked_addr as u32));
            self.logger.borrow_mut().add_entry(
                EntryCategory::Debug,
                format!("rom read: {data:x?} from {masked_addr:x}"),
            );
            data
        }
    }

    fn mem_write(&mut self) {
        let addr = self.addr_val.unwrap();
        let val = self.bus_val.unwrap();
        let masked_addr = addr & !(1 << 15);
        if addr & 1 << 15 != 0 {
            // ram
            self.data_ram.write(masked_addr, val);
        } else {
            // rom
            // nop
            // TODO: alert of nop
            panic!("writing to rom!")
        }
    }

    // used for examining state, not part of sim directly
    fn vram_write(&mut self) {
        let addr = self.addr_val.unwrap();
        let val = self.bus_val.unwrap();
        let masked_addr = addr & !(1 << 15);
        if addr & (1 << 15) == 0 {
            // vram
            self.video.write().unwrap().write(masked_addr, val);
        } else {
            // rom
            // nop
            // TODO: alert of nop
            panic!("writing to rom!")
        }
    }
    // used for examining state, not part of sim directly
    pub fn mem_read_state(&self, addr: u16) -> Option<u8> {
        let masked_addr = addr & !(1 << 15);
        if addr & 1 << 15 != 0 {
            // ram
            self.data_ram.read(masked_addr)
        } else {
            self.data_rom
                .read(assembler::asm_to_rom_addr(masked_addr as u32))
        }
    }

    fn bout_value(&self) -> Option<u8> {
        // bout 0:
        // 0 - empty
        // 1 - abus high
        // 2 - abus low
        // 3 - mem read
        // 4 - mar cnt
        // 5 - z bout
        // 6 - x bout
        // 7 - y bout
        // bout 1:
        // 8 - unused
        // 9 - unused
        // 10 - a bout
        // 11 - keyb bout
        // 12 - b bout
        // 13 - f bout
        // 14 - flag bout
        // 15 - halt
        let bout_val = match self.get_opcode_output().get_bout() {
            0 => None, // unused
            1 => {
                // hi
                Some(((self.addr_value().unwrap() & (0xff << 8)) >> 8) as u8)
            }
            2 => {
                // lo
                Some((self.addr_value().unwrap() & 0xff) as u8)
            }
            3 => self.mem_read(),
            4 => None, // MRcnt
            5 => self.z.bout(),
            6 => self.x.bout(),
            7 => self.y.bout(),
            8 => None, // unused
            9 => None, // unused
            10 => self.a.bout(),
            11 => self.keyboard.bout(),
            12 => self.b.bout(),
            13 => self.alu.bout(),
            14 => self.flags.bout(),
            15 => None, // Halt
            _ => unreachable!(),
        };

        if self.get_opcode_output().get_misc() == Action::VramRead.to_output().get_misc()
            && self.get_opcode_output().get_flag_select()
                == Action::VramRead.to_output().get_flag_select()
        {
            // nothing should be on the bus at this point
            assert_eq!(bout_val, None);
            // vram_read
            self.video.read().unwrap().read(self.addr_value().unwrap())
        } else {
            bout_val
        }
    }

    fn addr_value(&self) -> Option<u16> {
        // aout:
        // 0 - empty
        // 1 - sp aout
        // 2 - mar aout
        // 3 - pc aout
        match self.get_opcode_output().get_addr() {
            0 => None,
            1 => self.sp.aout(),
            2 => self.mar.aout(),
            3 => self.pc.aout(),
            _ => unreachable!(),
        }
    }

    fn get_opcode_addr(&self) -> u32 {
        Opcode {
            step: self.step_counter.state().unwrap(),
            ir: self.ir.state().unwrap(),
            ir2: Opcode::ir2_from_physical_value(self.ir2.state().unwrap()),
            not_vram_active: false,
        }
        .to_addr()
    }

    fn get_opcode_output(&self) -> Output {
        let data = (self.opcode_latch0.state().unwrap() as u16)
            | ((self.opcode_latch1.state().unwrap() as u16) << 8);
        Output::from_output_data(data)
    }

    fn pc_jump_enabled(&self) -> bool {
        let control_actions = self.get_opcode_output();
        let flag_select = control_actions.get_flag_select();

        // 0 is direct jump
        if flag_select == 0 {
            return true;
        }

        // otherwise its conditional jump
        self.flags.state().unwrap() & (1 << flag_select) != 0
    }

    fn perform_mutable_actions(&mut self) {
        // increase step
        // NOTE: must be at the top, since it might get reset later
        if self.startup_micro_en {
            self.step_counter.increment();
        }

        // at this point the bus and addr should be already updated from the last half clock phase
        let control_actions = self.get_opcode_output();

        // write 0:
        // 0 - empty
        // 1 - load mar high
        // 2 - load mar low
        // 3 - load sp high
        // 4 - load sp low
        // 5 - mem write
        // 6 - z write
        // 7 - ir write
        //
        // write 1:
        // 8 - a write
        // 9 - b write
        // 10 - flag write bus
        // 11 - pc load low
        // 12 - pc load high
        // 13 - x write
        // 14 - y write
        // 15 - ir2 write
        match control_actions.get_write() {
            0 => (),
            1 => self.mar.load_high(self.bus_val.unwrap()),
            2 => self.mar.load_low(self.bus_val.unwrap()),
            3 => self.sp.load_high(self.bus_val.unwrap()),
            4 => self.sp.load_low(self.bus_val.unwrap()),
            5 => self.mem_write(),
            6 => self.z.load(self.bus_val.unwrap()),
            7 => self.ir.load(self.bus_val.unwrap()),
            8 => self.a.load(self.bus_val.unwrap()),
            9 => self.b.load(self.bus_val.unwrap()),
            10 => self.flags.load(self.bus_val.unwrap()),
            11 => {
                if self.pc_jump_enabled() {
                    self.pc.load_low(self.bus_val.unwrap())
                }
            }
            12 => {
                if self.pc_jump_enabled() {
                    self.pc.load_high(self.bus_val.unwrap())
                }
            }
            13 => self.x.load(self.bus_val.unwrap()),
            14 => self.y.load(self.bus_val.unwrap()),
            15 => self.ir2.load(self.bus_val.unwrap()),
            _ => unreachable!(),
        };

        let other = control_actions.get_misc();

        // other mux enabled
        if other == 3 {
            // flag select actions:
            // 0 - vram write
            // 1 - vram read
            // 2 - sp dec
            // 3 - sp inc
            // 4 - y shift right
            // 5 - y shift left
            // 6 - x shift left
            // 7 - x shift right

            match control_actions.get_flag_select() {
                0 => self.vram_write(),
                1 => (),
                2 => self.sp.decrement(),
                3 => self.sp.increment(),
                4 => self.y.shift_right(),
                5 => self.y.shift_left(),
                6 => self.x.shift_left(),
                7 => self.x.shift_right(),
                _ => unreachable!(),
            }
        } else {
            // other:
            // 0 - empty
            // 1 - flag reg write
            // 2 - reset micro
            // 3 - flag select actions enable
            //
            match other {
                0 => (),
                1 => self.flags.load(self.alu.get_flags().unwrap()), //FlagWriteAlu
                2 => self.step_counter.reset(),                      // step reset
                _ => unreachable!(),
            };
        }

        // NOTE: update on bout pinout  changes
        match self.get_opcode_output().get_bout() {
            0..=3 => (),
            4 => self.mar.increment(), // MRcnt
            5..=15 => (),
            _ => unreachable!(),
        };
    }

    pub fn is_halt(&self) -> bool {
        self.halt
    }

    // simulates a clock cycle (higher frequency) happening
    pub fn step_half_clk(&mut self) {
        if self.halt {
            return;
        }

        // startup_micro_en gets set on first clk from high to low
        if !self.startup_micro_en && self.clk {
            self.startup_micro_en = true;
        }

        self.clk = !self.clk;

        if self.clk {
            // low->high clock right now
            // perform whatever op
            self.logger
                .borrow_mut()
                .add_entry(EntryCategory::Debug, "low to high clk".to_string());
            self.perform_mutable_actions();
        } else {
            // high->low clock right now
            // clock in rom
            self.logger
                .borrow_mut()
                .add_entry(EntryCategory::Debug, "high to low clk".to_string());

            let opcode_addr = self.get_opcode_addr();
            // self.logger.borrow_mut().add_entry(
            //     EntryCategory::Debug,
            //     format!("opcode_addr: {opcode_addr:x}"),
            // );

            diagnostic_from_addr(opcode_addr, &self.istr_set);
            // self.logger.borrow_mut().add_entry(
            //     EntryCategory::Debug,
            //     format!("FLAGS: {:?}", self.flags.state),
            // );

            self.opcode_latch0
                .load(self.opcode_rom0.read(opcode_addr).unwrap());
            self.opcode_latch1
                .load(self.opcode_rom1.read(opcode_addr).unwrap());

            // self.logger.borrow_mut().add_entry(EntryCategory::Debug,format!("latched opcode stuff")));

            let control_actions = self.get_opcode_output();
            // self.logger.borrow_mut().add_entry(EntryCategory::Debug,format!("control actions {:?}", control_actions.get_printable_data())));

            self.alu.update(
                opcode_addr,
                control_actions.get_flag_select(),
                self.flags.state(),
                self.a.state(),
                self.b.state(),
            );

            // increment pc cnt here
            // NOTE: must happen before addr, in hardware it gets done on transition and read only
            // matters on low to high transition
            if control_actions.get_pc_cnt() {
                self.pc.increment();
            }

            // update outputs of all non-clocked actions (output to buses)
            // NOTE; must update addr first since bus depends on it
            self.addr_val = self.addr_value();
            self.bus_val = self.bout_value();

            // NOTE: update halt on low clock to reflect hardware
            if self.get_opcode_output().get_bout() == 15 {
                self.halt = true
            };
        }

        self.logger
            .borrow_mut()
            .add_hardware_entry(HardwareState::new(
                self.clk,
                self.bus_val,
                self.addr_val,
                self.is_halt(),
            ));
    }

    pub fn reset(&mut self) {
        self.a.reset();
        self.b.reset();
        self.x.reset();
        self.y.reset();
        self.z.reset();
        self.flags.reset();

        self.mar.reset();
        self.pc.reset();
        self.sp.reset();

        self.ir.reset();
        self.ir2.reset();

        self.step_counter.reset();

        self.opcode_latch0.reset();
        self.opcode_latch1.reset();

        self.startup_micro_en = false;
        self.clk = false;

        self.bus_val = None;
        self.addr_val = None;

        self.halt = false;
    }

    pub fn load_opcode_roms(&mut self, rom0_path: &str, rom1_path: &str) {
        let mut rom0 = Vec::new();
        let mut rom1 = Vec::new();

        File::open(rom0_path)
            .unwrap()
            .read_to_end(&mut rom0)
            .unwrap();
        File::open(rom1_path)
            .unwrap()
            .read_to_end(&mut rom1)
            .unwrap();

        self.opcode_rom0.load_image(rom0);
        self.opcode_rom1.load_image(rom1);
    }

    pub fn load_program_rom(&mut self, rom_path: &str) {
        let mut rom = Vec::new();

        File::open(rom_path).unwrap().read_to_end(&mut rom).unwrap();

        self.load_program(rom);
    }

    pub fn load_program(&mut self, program: Vec<u8>) {
        self.data_rom.load_image(program);
    }
}
