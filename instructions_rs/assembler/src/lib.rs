mod address_alloc;
mod asm_gen;
pub mod asm_output;
mod ast;
mod directive_checker;
mod error;
mod eval;
mod istr_resolver;
mod parser;
mod types;

use std::{
    collections::{HashMap, HashSet},
    fs,
    sync::Arc,
};

use miette::{Context, IntoDiagnostic, Result};
use opcode_gen::{
    get_instruction_list,
    instructions::{AddressRegister, Instruction, Register},
};

use crate::{
    address_alloc::AllocationContext,
    asm_gen::AsmGenContext,
    ast::{MultiFileSource, NamedSourceFile},
    eval::{EvalContext, EvalSymbol, ExprValue},
    istr_resolver::gen_instruction_lookup_table,
    parser::ParseContext,
    types::{Symbol, Type},
};

pub fn parse_string(string_source: String) -> Result<AsmGenContext> {
    let file_path = "string".to_string();
    let source = MultiFileSource::new(vec![NamedSourceFile::new(string_source.clone(), file_path)]);

    parse_source(&string_source, source)
}

pub fn parse_file(file_path_str: &str) -> Result<AsmGenContext> {
    let file_path = file_path_str.to_string();
    let file = fs::read_to_string(file_path.clone())
        .into_diagnostic()
        .wrap_err("Failed reading file to parse")?;

    let source = MultiFileSource::new(vec![NamedSourceFile::new(file.clone(), file_path)]);
    parse_source(&file, source)
}

fn parse_source(source_str: &str, mut source: MultiFileSource) -> Result<AsmGenContext> {
    let mut parse_ctx = ParseContext::new(&mut source);

    let mut program = parser::parse_source(source_str, &mut parse_ctx)
        .map_err(|error| {
            // And this code provides the source code for inner error
            error.with_source_code(source.clone())
        })
        .wrap_err("Parsing file failed.")?;

    // println!("initial: {:#?}", program);

    let mut global_symbols = types::TypecheckContext::new();

    // add global symbols reserved for register names and the like

    for reg in Register::iterator() {
        global_symbols.push_global(Symbol {
            name: reg.name().to_string(),
            ty: Type::Register,
            span: None,
        })?;
    }

    for reg in AddressRegister::iterator() {
        global_symbols.push_global(Symbol {
            name: reg.name().to_string(),
            ty: Type::AddressRegister,
            span: None,
        })?;
    }

    // println!("initial: {:#?}", program);
    types::typecheck(&mut program, &mut global_symbols)
        .map_err(|error| error.with_source_code(source.clone()))
        .wrap_err("Typechecking failed.")?;

    let mut directives = HashSet::new();
    directives.insert("address".to_string());
    directives.insert("data".to_string());
    directives.insert("data_file".to_string());

    directive_checker::check_directives(&mut program, &directives)?;

    // first eval stage, parts of the program will be unknown since labels don't have values yet
    let mut valued_symbols = EvalContext::new(true);

    for reg in Register::iterator() {
        valued_symbols.push_global(EvalSymbol {
            name: reg.name().to_string(),
            ty: Type::Register,
            value: ExprValue::Register(*reg),
            span: None,
        })?;
    }

    for reg in AddressRegister::iterator() {
        valued_symbols.push_global(EvalSymbol {
            name: reg.name().to_string(),
            ty: Type::AddressRegister,
            value: ExprValue::AddressRegister(*reg),
            span: None,
        })?;
    }

    // println!("before macro eval: {:#?}", program);
    eval::eval_program(&mut program, &mut valued_symbols)
        .map_err(|error| error.with_source_code(source.clone()))
        .wrap_err("Failed to evaluate program")?;
    // println!("after macro eval: {:#?}", program);

    let all_istrs: Vec<Arc<Instruction>> =
        get_instruction_list().into_iter().map(Arc::new).collect();

    let istr_lookup = gen_instruction_lookup_table(&all_istrs)
        .wrap_err("Failed generating instruction lookup table")?;

    istr_resolver::resolve_instructions(&mut program, &istr_lookup)
        .map_err(|error| error.with_source_code(source.clone()))
        .wrap_err("Failed to resolve instructions")?;
    // println!("after instructions: {:#?}", program);

    address_alloc::allocate_adresses(&mut program, &mut AllocationContext::new())
        .map_err(|error| error.with_source_code(source.clone()))
        .wrap_err("Failed to allocate addresses")?;
    // println!("after addresses: {:#?}", program);

    // second eval, all values should be determined now
    let mut valued_symbols = EvalContext::new(false);

    for reg in Register::iterator() {
        valued_symbols.push_global(EvalSymbol {
            name: reg.name().to_string(),
            ty: Type::Register,
            value: ExprValue::Register(*reg),
            span: None,
        })?;
    }

    for reg in AddressRegister::iterator() {
        valued_symbols.push_global(EvalSymbol {
            name: reg.name().to_string(),
            ty: Type::AddressRegister,
            value: ExprValue::AddressRegister(*reg),
            span: None,
        })?;
    }
    // println!("{:#?}", program);

    eval::eval_program(&mut program, &mut valued_symbols)
        .map_err(|error| error.with_source_code(source.clone()))
        .wrap_err("Failed to evaluate program")?;
    // println!("after eval: {:#?}", program);

    // println!("{:#?}", program);

    let max_addr_size = 1 << 15;

    let mut asm_context = AsmGenContext::new(max_addr_size);

    asm_gen::generate_asm(&program, &mut asm_context)
        .map_err(|error| error.with_source_code(source.clone()))?;

    asm_context.render_pretty(&source);

    // println!("{:#?}", asm_context.istr_counts);

    let mut general_counts: HashMap<String, usize> = HashMap::new();

    for (istr, count) in asm_context.istr_counts.iter() {
        // println!("{}: {count}", );
        *general_counts
            .entry(istr.istr_name().to_string())
            .or_insert(0) += count;
    }

    for (istr, count) in general_counts.iter() {
        println!("{}: {count}", istr);
    }

    // println!("{:#?}", asm_context);

    // println!("Annotated rogram:");
    // println!("{}", asm_context.format_pretty());

    Ok(asm_context)
}

