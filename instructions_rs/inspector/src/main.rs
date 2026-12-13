use std::{
    cell::RefCell,
    error::Error,
    io::{self, Read, Write, stdout},
    rc::Rc,
    sync::{
        Arc,
        mpsc::{self, Receiver, Sender},
    },
    thread,
};

use serial2::SerialPort;
use sim::{CpuState, EntryCategory, Logger};

fn read_message(read_thread_rx: &Receiver<Vec<u8>>) -> String {
    let mut message = String::new();
    let mut message_started = false;
    'outer: loop {
        let curr_bytes = String::from_utf8(read_thread_rx.recv().unwrap()).unwrap();
        for char in curr_bytes.chars() {
            if char == ']' {
                // end message
                break 'outer;
            }

            if message_started {
                message.push(char);
            }

            if char == '[' {
                // start message
                message_started = true;
            }
        }
    }

    message
}

#[derive(Debug)]
struct HardwareState {
    clock_count: u32,
    clock_on: bool,
    addr: u16,
    bus: u8,
    halt: bool,
}

impl HardwareState {
    fn from_message(message: &str) -> Self {
        let data: Vec<_> = message.split(',').collect();

        Self {
            clock_count: data[0].parse::<u32>().unwrap(),
            clock_on: data[1].parse::<u8>().unwrap() != 0,
            addr: data[2].parse::<u16>().unwrap(),
            bus: data[3].parse::<u8>().unwrap(),
            halt: data[4].parse::<u8>().unwrap() != 0,
        }
    }
}

struct Inspector {
    write_thread_tx: Sender<Vec<u8>>,
    read_thread_rx: Receiver<Vec<u8>>,

    cpu_state: CpuState,
    logger: Rc<RefCell<Logger>>,

    clock_count: u32,
}

impl Inspector {
    fn new(write_thread_tx: Sender<Vec<u8>>, read_thread_rx: Receiver<Vec<u8>>) -> Self {
        let logger = Rc::new(RefCell::new(Logger::new(vec![
            EntryCategory::Debug,
            EntryCategory::Fatal,
            EntryCategory::Aout,
            EntryCategory::Ram,
        ])));

        let mut cpu_state = CpuState::new(Rc::clone(&logger));
        cpu_state.load_opcode_roms("../opcode_gen/rom0.bin", "../opcode_gen/rom1.bin");
        let asm_context = assembler::parse_file("../assembler/src/program.asm");

        if let Ok(asm_context) = asm_context {
            println!("{}", asm_context.format_pretty().unwrap());
            let asm_image = asm_context.assembly();
            let rom_image = assembler::asm_to_rom_image(asm_image);
            cpu_state.load_program(rom_image);
        } else {
            eprintln!("Error parsing file:");
            eprintln!("{:?}", asm_context.unwrap_err());
            panic!();
        }

        cpu_state.reset();

        Self {
            logger,
            write_thread_tx,
            cpu_state,
            read_thread_rx,
            clock_count: 0,
        }
    }

    fn step_clock(&mut self) -> bool {
        self.write_thread_tx.send("C\n".bytes().collect()).unwrap();

        let message = read_message(&self.read_thread_rx);
        let hardware_state = HardwareState::from_message(&message);
        // println!("state: {hardware_state:#?}");

        if hardware_state.clock_count != self.clock_count {
            println!(
                "Clock count mismatch: expected: {}, got: {}",
                self.clock_count, hardware_state.clock_count
            );
            return false;
        }

        self.cpu_state.step_half_clk();
        let borrowed_logger = self.logger.borrow();
        let sim_hardware_state = borrowed_logger.get_hardware_entries().last().unwrap();

        let mut sim_match = true;
        sim_match &= sim_hardware_state.halt == hardware_state.halt;
        // hardware clock goes at double frequency, won't match
        // sim_match &= sim_hardware_state.clk_on == hardware_state.clock_on;
        // NOTE: only check bus on low clock because adc and similar instructions change flags on write, changing the bus after the operation is performed
        if let Some(bus) = sim_hardware_state.bus
            && !sim_hardware_state.clk_on
        {
            sim_match &= bus == hardware_state.bus;
        }
        if let Some(addr) = sim_hardware_state.addr {
            sim_match &= addr == hardware_state.addr;
        }

        if !sim_match {
            println!("sim mismatch - sim: {sim_hardware_state:#?}, hardware: {hardware_state:#?}");
            return false;
        } else {
            // println!("sim matches - sim: {sim_hardware_state:#?}, hardware: {hardware_state:#?}");
            println!("sim matches - {}", self.clock_count);
        }

        // increase on this end
        self.clock_count += 1;

        if hardware_state.halt {
            println!("Halted! - {}", self.clock_count);
            return false;
        }

        true
    }

    fn reset_clk_count(&mut self) {
        self.write_thread_tx.send("I\n".bytes().collect()).unwrap();
        // also reset on this end
        self.clock_count = 0;
    }
}

fn main() {
    let port = SerialPort::open("/dev/ttyACM0", 115200).unwrap();
    let port = Arc::new(port);

    let (write_thread_tx, write_thread_rx) = mpsc::channel::<Vec<u8>>();
    let (read_thread_tx, read_thread_rx) = mpsc::channel::<Vec<u8>>();

    // write thread
    thread::spawn({
        let port = port.clone();
        move || {
            loop {
                let bytes = write_thread_rx.recv().unwrap();
                port.write_all(&bytes).unwrap();
                port.flush().unwrap();
            }
        }
    });

    // read thread
    thread::spawn({
        let port = port.clone();
        move || {
            let mut buffer = [0; 512];
            loop {
                match port.read(&mut buffer) {
                    Ok(n) => {
                        // TODO: handle reading zero as disconnect
                        // std::io::stdout().write_all(&buffer[..n]).unwrap();
                        // stdout().flush().unwrap();
                        read_thread_tx.send(buffer[..n].to_vec()).unwrap();
                    }
                    Err(ref e) if e.kind() == std::io::ErrorKind::TimedOut => continue,
                    _ => panic!(),
                }
            }
        }
    });

    let mut inspector = Inspector::new(write_thread_tx, read_thread_rx);

    let stdin = io::stdin();

    loop {
        let mut buffer = String::new();
        stdin.read_line(&mut buffer).unwrap();
        if buffer.starts_with('C') {
            inspector.step_clock();
        }

        // initialize count to zero
        if buffer.starts_with('I') {
            inspector.reset_clk_count();
        }

        // run sim until halt or mismatch
        if buffer.starts_with('R') {
            let params: Vec<_> = buffer.split(' ').collect();
            // println!("DEBUG: {params:#?}");

            if params.len() == 2
                && let Ok(num_cycles) = params[1].trim().parse::<u32>()
            {
                for _ in 0..num_cycles {
                    if !inspector.step_clock() {
                        break;
                    }
                }
            } else {
                while inspector.step_clock() {}
            }
        }
    }
}
