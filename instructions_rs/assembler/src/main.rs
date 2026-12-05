use assembler::{
    asm_output::{AsmOutput, BinaryOutput, LogisimOutput},
    asm_to_rom_pinouts, parse_file,
};
use miette::Result;

// if function is macro:
// inline function block inside call - should only happen if is emitting assembly, cannot call inside isntruction param / other expr (what aobut storing some asm in a variable?)
// inside block only consider context from params
// else:
// eval during eval stage
//
// with addr:
// label
// istr
// blocked label
// everything else is not
//
// parser - original ast
// typecheck - assign all symbols a type
// function resolver - find functions
// istr resolver - find all istrs
// addr alloc
// eval stage
//
// reuse eval stage twice:
// on first pass simplify as much as possible ()

fn main() -> Result<()> {
    let file_path_str = "src/program.asm";

    let rom_size = 1 << 17;

    let asm = parse_file(file_path_str)?;

    println!("assembled!");
    println!("{}", asm.format_pretty().unwrap());

    let rom_image = asm_to_rom_pinouts(asm.assembly());

    LogisimOutput::new("asm_logisim.img")?.generate_output(&rom_image)?;
    BinaryOutput::new("asm_bin.bin", rom_size)?.generate_output(&rom_image)?;

    Ok(())
}
