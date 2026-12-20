//! The function that makes the machine code of each builtin. Only programs that make builtins have these. C++ knows them from
//! `src/builtins/builtin-generators.h`.
use crate::builtin_definitions::*;
use crate::src::builtins::builtins::{Builtin, Generate};
use crate::src::codegen::x64::macro_assembler_x64::MacroAssembler;
use crate::src::compiler::code_assembler::CodeAssemblerState;

enum Generator {
    /// It builds a graph.
    CodeAssembler(unsafe fn(*mut CodeAssemblerState)),
    /// It writes instructions.
    MacroAssembler(unsafe fn(*mut MacroAssembler)),
    /// It needs none: C++ code, which V8 calls through an adaptor, and the bytecode handlers, which have one function for all.
    None,
}

macro_rules! generator {
    (CPP $name:ident) => {
        Generator::None
    };
    (BCH $name:ident) => {
        Generator::None
    };
    (ASM $name:ident) => {
        Generator::MacroAssembler(Generate::$name)
    };
    ($kind:ident $name:ident) => {
        Generator::CodeAssembler(Generate::$name)
    };
}

macro_rules! generators {
    ($($kind:ident($name:ident $($rest:tt)*))*) => {
        static GENERATORS: [Generator; COUNT as usize] = [$(generator!($kind $name)),*];
    };
}
builtin_list!(generators);

pub unsafe fn ForCodeAssembler(builtin: Builtin) -> Option<unsafe fn(*mut CodeAssemblerState)> {
    match GENERATORS[builtin as usize] {
        Generator::CodeAssembler(it) => Some(it),
        _ => unreachable!(),
    }
}

pub unsafe fn ForMacroAssembler(builtin: Builtin) -> Option<unsafe fn(*mut MacroAssembler)> {
    match GENERATORS[builtin as usize] {
        Generator::MacroAssembler(it) => Some(it),
        _ => unreachable!(),
    }
}
