use std::{error::Error, io};

use serial2::SerialPort;

fn main() -> Result<(), Box<dyn Error>> {
    let port = SerialPort::open("/dev/ttyACM0", 115200)?;

    let mut port_buffer = [0; 256];

    let stdin = io::stdin();

    loop {
        let mut buffer = String::new();
        stdin.read_line(&mut buffer)?;

        if buffer.starts_with('R') {
            let bytes: Vec<_> = "R\n".bytes().collect();
            port.write_all(&bytes)?;

            loop {
                let read = port.read(&mut port_buffer)?;
                if read != 0 {
                    let read_string = String::from_utf8(port_buffer.to_vec()).unwrap();
                    print!("{read_string}");
                }
            }
        }

        if buffer.starts_with('C') {
            let bytes: Vec<_> = "C\n".bytes().collect();
            port.write_all(&bytes)?;

            loop {
                let read = port.read(&mut port_buffer)?;
                if read != 0 {
                    let read_string = String::from_utf8(port_buffer.to_vec()).unwrap();
                    print!("{read_string}");
                }
            }
        }
    }
}
