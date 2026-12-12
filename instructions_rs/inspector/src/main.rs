use std::{
    error::Error,
    io::{self, Read, Write, stdout},
    sync::{
        Arc,
        mpsc::{self, Receiver},
    },
    thread,
};

use serial2::SerialPort;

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

fn main() -> Result<(), Box<dyn Error>> {
    let port = SerialPort::open("/dev/ttyACM0", 115200)?;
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
                        std::io::stdout().write_all(&buffer[..n]).unwrap();
                        stdout().flush().unwrap();
                        read_thread_tx.send(buffer[..n].to_vec()).unwrap();
                    }
                    Err(ref e) if e.kind() == std::io::ErrorKind::TimedOut => continue,
                    _ => panic!(),
                }
            }
        }
    });

    let stdin = io::stdin();
    let mut clock_count = 0;

    loop {
        let mut buffer = String::new();
        stdin.read_line(&mut buffer).unwrap();
        if buffer.starts_with('C') {
            write_thread_tx.send("C\n".bytes().collect()).unwrap();

            let message = read_message(&read_thread_rx);
            let state = HardwareState::from_message(&message);
            println!("state: {state:#?}");
            // TODO: ensure it checks out with the sim
            if state.clock_count != clock_count {
                // TODO: stop counting clock
                println!("Clock count mismatch!");
            }
            // increase on this end
            clock_count += 1;
        }

        // initialize count to zero
        if buffer.starts_with('I') {
            write_thread_tx.send("I\n".bytes().collect()).unwrap();
            // also reset on this end
            clock_count = 0;
        }

        // run sim until halt or mismatch
        if buffer.starts_with('R') {
            // TODO: impl
        }
    }
}
