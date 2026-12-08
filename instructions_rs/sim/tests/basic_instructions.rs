use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{Arc, RwLock};

use assembler::parse_string;

use sim::Logger;
use sim::*;

// TODO: add  fib test:
// ; fib {
// ; 	; initial conditions
// ; 	mv X, 0
// ; 	mv Y, 1
// ;
// ; 	mv Z, 255
// ;
// ; 	lda MAR, loop
// ;
// ; 	loop {
// ; 		add X, Y
// ; 		add Y, X
// ;
// ; 		sub Z, 1
// ;
// ; 		jnz Z, MAR
// ; 	}
// ;
// ;
// ; 	; return routine
// ; 	pop MAR
// ; 	jmp MAR
// ; }

fn run_program(source: String) -> Result<CpuState, String> {
    let logger = Rc::new(RefCell::new(Logger::new(vec![
        EntryCategory::HardwareUpdate,
        EntryCategory::Debug,
        EntryCategory::Fatal,
    ])));

    let mut state = CpuState::new(logger);

    state.load_opcode_roms("../opcode_gen/rom0.bin", "../opcode_gen/rom1.bin");

    let asm_context = parse_string(source);

    if let Ok(asm_context) = asm_context {
        println!("{}", asm_context.format_pretty().unwrap());
        let asm_image = asm_context.assembly();
        let rom_image = assembler::asm_to_rom_image(asm_image);
        state.load_program(rom_image);
    } else {
        eprintln!("Error parsing file:");
        eprintln!("{:?}", asm_context.unwrap_err());
        return Err("parsing error".to_string());
    }

    state.reset();

    let mut i = 1;
    loop {
        // perform full clock cycle
        state.step_half_clk();
        state.step_half_clk();

        // TODO: make i limit adjustable
        if state.is_halt() || i > 1_000_000 {
            break;
        }
        i += 1;
    }
    Ok(state)
}

#[test]
fn mv_istr() {
    let source = "mv A, 10\n";
    let final_state = run_program(source.into()).unwrap();
    assert_eq!(final_state.a.state(), Some(10));
}

#[test]
fn mv_istr_2() {
    let source = "mv A, 10
            mv B, A\n";
    let final_state = run_program(source.into()).unwrap();
    assert_eq!(final_state.a.state(), Some(10));
    assert_eq!(final_state.b.state(), Some(10));
}

#[test]
fn add_istr() {
    let source = "mv X, 5
            mv Y, 10
            add X, Y
            \n";
    let final_state = run_program(source.into()).unwrap();
    assert_eq!(final_state.x.state(), Some(15));
    assert_eq!(final_state.y.state(), Some(10));
}

#[test]
fn add_istr_overflow() {
    let source = " mv X, 255
            mv Y, 1
            add X, Y
            \n";
    let final_state = run_program(source.into()).unwrap();
    assert_eq!(final_state.x.state(), Some(0));
    assert_eq!(final_state.y.state(), Some(1));
    assert_eq!(final_state.get_flag(Flags::InvCarry), Some(false));
}

#[test]
fn zero_flag() {
    let source = "mv A, 0
            cmp A, 0
            \n";
    let final_state = run_program(source.into()).unwrap();
    assert_eq!(final_state.a.state(), Some(0));
    assert_eq!(final_state.get_flag(Flags::InvZero), Some(false));
}

#[test]
fn eq_flag() {
    let source = "mv A, 15
            cmp A, 15
            jeq if_equal, MAR
            mv X, 1
            jmp if_end, MAR
            if_equal:
            mv X, 2
            if_end:
            \n";
    let final_state = run_program(source.into()).unwrap();
    assert_eq!(final_state.x.state(), Some(2));
    assert_eq!(final_state.get_flag(Flags::Eq), Some(true));
}

#[test]
fn not_eq_flag() {
    let source = "mv A, 15
            cmp A, 13
            jeq if_equal, MAR
            mv X, 1
            jmp if_end, MAR
            if_equal:
            mv X, 2
            if_end:
            \n";
    let final_state = run_program(source.into()).unwrap();
    assert_eq!(final_state.x.state(), Some(1));
    assert_eq!(final_state.get_flag(Flags::Eq), Some(false));
}

#[test]
fn jc_flag() {
    let source = "; testing jc behavior
        less_than_test {
            mv A, 15
            cmp A, 13
            jc carry_on, MAR
            carry_off:
            mv X, 1
            jmp end, MAR
            carry_on:
            mv X, 2
            end:
        }
        equal_test {
            mv A, 15
            cmp A, 15
            jc carry_jmp, MAR
            carry_off:
            mv Y, 1
            jmp end, MAR
            carry_jmp:
            mv Y, 2
            end:
        }
        more_than_test {
            mv A, 15
            cmp A, 17
            jc carry_jmp, MAR
            carry_off:
            mv Z, 1
            jmp end, MAR
            carry_jmp:
            mv Z, 2
            end:
        }\n";

    let final_state = run_program(source.into()).unwrap();

    // println!(
    //     "x y z: {:?}, {:?}, {:?}",
    //     final_state.x.state(),
    //     final_state.y.state(),
    //     final_state.z.state()
    // );

    // jc jumps when A <= B
    assert_eq!(final_state.x.state(), Some(1));
    assert_eq!(final_state.y.state(), Some(2));
    assert_eq!(final_state.z.state(), Some(2));
}