pub fn asm_to_rom_addr(asm_addr: u32) -> u32 {
    opcode_gen::bit_transform(asm_addr, 0, 0)
        | opcode_gen::bit_transform(asm_addr, 1, 14)
        | opcode_gen::bit_transform(asm_addr, 2, 13)
        | opcode_gen::bit_transform(asm_addr, 3, 12)
        | opcode_gen::bit_transform(asm_addr, 4, 11)
        | opcode_gen::bit_transform(asm_addr, 5, 10)
        | opcode_gen::bit_transform(asm_addr, 6, 9)
        | opcode_gen::bit_transform(asm_addr, 7, 8)
        | opcode_gen::bit_transform(asm_addr, 8, 7)
        | opcode_gen::bit_transform(asm_addr, 9, 6)
        | opcode_gen::bit_transform(asm_addr, 10, 5)
        | opcode_gen::bit_transform(asm_addr, 11, 4)
        | opcode_gen::bit_transform(asm_addr, 12, 3)
        | opcode_gen::bit_transform(asm_addr, 13, 2)
        | opcode_gen::bit_transform(asm_addr, 14, 1)
}

pub fn rom_to_asm_addr(rom_addr: u32) -> u32 {
    opcode_gen::reverse_bit_transform(rom_addr, 0, 0)
        | opcode_gen::reverse_bit_transform(rom_addr, 1, 14)
        | opcode_gen::reverse_bit_transform(rom_addr, 2, 13)
        | opcode_gen::reverse_bit_transform(rom_addr, 3, 12)
        | opcode_gen::reverse_bit_transform(rom_addr, 4, 11)
        | opcode_gen::reverse_bit_transform(rom_addr, 5, 10)
        | opcode_gen::reverse_bit_transform(rom_addr, 6, 9)
        | opcode_gen::reverse_bit_transform(rom_addr, 7, 8)
        | opcode_gen::reverse_bit_transform(rom_addr, 8, 7)
        | opcode_gen::reverse_bit_transform(rom_addr, 9, 6)
        | opcode_gen::reverse_bit_transform(rom_addr, 10, 5)
        | opcode_gen::reverse_bit_transform(rom_addr, 11, 4)
        | opcode_gen::reverse_bit_transform(rom_addr, 12, 3)
        | opcode_gen::reverse_bit_transform(rom_addr, 13, 2)
        | opcode_gen::reverse_bit_transform(rom_addr, 14, 1)
}

// converts assembly contents into new container with the rom hardware pinouts
pub fn asm_to_rom_pinouts(asm: &[u8]) -> Vec<u8> {
    let rom_size: u32 = 1 << 17;
    let mut res = vec![0; rom_size as usize];

    for i in 1..rom_size {
        let asm_addr = rom_to_asm_addr(i);
        res[i as usize] = asm[asm_addr as usize];
    }

    res
}

// converts an image with the rom hardware pinouts into the normal asm
pub fn rom_to_asm_pinouts(rom_image: &[u8]) -> Vec<u8> {
    let rom_size: u32 = 1 << 17;
    let mut res = vec![0; rom_size as usize];

    for i in 1..rom_size {
        let rom_addr = asm_to_rom_addr(i);
        res[i as usize] = rom_image[rom_addr as usize];
    }

    res
}
