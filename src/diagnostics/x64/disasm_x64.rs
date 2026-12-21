// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/diagnostics/x64/disasm-x64.cc

use crate::builtin::__va_list_tag;
use crate::lib::array::array;
use crate::lib::span::span;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::IOFILE;
use crate::src::base::lazy_instance::LeakyObject;
use crate::src::base::logging::{fatal, unreachable};
use crate::src::base::memory::read_unaligned_value;
use crate::src::base::strings::{snprintf, vsnprintf};
use crate::src::base::vector::{Vector, vector_of_array};
use crate::src::codegen::x64::assembler_x64::{Assembler, AssemblerTupleType, VexW};
use crate::src::codegen::x64::register_x64::ROOT_REGISTER;
use crate::src::diagnostics::disasm::{Disassembler, NameConverter, UnimplementedOpcodeAction};
use rt::{Place as _, Ptr, Text as _};

pub type OperandType = u32;
pub const UNSET_OP_ORDER: OperandType = 0;
/// Operand size decides between 16, 32 and 64 bit operands.
/// Register destination, operand source.
pub const REG_OPER_OP_ORDER: OperandType = 1;
/// Operand destination, register source.
pub const OPER_REG_OP_ORDER: OperandType = 2;
/// Fixed 8-bit operands.
pub const BYTE_SIZE_OPERAND_FLAG: OperandType = 4;
pub const BYTE_REG_OPER_OP_ORDER: OperandType = REG_OPER_OP_ORDER | BYTE_SIZE_OPERAND_FLAG;
pub const BYTE_OPER_REG_OP_ORDER: OperandType = OPER_REG_OP_ORDER | BYTE_SIZE_OPERAND_FLAG;
/// XMM registers/operands can be mixed with normal operands.
pub const OPER_XMMREG_OP_ORDER: OperandType = BYTE_OPER_REG_OP_ORDER + 1;
pub const XMMREG_OPER_OP_ORDER: OperandType = OPER_XMMREG_OP_ORDER + 1;
pub const XMMREG_XMMOPER_OP_ORDER: OperandType = XMMREG_OPER_OP_ORDER + 1;
pub const XMMOPER_XMMREG_OP_ORDER: OperandType = XMMREG_XMMOPER_OP_ORDER + 1;

/// ------------------------------------------------------------------
/// Tables
/// ------------------------------------------------------------------
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ByteMnemonic {
    /// -1 terminates, otherwise must be in range (0..255)
    pub b: i32,
    pub op_order: OperandType,
    pub mnem: Ptr<i8>,
}

pub static TWO_OPERANDS_INSTR: rt::Const<[ByteMnemonic; 43]> = rt::Const::new([
    ByteMnemonic { b: 0, op_order: BYTE_OPER_REG_OP_ORDER, mnem: Ptr::new(c"add".as_ptr()) },
    ByteMnemonic { b: 1, op_order: OPER_REG_OP_ORDER, mnem: Ptr::new(c"add".as_ptr()) },
    ByteMnemonic { b: 2, op_order: BYTE_REG_OPER_OP_ORDER, mnem: Ptr::new(c"add".as_ptr()) },
    ByteMnemonic { b: 3, op_order: REG_OPER_OP_ORDER, mnem: Ptr::new(c"add".as_ptr()) },
    ByteMnemonic { b: 8, op_order: BYTE_OPER_REG_OP_ORDER, mnem: Ptr::new(c"or".as_ptr()) },
    ByteMnemonic { b: 9, op_order: OPER_REG_OP_ORDER, mnem: Ptr::new(c"or".as_ptr()) },
    ByteMnemonic { b: 0x0A, op_order: BYTE_REG_OPER_OP_ORDER, mnem: Ptr::new(c"or".as_ptr()) },
    ByteMnemonic { b: 0x0B, op_order: REG_OPER_OP_ORDER, mnem: Ptr::new(c"or".as_ptr()) },
    ByteMnemonic { b: 0x10, op_order: BYTE_OPER_REG_OP_ORDER, mnem: Ptr::new(c"adc".as_ptr()) },
    ByteMnemonic { b: 0x11, op_order: OPER_REG_OP_ORDER, mnem: Ptr::new(c"adc".as_ptr()) },
    ByteMnemonic { b: 0x12, op_order: BYTE_REG_OPER_OP_ORDER, mnem: Ptr::new(c"adc".as_ptr()) },
    ByteMnemonic { b: 0x13, op_order: REG_OPER_OP_ORDER, mnem: Ptr::new(c"adc".as_ptr()) },
    ByteMnemonic { b: 0x18, op_order: BYTE_OPER_REG_OP_ORDER, mnem: Ptr::new(c"sbb".as_ptr()) },
    ByteMnemonic { b: 0x19, op_order: OPER_REG_OP_ORDER, mnem: Ptr::new(c"sbb".as_ptr()) },
    ByteMnemonic { b: 0x1A, op_order: BYTE_REG_OPER_OP_ORDER, mnem: Ptr::new(c"sbb".as_ptr()) },
    ByteMnemonic { b: 0x1B, op_order: REG_OPER_OP_ORDER, mnem: Ptr::new(c"sbb".as_ptr()) },
    ByteMnemonic { b: 0x20, op_order: BYTE_OPER_REG_OP_ORDER, mnem: Ptr::new(c"and".as_ptr()) },
    ByteMnemonic { b: 0x21, op_order: OPER_REG_OP_ORDER, mnem: Ptr::new(c"and".as_ptr()) },
    ByteMnemonic { b: 0x22, op_order: BYTE_REG_OPER_OP_ORDER, mnem: Ptr::new(c"and".as_ptr()) },
    ByteMnemonic { b: 0x23, op_order: REG_OPER_OP_ORDER, mnem: Ptr::new(c"and".as_ptr()) },
    ByteMnemonic { b: 0x28, op_order: BYTE_OPER_REG_OP_ORDER, mnem: Ptr::new(c"sub".as_ptr()) },
    ByteMnemonic { b: 0x29, op_order: OPER_REG_OP_ORDER, mnem: Ptr::new(c"sub".as_ptr()) },
    ByteMnemonic { b: 0x2A, op_order: BYTE_REG_OPER_OP_ORDER, mnem: Ptr::new(c"sub".as_ptr()) },
    ByteMnemonic { b: 0x2B, op_order: REG_OPER_OP_ORDER, mnem: Ptr::new(c"sub".as_ptr()) },
    ByteMnemonic { b: 0x30, op_order: BYTE_OPER_REG_OP_ORDER, mnem: Ptr::new(c"xor".as_ptr()) },
    ByteMnemonic { b: 0x31, op_order: OPER_REG_OP_ORDER, mnem: Ptr::new(c"xor".as_ptr()) },
    ByteMnemonic { b: 0x32, op_order: BYTE_REG_OPER_OP_ORDER, mnem: Ptr::new(c"xor".as_ptr()) },
    ByteMnemonic { b: 0x33, op_order: REG_OPER_OP_ORDER, mnem: Ptr::new(c"xor".as_ptr()) },
    ByteMnemonic { b: 0x38, op_order: BYTE_OPER_REG_OP_ORDER, mnem: Ptr::new(c"cmp".as_ptr()) },
    ByteMnemonic { b: 0x39, op_order: OPER_REG_OP_ORDER, mnem: Ptr::new(c"cmp".as_ptr()) },
    ByteMnemonic { b: 0x3A, op_order: BYTE_REG_OPER_OP_ORDER, mnem: Ptr::new(c"cmp".as_ptr()) },
    ByteMnemonic { b: 0x3B, op_order: REG_OPER_OP_ORDER, mnem: Ptr::new(c"cmp".as_ptr()) },
    ByteMnemonic { b: 0x63, op_order: REG_OPER_OP_ORDER, mnem: Ptr::new(c"movsxl".as_ptr()) },
    ByteMnemonic { b: 0x84, op_order: BYTE_REG_OPER_OP_ORDER, mnem: Ptr::new(c"test".as_ptr()) },
    ByteMnemonic { b: 0x85, op_order: REG_OPER_OP_ORDER, mnem: Ptr::new(c"test".as_ptr()) },
    ByteMnemonic { b: 0x86, op_order: BYTE_REG_OPER_OP_ORDER, mnem: Ptr::new(c"xchg".as_ptr()) },
    ByteMnemonic { b: 0x87, op_order: REG_OPER_OP_ORDER, mnem: Ptr::new(c"xchg".as_ptr()) },
    ByteMnemonic { b: 0x88, op_order: BYTE_OPER_REG_OP_ORDER, mnem: Ptr::new(c"mov".as_ptr()) },
    ByteMnemonic { b: 0x89, op_order: OPER_REG_OP_ORDER, mnem: Ptr::new(c"mov".as_ptr()) },
    ByteMnemonic { b: 0x8A, op_order: BYTE_REG_OPER_OP_ORDER, mnem: Ptr::new(c"mov".as_ptr()) },
    ByteMnemonic { b: 0x8B, op_order: REG_OPER_OP_ORDER, mnem: Ptr::new(c"mov".as_ptr()) },
    ByteMnemonic { b: 0x8D, op_order: REG_OPER_OP_ORDER, mnem: Ptr::new(c"lea".as_ptr()) },
    ByteMnemonic { b: -1, op_order: UNSET_OP_ORDER, mnem: Ptr::new(rt::EMPTY.as_ptr()) },
]);

pub static ZERO_OPERANDS_INSTR: rt::Const<[ByteMnemonic; 18]> = rt::Const::new([
    ByteMnemonic { b: 0xC3, op_order: UNSET_OP_ORDER, mnem: Ptr::new(c"ret".as_ptr()) },
    ByteMnemonic { b: 0xC9, op_order: UNSET_OP_ORDER, mnem: Ptr::new(c"leave".as_ptr()) },
    ByteMnemonic { b: 0xF4, op_order: UNSET_OP_ORDER, mnem: Ptr::new(c"hlt".as_ptr()) },
    ByteMnemonic { b: 0xFC, op_order: UNSET_OP_ORDER, mnem: Ptr::new(c"cld".as_ptr()) },
    ByteMnemonic { b: 0xCC, op_order: UNSET_OP_ORDER, mnem: Ptr::new(c"int3".as_ptr()) },
    ByteMnemonic { b: 0x60, op_order: UNSET_OP_ORDER, mnem: Ptr::new(c"pushad".as_ptr()) },
    ByteMnemonic { b: 0x61, op_order: UNSET_OP_ORDER, mnem: Ptr::new(c"popad".as_ptr()) },
    ByteMnemonic { b: 0x9C, op_order: UNSET_OP_ORDER, mnem: Ptr::new(c"pushfd".as_ptr()) },
    ByteMnemonic { b: 0x9D, op_order: UNSET_OP_ORDER, mnem: Ptr::new(c"popfd".as_ptr()) },
    ByteMnemonic { b: 0x9E, op_order: UNSET_OP_ORDER, mnem: Ptr::new(c"sahf".as_ptr()) },
    ByteMnemonic { b: 0x99, op_order: UNSET_OP_ORDER, mnem: Ptr::new(c"cdq".as_ptr()) },
    ByteMnemonic { b: 0x9B, op_order: UNSET_OP_ORDER, mnem: Ptr::new(c"fwait".as_ptr()) },
    ByteMnemonic { b: 0xAB, op_order: UNSET_OP_ORDER, mnem: Ptr::new(c"stos".as_ptr()) },
    ByteMnemonic { b: 0xA4, op_order: UNSET_OP_ORDER, mnem: Ptr::new(c"movs".as_ptr()) },
    ByteMnemonic { b: 0xA5, op_order: UNSET_OP_ORDER, mnem: Ptr::new(c"movs".as_ptr()) },
    ByteMnemonic { b: 0xA6, op_order: UNSET_OP_ORDER, mnem: Ptr::new(c"cmps".as_ptr()) },
    ByteMnemonic { b: 0xA7, op_order: UNSET_OP_ORDER, mnem: Ptr::new(c"cmps".as_ptr()) },
    ByteMnemonic { b: -1, op_order: UNSET_OP_ORDER, mnem: Ptr::new(rt::EMPTY.as_ptr()) },
]);

pub static CALL_JUMP_INSTR: rt::Const<[ByteMnemonic; 3]> = rt::Const::new([
    ByteMnemonic { b: 0xE8, op_order: UNSET_OP_ORDER, mnem: Ptr::new(c"call".as_ptr()) },
    ByteMnemonic { b: 0xE9, op_order: UNSET_OP_ORDER, mnem: Ptr::new(c"jmp".as_ptr()) },
    ByteMnemonic { b: -1, op_order: UNSET_OP_ORDER, mnem: Ptr::new(rt::EMPTY.as_ptr()) },
]);

pub static SHORT_IMMEDIATE_INSTR: rt::Const<[ByteMnemonic; 9]> = rt::Const::new([
    ByteMnemonic { b: 5, op_order: UNSET_OP_ORDER, mnem: Ptr::new(c"add".as_ptr()) },
    ByteMnemonic { b: 0x0D, op_order: UNSET_OP_ORDER, mnem: Ptr::new(c"or".as_ptr()) },
    ByteMnemonic { b: 0x15, op_order: UNSET_OP_ORDER, mnem: Ptr::new(c"adc".as_ptr()) },
    ByteMnemonic { b: 0x1D, op_order: UNSET_OP_ORDER, mnem: Ptr::new(c"sbb".as_ptr()) },
    ByteMnemonic { b: 0x25, op_order: UNSET_OP_ORDER, mnem: Ptr::new(c"and".as_ptr()) },
    ByteMnemonic { b: 0x2D, op_order: UNSET_OP_ORDER, mnem: Ptr::new(c"sub".as_ptr()) },
    ByteMnemonic { b: 0x35, op_order: UNSET_OP_ORDER, mnem: Ptr::new(c"xor".as_ptr()) },
    ByteMnemonic { b: 0x3D, op_order: UNSET_OP_ORDER, mnem: Ptr::new(c"cmp".as_ptr()) },
    ByteMnemonic { b: -1, op_order: UNSET_OP_ORDER, mnem: Ptr::new(rt::EMPTY.as_ptr()) },
]);

pub static CONDITIONAL_CODE_SUFFIX: rt::Const<[Ptr<i8>; 16]> = rt::Const::new([
    Ptr::new(c"o".as_ptr()),
    Ptr::new(c"no".as_ptr()),
    Ptr::new(c"c".as_ptr()),
    Ptr::new(c"nc".as_ptr()),
    Ptr::new(c"z".as_ptr()),
    Ptr::new(c"nz".as_ptr()),
    Ptr::new(c"na".as_ptr()),
    Ptr::new(c"a".as_ptr()),
    Ptr::new(c"s".as_ptr()),
    Ptr::new(c"ns".as_ptr()),
    Ptr::new(c"pe".as_ptr()),
    Ptr::new(c"po".as_ptr()),
    Ptr::new(c"l".as_ptr()),
    Ptr::new(c"ge".as_ptr()),
    Ptr::new(c"le".as_ptr()),
    Ptr::new(c"g".as_ptr()),
]);

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum InstructionType {
    NO_INSTR,
    ZERO_OPERANDS_INSTR,
    TWO_OPERANDS_INSTR,
    JUMP_CONDITIONAL_SHORT_INSTR,
    REGISTER_INSTR,
    /// Has implicit 64-bit operand size.
    PUSHPOP_INSTR,
    MOVE_REG_INSTR,
    CALL_JUMP_INSTR,
    SHORT_IMMEDIATE_INSTR,
}

pub type Prefixes = u32;
pub const ESCAPE_PREFIX: Prefixes = 0x0F;
pub const EVEX_PREFIX: Prefixes = 0x62;
pub const SEGMENT_FS_OVERRIDE_PREFIX: Prefixes = 0x64;
pub const OPERAND_SIZE_OVERRIDE_PREFIX: Prefixes = 0x66;
pub const ADDRESS_SIZE_OVERRIDE_PREFIX: Prefixes = 0x67;
pub const VEX3_PREFIX: Prefixes = 0xC4;
pub const VEX2_PREFIX: Prefixes = 0xC5;
pub const REX2_PREFIX: Prefixes = 0xD5;
pub const LOCK_PREFIX: Prefixes = 0xF0;
pub const REPNE_PREFIX: Prefixes = 0xF2;
pub const REP_PREFIX: Prefixes = 0xF3;
pub const REPEQ_PREFIX: Prefixes = REP_PREFIX;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionDesc {
    pub mnem: Ptr<i8>,
    pub type_: InstructionType,
    pub op_order: OperandType,
    /// Fixed 8-bit operation.
    pub byte_size_operation: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionTable {
    pub instructions: [InstructionDesc; 256],
}

impl InstructionTable {
    #[inline]
    pub unsafe fn get(&self, x: u8) -> Ptr<InstructionDesc> {
        self.instructions.p().cast::<InstructionDesc>().offset(x as isize)
    }

    pub unsafe fn construct(&self) {
        self.clear();
        self.init();
    }

    pub unsafe fn clear(&self) {
        for i in 0..256i32 {
            self.instructions.p().cast::<InstructionDesc>().offset(i as isize).m().mnem = c"(bad)".p();
            self.instructions.p().cast::<InstructionDesc>().offset(i as isize).m().type_ = InstructionType::NO_INSTR;
            self.instructions.p().cast::<InstructionDesc>().offset(i as isize).m().op_order = UNSET_OP_ORDER;
            self.instructions.p().cast::<InstructionDesc>().offset(i as isize).m().byte_size_operation = false;
        }
    }

    pub unsafe fn init(&self) {
        self.copy_table(TWO_OPERANDS_INSTR.p().cast(), InstructionType::TWO_OPERANDS_INSTR);
        self.copy_table(ZERO_OPERANDS_INSTR.p().cast(), InstructionType::ZERO_OPERANDS_INSTR);
        self.copy_table(CALL_JUMP_INSTR.p().cast(), InstructionType::CALL_JUMP_INSTR);
        self.copy_table(SHORT_IMMEDIATE_INSTR.p().cast(), InstructionType::SHORT_IMMEDIATE_INSTR);
        self.add_jump_conditional_short();
        self.set_table_range(InstructionType::PUSHPOP_INSTR, 0x50, 0x57, false, c"push".p());
        self.set_table_range(InstructionType::PUSHPOP_INSTR, 0x58, 0x5F, false, c"pop".p());
        self.set_table_range(InstructionType::MOVE_REG_INSTR, 0xB8, 0xBF, false, c"mov".p());
    }

    pub unsafe fn copy_table(&self, bm: Ptr<ByteMnemonic>, type_: InstructionType) {
        let mut i: i32 = 0;
        while bm.offset(i as isize).b >= 0 {
            let id = self.instructions.p().cast::<InstructionDesc>().offset(bm.offset(i as isize).b as isize);
            id.m().mnem = bm.offset(i as isize).mnem;
            let op_order = bm.offset(i as isize).op_order;
            id.m().op_order = op_order & !BYTE_SIZE_OPERAND_FLAG;
            rt::dcheck!(matches!(id.type_, InstructionType::NO_INSTR)); // Information not already entered
            id.m().type_ = type_;
            id.m().byte_size_operation = (op_order & BYTE_SIZE_OPERAND_FLAG) != 0;
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn set_table_range(&self, type_: InstructionType, start: u8, end: u8, byte_size: bool, mnem: Ptr<i8>) {
        let mut b = start;
        while b <= end {
            let id = self.instructions.p().cast::<InstructionDesc>().offset(b as isize);
            rt::dcheck!(matches!(id.type_, InstructionType::NO_INSTR)); // Information not already entered
            id.m().mnem = mnem;
            id.m().type_ = type_;
            id.m().byte_size_operation = byte_size;
            b = b.wrapping_add(1);
        }
    }

    pub unsafe fn add_jump_conditional_short(&self) {
        let mut b: u8 = 0x70;
        while b <= 0x7F {
            let id = self.instructions.p().cast::<InstructionDesc>().offset(b as isize);
            rt::dcheck!(matches!(id.type_, InstructionType::NO_INSTR)); // Information not already entered
            id.m().mnem = Ptr::null(); // Computed depending on condition code.
            id.m().type_ = InstructionType::JUMP_CONDITIONAL_SHORT_INSTR;
            b += 1;
        }
    }
}

pub unsafe fn get_instruction_table() -> Ptr<InstructionTable> {
    if GET_INSTRUCTION_TABLE_OBJECT_GUARD.begin() {
        GET_INSTRUCTION_TABLE_OBJECT.p().construct_instruction_table();
        GET_INSTRUCTION_TABLE_OBJECT_GUARD.end();
    }
    GET_INSTRUCTION_TABLE_OBJECT.p().get()
}

pub static GET_INSTRUCTION_TABLE_OBJECT: rt::Global<LeakyObject<InstructionTable>> = rt::Global::zeroed();

pub static GET_INSTRUCTION_TABLE_OBJECT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static CMOV_INSTRUCTIONS: rt::Const<[InstructionDesc; 16]> = rt::Const::new([
    InstructionDesc {
        mnem: Ptr::new(c"cmovo".as_ptr()),
        type_: InstructionType::TWO_OPERANDS_INSTR,
        op_order: REG_OPER_OP_ORDER,
        byte_size_operation: false,
    },
    InstructionDesc {
        mnem: Ptr::new(c"cmovno".as_ptr()),
        type_: InstructionType::TWO_OPERANDS_INSTR,
        op_order: REG_OPER_OP_ORDER,
        byte_size_operation: false,
    },
    InstructionDesc {
        mnem: Ptr::new(c"cmovc".as_ptr()),
        type_: InstructionType::TWO_OPERANDS_INSTR,
        op_order: REG_OPER_OP_ORDER,
        byte_size_operation: false,
    },
    InstructionDesc {
        mnem: Ptr::new(c"cmovnc".as_ptr()),
        type_: InstructionType::TWO_OPERANDS_INSTR,
        op_order: REG_OPER_OP_ORDER,
        byte_size_operation: false,
    },
    InstructionDesc {
        mnem: Ptr::new(c"cmovz".as_ptr()),
        type_: InstructionType::TWO_OPERANDS_INSTR,
        op_order: REG_OPER_OP_ORDER,
        byte_size_operation: false,
    },
    InstructionDesc {
        mnem: Ptr::new(c"cmovnz".as_ptr()),
        type_: InstructionType::TWO_OPERANDS_INSTR,
        op_order: REG_OPER_OP_ORDER,
        byte_size_operation: false,
    },
    InstructionDesc {
        mnem: Ptr::new(c"cmovna".as_ptr()),
        type_: InstructionType::TWO_OPERANDS_INSTR,
        op_order: REG_OPER_OP_ORDER,
        byte_size_operation: false,
    },
    InstructionDesc {
        mnem: Ptr::new(c"cmova".as_ptr()),
        type_: InstructionType::TWO_OPERANDS_INSTR,
        op_order: REG_OPER_OP_ORDER,
        byte_size_operation: false,
    },
    InstructionDesc {
        mnem: Ptr::new(c"cmovs".as_ptr()),
        type_: InstructionType::TWO_OPERANDS_INSTR,
        op_order: REG_OPER_OP_ORDER,
        byte_size_operation: false,
    },
    InstructionDesc {
        mnem: Ptr::new(c"cmovns".as_ptr()),
        type_: InstructionType::TWO_OPERANDS_INSTR,
        op_order: REG_OPER_OP_ORDER,
        byte_size_operation: false,
    },
    InstructionDesc {
        mnem: Ptr::new(c"cmovpe".as_ptr()),
        type_: InstructionType::TWO_OPERANDS_INSTR,
        op_order: REG_OPER_OP_ORDER,
        byte_size_operation: false,
    },
    InstructionDesc {
        mnem: Ptr::new(c"cmovpo".as_ptr()),
        type_: InstructionType::TWO_OPERANDS_INSTR,
        op_order: REG_OPER_OP_ORDER,
        byte_size_operation: false,
    },
    InstructionDesc {
        mnem: Ptr::new(c"cmovl".as_ptr()),
        type_: InstructionType::TWO_OPERANDS_INSTR,
        op_order: REG_OPER_OP_ORDER,
        byte_size_operation: false,
    },
    InstructionDesc {
        mnem: Ptr::new(c"cmovge".as_ptr()),
        type_: InstructionType::TWO_OPERANDS_INSTR,
        op_order: REG_OPER_OP_ORDER,
        byte_size_operation: false,
    },
    InstructionDesc {
        mnem: Ptr::new(c"cmovle".as_ptr()),
        type_: InstructionType::TWO_OPERANDS_INSTR,
        op_order: REG_OPER_OP_ORDER,
        byte_size_operation: false,
    },
    InstructionDesc {
        mnem: Ptr::new(c"cmovg".as_ptr()),
        type_: InstructionType::TWO_OPERANDS_INSTR,
        op_order: REG_OPER_OP_ORDER,
        byte_size_operation: false,
    },
]);

pub static CMP_PSEUDO_OP: rt::Const<[Ptr<i8>; 16]> = rt::Const::new([
    Ptr::new(c"eq".as_ptr()),
    Ptr::new(c"lt".as_ptr()),
    Ptr::new(c"le".as_ptr()),
    Ptr::new(c"unord".as_ptr()),
    Ptr::new(c"neq".as_ptr()),
    Ptr::new(c"nlt".as_ptr()),
    Ptr::new(c"nle".as_ptr()),
    Ptr::new(c"ord".as_ptr()),
    Ptr::new(c"eq_uq".as_ptr()),
    Ptr::new(c"nge".as_ptr()),
    Ptr::new(c"ngt".as_ptr()),
    Ptr::new(c"false".as_ptr()),
    Ptr::new(c"neq_oq".as_ptr()),
    Ptr::new(c"ge".as_ptr()),
    Ptr::new(c"gt".as_ptr()),
    Ptr::new(c"true".as_ptr()),
]);

pub unsafe fn imm8(data: Ptr<u8>) -> i8 { *data.cast::<i8>() }

pub unsafe fn imm8_u(data: Ptr<u8>) -> u8 { *data }

pub unsafe fn imm16(data: Ptr<u8>) -> i16 { read_unaligned_value(data.raw() as usize) }

pub unsafe fn imm16_u(data: Ptr<u8>) -> u16 { read_unaligned_value(data.raw() as usize) }

pub unsafe fn imm32(data: Ptr<u8>) -> i32 { read_unaligned_value(data.raw() as usize) }

pub unsafe fn imm32_u(data: Ptr<u8>) -> u32 { read_unaligned_value(data.raw() as usize) }

pub unsafe fn imm64(data: Ptr<u8>) -> isize { read_unaligned_value(data.raw() as usize) }

/// A new DisassemblerX64 object is created to disassemble each instruction.
/// The object can only disassemble a single instruction.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisassemblerX64 {
    pub converter: Ptr<NameConverter>,
    pub tmp_buffer: array<i8, 128>,
    pub tmp_buffer_pos: u32,
    pub abort_on_unimplemented: bool,
    /// Prefixes parsed.
    pub rex: u8,
    /// 0x66 or (without group 3 prefix) 0x0.
    pub operand_size: u8,
    /// 0xF2, 0xF3, or (without group 1 prefix) 0.
    pub group_1_prefix: u8,
    /// 0x64 or (without group 2 prefix) 0.
    pub segment_prefix: u8,
    /// 0x67 or (without group 4 prefix) 0.
    pub address_size_prefix: u8,
    /// 0xC4 or 0xC5.
    pub vex_byte0: u8,
    pub vex_byte1: u8,
    /// only for 3 bytes vex prefix.
    pub vex_byte2: u8,
    /// 0x62 if EVEX prefix.
    pub evex_byte0: u8,
    pub evex_byte1: u8,
    pub evex_byte2: u8,
    pub evex_byte3: u8,
    /// 0xD5 if REX2 prefix.
    pub rex2_byte0: u8,
    pub rex2_byte1: u8,
    /// Byte size operand override.
    pub byte_size_operand: bool,
    pub hit_unimplemented_opcode: bool,
    pub instruction_table: Ptr<InstructionTable>,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DisassemblerX64OperandSize {
    OPERAND_BYTE_SIZE = 0,
    OPERAND_WORD_SIZE = 1,
    OPERAND_DOUBLEWORD_SIZE = 2,
    OPERAND_QUADWORD_SIZE = 3,
}

impl DisassemblerX64 {
    #[inline]
    pub unsafe fn construct(&self, converter: Ptr<NameConverter>, unimplemented_action: UnimplementedOpcodeAction) {
        self.m().converter = converter;
        self.m().tmp_buffer_pos = 0;
        self.m().abort_on_unimplemented =
            matches!(unimplemented_action, UnimplementedOpcodeAction::AbortOnUnimplementedOpcode);
        self.m().rex = 0;
        self.m().operand_size = 0;
        self.m().group_1_prefix = 0;
        self.m().segment_prefix = 0;
        self.m().address_size_prefix = 0;
        self.m().vex_byte0 = 0;
        self.m().vex_byte1 = 0;
        self.m().vex_byte2 = 0;
        self.m().evex_byte0 = 0;
        self.m().evex_byte1 = 0;
        self.m().evex_byte2 = 0;
        self.m().evex_byte3 = 0;
        self.m().rex2_byte0 = 0;
        self.m().rex2_byte1 = 0;
        self.m().byte_size_operand = false;
        self.m().hit_unimplemented_opcode = false;
        self.m().instruction_table = get_instruction_table();
        *self.tmp_buffer.index_mut(0).m() = 0;
    }

    #[inline]
    pub unsafe fn hit_unimplemented_opcode(&self) -> bool { self.hit_unimplemented_opcode }

    #[inline]
    pub unsafe fn set_rex(&self, rex: u8) {
        rt::dcheck!(0x40 == (rex & 0xF0));
        self.m().rex = rex;
    }

    #[inline]
    pub unsafe fn rex_b(&self) -> bool { (self.rex & 1) != 0 }

    /// Actual number of base register given the low bits and the rex.b state.
    #[inline]
    pub unsafe fn base_reg(&self, low_bits: i32) -> i32 { low_bits | (((self.rex & 1) as i32) << 3) }

    #[inline]
    pub unsafe fn rex_x(&self) -> bool { (self.rex & 2) != 0 }

    #[inline]
    pub unsafe fn rex_r(&self) -> bool { (self.rex & 4) != 0 }

    #[inline]
    pub unsafe fn rex_w(&self) -> bool { (self.rex & 8) != 0 }

    #[inline]
    pub unsafe fn vex_w(&self) -> bool {
        rt::dcheck!(self.vex_byte0 as i32 == VEX3_PREFIX as i32 || self.vex_byte0 as i32 == VEX2_PREFIX as i32);
        if self.vex_byte0 as i32 == VEX3_PREFIX as i32 { (self.vex_byte2 & 0x80) != 0 } else { false }
    }

    #[inline]
    pub unsafe fn vex_256(&self) -> bool {
        rt::dcheck!(self.vex_byte0 as i32 == VEX3_PREFIX as i32 || self.vex_byte0 as i32 == VEX2_PREFIX as i32);
        let checked: u8 = if self.vex_byte0 as i32 == VEX3_PREFIX as i32 { self.vex_byte2 } else { self.vex_byte1 };
        (checked & 4) != 0
    }

    #[inline]
    pub unsafe fn vex_none(&self) -> bool {
        rt::dcheck!(self.vex_byte0 as i32 == VEX3_PREFIX as i32 || self.vex_byte0 as i32 == VEX2_PREFIX as i32);
        let checked: u8 = if self.vex_byte0 as i32 == VEX3_PREFIX as i32 { self.vex_byte2 } else { self.vex_byte1 };
        (checked & 3) == 0
    }

    #[inline]
    pub unsafe fn vex_66(&self) -> bool {
        rt::dcheck!(self.vex_byte0 as i32 == VEX3_PREFIX as i32 || self.vex_byte0 as i32 == VEX2_PREFIX as i32);
        let checked: u8 = if self.vex_byte0 as i32 == VEX3_PREFIX as i32 { self.vex_byte2 } else { self.vex_byte1 };
        (checked & 3) == 1
    }

    #[inline]
    pub unsafe fn vex_f3(&self) -> bool {
        rt::dcheck!(self.vex_byte0 as i32 == VEX3_PREFIX as i32 || self.vex_byte0 as i32 == VEX2_PREFIX as i32);
        let checked: u8 = if self.vex_byte0 as i32 == VEX3_PREFIX as i32 { self.vex_byte2 } else { self.vex_byte1 };
        (checked & 3) == 2
    }

    #[inline]
    pub unsafe fn vex_f2(&self) -> bool {
        rt::dcheck!(self.vex_byte0 as i32 == VEX3_PREFIX as i32 || self.vex_byte0 as i32 == VEX2_PREFIX as i32);
        let checked: u8 = if self.vex_byte0 as i32 == VEX3_PREFIX as i32 { self.vex_byte2 } else { self.vex_byte1 };
        (checked & 3) == 3
    }

    #[inline]
    pub unsafe fn vex_0f(&self) -> bool {
        if self.vex_byte0 as i32 == VEX2_PREFIX as i32 {
            return true;
        }
        (self.vex_byte1 & 3) == 1
    }

    #[inline]
    pub unsafe fn vex_0f38(&self) -> bool {
        if self.vex_byte0 as i32 == VEX2_PREFIX as i32 {
            return false;
        }
        (self.vex_byte1 & 3) == 2
    }

    #[inline]
    pub unsafe fn vex_0f3a(&self) -> bool {
        if self.vex_byte0 as i32 == VEX2_PREFIX as i32 {
            return false;
        }
        (self.vex_byte1 & 3) == 3
    }

    #[inline]
    pub unsafe fn vex_vreg(&self) -> i32 {
        rt::dcheck!(self.vex_byte0 as i32 == VEX3_PREFIX as i32 || self.vex_byte0 as i32 == VEX2_PREFIX as i32);
        let checked: u8 = if self.vex_byte0 as i32 == VEX3_PREFIX as i32 { self.vex_byte2 } else { self.vex_byte1 };
        !(checked as i32 >> 3) & 0xF
    }

    /// EVEX helpers.
    #[inline]
    pub unsafe fn is_evex(&self) -> bool { self.evex_byte0 as i32 == EVEX_PREFIX as i32 }

    #[inline]
    pub unsafe fn evex_map1(&self) -> bool { (self.evex_byte1 & 7) == 1 }

    #[inline]
    pub unsafe fn evex_map2(&self) -> bool { (self.evex_byte1 & 7) == 2 }

    #[inline]
    pub unsafe fn evex_map3(&self) -> bool { (self.evex_byte1 & 7) == 3 }

    #[inline]
    pub unsafe fn evex_map4(&self) -> bool { (self.evex_byte1 & 7) == 4 }

    #[inline]
    pub unsafe fn evex_map5(&self) -> bool { (self.evex_byte1 & 7) == 5 }

    #[inline]
    pub unsafe fn evex_map6(&self) -> bool { (self.evex_byte1 & 7) == 6 }

    #[inline]
    pub unsafe fn evex_w(&self) -> bool { (self.evex_byte2 & 0x80) != 0 }

    #[inline]
    pub unsafe fn evex_pp(&self) -> i32 { (self.evex_byte2 & 3) as i32 }

    #[inline]
    pub unsafe fn evex_pp_none(&self) -> bool { self.evex_pp() == 0 }

    #[inline]
    pub unsafe fn evex_pp_66(&self) -> bool { self.evex_pp() == 1 }

    #[inline]
    pub unsafe fn evex_pp_f3(&self) -> bool { self.evex_pp() == 2 }

    #[inline]
    pub unsafe fn evex_pp_f2(&self) -> bool { self.evex_pp() == 3 }

    #[inline]
    pub unsafe fn evex_vvvv(&self) -> i32 { (!(self.evex_byte2 as i32) >> 3) & 0xF }

    /// Vector length in bytes decoded from EVEX.L'L (evex_byte3 bits 6:5):
    /// 0b00 = 16 (xmm), 0b01 = 32 (ymm), 0b10 = 64 (zmm). 0b11 is reserved (when
    /// EVEX.b selects embedded rounding the whole L'L field instead encodes the
    /// rounding mode); embedded rounding is not decoded here, so fall back to
    /// 128-bit for the reserved value.
    #[inline]
    pub unsafe fn evex_vector_length(&self) -> i32 {
        rt::dcheck!(self.is_evex());
        match (self.evex_byte3 as i32 >> 5) & 3 {
            1 => 32,
            2 => 64,
            _ => {
                // 0b00, and the reserved 0b11 fallback.
                16
            }
        }
    }

    #[inline]
    pub unsafe fn evex_nd(&self) -> bool { (self.evex_byte3 & 0x10) != 0 }

    #[inline]
    pub unsafe fn evex_scc(&self) -> i32 { (self.evex_byte3 & 0x0F) as i32 }

    #[inline]
    pub unsafe fn evex_v4(&self) -> i32 { if (self.evex_byte3 & 8) != 0 { 0 } else { 16 } }

    #[inline]
    pub unsafe fn evex_ndd_reg(&self) -> i32 { self.evex_vvvv() | self.evex_v4() }

    #[inline]
    // DCHECK_EQ(evex_byte0, EVEX_PREFIX);
    pub unsafe fn evex_aaa(&self) -> i32 { (self.evex_byte3 & 7) as i32 }

    /// true: zeroing ({z}); false: merging.
    #[inline]
    // DCHECK_EQ(evex_byte0, EVEX_PREFIX);
    pub unsafe fn evex_z(&self) -> bool { (self.evex_byte3 & 0x80) != 0 }

    #[inline]
    pub unsafe fn evex_reg(&self, modrm_regop: i32) -> i32 {
        let r3: i32 = if (self.evex_byte1 & 0x80) != 0 { 0 } else { 8 };
        let r4: i32 = if (self.evex_byte1 & 0x10) != 0 { 0 } else { 16 };
        (modrm_regop & 7) | r3 | r4
    }

    /// ModRM.rm register number for an APX legacy-integer (map 4) instruction:
    /// the high bits are EVEX.B3 (byte1 bit 5) and EVEX.B4 (byte1 bit 3). This is
    /// the GPR convention; AVX10/AVX-512 vector operands instead extend rm with
    /// EVEX.X (byte1 bit 6) and are decoded by get_modrm.
    #[inline]
    pub unsafe fn evex_rm_gpr(&self, modrm_rm: i32) -> i32 {
        let b3: i32 = if (self.evex_byte1 & 0x20) != 0 { 0 } else { 8 };
        let b4: i32 = if (self.evex_byte1 & 8) != 0 { 16 } else { 0 };
        (modrm_rm & 7) | b3 | b4
    }

    #[inline]
    pub unsafe fn evex_operand_size(&self) -> DisassemblerX64OperandSize {
        if self.evex_pp_66() {
            return DisassemblerX64OperandSize::OPERAND_WORD_SIZE;
        }
        if self.evex_w() {
            return DisassemblerX64OperandSize::OPERAND_QUADWORD_SIZE;
        }
        DisassemblerX64OperandSize::OPERAND_DOUBLEWORD_SIZE
    }

    #[inline]
    pub unsafe fn evex_operand_size_code(&self) -> i8 { *c"bwlq".p().offset(self.evex_operand_size() as isize) }

    /// REX2 helpers.
    #[inline]
    pub unsafe fn is_rex2(&self) -> bool { self.rex2_byte0 as i32 == REX2_PREFIX as i32 }

    #[inline]
    pub unsafe fn rex2_m(&self) -> bool { (self.rex2_byte1 & 0x80) != 0 }

    #[inline]
    pub unsafe fn rex2_w(&self) -> bool { (self.rex2_byte1 & 8) != 0 }

    #[inline]
    pub unsafe fn rex2_base_reg(&self, low_bits: i32) -> i32 {
        let b: i32 = if (self.rex2_byte1 & 1) != 0 { 8 } else { 0 };
        let b4: i32 = if (self.rex2_byte1 & 0x10) != 0 { 16 } else { 0 };
        low_bits | b | b4
    }

    /// Prefix/opcode-map/register accessors shared by VEX- and EVEX-encoded AVX
    /// instructions, so avx_vector_instruction can dispatch on both. For VEX these
    /// forward to the vex* helpers; for EVEX to the evex* helpers.
    #[inline]
    pub unsafe fn simd_prefix_none(&self) -> bool { if self.is_evex() { self.evex_pp_none() } else { self.vex_none() } }

    #[inline]
    pub unsafe fn simd_prefix_66(&self) -> bool { if self.is_evex() { self.evex_pp_66() } else { self.vex_66() } }

    #[inline]
    pub unsafe fn simd_prefix_f3(&self) -> bool { if self.is_evex() { self.evex_pp_f3() } else { self.vex_f3() } }

    #[inline]
    pub unsafe fn simd_prefix_f2(&self) -> bool { if self.is_evex() { self.evex_pp_f2() } else { self.vex_f2() } }

    #[inline]
    pub unsafe fn leading_0f(&self) -> bool { if self.is_evex() { self.evex_map1() } else { self.vex_0f() } }

    #[inline]
    pub unsafe fn leading_0f38(&self) -> bool { if self.is_evex() { self.evex_map2() } else { self.vex_0f38() } }

    #[inline]
    pub unsafe fn leading_0f3a(&self) -> bool { if self.is_evex() { self.evex_map3() } else { self.vex_0f3a() } }

    #[inline]
    pub unsafe fn get_vreg(&self) -> i32 {
        if self.is_evex() { self.evex_vvvv() | self.evex_v4() } else { self.vex_vreg() }
    }

    #[inline]
    pub unsafe fn vector_w(&self) -> bool { if self.is_evex() { self.evex_w() } else { self.vex_w() } }

    #[inline]
    pub unsafe fn operand_size(&self) -> DisassemblerX64OperandSize {
        if self.byte_size_operand {
            return DisassemblerX64OperandSize::OPERAND_BYTE_SIZE;
        }
        if self.rex_w() {
            return DisassemblerX64OperandSize::OPERAND_QUADWORD_SIZE;
        }
        if self.operand_size != 0 {
            return DisassemblerX64OperandSize::OPERAND_WORD_SIZE;
        }
        DisassemblerX64OperandSize::OPERAND_DOUBLEWORD_SIZE
    }

    #[inline]
    pub unsafe fn operand_size_code(&self) -> i8 { *c"bwlq".p().offset(self.operand_size() as isize) }

    #[inline]
    pub unsafe fn name_of_cpu_register(&self, reg: i32) -> Ptr<i8> { self.converter.name_of_cpu_register(reg) }

    pub unsafe fn name_of_cpu_register_plain(p0: *const Self, p1: i32) -> *const i8 {
        (*p0).name_of_cpu_register(p1).raw()
    }

    #[inline]
    pub unsafe fn name_of_byte_cpu_register(&self, reg: i32) -> Ptr<i8> {
        self.converter.name_of_byte_cpu_register(reg)
    }

    pub unsafe fn name_of_byte_cpu_register_plain(p0: *const Self, p1: i32) -> *const i8 {
        (*p0).name_of_byte_cpu_register(p1).raw()
    }

    #[inline]
    pub unsafe fn name_of_xmm_register(&self, reg: i32) -> Ptr<i8> { self.converter.name_of_xmm_register(reg) }

    pub unsafe fn name_of_xmm_register_plain(p0: *const Self, p1: i32) -> *const i8 {
        (*p0).name_of_xmm_register(p1).raw()
    }

    #[inline]
    pub unsafe fn name_of_avx_register(&self, reg: i32) -> Ptr<i8> {
        // EVEX carries the full vector length (xmm/ymm/zmm) in EVEX.L'L; VEX only
        // distinguishes 128/256-bit.
        if self.is_evex() {
            match self.evex_vector_length() {
                32 => return name_of_ymm_register(reg),
                64 => return name_of_zmm_register(reg),
                _ => return self.converter.name_of_xmm_register(reg),
            }
        }
        if self.vex_256() { name_of_ymm_register(reg) } else { self.converter.name_of_xmm_register(reg) }
    }

    pub unsafe fn name_of_avx_register_plain(p0: *const Self, p1: i32) -> *const i8 {
        (*p0).name_of_avx_register(p1).raw()
    }

    #[inline]
    // DCHECK_GE(reg, 0);
    // DCHECK_LT(reg, 8);
    pub unsafe fn name_of_k_register(&self, reg: i32) -> Ptr<i8> { *K_REGS.p().cast::<Ptr<i8>>().offset(reg as isize) }
}

pub static K_REGS: rt::Global<[Ptr<i8>; 8]> = rt::Global::new([
    Ptr::new(c"k0".as_ptr()),
    Ptr::new(c"k1".as_ptr()),
    Ptr::new(c"k2".as_ptr()),
    Ptr::new(c"k3".as_ptr()),
    Ptr::new(c"k4".as_ptr()),
    Ptr::new(c"k5".as_ptr()),
    Ptr::new(c"k6".as_ptr()),
    Ptr::new(c"k7".as_ptr()),
]);

impl DisassemblerX64 {
    /// Returns the "{k1}" / "{k1}{z}" suffix for an EVEX-masked destination, or
    /// "" when there is no opmask (aaa == 0) or the instruction is not EVEX.
    #[inline]
    pub unsafe fn evex_masking(&self) -> Ptr<i8> {
        if !self.is_evex() || self.evex_aaa() == 0 {
            return Ptr::new(rt::EMPTY.as_ptr());
        }
        *EVEX_MASKING_MASKING.p()[0]
            .p()
            .offset(if self.evex_z() { 1i32 } else { 0i32 } as isize)
            .cast::<Ptr<i8>>()
            .offset(self.evex_aaa() as isize)
    }
}

pub static EVEX_MASKING_MASKING: rt::Const<[[Ptr<i8>; 8]; 2]> = rt::Const::new([
    [
        Ptr::new(rt::EMPTY.as_ptr()),
        Ptr::new(c"{k1}".as_ptr()),
        Ptr::new(c"{k2}".as_ptr()),
        Ptr::new(c"{k3}".as_ptr()),
        Ptr::new(c"{k4}".as_ptr()),
        Ptr::new(c"{k5}".as_ptr()),
        Ptr::new(c"{k6}".as_ptr()),
        Ptr::new(c"{k7}".as_ptr()),
    ],
    [
        Ptr::new(rt::EMPTY.as_ptr()),
        Ptr::new(c"{k1}{z}".as_ptr()),
        Ptr::new(c"{k2}{z}".as_ptr()),
        Ptr::new(c"{k3}{z}".as_ptr()),
        Ptr::new(c"{k4}{z}".as_ptr()),
        Ptr::new(c"{k5}{z}".as_ptr()),
        Ptr::new(c"{k6}{z}".as_ptr()),
        Ptr::new(c"{k7}{z}".as_ptr()),
    ],
]);

impl DisassemblerX64 {
    #[inline]
    pub unsafe fn name_of_address(&self, addr: Ptr<u8>) -> Ptr<i8> { self.converter.name_of_address(addr) }

    /// Disassembler helper functions.
    #[inline]
    pub unsafe fn get_modrm(&self, data: u8, mod_: Ptr<i32>, regop: Ptr<i32>, rm: Ptr<i32>) {
        *mod_.m() = (data as i32 >> 6) & 3;
        *regop.m() = ((data & 0x38) as i32 >> 3) | if self.rex_r() { 8 } else { 0 };
        *rm.m() = (data & 7) as i32 | if self.rex_b() { 8 } else { 0 };
        if self.is_evex() && !self.evex_map4() {
            // AVX10/AVX-512 vector register extension to xmm0-31: reg gets EVEX.R'
            // and a register-direct rm gets EVEX.X (synthesized into rex_x); rex_r/
            // rex_b already supplied the low extension bit above. Map 4 is APX, which
            // uses a different rm-extension bit and re-derives its own operands in
            // apx_instruction, so it keeps the plain rex_r/rex_b decode.
            *regop.m() |= if (self.evex_byte1 & 0x10) != 0 { 0 } else { 16 }; // EVEX.R'
            if *mod_ == 3 {
                *rm.m() |= if self.rex_x() { 16 } else { 0 }; // EVEX.X (register-direct rm)
            }
        }
    }

    #[inline]
    pub unsafe fn get_sib(&self, data: u8, scale: Ptr<i32>, index: Ptr<i32>, base: Ptr<i32>) {
        *scale.m() = (data as i32 >> 6) & 3;
        *index.m() = ((data as i32 >> 3) & 7) | if self.rex_x() { 8 } else { 0 };
        *base.m() = (data & 7) as i32 | if self.rex_b() { 8 } else { 0 };
    }

    #[inline]
    pub unsafe fn unimplemented_instruction(&self) {
        self.m().hit_unimplemented_opcode = true;
        if self.abort_on_unimplemented {
            fatal!(c"'Unimplemented Instruction'");
        } else {
            self.append_to_buffer(c"'Unimplemented Instruction'".p(), rt::va!());
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn append_to_buffer(&self, format: Ptr<i8>, va_: rt::Varargs) {
        let buf = vector_of_array(self.tmp_buffer.p()).add(self.tmp_buffer_pos as usize);
        let mut args = rt::room!([__va_list_tag; 1]);
        rt::va_start(args.p().cast::<rt::VaList>(), va_);
        let result = vsnprintf(span::from_value(buf), format, args.p().cast());
        self.m().tmp_buffer_pos = self.tmp_buffer_pos.wrapping_add(result as u32);
    }

    pub unsafe fn try_append_root_relative_name(&self, offset: i32) {
        let maybe_name = self.converter.root_relative_name(offset);
        if !maybe_name.is_null() {
            self.append_to_buffer(c" (%s)".p(), rt::va!(maybe_name));
        }
    }

    pub unsafe fn print_right_operand_helper(
        &self,
        modrmp: Ptr<u8>,
        direct_register_name: rt::MemberFn,
        cd8_scale: u8,
    ) -> i32 {
        let mut mod_: i32 = 0;
        let mut regop: i32 = 0;
        let mut rm: i32 = 0;
        self.get_modrm(*modrmp, mod_.p(), regop.p(), rm.p());
        let register_name: rt::MemberFn = if mod_ == 3 {
            direct_register_name
        } else {
            rt::MemberFn::new(Self::name_of_cpu_register_plain as unsafe fn(*const Self, i32) -> *const i8)
        };
        match mod_ {
            0 => {
                if (rm & 7) == 5 {
                    self.append_to_buffer(c"[rip+0x%x]".p(), rt::va!(imm32(modrmp.add(1))));
                    5
                } else if (rm & 7) == 4 {
                    // Codes for SIB byte.
                    let sib = *modrmp.add(1);
                    let mut scale: i32 = 0;
                    let mut index: i32 = 0;
                    let mut base: i32 = 0;
                    self.get_sib(sib, scale.p(), index.p(), base.p());
                    // times_1
                    if index == 4 && (base & 7) == 4 && scale == 0 {
                        // index == rsp means no index. Only use sib byte with no index for
                        // rsp and r12 base.
                        self.append_to_buffer(c"[%s]".p(), rt::va!(self.name_of_cpu_register(base)));
                        2
                    } else if base == 5 {
                        // base == rbp means no base register (when mod == 0).
                        let disp = imm32(modrmp.add(2));
                        self.append_to_buffer(
                            c"[%s*%d%s0x%x]".p(),
                            rt::va!(
                                self.name_of_cpu_register(index),
                                1i32.wrapping_shl(scale as u32),
                                (if disp < 0 { Ptr::new(rt::literal(b"-\0")) } else { Ptr::new(rt::literal(b"+\0")) })
                                    .cast::<i8>(),
                                if disp < 0 { disp.wrapping_neg() } else { disp }
                            ),
                        );
                        6
                    } else if index != 4 && base != 5 {
                        // [base+index*scale]
                        self.append_to_buffer(
                            c"[%s+%s*%d]".p(),
                            rt::va!(
                                self.name_of_cpu_register(base),
                                self.name_of_cpu_register(index),
                                1i32.wrapping_shl(scale as u32)
                            ),
                        );
                        2
                    } else {
                        self.unimplemented_instruction();
                        1
                    }
                } else {
                    self.append_to_buffer(c"[%s]".p(), rt::va!(self.name_of_cpu_register(rm)));
                    1
                }
            }
            // fall through
            1 | 2 => {
                if (rm & 7) == 4 {
                    let sib = *modrmp.add(1);
                    let mut scale: i32 = 0;
                    let mut index: i32 = 0;
                    let mut base: i32 = 0;
                    self.get_sib(sib, scale.p(), index.p(), base.p());
                    // EVEX encodes the disp8 as a compressed displacement (disp8*N); for
                    // non-EVEX operands cd8_scale is 1.
                    let disp: i32 =
                        if mod_ == 2 { imm32(modrmp.add(2)) } else { imm8(modrmp.add(2)) as i32 * cd8_scale as i32 };
                    // times_1
                    if index == 4 && (base & 7) == 4 && scale == 0 {
                        self.append_to_buffer(
                            c"[%s%s0x%x]".p(),
                            rt::va!(
                                self.name_of_cpu_register(base),
                                (if disp < 0 { Ptr::new(rt::literal(b"-\0")) } else { Ptr::new(rt::literal(b"+\0")) })
                                    .cast::<i8>(),
                                if disp < 0 { disp.wrapping_neg() } else { disp }
                            ),
                        );
                    } else {
                        self.append_to_buffer(
                            c"[%s+%s*%d%s0x%x]".p(),
                            rt::va!(
                                self.name_of_cpu_register(base),
                                self.name_of_cpu_register(index),
                                1i32.wrapping_shl(scale as u32),
                                (if disp < 0 { Ptr::new(rt::literal(b"-\0")) } else { Ptr::new(rt::literal(b"+\0")) })
                                    .cast::<i8>(),
                                if disp < 0 { disp.wrapping_neg() } else { disp }
                            ),
                        );
                    }
                    if mod_ == 2 { 6 } else { 3 }
                } else {
                    // No sib.
                    let disp: i32 =
                        if mod_ == 2 { imm32(modrmp.add(1)) } else { imm8(modrmp.add(1)) as i32 * cd8_scale as i32 };
                    self.append_to_buffer(
                        c"[%s%s0x%x]".p(),
                        rt::va!(
                            self.name_of_cpu_register(rm),
                            (if disp < 0 { Ptr::new(rt::literal(b"-\0")) } else { Ptr::new(rt::literal(b"+\0")) })
                                .cast::<i8>(),
                            if disp < 0 { disp.wrapping_neg() } else { disp }
                        ),
                    );
                    if rm == ROOT_REGISTER.code() as i32 {
                        // For root-relative accesses, try to append a description.
                        self.try_append_root_relative_name(disp);
                    }
                    if mod_ == 2 { 5 } else { 2 }
                }
            }
            3 => {
                self.append_to_buffer(
                    c"%s".p(),
                    rt::va!(Ptr::new(register_name.get::<unsafe fn(*mut Self, i32) -> *const i8, _>(self.p())(
                        register_name.adjust(self.p()).raw(),
                        rm
                    ))),
                );
                1
            }
            _ => {
                self.unimplemented_instruction();
                1
            }
        }
    }

    pub unsafe fn print_immediate(&self, data: Ptr<u8>, size: DisassemblerX64OperandSize) -> i32 {
        let value: isize;
        let count: i32;
        match size {
            DisassemblerX64OperandSize::OPERAND_BYTE_SIZE => {
                value = *data as isize;
                count = 1;
            }
            DisassemblerX64OperandSize::OPERAND_WORD_SIZE => {
                value = imm16(data) as isize;
                count = 2;
            }
            DisassemblerX64OperandSize::OPERAND_DOUBLEWORD_SIZE => {
                value = imm32_u(data) as isize;
                count = 4;
            }
            DisassemblerX64OperandSize::OPERAND_QUADWORD_SIZE => {
                value = imm32(data) as isize;
                count = 4;
            }
        }
        self.append_to_buffer(c"%lx".p(), rt::va!(value));
        count
    }

    pub unsafe fn print_right_operand(&self, modrmp: Ptr<u8>) -> i32 {
        self.print_right_operand_helper(
            modrmp,
            rt::MemberFn::new(Self::name_of_cpu_register_plain as unsafe fn(*const Self, i32) -> *const i8),
            1,
        )
    }

    pub unsafe fn print_right_byte_operand(&self, modrmp: Ptr<u8>) -> i32 {
        self.print_right_operand_helper(
            modrmp,
            rt::MemberFn::new(Self::name_of_byte_cpu_register_plain as unsafe fn(*const Self, i32) -> *const i8),
            1,
        )
    }

    pub unsafe fn print_right_xmm_operand(&self, modrmp: Ptr<u8>) -> i32 {
        self.print_right_operand_helper(
            modrmp,
            rt::MemberFn::new(Self::name_of_xmm_register_plain as unsafe fn(*const Self, i32) -> *const i8),
            1,
        )
    }

    pub unsafe fn print_right_avx_operand(&self, modrmp: Ptr<u8>) -> i32 {
        self.print_right_operand_helper(
            modrmp,
            rt::MemberFn::new(Self::name_of_avx_register_plain as unsafe fn(*const Self, i32) -> *const i8),
            1,
        )
    }

    /// Prints the ModR/M "right" operand of an EVEX-encoded (AVX10/AVX-512) vector
    /// instruction. Register-direct operands use the 5-bit register number
    /// {EVEX.X:EVEX.B:ModRM.rm} (rex_x/rex_b are synthesized from the EVEX prefix by
    /// the caller); memory operands are printed with disp8*N compressed-displacement
    /// scaling selected by |tuple_type|.
    pub unsafe fn print_right_evex_operand(
        &self,
        modrmp: Ptr<u8>,
        tuple_type: AssemblerTupleType,
        mapping: rt::MemberFn,
    ) -> i32 {
        let cd8_scale = Assembler::tuple_type_to_n(
            tuple_type,
            if self.evex_w() { VexW::W1 } else { VexW::W0 },
            self.evex_vector_length(),
        );
        self.print_right_operand_helper(modrmp, mapping, cd8_scale)
    }

    /// Returns number of bytes used including the current *data.
    /// Writes instruction's mnemonic, left and right operands to 'tmp_buffer_'.
    pub unsafe fn print_operands(&self, mnem: Ptr<i8>, op_order: OperandType, data: Ptr<u8>) -> i32 {
        let modrm = *data;
        let mut mod_: i32 = 0;
        let mut regop: i32 = 0;
        let mut rm: i32 = 0;
        self.get_modrm(modrm, mod_.p(), regop.p(), rm.p());
        let register_name: Ptr<i8> = if self.byte_size_operand {
            self.name_of_byte_cpu_register(regop)
        } else {
            self.name_of_cpu_register(regop)
        };
        let advance: i32;
        match op_order {
            REG_OPER_OP_ORDER => {
                self.append_to_buffer(c"%s%c %s,".p(), rt::va!(mnem, self.operand_size_code() as i32, register_name));
                advance = if self.byte_size_operand {
                    self.print_right_byte_operand(data)
                } else {
                    self.print_right_operand(data)
                };
            }
            OPER_REG_OP_ORDER => {
                self.append_to_buffer(c"%s%c ".p(), rt::va!(mnem, self.operand_size_code() as i32));
                advance = if self.byte_size_operand {
                    self.print_right_byte_operand(data)
                } else {
                    self.print_right_operand(data)
                };
                self.append_to_buffer(c",%s".p(), rt::va!(register_name));
            }
            XMMREG_XMMOPER_OP_ORDER => {
                self.append_to_buffer(c"%s %s,".p(), rt::va!(mnem, self.name_of_xmm_register(regop)));
                advance = self.print_right_xmm_operand(data);
            }
            XMMOPER_XMMREG_OP_ORDER => {
                self.append_to_buffer(c"%s ".p(), rt::va!(mnem));
                advance = self.print_right_xmm_operand(data);
                self.append_to_buffer(c",%s".p(), rt::va!(self.name_of_xmm_register(regop)));
            }
            OPER_XMMREG_OP_ORDER => {
                self.append_to_buffer(c"%s ".p(), rt::va!(mnem));
                advance = self.print_right_operand(data);
                self.append_to_buffer(c",%s".p(), rt::va!(self.name_of_xmm_register(regop)));
            }
            XMMREG_OPER_OP_ORDER => {
                self.append_to_buffer(c"%s %s,".p(), rt::va!(mnem, self.name_of_xmm_register(regop)));
                advance = self.print_right_operand(data);
            }
            _ => {
                unreachable!();
            }
        }
        advance
    }

    /// Returns number of bytes used by machine instruction, including *data byte.
    /// Writes immediate instructions to 'tmp_buffer_'.
    pub unsafe fn print_immediate_op(&self, data: Ptr<u8>) -> i32 {
        rt::dcheck!(*data == 0x80 || *data == 0x81 || *data == 0x83);
        let byte_size_immediate = *data != 0x81;
        let modrm = *data.add(1);
        let mut mod_: i32 = 0;
        let mut regop: i32 = 0;
        let mut rm: i32 = 0;
        self.get_modrm(modrm, mod_.p(), regop.p(), rm.p());
        let mut mnem = c"Imm???".p();
        match regop {
            0 => {
                mnem = c"add".p();
            }
            1 => {
                mnem = c"or".p();
            }
            2 => {
                mnem = c"adc".p();
            }
            3 => {
                mnem = c"sbb".p();
            }
            4 => {
                mnem = c"and".p();
            }
            5 => {
                mnem = c"sub".p();
            }
            6 => {
                mnem = c"xor".p();
            }
            7 => {
                mnem = c"cmp".p();
            }
            _ => {
                self.unimplemented_instruction();
            }
        }
        self.append_to_buffer(c"%s%c ".p(), rt::va!(mnem, self.operand_size_code() as i32));
        let mut count: i32 = if self.byte_size_operand {
            self.print_right_byte_operand(data.add(1))
        } else {
            self.print_right_operand(data.add(1))
        };
        self.append_to_buffer(c",0x".p(), rt::va!());
        let immediate_size: DisassemblerX64OperandSize =
            if byte_size_immediate { DisassemblerX64OperandSize::OPERAND_BYTE_SIZE } else { self.operand_size() };
        count = count.wrapping_add(self.print_immediate(data.add(1).offset(count as isize), immediate_size));
        1i32.wrapping_add(count)
    }

    /// Returns number of bytes used, including *data.
    pub unsafe fn f6_f7_instruction(&self, data: Ptr<u8>) -> i32 {
        rt::dcheck!(*data == 0xF7 || *data == 0xF6);
        let modrm = *data.add(1);
        let mut mod_: i32 = 0;
        let mut regop: i32 = 0;
        let mut rm: i32 = 0;
        self.get_modrm(modrm, mod_.p(), regop.p(), rm.p());
        if regop != 0 {
            let mut mnem: Ptr<i8> = Ptr::null();
            match regop {
                2 => {
                    mnem = c"not".p();
                }
                3 => {
                    mnem = c"neg".p();
                }
                4 => {
                    mnem = c"mul".p();
                }
                5 => {
                    mnem = c"imul".p();
                }
                6 => {
                    mnem = c"div".p();
                }
                7 => {
                    mnem = c"idiv".p();
                }
                _ => {
                    self.unimplemented_instruction();
                }
            }
            if mod_ == 3 {
                self.append_to_buffer(
                    c"%s%c %s".p(),
                    rt::va!(mnem, self.operand_size_code() as i32, self.name_of_cpu_register(rm)),
                );
                2
            } else {
                self.append_to_buffer(c"%s%c ".p(), rt::va!(mnem, self.operand_size_code() as i32));
                let mut count = self.print_right_operand(data.add(1)); // Use name of 64-bit register.
                1i32.wrapping_add(count)
            }
        } else if regop == 0 {
            self.append_to_buffer(c"test%c ".p(), rt::va!(self.operand_size_code() as i32));
            let mut count = self.print_right_operand(data.add(1)); // Use name of 64-bit register.
            self.append_to_buffer(c",0x".p(), rt::va!());
            count = count.wrapping_add(self.print_immediate(data.add(1).offset(count as isize), self.operand_size()));
            1i32.wrapping_add(count)
        } else {
            self.unimplemented_instruction();
            2
        }
    }

    pub unsafe fn shift_instruction(&self, data: Ptr<u8>) -> i32 {
        let op = *data & !1;
        let mut count: i32 = 1;
        if op != 0xD0 && op != 0xD2 && op != 0xC0 {
            self.unimplemented_instruction();
            return count;
        }
        // Print mneumonic.
        let modrm = *data.offset(count as isize);
        let mut mod_: i32 = 0;
        let mut regop: i32 = 0;
        let mut rm: i32 = 0;
        self.get_modrm(modrm, mod_.p(), regop.p(), rm.p());
        regop &= 7; // The REX.R bit does not affect the operation.
        let mnem: Ptr<i8> = match regop {
            0 => c"rol".p(),
            1 => c"ror".p(),
            2 => c"rcl".p(),
            3 => c"rcr".p(),
            4 => c"shl".p(),
            5 => c"shr".p(),
            7 => c"sar".p(),
            _ => {
                self.unimplemented_instruction();
                return count.wrapping_add(1);
            }
        };
        rt::dcheck!(!mnem.is_null());
        self.append_to_buffer(c"%s%c ".p(), rt::va!(mnem, self.operand_size_code() as i32));
        count = count.wrapping_add(self.print_right_operand(data.offset(count as isize)));
        if op == 0xD2 {
            self.append_to_buffer(c",cl".p(), rt::va!());
        } else {
            let imm8: i32;
            if op == 0xD0 {
                imm8 = 1;
            } else {
                rt::dcheck!(0xC0 == op);
                imm8 = *data.offset(count as isize) as i32;
                count = count.wrapping_add(1);
            }
            self.append_to_buffer(c",%d".p(), rt::va!(imm8));
        }
        count
    }

    /// Returns number of bytes used, including *data.
    pub unsafe fn jump_short(&self, data: Ptr<u8>) -> i32 {
        rt::dcheck!(0xEB == *data);
        let b = *data.add(1);
        let dest = data.offset(b as i8 as isize).add(2);
        self.append_to_buffer(c"jmp %s".p(), rt::va!(self.name_of_address(dest)));
        2
    }

    /// Returns number of bytes used, including *data.
    pub unsafe fn jump_conditional(&self, data: Ptr<u8>) -> i32 {
        rt::dcheck!(0x0F == *data);
        let cond = *data.add(1) & 0x0F;
        let dest = data.offset(imm32(data.add(2)) as isize).add(6);
        let mnem = *CONDITIONAL_CODE_SUFFIX.p().cast::<Ptr<i8>>().offset(cond as isize);
        self.append_to_buffer(c"j%s %s".p(), rt::va!(mnem, self.name_of_address(dest)));
        // includes 0x0F
        6
    }

    /// Returns number of bytes used, including *data.
    pub unsafe fn jump_conditional_short(&self, data: Ptr<u8>) -> i32 {
        let cond = *data & 0x0F;
        let b = *data.add(1);
        let dest = data.offset(b as i8 as isize).add(2);
        let mnem = *CONDITIONAL_CODE_SUFFIX.p().cast::<Ptr<i8>>().offset(cond as isize);
        self.append_to_buffer(c"j%s %s".p(), rt::va!(mnem, self.name_of_address(dest)));
        2
    }

    /// Returns number of bytes used, including *data.
    pub unsafe fn set_cc(&self, data: Ptr<u8>) -> i32 {
        rt::dcheck!(0x0F == *data);
        let cond = *data.add(1) & 0x0F;
        let mnem = *CONDITIONAL_CODE_SUFFIX.p().cast::<Ptr<i8>>().offset(cond as isize);
        self.append_to_buffer(c"set%s%c ".p(), rt::va!(mnem, self.operand_size_code() as i32));
        self.print_right_byte_operand(data.add(2));
        // includes 0x0F
        3
    }
}

pub static SF_STR: rt::Global<[Ptr<i8>; 4]> = rt::Global::new([
    Ptr::new(rt::EMPTY.as_ptr()),
    Ptr::new(c"rl".as_ptr()),
    Ptr::new(c"ra".as_ptr()),
    Ptr::new(c"ll".as_ptr()),
]);

impl DisassemblerX64 {
    /// TODO(v8:536954139): Audit shared VEX/EVEX opcode cases below. Cases using
    /// print_right_operand or print_right_avx_operand may require print_right_evex_operand
    /// to correctly decode EVEX memory instructions.
    pub unsafe fn avx_vector_instruction(&self, data: Ptr<u8>) -> i32 {
        let opcode = *data;
        let mut current = data.add(1);
        if self.is_evex() {
            // Synthesize rex from the EVEX prefix (rex.r = ~EVEX.R, rex.x = ~EVEX.X,
            // rex.b = ~EVEX.B, rex.w = EVEX.W) so PrintRight{,EVEX}Operand decode
            // extended base/index and register operands.
            let mut synth_rex: u8 = 0x40;
            if (self.evex_byte1 & 0x80) == 0 {
                synth_rex |= 4;
            }
            if (self.evex_byte1 & 0x40) == 0 {
                synth_rex |= 2;
            }
            if (self.evex_byte1 & 0x20) == 0 {
                synth_rex |= 1;
            }
            if self.evex_w() {
                synth_rex |= 8;
            }
            self.set_rex(synth_rex);
        }
        let is_round = self.is_evex() && self.evex_map3() && self.evex_pp_none() && opcode == 8;
        if self.is_evex() && (self.evex_map5() || self.evex_map6() || is_round) {
            // Decode only the unmasked, non-broadcast XMM/YMM FP16 forms we emit.
            // Require EVEX.z, L', b and aaa to be zero; L and V' may be set.
            let mut mnemonic: Ptr<i8> = Ptr::null();
            let is_unary = is_round || (self.evex_map5() && opcode == 0x51);
            if is_round {
                mnemonic = c"vrndscaleph".p();
            } else if self.evex_map5() && self.evex_pp_none() {
                if opcode == 0x51 {
                    mnemonic = c"vsqrtph".p();
                }
                if opcode == 0x58 {
                    mnemonic = c"vaddph".p();
                }
                if opcode == 0x59 {
                    mnemonic = c"vmulph".p();
                }
                if opcode == 0x5c {
                    mnemonic = c"vsubph".p();
                }
                if opcode == 0x5d {
                    mnemonic = c"vminph".p();
                }
                if opcode == 0x5e {
                    mnemonic = c"vdivph".p();
                }
                if opcode == 0x5f {
                    mnemonic = c"vmaxph".p();
                }
            } else if self.evex_map6() && self.evex_pp_66() {
                if opcode == 0xa8 {
                    mnemonic = c"vfmadd213ph".p();
                }
                if opcode == 0xac {
                    mnemonic = c"vfnmadd213ph".p();
                }
            }
            if !mnemonic.is_null()
                && !self.evex_w()
                && (self.evex_byte3 & 0xd7) == 0
                && (!is_unary || self.get_vreg() == 0)
            {
                let mut mod_: i32 = 0;
                let mut regop: i32 = 0;
                let mut rm: i32 = 0;
                self.get_modrm(*current, mod_.p(), regop.p(), rm.p());
                self.append_to_buffer(c"%s %s,".p(), rt::va!(mnemonic, self.name_of_avx_register(regop)));
                if !is_unary {
                    self.append_to_buffer(c"%s,".p(), rt::va!(self.name_of_avx_register(self.get_vreg())));
                }
                current = current.offset(self.print_right_evex_operand(
                    current,
                    AssemblerTupleType::Full,
                    rt::MemberFn::new(Self::name_of_avx_register_plain as unsafe fn(*const Self, i32) -> *const i8),
                ) as isize);
                if is_round {
                    self.append_to_buffer(c",0x%x".p(), rt::va!(*current as i32));
                    current = current.add(1);
                }
            } else {
                self.unimplemented_instruction();
            }
            return rt::ptr_diff(current, data) as i32;
        }
        if self.simd_prefix_66() && self.leading_0f38() {
            let mut mod_: i32 = 0;
            let mut regop: i32 = 0;
            let mut rm: i32 = 0;
            let vvvv = self.get_vreg();
            self.get_modrm(*current, mod_.p(), regop.p(), rm.p());
            match opcode {
                19 => {
                    self.append_to_buffer(c"vcvtph2ps %s,".p(), rt::va!(self.name_of_avx_register(regop)));
                    current = current.offset(self.print_right_xmm_operand(current) as isize);
                }
                24 => {
                    self.append_to_buffer(c"vbroadcastss %s,".p(), rt::va!(self.name_of_avx_register(regop)));
                    current = current.offset(self.print_right_xmm_operand(current) as isize);
                }
                25 => {
                    self.append_to_buffer(c"vbroadcastsd %s,".p(), rt::va!(self.name_of_avx_register(regop)));
                    current = current.offset(self.print_right_xmm_operand(current) as isize);
                }
                31 => {
                    if self.is_evex() && self.evex_w() {
                        self.append_to_buffer(c"vpabsq %s,".p(), rt::va!(self.name_of_avx_register(regop)));
                        current = current.offset(self.print_right_evex_operand(
                            current,
                            AssemblerTupleType::Full,
                            rt::MemberFn::new(
                                Self::name_of_avx_register_plain as unsafe fn(*const Self, i32) -> *const i8,
                            ),
                        ) as isize);
                    } else {
                        self.unimplemented_instruction();
                    }
                }
                84 => {
                    if self.is_evex() && !self.evex_w() {
                        self.append_to_buffer(c"vpopcntb %s,".p(), rt::va!(self.name_of_avx_register(regop)));
                        current = current.offset(self.print_right_evex_operand(
                            current,
                            AssemblerTupleType::FullMem,
                            rt::MemberFn::new(
                                Self::name_of_avx_register_plain as unsafe fn(*const Self, i32) -> *const i8,
                            ),
                        ) as isize);
                    } else {
                        self.unimplemented_instruction();
                    }
                }
                247 => {
                    self.append_to_buffer(
                        c"shlx%c %s,".p(),
                        rt::va!(self.operand_size_code() as i32, self.name_of_cpu_register(regop)),
                    );
                    current = current.offset(self.print_right_operand(current) as isize);
                    self.append_to_buffer(c",%s".p(), rt::va!(self.name_of_cpu_register(vvvv)));
                }
                80 => {
                    self.append_to_buffer(
                        c"vpdpbusd %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                0 => {
                    self.append_to_buffer(
                        c"vpshufb %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                1 => {
                    self.append_to_buffer(
                        c"vphaddw %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                2 => {
                    self.append_to_buffer(
                        c"vphaddd %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                4 => {
                    self.append_to_buffer(
                        c"vpmaddubsw %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                8 => {
                    self.append_to_buffer(
                        c"vpsignb %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                9 => {
                    self.append_to_buffer(
                        c"vpsignw %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                10 => {
                    self.append_to_buffer(
                        c"vpsignd %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                11 => {
                    self.append_to_buffer(
                        c"vpmulhrsw %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                40 => {
                    self.append_to_buffer(
                        c"vpmuldq %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                41 => {
                    self.append_to_buffer(
                        c"vpcmpeqq %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                43 => {
                    self.append_to_buffer(
                        c"vpackusdw %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                56 => {
                    self.append_to_buffer(
                        c"vpminsb %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                57 => {
                    if self.is_evex() && self.evex_w() {
                        self.append_to_buffer(
                            c"vpminsq %s,%s,".p(),
                            rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                        );
                        current = current.offset(self.print_right_evex_operand(
                            current,
                            AssemblerTupleType::Full,
                            rt::MemberFn::new(
                                Self::name_of_avx_register_plain as unsafe fn(*const Self, i32) -> *const i8,
                            ),
                        ) as isize);
                    } else {
                        self.append_to_buffer(
                            c"vpminsd %s,%s,".p(),
                            rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                        );
                        current = current.offset(self.print_right_avx_operand(current) as isize);
                    }
                }
                58 => {
                    self.append_to_buffer(
                        c"vpminuw %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                59 => {
                    self.append_to_buffer(
                        c"vpminud %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                60 => {
                    self.append_to_buffer(
                        c"vpmaxsb %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                61 => {
                    self.append_to_buffer(
                        c"vpmaxsd %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                62 => {
                    self.append_to_buffer(
                        c"vpmaxuw %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                63 => {
                    self.append_to_buffer(
                        c"vpmaxud %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                64 => {
                    if self.is_evex() && self.evex_w() {
                        self.append_to_buffer(
                            c"vpmullq %s,%s,".p(),
                            rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                        );
                        current = current.offset(self.print_right_evex_operand(
                            current,
                            AssemblerTupleType::Full,
                            rt::MemberFn::new(
                                Self::name_of_avx_register_plain as unsafe fn(*const Self, i32) -> *const i8,
                            ),
                        ) as isize);
                    } else {
                        self.append_to_buffer(
                            c"vpmulld %s,%s,".p(),
                            rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                        );
                        current = current.offset(self.print_right_avx_operand(current) as isize);
                    }
                }
                55 => {
                    self.append_to_buffer(
                        c"vpcmpgtq %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                28 => {
                    self.append_to_buffer(c"vpabsb %s,".p(), rt::va!(self.name_of_avx_register(regop)));
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                29 => {
                    self.append_to_buffer(c"vpabsw %s,".p(), rt::va!(self.name_of_avx_register(regop)));
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                30 => {
                    self.append_to_buffer(c"vpabsd %s,".p(), rt::va!(self.name_of_avx_register(regop)));
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                23 => {
                    self.append_to_buffer(c"vptest %s,".p(), rt::va!(self.name_of_avx_register(regop)));
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                32 => {
                    self.append_to_buffer(c"vpmovsxbw %s,".p(), rt::va!(self.name_of_avx_register(regop)));
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                35 => {
                    self.append_to_buffer(c"vpmovsxwd %s,".p(), rt::va!(self.name_of_avx_register(regop)));
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                37 => {
                    self.append_to_buffer(c"vpmovsxdq %s,".p(), rt::va!(self.name_of_avx_register(regop)));
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                48 => {
                    self.append_to_buffer(c"vpmovzxbw %s,".p(), rt::va!(self.name_of_avx_register(regop)));
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                49 => {
                    self.append_to_buffer(c"vpmovzxbd %s,".p(), rt::va!(self.name_of_avx_register(regop)));
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                51 => {
                    self.append_to_buffer(c"vpmovzxwd %s,".p(), rt::va!(self.name_of_avx_register(regop)));
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                53 => {
                    self.append_to_buffer(c"vpmovzxdq %s,".p(), rt::va!(self.name_of_avx_register(regop)));
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                120 => {
                    self.append_to_buffer(c"vpbroadcastb %s,".p(), rt::va!(self.name_of_avx_register(regop)));
                    current = current.offset(self.print_right_xmm_operand(current) as isize);
                }
                121 => {
                    self.append_to_buffer(c"vpbroadcastw %s,".p(), rt::va!(self.name_of_avx_register(regop)));
                    current = current.offset(self.print_right_xmm_operand(current) as isize);
                }
                88 => {
                    self.append_to_buffer(c"vpbroadcastd %s,".p(), rt::va!(self.name_of_avx_register(regop)));
                    current = current.offset(self.print_right_xmm_operand(current) as isize);
                }
                89 => {
                    self.append_to_buffer(c"vpbroadcastq %s,".p(), rt::va!(self.name_of_avx_register(regop)));
                    current = current.offset(self.print_right_xmm_operand(current) as isize);
                }
                _ => {
                    // Handle all the fma instructions here in the default branch since they
                    // have the same opcodes but differ by rex_w.
                    if self.rex_w() {
                        match opcode {
                            153 => {
                                self.append_to_buffer(
                                    c"vfmadd132sd %s,%s,".p(),
                                    rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                                );
                                current = current.offset(self.print_right_avx_operand(current) as isize);
                            }
                            169 => {
                                self.append_to_buffer(
                                    c"vfmadd213sd %s,%s,".p(),
                                    rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                                );
                                current = current.offset(self.print_right_avx_operand(current) as isize);
                            }
                            185 => {
                                self.append_to_buffer(
                                    c"vfmadd231sd %s,%s,".p(),
                                    rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                                );
                                current = current.offset(self.print_right_avx_operand(current) as isize);
                            }
                            155 => {
                                self.append_to_buffer(
                                    c"vfmsub132sd %s,%s,".p(),
                                    rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                                );
                                current = current.offset(self.print_right_avx_operand(current) as isize);
                            }
                            171 => {
                                self.append_to_buffer(
                                    c"vfmsub213sd %s,%s,".p(),
                                    rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                                );
                                current = current.offset(self.print_right_avx_operand(current) as isize);
                            }
                            187 => {
                                self.append_to_buffer(
                                    c"vfmsub231sd %s,%s,".p(),
                                    rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                                );
                                current = current.offset(self.print_right_avx_operand(current) as isize);
                            }
                            157 => {
                                self.append_to_buffer(
                                    c"vfnmadd132sd %s,%s,".p(),
                                    rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                                );
                                current = current.offset(self.print_right_avx_operand(current) as isize);
                            }
                            173 => {
                                self.append_to_buffer(
                                    c"vfnmadd213sd %s,%s,".p(),
                                    rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                                );
                                current = current.offset(self.print_right_avx_operand(current) as isize);
                            }
                            189 => {
                                self.append_to_buffer(
                                    c"vfnmadd231sd %s,%s,".p(),
                                    rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                                );
                                current = current.offset(self.print_right_avx_operand(current) as isize);
                            }
                            159 => {
                                self.append_to_buffer(
                                    c"vfnmsub132sd %s,%s,".p(),
                                    rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                                );
                                current = current.offset(self.print_right_avx_operand(current) as isize);
                            }
                            175 => {
                                self.append_to_buffer(
                                    c"vfnmsub213sd %s,%s,".p(),
                                    rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                                );
                                current = current.offset(self.print_right_avx_operand(current) as isize);
                            }
                            191 => {
                                self.append_to_buffer(
                                    c"vfnmsub231sd %s,%s,".p(),
                                    rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                                );
                                current = current.offset(self.print_right_avx_operand(current) as isize);
                            }
                            152 => {
                                self.append_to_buffer(
                                    c"vfmadd132pd %s,%s,".p(),
                                    rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                                );
                                current = current.offset(self.print_right_avx_operand(current) as isize);
                            }
                            168 => {
                                self.append_to_buffer(
                                    c"vfmadd213pd %s,%s,".p(),
                                    rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                                );
                                current = current.offset(self.print_right_avx_operand(current) as isize);
                            }
                            184 => {
                                self.append_to_buffer(
                                    c"vfmadd231pd %s,%s,".p(),
                                    rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                                );
                                current = current.offset(self.print_right_avx_operand(current) as isize);
                            }
                            156 => {
                                self.append_to_buffer(
                                    c"vfnmadd132pd %s,%s,".p(),
                                    rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                                );
                                current = current.offset(self.print_right_avx_operand(current) as isize);
                            }
                            172 => {
                                self.append_to_buffer(
                                    c"vfnmadd213pd %s,%s,".p(),
                                    rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                                );
                                current = current.offset(self.print_right_avx_operand(current) as isize);
                            }
                            188 => {
                                self.append_to_buffer(
                                    c"vfnmadd231pd %s,%s,".p(),
                                    rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                                );
                                current = current.offset(self.print_right_avx_operand(current) as isize);
                            }
                            _ => {
                                self.unimplemented_instruction();
                            }
                        }
                    } else {
                        match opcode {
                            153 => {
                                self.append_to_buffer(
                                    c"vfmadd132ss %s,%s,".p(),
                                    rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                                );
                                current = current.offset(self.print_right_avx_operand(current) as isize);
                            }
                            169 => {
                                self.append_to_buffer(
                                    c"vfmadd213ss %s,%s,".p(),
                                    rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                                );
                                current = current.offset(self.print_right_avx_operand(current) as isize);
                            }
                            185 => {
                                self.append_to_buffer(
                                    c"vfmadd231ss %s,%s,".p(),
                                    rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                                );
                                current = current.offset(self.print_right_avx_operand(current) as isize);
                            }
                            155 => {
                                self.append_to_buffer(
                                    c"vfmsub132ss %s,%s,".p(),
                                    rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                                );
                                current = current.offset(self.print_right_avx_operand(current) as isize);
                            }
                            171 => {
                                self.append_to_buffer(
                                    c"vfmsub213ss %s,%s,".p(),
                                    rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                                );
                                current = current.offset(self.print_right_avx_operand(current) as isize);
                            }
                            187 => {
                                self.append_to_buffer(
                                    c"vfmsub231ss %s,%s,".p(),
                                    rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                                );
                                current = current.offset(self.print_right_avx_operand(current) as isize);
                            }
                            157 => {
                                self.append_to_buffer(
                                    c"vfnmadd132ss %s,%s,".p(),
                                    rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                                );
                                current = current.offset(self.print_right_avx_operand(current) as isize);
                            }
                            173 => {
                                self.append_to_buffer(
                                    c"vfnmadd213ss %s,%s,".p(),
                                    rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                                );
                                current = current.offset(self.print_right_avx_operand(current) as isize);
                            }
                            189 => {
                                self.append_to_buffer(
                                    c"vfnmadd231ss %s,%s,".p(),
                                    rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                                );
                                current = current.offset(self.print_right_avx_operand(current) as isize);
                            }
                            159 => {
                                self.append_to_buffer(
                                    c"vfnmsub132ss %s,%s,".p(),
                                    rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                                );
                                current = current.offset(self.print_right_avx_operand(current) as isize);
                            }
                            175 => {
                                self.append_to_buffer(
                                    c"vfnmsub213ss %s,%s,".p(),
                                    rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                                );
                                current = current.offset(self.print_right_avx_operand(current) as isize);
                            }
                            191 => {
                                self.append_to_buffer(
                                    c"vfnmsub231ss %s,%s,".p(),
                                    rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                                );
                                current = current.offset(self.print_right_avx_operand(current) as isize);
                            }
                            152 => {
                                self.append_to_buffer(
                                    c"vfmadd132ps %s,%s,".p(),
                                    rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                                );
                                current = current.offset(self.print_right_avx_operand(current) as isize);
                            }
                            168 => {
                                self.append_to_buffer(
                                    c"vfmadd213ps %s,%s,".p(),
                                    rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                                );
                                current = current.offset(self.print_right_avx_operand(current) as isize);
                            }
                            184 => {
                                self.append_to_buffer(
                                    c"vfmadd231ps %s,%s,".p(),
                                    rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                                );
                                current = current.offset(self.print_right_avx_operand(current) as isize);
                            }
                            156 => {
                                self.append_to_buffer(
                                    c"vfnmadd132ps %s,%s,".p(),
                                    rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                                );
                                current = current.offset(self.print_right_avx_operand(current) as isize);
                            }
                            172 => {
                                self.append_to_buffer(
                                    c"vfnmadd213ps %s,%s,".p(),
                                    rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                                );
                                current = current.offset(self.print_right_avx_operand(current) as isize);
                            }
                            188 => {
                                self.append_to_buffer(
                                    c"vfnmadd231ps %s,%s,".p(),
                                    rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                                );
                                current = current.offset(self.print_right_avx_operand(current) as isize);
                            }
                            _ => {
                                self.unimplemented_instruction();
                            }
                        }
                    }
                }
            }
        } else if self.simd_prefix_66() && self.leading_0f3a() {
            let mut mod_: i32 = 0;
            let mut regop: i32 = 0;
            let mut rm: i32 = 0;
            let vvvv = self.get_vreg();
            self.get_modrm(*current, mod_.p(), regop.p(), rm.p());
            match opcode {
                0 => {
                    self.append_to_buffer(c"vpermq %s,".p(), rt::va!(self.name_of_avx_register(regop)));
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                    self.append_to_buffer(c",0x%x".p(), rt::va!(*current as i32));
                    current = current.add(1);
                }
                6 => {
                    self.append_to_buffer(
                        c"vperm2f128 %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                    self.append_to_buffer(c",0x%x".p(), rt::va!(*current as i32));
                    current = current.add(1);
                }
                8 => {
                    self.append_to_buffer(c"vroundps %s,".p(), rt::va!(self.name_of_avx_register(regop)));
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                    self.append_to_buffer(c",0x%x".p(), rt::va!(*current as i32));
                    current = current.add(1);
                }
                9 => {
                    self.append_to_buffer(c"vroundpd %s,".p(), rt::va!(self.name_of_avx_register(regop)));
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                    self.append_to_buffer(c",0x%x".p(), rt::va!(*current as i32));
                    current = current.add(1);
                }
                10 => {
                    self.append_to_buffer(
                        c"vroundss %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                    self.append_to_buffer(c",0x%x".p(), rt::va!(*current as i32));
                    current = current.add(1);
                }
                11 => {
                    self.append_to_buffer(
                        c"vroundsd %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                    self.append_to_buffer(c",0x%x".p(), rt::va!(*current as i32));
                    current = current.add(1);
                }
                14 => {
                    self.append_to_buffer(
                        c"vpblendw %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                    self.append_to_buffer(c",0x%x".p(), rt::va!(*current as i32));
                    current = current.add(1);
                }
                15 => {
                    self.append_to_buffer(
                        c"vpalignr %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                    self.append_to_buffer(c",0x%x".p(), rt::va!(*current as i32));
                    current = current.add(1);
                }
                20 => {
                    self.append_to_buffer(c"vpextrb ".p(), rt::va!());
                    current = current.offset(self.print_right_byte_operand(current) as isize);
                    self.append_to_buffer(c",%s,0x%x".p(), rt::va!(self.name_of_avx_register(regop), *current as i32));
                    current = current.add(1);
                }
                21 => {
                    self.append_to_buffer(c"vpextrw ".p(), rt::va!());
                    current = current.offset(self.print_right_operand(current) as isize);
                    self.append_to_buffer(c",%s,0x%x".p(), rt::va!(self.name_of_avx_register(regop), *current as i32));
                    current = current.add(1);
                }
                22 => {
                    self.append_to_buffer(
                        c"vpextr%c ".p(),
                        rt::va!(if self.rex_w() { b'q' as i8 } else { b'd' as i8 } as i32),
                    );
                    current = current.offset(self.print_right_operand(current) as isize);
                    self.append_to_buffer(c",%s,0x%x".p(), rt::va!(self.name_of_avx_register(regop), *current as i32));
                    current = current.add(1);
                }
                23 => {
                    self.append_to_buffer(c"vextractps ".p(), rt::va!());
                    current = current.offset(self.print_right_operand(current) as isize);
                    self.append_to_buffer(c",%s,0x%x".p(), rt::va!(self.name_of_avx_register(regop), *current as i32));
                    current = current.add(1);
                }
                25 => {
                    self.append_to_buffer(c"vextractf128 ".p(), rt::va!());
                    current = current.offset(self.print_right_xmm_operand(current) as isize);
                    self.append_to_buffer(c",%s,0x%x".p(), rt::va!(self.name_of_avx_register(regop), *current as i32));
                    current = current.add(1);
                }
                29 => {
                    self.append_to_buffer(c"vcvtps2ph ".p(), rt::va!());
                    current = current.offset(self.print_right_xmm_operand(current) as isize);
                    self.append_to_buffer(c",%s,0x%x".p(), rt::va!(self.name_of_avx_register(regop), *current as i32));
                    current = current.add(1);
                }
                32 => {
                    self.append_to_buffer(
                        c"vpinsrb %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_byte_operand(current) as isize);
                    self.append_to_buffer(c",0x%x".p(), rt::va!(*current as i32));
                    current = current.add(1);
                }
                33 => {
                    self.append_to_buffer(
                        c"vinsertps %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                    self.append_to_buffer(c",0x%x".p(), rt::va!(*current as i32));
                    current = current.add(1);
                }
                34 => {
                    self.append_to_buffer(
                        c"vpinsr%c %s,%s,".p(),
                        rt::va!(
                            if self.rex_w() { b'q' as i8 } else { b'd' as i8 } as i32,
                            self.name_of_avx_register(regop),
                            self.name_of_avx_register(vvvv)
                        ),
                    );
                    current = current.offset(self.print_right_operand(current) as isize);
                    self.append_to_buffer(c",0x%x".p(), rt::va!(*current as i32));
                    current = current.add(1);
                }
                37 => {
                    if self.is_evex() {
                        self.append_to_buffer(
                            c"vpternlog%c %s%s,%s,".p(),
                            rt::va!(
                                if self.evex_w() { b'q' as i8 } else { b'd' as i8 } as i32,
                                self.name_of_avx_register(regop),
                                self.evex_masking(),
                                self.name_of_avx_register(vvvv)
                            ),
                        );
                        current = current.offset(self.print_right_evex_operand(
                            current,
                            AssemblerTupleType::Full,
                            rt::MemberFn::new(
                                Self::name_of_avx_register_plain as unsafe fn(*const Self, i32) -> *const i8,
                            ),
                        ) as isize);
                        self.append_to_buffer(c",0x%x".p(), rt::va!(*current as i32));
                        current = current.add(1);
                    } else {
                        self.unimplemented_instruction();
                    }
                }
                56 => {
                    self.append_to_buffer(
                        c"vinserti128 %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_xmm_operand(current) as isize);
                    self.append_to_buffer(c",0x%x".p(), rt::va!(*current as i32));
                    current = current.add(1);
                }
                63 => {
                    if self.is_evex() {
                        self.append_to_buffer(
                            c"vpcmpb %s,%s,".p(),
                            rt::va!(self.name_of_k_register(regop & 7), self.name_of_avx_register(vvvv)),
                        );
                        current = current.offset(self.print_right_evex_operand(
                            current,
                            AssemblerTupleType::FullMem,
                            rt::MemberFn::new(
                                Self::name_of_avx_register_plain as unsafe fn(*const Self, i32) -> *const i8,
                            ),
                        ) as isize);
                        self.append_to_buffer(c",0x%x".p(), rt::va!(*current as i32));
                        current = current.add(1);
                    } else {
                        self.unimplemented_instruction();
                    }
                }
                74 => {
                    self.append_to_buffer(
                        c"vblendvps %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                    self.append_to_buffer(c",%s".p(), rt::va!(self.name_of_avx_register(*current as i32 >> 4)));
                    current = current.add(1);
                }
                75 => {
                    self.append_to_buffer(
                        c"vblendvpd %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                    self.append_to_buffer(c",%s".p(), rt::va!(self.name_of_avx_register(*current as i32 >> 4)));
                    current = current.add(1);
                }
                76 => {
                    self.append_to_buffer(
                        c"vpblendvb %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                    self.append_to_buffer(c",%s".p(), rt::va!(self.name_of_avx_register(*current as i32 >> 4)));
                    current = current.add(1);
                }
                _ => {
                    self.unimplemented_instruction();
                }
            }
        } else if self.simd_prefix_f3() && self.leading_0f() {
            let mut mod_: i32 = 0;
            let mut regop: i32 = 0;
            let mut rm: i32 = 0;
            let vvvv = self.get_vreg();
            self.get_modrm(*current, mod_.p(), regop.p(), rm.p());
            match opcode {
                16 => {
                    self.append_to_buffer(c"vmovss %s,".p(), rt::va!(self.name_of_avx_register(regop)));
                    if mod_ == 3 {
                        self.append_to_buffer(c"%s,".p(), rt::va!(self.name_of_avx_register(vvvv)));
                    }
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                17 => {
                    self.append_to_buffer(c"vmovss ".p(), rt::va!());
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                    if mod_ == 3 {
                        self.append_to_buffer(c",%s".p(), rt::va!(self.name_of_avx_register(vvvv)));
                    }
                    self.append_to_buffer(c",%s".p(), rt::va!(self.name_of_avx_register(regop)));
                }
                22 => {
                    self.append_to_buffer(c"vmovshdup %s,".p(), rt::va!(self.name_of_avx_register(regop)));
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                42 => {
                    self.append_to_buffer(
                        c"%s %s,%s,".p(),
                        rt::va!(
                            (if self.vector_w() {
                                Ptr::new(rt::literal(b"vcvtqsi2ss\0"))
                            } else {
                                Ptr::new(rt::literal(b"vcvtlsi2ss\0"))
                            })
                            .cast::<i8>(),
                            self.name_of_avx_register(regop),
                            self.name_of_avx_register(vvvv)
                        ),
                    );
                    current = current.offset(self.print_right_operand(current) as isize);
                }
                44 => {
                    self.append_to_buffer(
                        c"vcvttss2si%s %s,".p(),
                        rt::va!(
                            if self.vector_w() { c"q".p() } else { Ptr::new(rt::EMPTY.as_ptr()) },
                            self.name_of_cpu_register(regop)
                        ),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                81 => {
                    self.append_to_buffer(
                        c"vsqrtss %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                88 => {
                    self.append_to_buffer(
                        c"vaddss %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                89 => {
                    self.append_to_buffer(
                        c"vmulss %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                90 => {
                    self.append_to_buffer(
                        c"vcvtss2sd %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                91 => {
                    self.append_to_buffer(c"vcvttps2dq %s,".p(), rt::va!(self.name_of_avx_register(regop)));
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                92 => {
                    self.append_to_buffer(
                        c"vsubss %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                93 => {
                    self.append_to_buffer(
                        c"vminss %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                94 => {
                    self.append_to_buffer(
                        c"vdivss %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                95 => {
                    self.append_to_buffer(
                        c"vmaxss %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                111 => {
                    self.append_to_buffer(c"vmovdqu %s,".p(), rt::va!(self.name_of_avx_register(regop)));
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                112 => {
                    self.append_to_buffer(c"vpshufhw %s,".p(), rt::va!(self.name_of_avx_register(regop)));
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                    self.append_to_buffer(c",0x%x".p(), rt::va!(*current as i32));
                    current = current.add(1);
                }
                127 => {
                    self.append_to_buffer(c"vmovdqu ".p(), rt::va!());
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                    self.append_to_buffer(c",%s".p(), rt::va!(self.name_of_avx_register(regop)));
                }
                230 => {
                    self.append_to_buffer(c"vcvtdq2pd %s,".p(), rt::va!(self.name_of_avx_register(regop)));
                    current = current.offset(self.print_right_xmm_operand(current) as isize);
                }
                194 => {
                    self.append_to_buffer(
                        c"vcmpss %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                    self.append_to_buffer(
                        c",(%s)".p(),
                        rt::va!(*CMP_PSEUDO_OP.p().cast::<Ptr<i8>>().offset(*current as isize)),
                    );
                    current = current.add(1);
                }
                _ => {
                    self.unimplemented_instruction();
                }
            }
        } else if self.simd_prefix_f2() && self.leading_0f() {
            let mut mod_: i32 = 0;
            let mut regop: i32 = 0;
            let mut rm: i32 = 0;
            let vvvv = self.get_vreg();
            self.get_modrm(*current, mod_.p(), regop.p(), rm.p());
            match opcode {
                16 => {
                    self.append_to_buffer(c"vmovsd %s,".p(), rt::va!(self.name_of_avx_register(regop)));
                    if mod_ == 3 {
                        self.append_to_buffer(c"%s,".p(), rt::va!(self.name_of_avx_register(vvvv)));
                    }
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                17 => {
                    self.append_to_buffer(c"vmovsd ".p(), rt::va!());
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                    if mod_ == 3 {
                        self.append_to_buffer(c",%s".p(), rt::va!(self.name_of_avx_register(vvvv)));
                    }
                    self.append_to_buffer(c",%s".p(), rt::va!(self.name_of_avx_register(regop)));
                }
                18 => {
                    self.append_to_buffer(c"vmovddup %s,".p(), rt::va!(self.name_of_avx_register(regop)));
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                42 => {
                    self.append_to_buffer(
                        c"%s %s,%s,".p(),
                        rt::va!(
                            (if self.vector_w() {
                                Ptr::new(rt::literal(b"vcvtqsi2sd\0"))
                            } else {
                                Ptr::new(rt::literal(b"vcvtlsi2sd\0"))
                            })
                            .cast::<i8>(),
                            self.name_of_avx_register(regop),
                            self.name_of_avx_register(vvvv)
                        ),
                    );
                    current = current.offset(self.print_right_operand(current) as isize);
                }
                44 => {
                    self.append_to_buffer(
                        c"vcvttsd2si%s %s,".p(),
                        rt::va!(
                            if self.vector_w() { c"q".p() } else { Ptr::new(rt::EMPTY.as_ptr()) },
                            self.name_of_cpu_register(regop)
                        ),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                45 => {
                    self.append_to_buffer(
                        c"vcvtsd2si%s %s,".p(),
                        rt::va!(
                            if self.vector_w() { c"q".p() } else { Ptr::new(rt::EMPTY.as_ptr()) },
                            self.name_of_cpu_register(regop)
                        ),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                240 => {
                    self.append_to_buffer(c"vlddqu %s,".p(), rt::va!(self.name_of_avx_register(regop)));
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                112 => {
                    self.append_to_buffer(c"vpshuflw %s,".p(), rt::va!(self.name_of_avx_register(regop)));
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                    self.append_to_buffer(c",0x%x".p(), rt::va!(*current as i32));
                    current = current.add(1);
                }
                124 => {
                    self.append_to_buffer(
                        c"vhaddps %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                194 => {
                    self.append_to_buffer(
                        c"vcmpsd %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                    self.append_to_buffer(
                        c",(%s)".p(),
                        rt::va!(*CMP_PSEUDO_OP.p().cast::<Ptr<i8>>().offset(*current as isize)),
                    );
                    current = current.add(1);
                }
                146 => {
                    self.append_to_buffer(
                        c"kmovd %s,%s".p(),
                        rt::va!(self.name_of_k_register(regop & 7), self.name_of_cpu_register(rm)),
                    );
                    current = current.add(1);
                }
                147 => {
                    self.append_to_buffer(
                        c"kmovd %s,%s".p(),
                        rt::va!(self.name_of_cpu_register(rm), self.name_of_k_register(regop & 7)),
                    );
                    current = current.add(1);
                }
                81 => {
                    self.append_to_buffer(
                        c"vsqrtsd %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                88 => {
                    self.append_to_buffer(
                        c"vaddsd %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                89 => {
                    self.append_to_buffer(
                        c"vmulsd %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                90 => {
                    self.append_to_buffer(
                        c"vcvtsd2ss %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                92 => {
                    self.append_to_buffer(
                        c"vsubsd %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                93 => {
                    self.append_to_buffer(
                        c"vminsd %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                94 => {
                    self.append_to_buffer(
                        c"vdivsd %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                95 => {
                    self.append_to_buffer(
                        c"vmaxsd %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                _ => {
                    self.unimplemented_instruction();
                }
            }
        } else if self.simd_prefix_none() && self.leading_0f38() {
            let mut mod_: i32 = 0;
            let mut regop: i32 = 0;
            let mut rm: i32 = 0;
            let vvvv = self.get_vreg();
            self.get_modrm(*current, mod_.p(), regop.p(), rm.p());
            let mut mnem = c"?".p();
            match opcode {
                242 => {
                    self.append_to_buffer(
                        c"andn%c %s,%s,".p(),
                        rt::va!(
                            self.operand_size_code() as i32,
                            self.name_of_cpu_register(regop),
                            self.name_of_cpu_register(vvvv)
                        ),
                    );
                    current = current.offset(self.print_right_operand(current) as isize);
                }
                245 => {
                    self.append_to_buffer(
                        c"bzhi%c %s,".p(),
                        rt::va!(self.operand_size_code() as i32, self.name_of_cpu_register(regop)),
                    );
                    current = current.offset(self.print_right_operand(current) as isize);
                    self.append_to_buffer(c",%s".p(), rt::va!(self.name_of_cpu_register(vvvv)));
                }
                247 => {
                    self.append_to_buffer(
                        c"bextr%c %s,".p(),
                        rt::va!(self.operand_size_code() as i32, self.name_of_cpu_register(regop)),
                    );
                    current = current.offset(self.print_right_operand(current) as isize);
                    self.append_to_buffer(c",%s".p(), rt::va!(self.name_of_cpu_register(vvvv)));
                }
                243 => {
                    match regop {
                        1 => {
                            mnem = c"blsr".p();
                        }
                        2 => {
                            mnem = c"blsmsk".p();
                        }
                        3 => {
                            mnem = c"blsi".p();
                        }
                        _ => {
                            self.unimplemented_instruction();
                        }
                    }
                    self.append_to_buffer(
                        c"%s%c %s,".p(),
                        rt::va!(mnem, self.operand_size_code() as i32, self.name_of_cpu_register(vvvv)),
                    );
                    current = current.offset(self.print_right_operand(current) as isize);
                    mnem = c"?".p();
                }
                _ => {
                    self.unimplemented_instruction();
                }
            }
        } else if self.simd_prefix_f2() && self.leading_0f38() {
            let mut mod_: i32 = 0;
            let mut regop: i32 = 0;
            let mut rm: i32 = 0;
            let vvvv = self.get_vreg();
            self.get_modrm(*current, mod_.p(), regop.p(), rm.p());
            match opcode {
                245 => {
                    self.append_to_buffer(
                        c"pdep%c %s,%s,".p(),
                        rt::va!(
                            self.operand_size_code() as i32,
                            self.name_of_cpu_register(regop),
                            self.name_of_cpu_register(vvvv)
                        ),
                    );
                    current = current.offset(self.print_right_operand(current) as isize);
                }
                246 => {
                    self.append_to_buffer(
                        c"mulx%c %s,%s,".p(),
                        rt::va!(
                            self.operand_size_code() as i32,
                            self.name_of_cpu_register(regop),
                            self.name_of_cpu_register(vvvv)
                        ),
                    );
                    current = current.offset(self.print_right_operand(current) as isize);
                }
                247 => {
                    self.append_to_buffer(
                        c"shrx%c %s,".p(),
                        rt::va!(self.operand_size_code() as i32, self.name_of_cpu_register(regop)),
                    );
                    current = current.offset(self.print_right_operand(current) as isize);
                    self.append_to_buffer(c",%s".p(), rt::va!(self.name_of_cpu_register(vvvv)));
                }
                80 => {
                    self.append_to_buffer(
                        c"vpdpbssd %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                _ => {
                    self.unimplemented_instruction();
                }
            }
        } else if self.simd_prefix_f3() && self.leading_0f38() {
            let mut mod_: i32 = 0;
            let mut regop: i32 = 0;
            let mut rm: i32 = 0;
            let vvvv = self.get_vreg();
            self.get_modrm(*current, mod_.p(), regop.p(), rm.p());
            match opcode {
                245 => {
                    self.append_to_buffer(
                        c"pext%c %s,%s,".p(),
                        rt::va!(
                            self.operand_size_code() as i32,
                            self.name_of_cpu_register(regop),
                            self.name_of_cpu_register(vvvv)
                        ),
                    );
                    current = current.offset(self.print_right_operand(current) as isize);
                }
                247 => {
                    self.append_to_buffer(
                        c"sarx%c %s,".p(),
                        rt::va!(self.operand_size_code() as i32, self.name_of_cpu_register(regop)),
                    );
                    current = current.offset(self.print_right_operand(current) as isize);
                    self.append_to_buffer(c",%s".p(), rt::va!(self.name_of_cpu_register(vvvv)));
                }
                _ => {
                    self.unimplemented_instruction();
                }
            }
        } else if self.simd_prefix_f2() && self.leading_0f3a() {
            let mut mod_: i32 = 0;
            let mut regop: i32 = 0;
            let mut rm: i32 = 0;
            self.get_modrm(*current, mod_.p(), regop.p(), rm.p());
            match opcode {
                240 => {
                    self.append_to_buffer(
                        c"rorx%c %s,".p(),
                        rt::va!(self.operand_size_code() as i32, self.name_of_cpu_register(regop)),
                    );
                    current = current.offset(self.print_right_operand(current) as isize);
                    match self.operand_size() {
                        DisassemblerX64OperandSize::OPERAND_DOUBLEWORD_SIZE => {
                            self.append_to_buffer(c",%d".p(), rt::va!((*current & 0x1F) as i32));
                        }
                        DisassemblerX64OperandSize::OPERAND_QUADWORD_SIZE => {
                            self.append_to_buffer(c",%d".p(), rt::va!((*current & 0x3F) as i32));
                        }
                        _ => {
                            self.unimplemented_instruction();
                        }
                    }
                    current = current.add(1);
                }
                _ => {
                    self.unimplemented_instruction();
                }
            }
        } else if self.simd_prefix_none() && self.leading_0f() {
            let mut mod_: i32 = 0;
            let mut regop: i32 = 0;
            let mut rm: i32 = 0;
            let vvvv = self.get_vreg();
            self.get_modrm(*current, mod_.p(), regop.p(), rm.p());
            match opcode {
                16 => {
                    self.append_to_buffer(c"vmovups %s,".p(), rt::va!(self.name_of_avx_register(regop)));
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                17 => {
                    self.append_to_buffer(c"vmovups ".p(), rt::va!());
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                    self.append_to_buffer(c",%s".p(), rt::va!(self.name_of_avx_register(regop)));
                }
                18 => {
                    if mod_ == 3 {
                        self.append_to_buffer(
                            c"vmovhlps %s,%s,".p(),
                            rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                        );
                        current = current.offset(self.print_right_avx_operand(current) as isize);
                    } else {
                        self.append_to_buffer(
                            c"vmovlps %s,%s,".p(),
                            rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                        );
                        current = current.offset(self.print_right_avx_operand(current) as isize);
                    }
                }
                19 => {
                    self.append_to_buffer(c"vmovlps ".p(), rt::va!());
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                    self.append_to_buffer(c",%s".p(), rt::va!(self.name_of_avx_register(regop)));
                }
                22 => {
                    if mod_ == 3 {
                        self.append_to_buffer(
                            c"vmovlhps %s,%s,".p(),
                            rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                        );
                        current = current.offset(self.print_right_avx_operand(current) as isize);
                    } else {
                        self.append_to_buffer(
                            c"vmovhps %s,%s,".p(),
                            rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                        );
                        current = current.offset(self.print_right_avx_operand(current) as isize);
                    }
                }
                23 => {
                    self.append_to_buffer(c"vmovhps ".p(), rt::va!());
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                    self.append_to_buffer(c",%s".p(), rt::va!(self.name_of_avx_register(regop)));
                }
                40 => {
                    self.append_to_buffer(c"vmovaps %s,".p(), rt::va!(self.name_of_avx_register(regop)));
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                41 => {
                    self.append_to_buffer(c"vmovaps ".p(), rt::va!());
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                    self.append_to_buffer(c",%s".p(), rt::va!(self.name_of_avx_register(regop)));
                }
                46 => {
                    self.append_to_buffer(c"vucomiss %s,".p(), rt::va!(self.name_of_avx_register(regop)));
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                80 => {
                    self.append_to_buffer(c"vmovmskps %s,".p(), rt::va!(self.name_of_cpu_register(regop)));
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                119 => {
                    self.append_to_buffer(c"vzeroupper".p(), rt::va!());
                }
                194 => {
                    self.append_to_buffer(
                        c"vcmpps %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                    self.append_to_buffer(
                        c",(%s)".p(),
                        rt::va!(*CMP_PSEUDO_OP.p().cast::<Ptr<i8>>().offset(*current as isize)),
                    );
                    current = current.add(1);
                }
                198 => {
                    self.append_to_buffer(
                        c"vshufps %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                    self.append_to_buffer(c",0x%x".p(), rt::va!(*current as i32));
                    current = current.add(1);
                }
                81 => {
                    self.append_to_buffer(c"vsqrtps %s,".p(), rt::va!(self.name_of_avx_register(regop)));
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                82 => {
                    self.append_to_buffer(c"vrsqrtps %s,".p(), rt::va!(self.name_of_avx_register(regop)));
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                83 => {
                    self.append_to_buffer(c"vrcpps %s,".p(), rt::va!(self.name_of_avx_register(regop)));
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                90 => {
                    self.append_to_buffer(c"vcvtps2pd %s,".p(), rt::va!(self.name_of_avx_register(regop)));
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                91 => {
                    self.append_to_buffer(c"vcvtdq2ps %s,".p(), rt::va!(self.name_of_avx_register(regop)));
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                20 => {
                    self.append_to_buffer(
                        c"vunpcklps %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                84 => {
                    self.append_to_buffer(
                        c"vandps %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                85 => {
                    self.append_to_buffer(
                        c"vandnps %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                86 => {
                    self.append_to_buffer(
                        c"vorps %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                87 => {
                    self.append_to_buffer(
                        c"vxorps %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                88 => {
                    self.append_to_buffer(
                        c"vaddps %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                89 => {
                    self.append_to_buffer(
                        c"vmulps %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                92 => {
                    self.append_to_buffer(
                        c"vsubps %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                93 => {
                    self.append_to_buffer(
                        c"vminps %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                94 => {
                    self.append_to_buffer(
                        c"vdivps %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                95 => {
                    self.append_to_buffer(
                        c"vmaxps %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                _ => {
                    self.unimplemented_instruction();
                }
            }
        } else if self.simd_prefix_66() && self.leading_0f() {
            let mut mod_: i32 = 0;
            let mut regop: i32 = 0;
            let mut rm: i32 = 0;
            let vvvv = self.get_vreg();
            self.get_modrm(*current, mod_.p(), regop.p(), rm.p());
            match opcode {
                16 => {
                    self.append_to_buffer(c"vmovupd %s,".p(), rt::va!(self.name_of_avx_register(regop)));
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                17 => {
                    self.append_to_buffer(c"vmovupd ".p(), rt::va!());
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                    self.append_to_buffer(c",%s".p(), rt::va!(self.name_of_avx_register(regop)));
                }
                40 => {
                    self.append_to_buffer(c"vmovapd %s,".p(), rt::va!(self.name_of_avx_register(regop)));
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                41 => {
                    self.append_to_buffer(c"vmovapd ".p(), rt::va!());
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                    self.append_to_buffer(c",%s".p(), rt::va!(self.name_of_avx_register(regop)));
                }
                80 => {
                    self.append_to_buffer(c"vmovmskpd %s,".p(), rt::va!(self.name_of_cpu_register(regop)));
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                110 => {
                    self.append_to_buffer(
                        c"vmov%c %s,".p(),
                        rt::va!(
                            if self.vector_w() { b'q' as i8 } else { b'd' as i8 } as i32,
                            self.name_of_avx_register(regop)
                        ),
                    );
                    current = current.offset(self.print_right_operand(current) as isize);
                }
                111 => {
                    self.append_to_buffer(c"vmovdqa %s,".p(), rt::va!(self.name_of_avx_register(regop)));
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                112 => {
                    self.append_to_buffer(c"vpshufd %s,".p(), rt::va!(self.name_of_avx_register(regop)));
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                    self.append_to_buffer(c",0x%x".p(), rt::va!(*current as i32));
                    current = current.add(1);
                }
                113 => {
                    self.append_to_buffer(
                        c"vps%sw %s,".p(),
                        rt::va!(
                            *SF_STR.p().cast::<Ptr<i8>>().offset((regop / 2) as isize),
                            self.name_of_avx_register(vvvv)
                        ),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                    self.append_to_buffer(c",%u".p(), rt::va!(*current as i32));
                    current = current.add(1);
                }
                114 => {
                    if self.is_evex() && self.evex_w() && regop == 4 {
                        self.append_to_buffer(c"vpsraq %s,".p(), rt::va!(self.name_of_avx_register(vvvv)));
                        current = current.offset(self.print_right_evex_operand(
                            current,
                            AssemblerTupleType::Full,
                            rt::MemberFn::new(
                                Self::name_of_avx_register_plain as unsafe fn(*const Self, i32) -> *const i8,
                            ),
                        ) as isize);
                        self.append_to_buffer(c",%u".p(), rt::va!(*current as i32));
                        current = current.add(1);
                    } else {
                        self.append_to_buffer(
                            c"vps%sd %s,".p(),
                            rt::va!(
                                *SF_STR.p().cast::<Ptr<i8>>().offset((regop / 2) as isize),
                                self.name_of_avx_register(vvvv)
                            ),
                        );
                        current = current.offset(self.print_right_avx_operand(current) as isize);
                        self.append_to_buffer(c",%u".p(), rt::va!(*current as i32));
                        current = current.add(1);
                    }
                }
                115 => {
                    self.append_to_buffer(
                        c"vps%sq %s,".p(),
                        rt::va!(
                            *SF_STR.p().cast::<Ptr<i8>>().offset((regop / 2) as isize),
                            self.name_of_avx_register(vvvv)
                        ),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                    self.append_to_buffer(c",%u".p(), rt::va!(*current as i32));
                    current = current.add(1);
                }
                126 => {
                    self.append_to_buffer(
                        c"vmov%c ".p(),
                        rt::va!(if self.vector_w() { b'q' as i8 } else { b'd' as i8 } as i32),
                    );
                    current = current.offset(self.print_right_operand(current) as isize);
                    self.append_to_buffer(c",%s".p(), rt::va!(self.name_of_avx_register(regop)));
                }
                194 => {
                    self.append_to_buffer(
                        c"vcmppd %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                    self.append_to_buffer(
                        c",(%s)".p(),
                        rt::va!(*CMP_PSEUDO_OP.p().cast::<Ptr<i8>>().offset(*current as isize)),
                    );
                    current = current.add(1);
                }
                196 => {
                    self.append_to_buffer(
                        c"vpinsrw %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_operand(current) as isize);
                    self.append_to_buffer(c",0x%x".p(), rt::va!(*current as i32));
                    current = current.add(1);
                }
                197 => {
                    self.append_to_buffer(c"vpextrw %s,".p(), rt::va!(self.name_of_cpu_register(regop)));
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                    self.append_to_buffer(c",0x%x".p(), rt::va!(*current as i32));
                    current = current.add(1);
                }
                215 => {
                    self.append_to_buffer(c"vpmovmskb %s,".p(), rt::va!(self.name_of_cpu_register(regop)));
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                84 => {
                    self.append_to_buffer(
                        c"vandpd %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                85 => {
                    self.append_to_buffer(
                        c"vandnpd %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                86 => {
                    self.append_to_buffer(
                        c"vorpd %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                87 => {
                    self.append_to_buffer(
                        c"vxorpd %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                88 => {
                    self.append_to_buffer(
                        c"vaddpd %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                89 => {
                    self.append_to_buffer(
                        c"vmulpd %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                92 => {
                    self.append_to_buffer(
                        c"vsubpd %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                93 => {
                    self.append_to_buffer(
                        c"vminpd %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                94 => {
                    self.append_to_buffer(
                        c"vdivpd %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                95 => {
                    self.append_to_buffer(
                        c"vmaxpd %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                96 => {
                    self.append_to_buffer(
                        c"vpunpcklbw %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                97 => {
                    self.append_to_buffer(
                        c"vpunpcklwd %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                98 => {
                    self.append_to_buffer(
                        c"vpunpckldq %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                99 => {
                    self.append_to_buffer(
                        c"vpacksswb %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                100 => {
                    self.append_to_buffer(
                        c"vpcmpgtb %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                101 => {
                    self.append_to_buffer(
                        c"vpcmpgtw %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                102 => {
                    self.append_to_buffer(
                        c"vpcmpgtd %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                103 => {
                    self.append_to_buffer(
                        c"vpackuswb %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                104 => {
                    self.append_to_buffer(
                        c"vpunpckhbw %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                105 => {
                    self.append_to_buffer(
                        c"vpunpckhwd %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                106 => {
                    self.append_to_buffer(
                        c"vpunpckhdq %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                107 => {
                    self.append_to_buffer(
                        c"vpackssdw %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                108 => {
                    self.append_to_buffer(
                        c"vpunpcklqdq %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                109 => {
                    self.append_to_buffer(
                        c"vpunpckhqdq %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                116 => {
                    self.append_to_buffer(
                        c"vpcmpeqb %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                117 => {
                    self.append_to_buffer(
                        c"vpcmpeqw %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                118 => {
                    self.append_to_buffer(
                        c"vpcmpeqd %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                212 => {
                    self.append_to_buffer(
                        c"vpaddq %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                213 => {
                    self.append_to_buffer(
                        c"vpmullw %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                216 => {
                    self.append_to_buffer(
                        c"vpsubusb %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                217 => {
                    self.append_to_buffer(
                        c"vpsubusw %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                218 => {
                    self.append_to_buffer(
                        c"vpminub %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                219 => {
                    self.append_to_buffer(
                        c"vpand %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                220 => {
                    self.append_to_buffer(
                        c"vpaddusb %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                221 => {
                    self.append_to_buffer(
                        c"vpaddusw %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                222 => {
                    self.append_to_buffer(
                        c"vpmaxub %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                223 => {
                    self.append_to_buffer(
                        c"vpandn %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                224 => {
                    self.append_to_buffer(
                        c"vpavgb %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                227 => {
                    self.append_to_buffer(
                        c"vpavgw %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                228 => {
                    self.append_to_buffer(
                        c"vpmulhuw %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                229 => {
                    self.append_to_buffer(
                        c"vpmulhw %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                232 => {
                    self.append_to_buffer(
                        c"vpsubsb %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                233 => {
                    self.append_to_buffer(
                        c"vpsubsw %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                234 => {
                    self.append_to_buffer(
                        c"vpminsw %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                235 => {
                    self.append_to_buffer(
                        c"vpor %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                236 => {
                    self.append_to_buffer(
                        c"vpaddsb %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                237 => {
                    self.append_to_buffer(
                        c"vpaddsw %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                238 => {
                    self.append_to_buffer(
                        c"vpmaxsw %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                239 => {
                    self.append_to_buffer(
                        c"vpxor %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                244 => {
                    self.append_to_buffer(
                        c"vpmuludq %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                245 => {
                    self.append_to_buffer(
                        c"vpmaddwd %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                248 => {
                    self.append_to_buffer(
                        c"vpsubb %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                249 => {
                    self.append_to_buffer(
                        c"vpsubw %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                250 => {
                    self.append_to_buffer(
                        c"vpsubd %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                251 => {
                    self.append_to_buffer(
                        c"vpsubq %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                252 => {
                    self.append_to_buffer(
                        c"vpaddb %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                253 => {
                    self.append_to_buffer(
                        c"vpaddw %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                254 => {
                    self.append_to_buffer(
                        c"vpaddd %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                209 => {
                    self.append_to_buffer(
                        c"vpsrlw %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                210 => {
                    self.append_to_buffer(
                        c"vpsrld %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                211 => {
                    self.append_to_buffer(
                        c"vpsrlq %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                225 => {
                    self.append_to_buffer(
                        c"vpsraw %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                226 => {
                    if self.is_evex() && self.evex_w() {
                        self.append_to_buffer(
                            c"vpsraq %s,%s,".p(),
                            rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                        );
                        current = current.offset(self.print_right_evex_operand(
                            current,
                            AssemblerTupleType::Mem128,
                            rt::MemberFn::new(
                                Self::name_of_avx_register_plain as unsafe fn(*const Self, i32) -> *const i8,
                            ),
                        ) as isize);
                    } else {
                        self.append_to_buffer(
                            c"vpsrad %s,%s,".p(),
                            rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                        );
                        current = current.offset(self.print_right_avx_operand(current) as isize);
                    }
                }
                241 => {
                    self.append_to_buffer(
                        c"vpsllw %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                242 => {
                    self.append_to_buffer(
                        c"vpslld %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                243 => {
                    self.append_to_buffer(
                        c"vpsllq %s,%s,".p(),
                        rt::va!(self.name_of_avx_register(regop), self.name_of_avx_register(vvvv)),
                    );
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                46 => {
                    self.append_to_buffer(c"vucomisd %s,".p(), rt::va!(self.name_of_avx_register(regop)));
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                81 => {
                    self.append_to_buffer(c"vsqrtpd %s,".p(), rt::va!(self.name_of_avx_register(regop)));
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                90 => {
                    self.append_to_buffer(c"vcvtpd2ps %s,".p(), rt::va!(self.name_of_xmm_register(regop)));
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                91 => {
                    self.append_to_buffer(c"vcvtps2dq %s,".p(), rt::va!(self.name_of_avx_register(regop)));
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                230 => {
                    self.append_to_buffer(c"vcvttpd2dq %s,".p(), rt::va!(self.name_of_xmm_register(regop)));
                    current = current.offset(self.print_right_avx_operand(current) as isize);
                }
                _ => {
                    self.unimplemented_instruction();
                }
            }
        } else {
            self.unimplemented_instruction();
        }
        rt::ptr_diff(current, data) as i32
    }

    /// Returns number of bytes used, including *data.
    pub unsafe fn fpu_instruction(&self, data: Ptr<u8>) -> i32 {
        let escape_opcode = *data;
        rt::dcheck!(0xD8 == (escape_opcode & 0xF8));
        let modrm_byte = *data.add(1);
        if modrm_byte >= 0xC0 {
            self.register_fpu_instruction(escape_opcode as i32, modrm_byte)
        } else {
            self.memory_fpu_instruction(escape_opcode as i32, modrm_byte as i32, data.add(1))
        }
    }

    pub unsafe fn memory_fpu_instruction(&self, escape_opcode: i32, modrm_byte: i32, modrm_start: Ptr<u8>) -> i32 {
        let mut mnem = c"?".p();
        let regop = (modrm_byte >> 3) & 7; // reg/op field of modrm byte.
        match escape_opcode {
            217 => match regop {
                0 => {
                    mnem = c"fld_s".p();
                }
                3 => {
                    mnem = c"fstp_s".p();
                }
                7 => {
                    mnem = c"fstcw".p();
                }
                _ => {
                    self.unimplemented_instruction();
                }
            },
            219 => match regop {
                0 => {
                    mnem = c"fild_s".p();
                }
                1 => {
                    mnem = c"fisttp_s".p();
                }
                2 => {
                    mnem = c"fist_s".p();
                }
                3 => {
                    mnem = c"fistp_s".p();
                }
                _ => {
                    self.unimplemented_instruction();
                }
            },
            221 => match regop {
                0 => {
                    mnem = c"fld_d".p();
                }
                3 => {
                    mnem = c"fstp_d".p();
                }
                _ => {
                    self.unimplemented_instruction();
                }
            },
            223 => match regop {
                5 => {
                    mnem = c"fild_d".p();
                }
                7 => {
                    mnem = c"fistp_d".p();
                }
                _ => {
                    self.unimplemented_instruction();
                }
            },
            _ => {
                self.unimplemented_instruction();
            }
        }
        self.append_to_buffer(c"%s ".p(), rt::va!(mnem));
        let count = self.print_right_operand(modrm_start);
        count.wrapping_add(1)
    }

    pub unsafe fn register_fpu_instruction(&self, escape_opcode: i32, modrm_byte: u8) -> i32 {
        let mut has_register = false; // Is the FPU register encoded in modrm_byte?
        let mut mnem = c"?".p();
        match escape_opcode {
            216 => {
                self.unimplemented_instruction();
            }
            217 => match (modrm_byte & 0xF8) as i32 {
                192 => {
                    mnem = c"fld".p();
                    has_register = true;
                }
                200 => {
                    mnem = c"fxch".p();
                    has_register = true;
                }
                _ => match modrm_byte {
                    224 => {
                        mnem = c"fchs".p();
                    }
                    225 => {
                        mnem = c"fabs".p();
                    }
                    227 => {
                        mnem = c"fninit".p();
                    }
                    228 => {
                        mnem = c"ftst".p();
                    }
                    232 => {
                        mnem = c"fld1".p();
                    }
                    235 => {
                        mnem = c"fldpi".p();
                    }
                    237 => {
                        mnem = c"fldln2".p();
                    }
                    238 => {
                        mnem = c"fldz".p();
                    }
                    240 => {
                        mnem = c"f2xm1".p();
                    }
                    241 => {
                        mnem = c"fyl2x".p();
                    }
                    242 => {
                        mnem = c"fptan".p();
                    }
                    245 => {
                        mnem = c"fprem1".p();
                    }
                    247 => {
                        mnem = c"fincstp".p();
                    }
                    248 => {
                        mnem = c"fprem".p();
                    }
                    252 => {
                        mnem = c"frndint".p();
                    }
                    253 => {
                        mnem = c"fscale".p();
                    }
                    254 => {
                        mnem = c"fsin".p();
                    }
                    255 => {
                        mnem = c"fcos".p();
                    }
                    _ => {
                        self.unimplemented_instruction();
                    }
                },
            },
            218 => {
                if modrm_byte == 0xE9 {
                    mnem = c"fucompp".p();
                } else {
                    self.unimplemented_instruction();
                }
            }
            219 => {
                if (modrm_byte & 0xF8) == 0xE8 {
                    mnem = c"fucomi".p();
                    has_register = true;
                } else if modrm_byte == 0xE2 {
                    mnem = c"fclex".p();
                } else if modrm_byte == 0xE3 {
                    mnem = c"fninit".p();
                } else {
                    self.unimplemented_instruction();
                }
            }
            220 => {
                has_register = true;
                match (modrm_byte & 0xF8) as i32 {
                    192 => {
                        mnem = c"fadd".p();
                    }
                    232 => {
                        mnem = c"fsub".p();
                    }
                    200 => {
                        mnem = c"fmul".p();
                    }
                    248 => {
                        mnem = c"fdiv".p();
                    }
                    _ => {
                        self.unimplemented_instruction();
                    }
                }
            }
            221 => {
                has_register = true;
                match (modrm_byte & 0xF8) as i32 {
                    192 => {
                        mnem = c"ffree".p();
                    }
                    216 => {
                        mnem = c"fstp".p();
                    }
                    _ => {
                        self.unimplemented_instruction();
                    }
                }
            }
            222 => {
                if modrm_byte == 0xD9 {
                    mnem = c"fcompp".p();
                } else {
                    has_register = true;
                    match (modrm_byte & 0xF8) as i32 {
                        192 => {
                            mnem = c"faddp".p();
                        }
                        232 => {
                            mnem = c"fsubp".p();
                        }
                        200 => {
                            mnem = c"fmulp".p();
                        }
                        248 => {
                            mnem = c"fdivp".p();
                        }
                        _ => {
                            self.unimplemented_instruction();
                        }
                    }
                }
            }
            223 => {
                if modrm_byte == 0xE0 {
                    mnem = c"fnstsw_ax".p();
                } else if (modrm_byte & 0xF8) == 0xE8 {
                    mnem = c"fucomip".p();
                    has_register = true;
                }
            }
            _ => {
                self.unimplemented_instruction();
            }
        }
        if has_register {
            self.append_to_buffer(c"%s st%d".p(), rt::va!(mnem, (modrm_byte & 7) as i32));
        } else {
            self.append_to_buffer(c"%s".p(), rt::va!(mnem));
        }
        2
    }

    /// Handle all two-byte opcodes, which start with 0x0F.
    /// These instructions may be affected by an 0x66, 0xF2, or 0xF3 prefix.
    pub unsafe fn two_byte_opcode_instruction(&self, data: Ptr<u8>) -> i32 {
        let opcode = *data.add(1);
        let mut current = data.add(2);
        // At return, "current" points to the start of the next instruction.
        let mut mnemonic = self.two_byte_mnemonic(opcode);
        // Not every instruction will use this, but it doesn't hurt to figure it out
        // here, since it doesn't update any pointers.
        let mut mod_: i32 = 0;
        let mut regop: i32 = 0;
        let mut rm: i32 = 0;
        self.get_modrm(*current, mod_.p(), regop.p(), rm.p());
        if self.operand_size == 0x66 {
            // These are three-byte opcodes, see three_byte_opcode_instruction.
            rt::dcheck!(0x38 != opcode);
            rt::dcheck!(0x3A != opcode);
            // 0x66 0x0F prefix.
            if opcode == 0xC1 {
                current = current.offset(self.print_operands(c"xadd".p(), OPER_REG_OP_ORDER, current) as isize);
            } else if opcode == 0x1F {
                current = current.add(1);
                if rm == 4 {
                    // SIB byte present.
                    current = current.add(1);
                }
                if mod_ == 1 {
                    // Byte displacement.
                    current = current.add(1);
                } else if mod_ == 2 {
                    // 32-bit displacement.
                    current = current.add(4);
                } // else no immediate displacement.
                self.append_to_buffer(c"nop".p(), rt::va!());
            } else if opcode == 0x10 {
                current = current.offset(self.print_operands(c"movupd".p(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
            } else if opcode == 0x11 {
                current = current.offset(self.print_operands(c"movupd".p(), XMMOPER_XMMREG_OP_ORDER, current) as isize);
            } else if opcode == 0x28 {
                current = current.offset(self.print_operands(c"movapd".p(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
            } else if opcode == 0x29 {
                current = current.offset(self.print_operands(c"movapd".p(), XMMOPER_XMMREG_OP_ORDER, current) as isize);
            } else if opcode == 0x6E {
                current = current.offset(
                    self.print_operands(
                        (if self.rex_w() {
                            Ptr::new(rt::literal(b"movq\0"))
                        } else {
                            Ptr::new(rt::literal(b"movd\0"))
                        })
                        .cast(),
                        XMMREG_OPER_OP_ORDER,
                        current,
                    ) as isize,
                );
            } else if opcode == 0x6F {
                current = current.offset(self.print_operands(c"movdqa".p(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
            } else if opcode == 0x7E {
                current = current.offset(
                    self.print_operands(
                        (if self.rex_w() {
                            Ptr::new(rt::literal(b"movq\0"))
                        } else {
                            Ptr::new(rt::literal(b"movd\0"))
                        })
                        .cast(),
                        OPER_XMMREG_OP_ORDER,
                        current,
                    ) as isize,
                );
            } else if opcode == 0x7F {
                current = current.offset(self.print_operands(c"movdqa".p(), XMMOPER_XMMREG_OP_ORDER, current) as isize);
            } else if opcode == 0xD6 {
                current = current.offset(self.print_operands(c"movq".p(), XMMOPER_XMMREG_OP_ORDER, current) as isize);
            } else if opcode == 0x50 {
                self.append_to_buffer(c"movmskpd %s,".p(), rt::va!(self.name_of_cpu_register(regop)));
                current = current.offset(self.print_right_xmm_operand(current) as isize);
            } else if opcode == 0x70 {
                current = current.offset(self.print_operands(c"pshufd".p(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
                self.append_to_buffer(c",0x%x".p(), rt::va!(*current as i32));
                current = current.add(1);
            } else if opcode == 0x71 {
                current = current.add(1);
                self.append_to_buffer(
                    c"ps%sw %s,%d".p(),
                    rt::va!(
                        *SF_STR.p().cast::<Ptr<i8>>().offset((regop / 2) as isize),
                        self.name_of_xmm_register(rm),
                        (*current & 0x7F) as i32
                    ),
                );
                current = current.add(1);
            } else if opcode == 0x72 {
                current = current.add(1);
                self.append_to_buffer(
                    c"ps%sd %s,%d".p(),
                    rt::va!(
                        *SF_STR.p().cast::<Ptr<i8>>().offset((regop / 2) as isize),
                        self.name_of_xmm_register(rm),
                        (*current & 0x7F) as i32
                    ),
                );
                current = current.add(1);
            } else if opcode == 0x73 {
                current = current.add(1);
                self.append_to_buffer(
                    c"ps%sq %s,%d".p(),
                    rt::va!(
                        *SF_STR.p().cast::<Ptr<i8>>().offset((regop / 2) as isize),
                        self.name_of_xmm_register(rm),
                        (*current & 0x7F) as i32
                    ),
                );
                current = current.add(1);
            } else if opcode == 0xB1 {
                current = current.offset(self.print_operands(c"cmpxchg".p(), OPER_REG_OP_ORDER, current) as isize);
            } else if opcode == 0xC2 {
                self.append_to_buffer(c"cmppd %s,".p(), rt::va!(self.name_of_xmm_register(regop)));
                current = current.offset(self.print_right_xmm_operand(current) as isize);
                self.append_to_buffer(
                    c",(%s)".p(),
                    rt::va!(*CMP_PSEUDO_OP.p().cast::<Ptr<i8>>().offset(*current as isize)),
                );
                current = current.add(1);
            } else if opcode == 0xC4 {
                current = current.offset(self.print_operands(c"pinsrw".p(), XMMREG_OPER_OP_ORDER, current) as isize);
                self.append_to_buffer(c",0x%x".p(), rt::va!((*current & 7) as i32));
                current = current.add(1);
            } else if opcode == 0xD7 {
                current = current.offset(self.print_operands(c"pmovmskb".p(), OPER_XMMREG_OP_ORDER, current) as isize);
            } else {
                match opcode {
                    84 => {
                        mnemonic = c"andpd".p();
                    }
                    85 => {
                        mnemonic = c"andnpd".p();
                    }
                    86 => {
                        mnemonic = c"orpd".p();
                    }
                    87 => {
                        mnemonic = c"xorpd".p();
                    }
                    88 => {
                        mnemonic = c"addpd".p();
                    }
                    89 => {
                        mnemonic = c"mulpd".p();
                    }
                    92 => {
                        mnemonic = c"subpd".p();
                    }
                    93 => {
                        mnemonic = c"minpd".p();
                    }
                    94 => {
                        mnemonic = c"divpd".p();
                    }
                    95 => {
                        mnemonic = c"maxpd".p();
                    }
                    96 => {
                        mnemonic = c"punpcklbw".p();
                    }
                    97 => {
                        mnemonic = c"punpcklwd".p();
                    }
                    98 => {
                        mnemonic = c"punpckldq".p();
                    }
                    99 => {
                        mnemonic = c"packsswb".p();
                    }
                    100 => {
                        mnemonic = c"pcmpgtb".p();
                    }
                    101 => {
                        mnemonic = c"pcmpgtw".p();
                    }
                    102 => {
                        mnemonic = c"pcmpgtd".p();
                    }
                    103 => {
                        mnemonic = c"packuswb".p();
                    }
                    104 => {
                        mnemonic = c"punpckhbw".p();
                    }
                    105 => {
                        mnemonic = c"punpckhwd".p();
                    }
                    106 => {
                        mnemonic = c"punpckhdq".p();
                    }
                    107 => {
                        mnemonic = c"packssdw".p();
                    }
                    108 => {
                        mnemonic = c"punpcklqdq".p();
                    }
                    109 => {
                        mnemonic = c"punpckhqdq".p();
                    }
                    116 => {
                        mnemonic = c"pcmpeqb".p();
                    }
                    117 => {
                        mnemonic = c"pcmpeqw".p();
                    }
                    118 => {
                        mnemonic = c"pcmpeqd".p();
                    }
                    212 => {
                        mnemonic = c"paddq".p();
                    }
                    213 => {
                        mnemonic = c"pmullw".p();
                    }
                    216 => {
                        mnemonic = c"psubusb".p();
                    }
                    217 => {
                        mnemonic = c"psubusw".p();
                    }
                    218 => {
                        mnemonic = c"pminub".p();
                    }
                    219 => {
                        mnemonic = c"pand".p();
                    }
                    220 => {
                        mnemonic = c"paddusb".p();
                    }
                    221 => {
                        mnemonic = c"paddusw".p();
                    }
                    222 => {
                        mnemonic = c"pmaxub".p();
                    }
                    223 => {
                        mnemonic = c"pandn".p();
                    }
                    224 => {
                        mnemonic = c"pavgb".p();
                    }
                    227 => {
                        mnemonic = c"pavgw".p();
                    }
                    228 => {
                        mnemonic = c"pmulhuw".p();
                    }
                    229 => {
                        mnemonic = c"pmulhw".p();
                    }
                    232 => {
                        mnemonic = c"psubsb".p();
                    }
                    233 => {
                        mnemonic = c"psubsw".p();
                    }
                    234 => {
                        mnemonic = c"pminsw".p();
                    }
                    235 => {
                        mnemonic = c"por".p();
                    }
                    236 => {
                        mnemonic = c"paddsb".p();
                    }
                    237 => {
                        mnemonic = c"paddsw".p();
                    }
                    238 => {
                        mnemonic = c"pmaxsw".p();
                    }
                    239 => {
                        mnemonic = c"pxor".p();
                    }
                    244 => {
                        mnemonic = c"pmuludq".p();
                    }
                    245 => {
                        mnemonic = c"pmaddwd".p();
                    }
                    248 => {
                        mnemonic = c"psubb".p();
                    }
                    249 => {
                        mnemonic = c"psubw".p();
                    }
                    250 => {
                        mnemonic = c"psubd".p();
                    }
                    251 => {
                        mnemonic = c"psubq".p();
                    }
                    252 => {
                        mnemonic = c"paddb".p();
                    }
                    253 => {
                        mnemonic = c"paddw".p();
                    }
                    254 => {
                        mnemonic = c"paddd".p();
                    }
                    209 => {
                        mnemonic = c"psrlw".p();
                    }
                    210 => {
                        mnemonic = c"psrld".p();
                    }
                    211 => {
                        mnemonic = c"psrlq".p();
                    }
                    225 => {
                        mnemonic = c"psraw".p();
                    }
                    226 => {
                        mnemonic = c"psrad".p();
                    }
                    241 => {
                        mnemonic = c"psllw".p();
                    }
                    242 => {
                        mnemonic = c"pslld".p();
                    }
                    243 => {
                        mnemonic = c"psllq".p();
                    }
                    46 => {
                        mnemonic = c"ucomisd".p();
                    }
                    81 => {
                        mnemonic = c"sqrtpd".p();
                    }
                    90 => {
                        mnemonic = c"cvtpd2ps".p();
                    }
                    91 => {
                        mnemonic = c"cvtps2dq".p();
                    }
                    230 => {
                        mnemonic = c"cvttpd2dq".p();
                    }
                    _ => {}
                }
                self.append_to_buffer(c"%s %s,".p(), rt::va!(mnemonic, self.name_of_xmm_register(regop)));
                current = current.offset(self.print_right_xmm_operand(current) as isize);
            }
        } else if self.group_1_prefix == 0xF2 {
            // Beginning of instructions with prefix 0xF2.
            if opcode == 0x10 {
                // MOVSD: Move scalar double-precision fp to/from/between XMM registers.
                current = current.offset(self.print_operands(c"movsd".p(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
            } else if opcode == 0x11 {
                current = current.offset(self.print_operands(c"movsd".p(), XMMOPER_XMMREG_OP_ORDER, current) as isize);
            } else if opcode == 0x12 {
                current =
                    current.offset(self.print_operands(c"movddup".p(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
            } else if opcode == 0x2A {
                // CVTSI2SD: integer to XMM double conversion.
                current = current.offset(self.print_operands(mnemonic, XMMREG_OPER_OP_ORDER, current) as isize);
            } else if opcode == 0x2C {
                // CVTTSD2SI:
                // Convert with truncation scalar double-precision FP to integer.
                self.append_to_buffer(
                    c"cvttsd2si%c %s,".p(),
                    rt::va!(self.operand_size_code() as i32, self.name_of_cpu_register(regop)),
                );
                current = current.offset(self.print_right_xmm_operand(current) as isize);
            } else if opcode == 0x2D {
                // CVTSD2SI: Convert scalar double-precision FP to integer.
                self.append_to_buffer(
                    c"cvtsd2si%c %s,".p(),
                    rt::va!(self.operand_size_code() as i32, self.name_of_cpu_register(regop)),
                );
                current = current.offset(self.print_right_xmm_operand(current) as isize);
            } else if opcode == 0x5B {
                // CVTTPS2DQ: Convert packed single-precision FP values to packed signed
                // doubleword integer values
                self.append_to_buffer(
                    c"cvttps2dq%c %s,".p(),
                    rt::va!(self.operand_size_code() as i32, self.name_of_cpu_register(regop)),
                );
                current = current.offset(self.print_right_xmm_operand(current) as isize);
            } else if (opcode & 0xF8) == 0x58 || opcode == 0x51 {
                // XMM arithmetic. Mnemonic was retrieved at the start of this function.
                current = current.offset(self.print_operands(mnemonic, XMMREG_XMMOPER_OP_ORDER, current) as isize);
            } else if opcode == 0x70 {
                current =
                    current.offset(self.print_operands(c"pshuflw".p(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
                self.append_to_buffer(c",%d".p(), rt::va!(*current as i32));
                current = current.add(1);
            } else if opcode == 0xC2 {
                self.append_to_buffer(
                    c"cmp%ssd %s,%s".p(),
                    rt::va!(
                        *CMP_PSEUDO_OP.p().cast::<Ptr<i8>>().offset(*current.add(1) as isize),
                        self.name_of_xmm_register(regop),
                        self.name_of_xmm_register(rm)
                    ),
                );
                current = current.add(2);
            } else if opcode == 0xF0 {
                current = current.offset(self.print_operands(c"lddqu".p(), XMMREG_OPER_OP_ORDER, current) as isize);
            } else if opcode == 0x7C {
                current = current.offset(self.print_operands(c"haddps".p(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
            } else {
                self.unimplemented_instruction();
            }
        } else if self.group_1_prefix == 0xF3 {
            // Instructions with prefix 0xF3.
            if opcode == 0x10 {
                // MOVSS: Move scalar double-precision fp to/from/between XMM registers.
                current = current.offset(self.print_operands(c"movss".p(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
            } else if opcode == 0x11 {
                current = current.offset(self.print_operands(c"movss".p(), OPER_XMMREG_OP_ORDER, current) as isize);
            } else if opcode == 0x16 {
                current =
                    current.offset(self.print_operands(c"movshdup".p(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
            } else if opcode == 0x2A {
                // CVTSI2SS: integer to XMM single conversion.
                current = current.offset(self.print_operands(mnemonic, XMMREG_OPER_OP_ORDER, current) as isize);
            } else if opcode == 0x2C {
                // CVTTSS2SI:
                // Convert with truncation scalar single-precision FP to dword integer.
                self.append_to_buffer(
                    c"cvttss2si%c %s,".p(),
                    rt::va!(self.operand_size_code() as i32, self.name_of_cpu_register(regop)),
                );
                current = current.offset(self.print_right_xmm_operand(current) as isize);
            } else if opcode == 0x70 {
                current =
                    current.offset(self.print_operands(c"pshufhw".p(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
                self.append_to_buffer(c",%d".p(), rt::va!(*current as i32));
                current = current.add(1);
            } else if opcode == 0x6F {
                current = current.offset(self.print_operands(c"movdqu".p(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
            } else if opcode == 0x7E {
                current = current.offset(self.print_operands(c"movq".p(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
            } else if opcode == 0x7F {
                current = current.offset(self.print_operands(c"movdqu".p(), XMMOPER_XMMREG_OP_ORDER, current) as isize);
            } else if (opcode & 0xF8) == 0x58 || opcode == 0x51 {
                // XMM arithmetic. Mnemonic was retrieved at the start of this function.
                current = current.offset(self.print_operands(mnemonic, XMMREG_XMMOPER_OP_ORDER, current) as isize);
            } else if opcode == 0xB8 {
                self.append_to_buffer(
                    c"popcnt%c %s,".p(),
                    rt::va!(self.operand_size_code() as i32, self.name_of_cpu_register(regop)),
                );
                current = current.offset(self.print_right_operand(current) as isize);
            } else if opcode == 0xBC {
                self.append_to_buffer(
                    c"tzcnt%c %s,".p(),
                    rt::va!(self.operand_size_code() as i32, self.name_of_cpu_register(regop)),
                );
                current = current.offset(self.print_right_operand(current) as isize);
            } else if opcode == 0xBD {
                self.append_to_buffer(
                    c"lzcnt%c %s,".p(),
                    rt::va!(self.operand_size_code() as i32, self.name_of_cpu_register(regop)),
                );
                current = current.offset(self.print_right_operand(current) as isize);
            } else if opcode == 0xC2 {
                self.append_to_buffer(
                    c"cmp%sss %s,%s".p(),
                    rt::va!(
                        *CMP_PSEUDO_OP.p().cast::<Ptr<i8>>().offset(*current.add(1) as isize),
                        self.name_of_xmm_register(regop),
                        self.name_of_xmm_register(rm)
                    ),
                );
                current = current.add(2);
            } else if opcode == 0xE6 {
                current =
                    current.offset(self.print_operands(c"cvtdq2pd".p(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
            } else if opcode == 0xAE {
                // incssp[d|q]
                self.append_to_buffer(c"incssp%c ".p(), rt::va!(self.operand_size_code() as i32));
                current = current.offset(self.print_right_operand(current) as isize);
            } else {
                self.unimplemented_instruction();
            }
        } else if opcode == 0x10 {
            // movups xmm, xmm/m128
            current = current.offset(self.print_operands(c"movups".p(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
        } else if opcode == 0x11 {
            // movups xmm/m128, xmm
            current = current.offset(self.print_operands(c"movups".p(), XMMOPER_XMMREG_OP_ORDER, current) as isize);
        } else if opcode == 0x12 {
            // movhlps xmm1, xmm2
            // movlps xmm1, m64
            if mod_ == 3 {
                current =
                    current.offset(self.print_operands(c"movhlps".p(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
            } else {
                current = current.offset(self.print_operands(c"movlps".p(), XMMREG_OPER_OP_ORDER, current) as isize);
            }
        } else if opcode == 0x13 {
            // movlps m64, xmm1
            current = current.offset(self.print_operands(c"movlps".p(), XMMOPER_XMMREG_OP_ORDER, current) as isize);
        } else if opcode == 0x16 {
            if mod_ == 3 {
                current =
                    current.offset(self.print_operands(c"movlhps".p(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
            } else {
                current = current.offset(self.print_operands(c"movhps".p(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
            }
        } else if opcode == 0x17 {
            current = current.offset(self.print_operands(c"movhps".p(), XMMOPER_XMMREG_OP_ORDER, current) as isize);
        } else if opcode == 0x1F {
            // NOP
            current = current.add(1);
            if rm == 4 {
                // SIB byte present.
                current = current.add(1);
            }
            if mod_ == 1 {
                // Byte displacement.
                current = current.add(1);
            } else if mod_ == 2 {
                // 32-bit displacement.
                current = current.add(4);
            } // else no immediate displacement.
            self.append_to_buffer(c"nop".p(), rt::va!());
        } else if opcode == 0x28 {
            current = current.offset(self.print_operands(c"movaps".p(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
        } else if opcode == 0x29 {
            current = current.offset(self.print_operands(c"movaps".p(), XMMOPER_XMMREG_OP_ORDER, current) as isize);
        } else if opcode == 0x2E {
            current = current.offset(self.print_operands(c"ucomiss".p(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
        } else if opcode == 0xA2 {
            // CPUID
            self.append_to_buffer(c"%s".p(), rt::va!(mnemonic));
        } else if (opcode & 0xF0) == 0x40 {
            // CMOVcc: conditional move.
            let condition = (opcode & 0x0F) as i32;
            let idesc = CMOV_INSTRUCTIONS.p().cast::<InstructionDesc>().offset(condition as isize);
            self.m().byte_size_operand = idesc.byte_size_operation;
            current = current.offset(self.print_operands(idesc.mnem, idesc.op_order, current) as isize);
        } else if opcode == 0xC0 {
            self.m().byte_size_operand = true;
            current = current.offset(self.print_operands(c"xadd".p(), OPER_REG_OP_ORDER, current) as isize);
        } else if opcode == 0xC1 {
            current = current.offset(self.print_operands(c"xadd".p(), OPER_REG_OP_ORDER, current) as isize);
        } else if opcode == 0xC2 {
            // cmpps xmm, xmm/m128, imm8
            self.append_to_buffer(c"cmpps %s,".p(), rt::va!(self.name_of_xmm_register(regop)));
            current = current.offset(self.print_right_xmm_operand(current) as isize);
            self.append_to_buffer(c",%s".p(), rt::va!(*CMP_PSEUDO_OP.p().cast::<Ptr<i8>>().offset(*current as isize)));
            current = current.add(1);
        } else if opcode == 0xC6 {
            // shufps xmm, xmm/m128, imm8
            self.append_to_buffer(c"shufps %s,".p(), rt::va!(self.name_of_xmm_register(regop)));
            current = current.offset(self.print_right_xmm_operand(current) as isize);
            self.append_to_buffer(c",%d".p(), rt::va!(*current as i32));
            current = current.add(1);
        } else if opcode >= 0xC8 && opcode <= 0xCF {
            // bswap
            let reg = (opcode as i32 - 0xC8) | if self.rex_b() { 8 } else { 0 };
            self.append_to_buffer(
                c"bswap%c %s".p(),
                rt::va!(self.operand_size_code() as i32, self.name_of_cpu_register(reg)),
            );
        } else if opcode == 0x50 {
            // movmskps reg, xmm
            self.append_to_buffer(c"movmskps %s,".p(), rt::va!(self.name_of_cpu_register(regop)));
            current = current.offset(self.print_right_xmm_operand(current) as isize);
        } else if (opcode & 0xF0) == 0x80 {
            // Jcc: Conditional jump (branch).
            current = data.offset(self.jump_conditional(data) as isize);
        } else if opcode == 0xBE || opcode == 0xBF || opcode == 0xB6 || opcode == 0xB7 || opcode == 0xAF {
            // Size-extending moves, IMUL.
            current = current.offset(self.print_operands(mnemonic, REG_OPER_OP_ORDER, current) as isize);
        } else if (opcode & 0xF0) == 0x90 {
            // SETcc: Set byte on condition. Needs pointer to beginning of instruction.
            current = data.offset(self.set_cc(data) as isize);
        } else if opcode == 0xA3 || opcode == 0xA5 || opcode == 0xAB || opcode == 0xAD {
            // BT (bit test), SHLD, BTS (bit test and set),
            // SHRD (double-precision shift)
            self.append_to_buffer(c"%s ".p(), rt::va!(mnemonic));
            current = current.offset(self.print_right_operand(current) as isize);
            if opcode == 0xAB || opcode == 0xA3 {
                // bt and bts don't use the cl register.
                self.append_to_buffer(c",%s".p(), rt::va!(self.name_of_cpu_register(regop)));
            } else {
                self.append_to_buffer(c",%s,cl".p(), rt::va!(self.name_of_cpu_register(regop)));
            }
        } else if opcode == 0xBA {
            // BTS / BTR (bit test and set/reset) with immediate
            mnemonic = if regop == 5 {
                c"bts".p()
            } else if regop == 6 {
                c"btr".p()
            } else {
                c"?".p()
            };
            self.append_to_buffer(c"%s ".p(), rt::va!(mnemonic));
            current = current.offset(self.print_right_operand(current) as isize);
            self.append_to_buffer(c",%d".p(), rt::va!(*current as i32));
            current = current.add(1);
        } else if opcode == 0xB8 || opcode == 0xBC || opcode == 0xBD {
            // POPCNT, CTZ, CLZ.
            self.append_to_buffer(c"%s%c ".p(), rt::va!(mnemonic, self.operand_size_code() as i32));
            self.append_to_buffer(c"%s,".p(), rt::va!(self.name_of_cpu_register(regop)));
            current = current.offset(self.print_right_operand(current) as isize);
        } else if opcode == 0x0B {
            self.append_to_buffer(c"ud2".p(), rt::va!());
        } else if opcode == 0xB0 || opcode == 0xB1 {
            // CMPXCHG.
            if opcode == 0xB0 {
                self.m().byte_size_operand = true;
            }
            current = current.offset(self.print_operands(mnemonic, OPER_REG_OP_ORDER, current) as isize);
        } else if opcode == 0xAE && (*data.add(2) & 0xF8) == 0xF0 {
            self.append_to_buffer(c"mfence".p(), rt::va!());
            current = data.add(3);
        } else if opcode == 0xAE && (*data.add(2) & 0xF8) == 0xE8 {
            self.append_to_buffer(c"lfence".p(), rt::va!());
            current = data.add(3);
        } else if opcode == 0xAE && regop == 3 && mod_ != 3 {
            self.append_to_buffer(c"stmxcsr ".p(), rt::va!());
            current = current.offset(self.print_right_operand(current) as isize);
        } else if opcode == 0x51 {
            current = current.offset(self.print_operands(c"sqrtps".p(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
        } else if opcode == 0x52 {
            current = current.offset(self.print_operands(c"rsqrtps".p(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
        } else if opcode == 0x53 {
            current = current.offset(self.print_operands(c"rcpps".p(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
        } else if opcode == 0x5A {
            current = current.offset(self.print_operands(c"cvtps2pd".p(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
        } else if opcode == 0x5B {
            current = current.offset(self.print_operands(c"cvtdq2ps".p(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
        } else if opcode == 0x14 {
            current = current.offset(self.print_operands(c"unpcklps".p(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
        } else if opcode == 0x54 {
            current = current.offset(self.print_operands(c"andps".p(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
        } else if opcode == 0x55 {
            current = current.offset(self.print_operands(c"andnps".p(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
        } else if opcode == 0x56 {
            current = current.offset(self.print_operands(c"orps".p(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
        } else if opcode == 0x57 {
            current = current.offset(self.print_operands(c"xorps".p(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
        } else if opcode == 0x58 {
            current = current.offset(self.print_operands(c"addps".p(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
        } else if opcode == 0x59 {
            current = current.offset(self.print_operands(c"mulps".p(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
        } else if opcode == 0x5C {
            current = current.offset(self.print_operands(c"subps".p(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
        } else if opcode == 0x5D {
            current = current.offset(self.print_operands(c"minps".p(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
        } else if opcode == 0x5E {
            current = current.offset(self.print_operands(c"divps".p(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
        } else if opcode == 0x5F {
            current = current.offset(self.print_operands(c"maxps".p(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
            // clang-format on
        } else {
            self.unimplemented_instruction();
        }
        rt::ptr_diff(current, data) as i32
    }

    /// Handle all three-byte opcodes, which start with 0x0F38 or 0x0F3A.
    /// These instructions may be affected by an 0x66, 0xF2, or 0xF3 prefix, but we
    /// only have instructions prefixed with 0x66 for now.
    pub unsafe fn three_byte_opcode_instruction(&self, data: Ptr<u8>) -> i32 {
        rt::dcheck!(0x0F == *data);
        // Only support 3-byte opcodes prefixed with 0x66 for now.
        rt::dcheck!(0x66 == self.operand_size);
        let second_byte = *data.add(1);
        let third_byte = *data.add(2);
        let mut current = data.add(3);
        let mut mod_: i32 = 0;
        let mut regop: i32 = 0;
        let mut rm: i32 = 0;
        self.get_modrm(*current, mod_.p(), regop.p(), rm.p());
        if second_byte == 0x38 {
            match third_byte {
                16 => {
                    current =
                        current.offset(self.print_operands(c"pblendvb".p(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
                    self.append_to_buffer(c",<xmm0>".p(), rt::va!());
                }
                20 => {
                    current =
                        current.offset(self.print_operands(c"blendvps".p(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
                    self.append_to_buffer(c",<xmm0>".p(), rt::va!());
                }
                21 => {
                    current =
                        current.offset(self.print_operands(c"blendvpd".p(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
                    self.append_to_buffer(c",<xmm0>".p(), rt::va!());
                }
                0 => {
                    current =
                        current.offset(self.print_operands(c"pshufb".p(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
                }
                1 => {
                    current =
                        current.offset(self.print_operands(c"phaddw".p(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
                }
                2 => {
                    current =
                        current.offset(self.print_operands(c"phaddd".p(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
                }
                4 => {
                    current = current
                        .offset(self.print_operands(c"pmaddubsw".p(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
                }
                8 => {
                    current =
                        current.offset(self.print_operands(c"psignb".p(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
                }
                9 => {
                    current =
                        current.offset(self.print_operands(c"psignw".p(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
                }
                10 => {
                    current =
                        current.offset(self.print_operands(c"psignd".p(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
                }
                11 => {
                    current =
                        current.offset(self.print_operands(c"pmulhrsw".p(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
                }
                28 => {
                    current =
                        current.offset(self.print_operands(c"pabsb".p(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
                }
                29 => {
                    current =
                        current.offset(self.print_operands(c"pabsw".p(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
                }
                30 => {
                    current =
                        current.offset(self.print_operands(c"pabsd".p(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
                }
                40 => {
                    current =
                        current.offset(self.print_operands(c"pmuldq".p(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
                }
                41 => {
                    current =
                        current.offset(self.print_operands(c"pcmpeqq".p(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
                }
                43 => {
                    current =
                        current.offset(self.print_operands(c"packusdw".p(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
                }
                56 => {
                    current =
                        current.offset(self.print_operands(c"pminsb".p(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
                }
                57 => {
                    current =
                        current.offset(self.print_operands(c"pminsd".p(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
                }
                58 => {
                    current =
                        current.offset(self.print_operands(c"pminuw".p(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
                }
                59 => {
                    current =
                        current.offset(self.print_operands(c"pminud".p(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
                }
                60 => {
                    current =
                        current.offset(self.print_operands(c"pmaxsb".p(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
                }
                61 => {
                    current =
                        current.offset(self.print_operands(c"pmaxsd".p(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
                }
                62 => {
                    current =
                        current.offset(self.print_operands(c"pmaxuw".p(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
                }
                63 => {
                    current =
                        current.offset(self.print_operands(c"pmaxud".p(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
                }
                64 => {
                    current =
                        current.offset(self.print_operands(c"pmulld".p(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
                }
                23 => {
                    current =
                        current.offset(self.print_operands(c"ptest".p(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
                }
                32 => {
                    current =
                        current.offset(self.print_operands(c"pmovsxbw".p(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
                }
                35 => {
                    current =
                        current.offset(self.print_operands(c"pmovsxwd".p(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
                }
                37 => {
                    current =
                        current.offset(self.print_operands(c"pmovsxdq".p(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
                }
                48 => {
                    current =
                        current.offset(self.print_operands(c"pmovzxbw".p(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
                }
                49 => {
                    current =
                        current.offset(self.print_operands(c"pmovzxbd".p(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
                }
                51 => {
                    current =
                        current.offset(self.print_operands(c"pmovzxwd".p(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
                }
                53 => {
                    current =
                        current.offset(self.print_operands(c"pmovzxdq".p(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
                }
                55 => {
                    current =
                        current.offset(self.print_operands(c"pcmpgtq".p(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
                }
                _ => {
                    self.unimplemented_instruction();
                }
            }
        } else if third_byte == 0x17 {
            current = current.offset(self.print_operands(c"extractps".p(), OPER_XMMREG_OP_ORDER, current) as isize);
            self.append_to_buffer(c",%d".p(), rt::va!((*current & 3) as i32));
            current = current.add(1);
        } else if third_byte == 8 {
            current = current.offset(self.print_operands(c"roundps".p(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
            self.append_to_buffer(c",0x%x".p(), rt::va!((*current & 3) as i32));
            current = current.add(1);
        } else if third_byte == 9 {
            current = current.offset(self.print_operands(c"roundpd".p(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
            self.append_to_buffer(c",0x%x".p(), rt::va!((*current & 3) as i32));
            current = current.add(1);
        } else if third_byte == 0x0A {
            current = current.offset(self.print_operands(c"roundss".p(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
            self.append_to_buffer(c",0x%x".p(), rt::va!((*current & 3) as i32));
            current = current.add(1);
        } else if third_byte == 0x0B {
            current = current.offset(self.print_operands(c"roundsd".p(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
            self.append_to_buffer(c",0x%x".p(), rt::va!((*current & 3) as i32));
            current = current.add(1);
        } else if third_byte == 0x0E {
            current = current.offset(self.print_operands(c"pblendw".p(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
            self.append_to_buffer(c",0x%x".p(), rt::va!(*current as i32));
            current = current.add(1);
        } else if third_byte == 0x0F {
            current = current.offset(self.print_operands(c"palignr".p(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
            self.append_to_buffer(c",0x%x".p(), rt::va!(*current as i32));
            current = current.add(1);
        } else if third_byte == 0x14 {
            current = current.offset(self.print_operands(c"pextrb".p(), OPER_XMMREG_OP_ORDER, current) as isize);
            self.append_to_buffer(c",%d".p(), rt::va!((*current & 0xf) as i32));
            current = current.add(1);
        } else if third_byte == 0x15 {
            current = current.offset(self.print_operands(c"pextrw".p(), OPER_XMMREG_OP_ORDER, current) as isize);
            self.append_to_buffer(c",%d".p(), rt::va!((*current & 7) as i32));
            current = current.add(1);
        } else if third_byte == 0x16 {
            let mnem =
                (if self.rex_w() { Ptr::new(rt::literal(b"pextrq\0")) } else { Ptr::new(rt::literal(b"pextrd\0")) })
                    .cast::<i8>();
            current = current.offset(self.print_operands(mnem, OPER_XMMREG_OP_ORDER, current) as isize);
            self.append_to_buffer(c",%d".p(), rt::va!((*current & 3) as i32));
            current = current.add(1);
        } else if third_byte == 0x20 {
            current = current.offset(self.print_operands(c"pinsrb".p(), XMMREG_OPER_OP_ORDER, current) as isize);
            self.append_to_buffer(c",%d".p(), rt::va!((*current & 0xf) as i32));
            current = current.add(1);
        } else if third_byte == 0x21 {
            current = current.offset(self.print_operands(c"insertps".p(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
            self.append_to_buffer(c",0x%x".p(), rt::va!(*current as i32));
            current = current.add(1);
        } else if third_byte == 0x22 {
            let mnem =
                (if self.rex_w() { Ptr::new(rt::literal(b"pinsrq\0")) } else { Ptr::new(rt::literal(b"pinsrd\0")) })
                    .cast::<i8>();
            current = current.offset(self.print_operands(mnem, XMMREG_OPER_OP_ORDER, current) as isize);
            self.append_to_buffer(c",%d".p(), rt::va!((*current & 3) as i32));
            current = current.add(1);
        } else {
            self.unimplemented_instruction();
        }
        rt::ptr_diff(current, data) as i32
    }

    /// Mnemonics for two-byte opcode instructions starting with 0x0F.
    /// The argument is the second byte of the two-byte opcode.
    /// Returns nullptr if the instruction is not handled here.
    pub unsafe fn two_byte_mnemonic(&self, opcode: u8) -> Ptr<i8> {
        if opcode >= 0xC8 && opcode <= 0xCF {
            return c"bswap".p();
        }
        match opcode {
            31 => c"nop".p(),
            // F2/F3 prefix.
            42 => (if self.group_1_prefix == 0xF2 {
                Ptr::new(rt::literal(b"cvtsi2sd\0"))
            } else {
                Ptr::new(rt::literal(b"cvtsi2ss\0"))
            })
            .cast(),
            // F2/F3 prefix.
            81 => (if self.group_1_prefix == 0xF2 {
                Ptr::new(rt::literal(b"sqrtsd\0"))
            } else {
                Ptr::new(rt::literal(b"sqrtss\0"))
            })
            .cast(),
            // F2/F3 prefix.
            88 => (if self.group_1_prefix == 0xF2 {
                Ptr::new(rt::literal(b"addsd\0"))
            } else {
                Ptr::new(rt::literal(b"addss\0"))
            })
            .cast(),
            // F2/F3 prefix.
            89 => (if self.group_1_prefix == 0xF2 {
                Ptr::new(rt::literal(b"mulsd\0"))
            } else {
                Ptr::new(rt::literal(b"mulss\0"))
            })
            .cast(),
            // F2/F3 prefix.
            90 => (if self.group_1_prefix == 0xF2 {
                Ptr::new(rt::literal(b"cvtsd2ss\0"))
            } else {
                Ptr::new(rt::literal(b"cvtss2sd\0"))
            })
            .cast(),
            // F2/F3 prefix.
            91 => c"cvttps2dq".p(),
            // F2/F3 prefix.
            93 => (if self.group_1_prefix == 0xF2 {
                Ptr::new(rt::literal(b"minsd\0"))
            } else {
                Ptr::new(rt::literal(b"minss\0"))
            })
            .cast(),
            // F2/F3 prefix.
            92 => (if self.group_1_prefix == 0xF2 {
                Ptr::new(rt::literal(b"subsd\0"))
            } else {
                Ptr::new(rt::literal(b"subss\0"))
            })
            .cast(),
            // F2/F3 prefix.
            94 => (if self.group_1_prefix == 0xF2 {
                Ptr::new(rt::literal(b"divsd\0"))
            } else {
                Ptr::new(rt::literal(b"divss\0"))
            })
            .cast(),
            // F2/F3 prefix.
            95 => (if self.group_1_prefix == 0xF2 {
                Ptr::new(rt::literal(b"maxsd\0"))
            } else {
                Ptr::new(rt::literal(b"maxss\0"))
            })
            .cast(),
            162 => c"cpuid".p(),
            163 => c"bt".p(),
            165 => c"shld".p(),
            171 => c"bts".p(),
            173 => c"shrd".p(),
            175 => c"imul".p(),
            176 | 177 => c"cmpxchg".p(),
            182 => c"movzxb".p(),
            183 => c"movzxw".p(),
            188 => c"bsf".p(),
            189 => c"bsr".p(),
            190 => c"movsxb".p(),
            191 => c"movsxw".p(),
            194 => c"cmpss".p(),
            _ => Ptr::null(),
        }
    }

    /// Returns number of bytes used, including *data.
    pub unsafe fn apx_instruction(&self, mut data: Ptr<u8>) -> i32 {
        let start = data;
        let opcode = *data;
        data = data.add(1);
        let size_code = self.evex_operand_size_code();
        let is_w = self.evex_w();
        let has_nd = self.evex_nd();
        let mut mod_: i32 = 0;
        let mut regop: i32 = 0;
        let mut rm: i32 = 0;
        self.get_modrm(*data, mod_.p(), regop.p(), rm.p());
        let full_regop = self.evex_reg(regop);
        let full_rm = self.evex_rm_gpr(rm);
        let ndd_reg = self.evex_ndd_reg();
        // Synthesize rex for print_right_operand.
        let mut synth_rex: u8 = 0x40;
        if (self.evex_byte1 & 0x80) == 0 {
            synth_rex |= 4;
        }
        if (self.evex_byte1 & 0x40) == 0 {
            synth_rex |= 2;
        }
        if (self.evex_byte1 & 0x20) == 0 {
            synth_rex |= 1;
        }
        if is_w {
            synth_rex |= 8;
        }
        self.set_rex(synth_rex);
        let is_ccmp_ctest_opcode = opcode == 0x38
            || opcode == 0x39
            || opcode == 0x3A
            || opcode == 0x3B
            || opcode == 0x80
            || opcode == 0x81
            || opcode == 0x83
            || opcode == 0x84
            || opcode == 0x85
            || opcode == 0xF6
            || opcode == 0xF7;
        if !has_nd && is_ccmp_ctest_opcode {
            let scc = self.evex_scc();
            let cc_suffix = *CONDITIONAL_CODE_SUFFIX.p().cast::<Ptr<i8>>().offset(scc as isize);
            match opcode {
                56 => {
                    self.append_to_buffer(c"ccmpb%s ".p(), rt::va!(cc_suffix));
                    data = data.offset(self.print_right_byte_operand(data) as isize);
                    self.append_to_buffer(c",%s".p(), rt::va!(self.name_of_byte_cpu_register(full_regop & 0xF)));
                }
                57 => {
                    self.append_to_buffer(c"ccmp%s%c ".p(), rt::va!(cc_suffix, size_code as i32));
                    data = data.offset(self.print_right_operand(data) as isize);
                    self.append_to_buffer(c",%s".p(), rt::va!(self.name_of_cpu_register(full_regop & 0xF)));
                }
                58 => {
                    self.append_to_buffer(
                        c"ccmpb%s %s,".p(),
                        rt::va!(cc_suffix, self.name_of_byte_cpu_register(full_regop & 0xF)),
                    );
                    data = data.offset(self.print_right_byte_operand(data) as isize);
                }
                59 => {
                    self.append_to_buffer(
                        c"ccmp%s%c %s,".p(),
                        rt::va!(cc_suffix, size_code as i32, self.name_of_cpu_register(full_regop & 0xF)),
                    );
                    data = data.offset(self.print_right_operand(data) as isize);
                }
                128 => {
                    self.append_to_buffer(c"ccmpb%s ".p(), rt::va!(cc_suffix));
                    data = data.offset(self.print_right_byte_operand(data) as isize);
                    self.append_to_buffer(c",0x%x".p(), rt::va!(*data as i32));
                    data = data.add(1);
                }
                129 => {
                    self.append_to_buffer(c"ccmp%s%c ".p(), rt::va!(cc_suffix, size_code as i32));
                    data = data.offset(self.print_right_operand(data) as isize);
                    if self.evex_pp_66() {
                        self.append_to_buffer(c",0x%x".p(), rt::va!(imm16(data) as i32));
                        data = data.add(2);
                    } else {
                        self.append_to_buffer(c",0x%x".p(), rt::va!(imm32(data)));
                        data = data.add(4);
                    }
                }
                131 => {
                    self.append_to_buffer(c"ccmp%s%c ".p(), rt::va!(cc_suffix, size_code as i32));
                    data = data.offset(self.print_right_operand(data) as isize);
                    self.append_to_buffer(c",0x%x".p(), rt::va!(imm8(data) as i32));
                    data = data.add(1);
                }
                132 => {
                    self.append_to_buffer(c"ctestb%s ".p(), rt::va!(cc_suffix));
                    data = data.offset(self.print_right_byte_operand(data) as isize);
                    self.append_to_buffer(c",%s".p(), rt::va!(self.name_of_byte_cpu_register(full_regop & 0xF)));
                }
                133 => {
                    self.append_to_buffer(c"ctest%s%c ".p(), rt::va!(cc_suffix, size_code as i32));
                    data = data.offset(self.print_right_operand(data) as isize);
                    self.append_to_buffer(c",%s".p(), rt::va!(self.name_of_cpu_register(full_regop & 0xF)));
                }
                246 => {
                    self.append_to_buffer(c"ctestb%s ".p(), rt::va!(cc_suffix));
                    data = data.offset(self.print_right_byte_operand(data) as isize);
                    self.append_to_buffer(c",0x%x".p(), rt::va!(*data as i32));
                    data = data.add(1);
                }
                247 => {
                    self.append_to_buffer(c"ctest%s%c ".p(), rt::va!(cc_suffix, size_code as i32));
                    data = data.offset(self.print_right_operand(data) as isize);
                    if self.evex_pp_66() {
                        self.append_to_buffer(c",0x%x".p(), rt::va!(imm16(data) as i32));
                        data = data.add(2);
                    } else {
                        self.append_to_buffer(c",0x%x".p(), rt::va!(imm32(data)));
                        data = data.add(4);
                    }
                }
                _ => {
                    self.unimplemented_instruction();
                    data = data.add(1);
                }
            }
            return rt::ptr_diff(data, start) as i32;
        }
        // SETZUCC.
        if self.evex_pp_f2() && has_nd && opcode >= 0x40 && opcode <= 0x4F {
            let cc = opcode as i32 - 0x40;
            let cc_suffix = *CONDITIONAL_CODE_SUFFIX.p().cast::<Ptr<i8>>().offset(cc as isize);
            self.append_to_buffer(c"setzu%s ".p(), rt::va!(cc_suffix));
            data = data.offset(self.print_right_operand(data) as isize);
            return rt::ptr_diff(data, start) as i32;
        }
        // CMOVcc and CFCMOVcc.
        if opcode >= 0x40 && opcode <= 0x4F {
            let cc = opcode as i32 - 0x40;
            let cc_suffix = *CONDITIONAL_CODE_SUFFIX.p().cast::<Ptr<i8>>().offset(cc as isize);
            let nf_set = (self.evex_byte3 & 4) != 0;
            if !has_nd && nf_set {
                self.append_to_buffer(
                    c"cmov%s%c %s,%s,".p(),
                    rt::va!(
                        cc_suffix,
                        size_code as i32,
                        self.name_of_cpu_register(ndd_reg & 0xF),
                        self.name_of_cpu_register(full_regop & 0xF)
                    ),
                );
                data = data.offset(self.print_right_operand(data) as isize);
            } else if !has_nd && !nf_set {
                self.append_to_buffer(
                    c"cfcmov%s%c %s,".p(),
                    rt::va!(cc_suffix, size_code as i32, self.name_of_cpu_register(full_regop & 0xF)),
                );
                data = data.offset(self.print_right_operand(data) as isize);
            } else if has_nd && !nf_set {
                self.append_to_buffer(c"cfcmov%s%c ".p(), rt::va!(cc_suffix, size_code as i32));
                data = data.offset(self.print_right_operand(data) as isize);
                self.append_to_buffer(c",%s".p(), rt::va!(self.name_of_cpu_register(full_regop & 0xF)));
            } else {
                self.append_to_buffer(
                    c"cfcmov%s%c %s,%s,".p(),
                    rt::va!(
                        cc_suffix,
                        size_code as i32,
                        self.name_of_cpu_register(ndd_reg & 0xF),
                        self.name_of_cpu_register(full_regop & 0xF)
                    ),
                );
                data = data.offset(self.print_right_operand(data) as isize);
            }
            return rt::ptr_diff(data, start) as i32;
        }
        // NDD arithmetic.
        if has_nd {
            let mut mnem: Ptr<i8> = Ptr::null();
            match opcode {
                0 | 1 | 2 | 3 => {
                    mnem = c"add".p();
                }
                8 | 9 | 10 | 11 => {
                    mnem = c"or".p();
                }
                16 | 17 | 18 | 19 => {
                    mnem = c"adc".p();
                }
                24 | 25 | 26 | 27 => {
                    mnem = c"sbb".p();
                }
                32 | 33 | 34 | 35 => {
                    mnem = c"and".p();
                }
                40 | 41 | 42 | 43 => {
                    mnem = c"sub".p();
                }
                48 | 49 | 50 | 51 => {
                    mnem = c"xor".p();
                }
                _ => {}
            }
            if !mnem.is_null() {
                let is_byte = (opcode & 1) == 0;
                let reg_is_dst = (opcode & 2) != 0;
                if is_byte {
                    if reg_is_dst {
                        self.append_to_buffer(
                            c"%sb %s,%s,".p(),
                            rt::va!(
                                mnem,
                                self.name_of_byte_cpu_register(ndd_reg & 0xF),
                                self.name_of_byte_cpu_register(full_regop & 0xF)
                            ),
                        );
                        data = data.offset(self.print_right_byte_operand(data) as isize);
                    } else {
                        self.append_to_buffer(
                            c"%sb %s,".p(),
                            rt::va!(mnem, self.name_of_byte_cpu_register(ndd_reg & 0xF)),
                        );
                        data = data.offset(self.print_right_byte_operand(data) as isize);
                        self.append_to_buffer(c",%s".p(), rt::va!(self.name_of_byte_cpu_register(full_regop & 0xF)));
                    }
                } else if reg_is_dst {
                    self.append_to_buffer(
                        c"%s%c %s,%s,".p(),
                        rt::va!(
                            mnem,
                            size_code as i32,
                            self.name_of_cpu_register(ndd_reg & 0xF),
                            self.name_of_cpu_register(full_regop & 0xF)
                        ),
                    );
                    data = data.offset(self.print_right_operand(data) as isize);
                } else {
                    self.append_to_buffer(
                        c"%s%c %s,".p(),
                        rt::va!(mnem, size_code as i32, self.name_of_cpu_register(ndd_reg & 0xF)),
                    );
                    data = data.offset(self.print_right_operand(data) as isize);
                    self.append_to_buffer(c",%s".p(), rt::va!(self.name_of_cpu_register(full_regop & 0xF)));
                }
                return rt::ptr_diff(data, start) as i32;
            }
            // NDD immediate arithmetic.
            if opcode == 0x80 || opcode == 0x81 || opcode == 0x83 {
                let mut imm_mnem: Ptr<i8> = Ptr::null();
                let subcode = regop & 7;
                match subcode {
                    0 => {
                        imm_mnem = c"add".p();
                    }
                    1 => {
                        imm_mnem = c"or".p();
                    }
                    2 => {
                        imm_mnem = c"adc".p();
                    }
                    3 => {
                        imm_mnem = c"sbb".p();
                    }
                    4 => {
                        imm_mnem = c"and".p();
                    }
                    5 => {
                        imm_mnem = c"sub".p();
                    }
                    6 => {
                        imm_mnem = c"xor".p();
                    }
                    7 => {
                        imm_mnem = c"cmp".p();
                    }
                    _ => {}
                }
                if opcode == 0x80 {
                    self.append_to_buffer(
                        c"%sb %s,".p(),
                        rt::va!(imm_mnem, self.name_of_byte_cpu_register(ndd_reg & 0xF)),
                    );
                    data = data.offset(self.print_right_byte_operand(data) as isize);
                    self.append_to_buffer(c",0x%x".p(), rt::va!(*data as i32));
                    data = data.add(1);
                } else if opcode == 0x83 {
                    self.append_to_buffer(
                        c"%s%c %s,".p(),
                        rt::va!(imm_mnem, size_code as i32, self.name_of_cpu_register(ndd_reg & 0xF)),
                    );
                    data = data.offset(self.print_right_operand(data) as isize);
                    self.append_to_buffer(c",0x%x".p(), rt::va!(imm8(data) as i32));
                    data = data.add(1);
                } else {
                    // 0x81
                    self.append_to_buffer(
                        c"%s%c %s,".p(),
                        rt::va!(imm_mnem, size_code as i32, self.name_of_cpu_register(ndd_reg & 0xF)),
                    );
                    data = data.offset(self.print_right_operand(data) as isize);
                    if self.evex_pp_66() {
                        self.append_to_buffer(c",0x%x".p(), rt::va!(imm16(data) as i32));
                        data = data.add(2);
                    } else {
                        self.append_to_buffer(c",0x%x".p(), rt::va!(imm32(data)));
                        data = data.add(4);
                    }
                }
                return rt::ptr_diff(data, start) as i32;
            }
            // NDD NOT/NEG.
            if opcode == 0xF7 || opcode == 0xF6 {
                let subcode = regop & 7;
                let mut f7_mnem: Ptr<i8> = Ptr::null();
                match subcode {
                    2 => {
                        f7_mnem = c"not".p();
                    }
                    3 => {
                        f7_mnem = c"neg".p();
                    }
                    _ => {}
                }
                if !f7_mnem.is_null() {
                    if opcode == 0xF6 {
                        self.append_to_buffer(
                            c"%sb %s,".p(),
                            rt::va!(f7_mnem, self.name_of_byte_cpu_register(ndd_reg & 0xF)),
                        );
                        data = data.offset(self.print_right_byte_operand(data) as isize);
                    } else {
                        self.append_to_buffer(
                            c"%s%c %s,".p(),
                            rt::va!(f7_mnem, size_code as i32, self.name_of_cpu_register(ndd_reg & 0xF)),
                        );
                        data = data.offset(self.print_right_operand(data) as isize);
                    }
                    return rt::ptr_diff(data, start) as i32;
                }
            }
            // NDD shift.
            if opcode == 0xC1 || opcode == 0xD1 || opcode == 0xD3 {
                let mut shift_mnem: Ptr<i8> = Ptr::null();
                let subcode = regop & 7;
                match subcode {
                    0 => {
                        shift_mnem = c"rol".p();
                    }
                    1 => {
                        shift_mnem = c"ror".p();
                    }
                    2 => {
                        shift_mnem = c"rcl".p();
                    }
                    3 => {
                        shift_mnem = c"rcr".p();
                    }
                    4 => {
                        shift_mnem = c"shl".p();
                    }
                    5 => {
                        shift_mnem = c"shr".p();
                    }
                    7 => {
                        shift_mnem = c"sar".p();
                    }
                    _ => {}
                }
                if !shift_mnem.is_null() {
                    self.append_to_buffer(
                        c"%s%c %s,".p(),
                        rt::va!(shift_mnem, size_code as i32, self.name_of_cpu_register(ndd_reg & 0xF)),
                    );
                    data = data.offset(self.print_right_operand(data) as isize);
                    if opcode == 0xC1 {
                        self.append_to_buffer(c",0x%x".p(), rt::va!(*data as i32));
                        data = data.add(1);
                    } else if opcode == 0xD1 {
                        self.append_to_buffer(c",1".p(), rt::va!());
                    } else {
                        self.append_to_buffer(c",cl".p(), rt::va!());
                    }
                    return rt::ptr_diff(data, start) as i32;
                }
            }
            // NDD imul.
            if opcode == 0xAF {
                self.append_to_buffer(
                    c"imul%c %s,%s,".p(),
                    rt::va!(
                        size_code as i32,
                        self.name_of_cpu_register(ndd_reg & 0xF),
                        self.name_of_cpu_register(full_regop & 0xF)
                    ),
                );
                data = data.offset(self.print_right_operand(data) as isize);
                return rt::ptr_diff(data, start) as i32;
            }
            // Push2/Pop2.
            if opcode == 0xFF {
                let subcode = regop & 7;
                if subcode == 6 {
                    let is_pq = is_w;
                    self.append_to_buffer(
                        c"%s %s,%s".p(),
                        rt::va!(
                            if is_pq { c"push2pq".p() } else { c"push2q".p() },
                            self.name_of_cpu_register(ndd_reg & 0xF),
                            self.name_of_cpu_register(full_rm & 0xF)
                        ),
                    );
                    data = data.add(1); // modrm
                    return rt::ptr_diff(data, start) as i32;
                }
            }
            if opcode == 0x8F {
                let subcode = regop & 7;
                if subcode == 0 {
                    let is_pq = is_w;
                    self.append_to_buffer(
                        c"%s %s,%s".p(),
                        rt::va!(
                            if is_pq { c"pop2pq".p() } else { c"pop2q".p() },
                            self.name_of_cpu_register(ndd_reg & 0xF),
                            self.name_of_cpu_register(full_rm & 0xF)
                        ),
                    );
                    data = data.add(1); // modrm
                    return rt::ptr_diff(data, start) as i32;
                }
            }
        }
        self.unimplemented_instruction();
        rt::ptr_diff(data, start) as i32
    }

    /// Returns number of bytes used, including *data.
    pub unsafe fn rex2_instruction(&self, mut data: Ptr<u8>) -> i32 {
        let start = data;
        let is_map1 = self.rex2_m();
        let is_w = self.rex2_w();
        // Synthesize rex for print_right_operand.
        let mut synth_rex: u8 = 0x40;
        if (self.rex2_byte1 & 4) != 0 {
            synth_rex |= 4;
        }
        if (self.rex2_byte1 & 2) != 0 {
            synth_rex |= 2;
        }
        if (self.rex2_byte1 & 1) != 0 {
            synth_rex |= 1;
        }
        if is_w {
            synth_rex |= 8;
        }
        self.set_rex(synth_rex);
        let opcode = *data;
        data = data.add(1);
        if !is_map1 {
            if opcode >= 0x50 && opcode <= 0x57 {
                let reg = self.rex2_base_reg((opcode & 7) as i32);
                self.append_to_buffer(c"pushpq %s".p(), rt::va!(self.name_of_cpu_register(reg & 0xF)));
                return rt::ptr_diff(data, start) as i32;
            }
            if opcode >= 0x58 && opcode <= 0x5F {
                let reg = self.rex2_base_reg((opcode & 7) as i32);
                self.append_to_buffer(c"poppq %s".p(), rt::va!(self.name_of_cpu_register(reg & 0xF)));
                return rt::ptr_diff(data, start) as i32;
            }
            if opcode == 0xA1 {
                let target = imm64(data);
                self.append_to_buffer(c"jmpabs 0x%lx".p(), rt::va!(target));
                data = data.add(8);
                return rt::ptr_diff(data, start) as i32;
            }
        }
        self.unimplemented_instruction();
        rt::ptr_diff(data, start) as i32
    }

    /// Writes one disassembled instruction into 'buffer' (0-terminated).
    /// Returns the length of the disassembled machine instruction in bytes.
    /// Disassembles the instruction at instr, and writes it into out_buffer.
    pub unsafe fn instruction_decode(&self, out_buffer: Vector<i8>, instr: Ptr<u8>) -> i32 {
        self.m().tmp_buffer_pos = 0; // starting to write as position 0
        let mut data = instr;
        // Will be set to false if the current instruction
        // is not in 'instructions' table.
        let mut processed = true;
        let mut current: u8 = 0;
        // Scan for prefixes.
        loop {
            current = *data;
            if current as i32 == OPERAND_SIZE_OVERRIDE_PREFIX as i32 {
                // Group 3 prefix.
                self.m().operand_size = current;
            } else if (current & 0xF0) == 0x40 {
                // REX prefix.
                self.set_rex(current);
                if self.rex_w() {
                    self.append_to_buffer(c"REX.W ".p(), rt::va!());
                }
            } else if (current & 0xFE) == 0xF2 {
                // Group 1 prefix (0xF2 or 0xF3).
                self.m().group_1_prefix = current;
            } else if current as i32 == LOCK_PREFIX as i32 {
                self.append_to_buffer(c"lock ".p(), rt::va!());
            } else if current as i32 == VEX3_PREFIX as i32 {
                self.m().vex_byte0 = current;
                self.m().vex_byte1 = *data.add(1);
                self.m().vex_byte2 = *data.add(2);
                self.set_rex((0x40 | (!(self.vex_byte1 as i32 >> 5) & 7) | ((self.vex_byte2 as i32 >> 4) & 8)) as u8);
                data = data.add(3);
                // Vex is the last prefix.
                break;
            } else if current as i32 == VEX2_PREFIX as i32 {
                self.m().vex_byte0 = current;
                self.m().vex_byte1 = *data.add(1);
                self.set_rex((0x40 | (!(self.vex_byte1 as i32 >> 5) & 4)) as u8);
                data = data.add(2);
                // Vex is the last prefix.
                break;
            } else if current as i32 == EVEX_PREFIX as i32 {
                self.m().evex_byte0 = current;
                self.m().evex_byte1 = *data.add(1);
                self.m().evex_byte2 = *data.add(2);
                self.m().evex_byte3 = *data.add(3);
                data = data.add(4);
                // EVEX is the last prefix.
                break;
            } else if current as i32 == REX2_PREFIX as i32 {
                self.m().rex2_byte0 = current;
                self.m().rex2_byte1 = *data.add(1);
                data = data.add(2);
                // REX2 is the last prefix.
                break;
            } else if current as i32 == SEGMENT_FS_OVERRIDE_PREFIX as i32 {
                self.m().segment_prefix = current;
            } else if current as i32 == ADDRESS_SIZE_OVERRIDE_PREFIX as i32 {
                self.m().address_size_prefix = current;
            } else {
                // Not a prefix - an opcode.
                break;
            }
            data = data.add(1);
        }
        // Decode AVX instructions.
        if self.vex_byte0 != 0 {
            processed = true;
            data = data.offset(self.avx_vector_instruction(data) as isize);
        } else if self.is_evex() {
            processed = true;
            // Route EVEX by opcode map. APX promotes legacy-integer instructions into
            // map 4, which apx_instruction decodes; every other map is an AVX10/AVX-512
            // vector instruction and shares avx_vector_instruction with the VEX forms.
            if self.evex_map4() {
                data = data.offset(self.apx_instruction(data) as isize);
            } else {
                data = data.offset(self.avx_vector_instruction(data) as isize);
            }
        } else if self.is_rex2() {
            processed = true;
            data = data.offset(self.rex2_instruction(data) as isize);
        } else if self.segment_prefix != 0 && self.address_size_prefix != 0 {
            if *data == 0x90 && *data.add(1) == 0x90 && *data.add(2) == 0x90 {
                self.append_to_buffer(c"sscmark".p(), rt::va!());
                processed = true;
                data = data.add(3);
            }
        } else {
            let idesc = self.instruction_table.get(current);
            self.m().byte_size_operand = idesc.byte_size_operation;
            match idesc.type_ {
                InstructionType::ZERO_OPERANDS_INSTR => {
                    if (current >= 0xA4 && current <= 0xA7) || (current >= 0xAA && current <= 0xAD) {
                        // String move or compare operations.
                        if self.group_1_prefix as i32 == REP_PREFIX as i32 {
                            // REP.
                            self.append_to_buffer(c"rep ".p(), rt::va!());
                        }
                        self.append_to_buffer(c"%s%c".p(), rt::va!(idesc.mnem, self.operand_size_code() as i32));
                    } else {
                        self.append_to_buffer(c"%s%c".p(), rt::va!(idesc.mnem, self.operand_size_code() as i32));
                    }
                    data = data.add(1);
                }
                InstructionType::TWO_OPERANDS_INSTR => {
                    data = data.add(1);
                    data = data.offset(self.print_operands(idesc.mnem, idesc.op_order, data) as isize);
                }
                InstructionType::JUMP_CONDITIONAL_SHORT_INSTR => {
                    data = data.offset(self.jump_conditional_short(data) as isize);
                }
                InstructionType::REGISTER_INSTR => {
                    self.append_to_buffer(
                        c"%s%c %s".p(),
                        rt::va!(
                            idesc.mnem,
                            self.operand_size_code() as i32,
                            self.name_of_cpu_register(self.base_reg((current & 7) as i32))
                        ),
                    );
                    data = data.add(1);
                }
                InstructionType::PUSHPOP_INSTR => {
                    self.append_to_buffer(
                        c"%s %s".p(),
                        rt::va!(idesc.mnem, self.name_of_cpu_register(self.base_reg((current & 7) as i32))),
                    );
                    data = data.add(1);
                }
                InstructionType::MOVE_REG_INSTR => {
                    let addr: Ptr<u8>;
                    match self.operand_size() {
                        DisassemblerX64OperandSize::OPERAND_WORD_SIZE => {
                            addr = Ptr::new(imm16(data.add(1)) as usize as *mut u8);
                            data = data.add(3);
                        }
                        DisassemblerX64OperandSize::OPERAND_DOUBLEWORD_SIZE => {
                            addr = Ptr::new(imm32_u(data.add(1)) as usize as *mut u8);
                            data = data.add(5);
                        }
                        DisassemblerX64OperandSize::OPERAND_QUADWORD_SIZE => {
                            addr = Ptr::new(imm64(data.add(1)) as usize as *mut u8);
                            data = data.add(9);
                        }
                        _ => {
                            unreachable!();
                        }
                    }
                    self.append_to_buffer(
                        c"mov%c %s,%s".p(),
                        rt::va!(
                            self.operand_size_code() as i32,
                            self.name_of_cpu_register(self.base_reg((current & 7) as i32)),
                            self.name_of_address(addr)
                        ),
                    );
                }
                InstructionType::CALL_JUMP_INSTR => {
                    let mut addr = data.offset(imm32(data.add(1)) as isize).add(5);
                    self.append_to_buffer(c"%s %s".p(), rt::va!(idesc.mnem, self.name_of_address(addr)));
                    data = data.add(5);
                }
                InstructionType::SHORT_IMMEDIATE_INSTR => {
                    let imm: i32;
                    if matches!(self.operand_size(), DisassemblerX64OperandSize::OPERAND_WORD_SIZE) {
                        imm = imm16(data.add(1)) as i32;
                        data = data.add(3);
                    } else {
                        imm = imm32(data.add(1));
                        data = data.add(5);
                    }
                    self.append_to_buffer(c"%s rax,0x%x".p(), rt::va!(idesc.mnem, imm));
                }
                InstructionType::NO_INSTR => {
                    processed = false;
                }
            }
        }
        // The first byte didn't match any of the simple opcodes, so we
        // need to do special processing on it.
        if !processed {
            let on = *data;
            match on {
                194 => {
                    self.append_to_buffer(c"ret 0x%x".p(), rt::va!(imm16_u(data.add(1)) as i32));
                    data = data.add(3);
                }
                // fall through
                105 | 107 => {
                    let mut count: i32 = 1;
                    count = count.wrapping_add(self.print_operands(
                        c"imul".p(),
                        REG_OPER_OP_ORDER,
                        data.offset(count as isize),
                    ));
                    self.append_to_buffer(c",0x".p(), rt::va!());
                    if *data == 0x69 {
                        count =
                            count.wrapping_add(self.print_immediate(data.offset(count as isize), self.operand_size()));
                    } else {
                        count = count.wrapping_add(self.print_immediate(
                            data.offset(count as isize),
                            DisassemblerX64OperandSize::OPERAND_BYTE_SIZE,
                        ));
                    }
                    data = data.offset(count as isize);
                }
                // fall through
                // 0x81 with sign extension bit set
                128 | 129 | 131 => {
                    if on == 128 {
                        self.m().byte_size_operand = true;
                    }
                    data = data.offset(self.print_immediate_op(data) as isize);
                }
                15 => {
                    // Check for three-byte opcodes, 0x0F38 or 0x0F3A.
                    if *data.add(1) == 0x38 || *data.add(1) == 0x3A {
                        data = data.offset(self.three_byte_opcode_instruction(data) as isize);
                    } else {
                        data = data.offset(self.two_byte_opcode_instruction(data) as isize);
                    }
                }
                143 => {
                    data = data.add(1);
                    let mut mod_: i32 = 0;
                    let mut regop: i32 = 0;
                    let mut rm: i32 = 0;
                    self.get_modrm(*data, mod_.p(), regop.p(), rm.p());
                    if regop == 0 {
                        self.append_to_buffer(c"pop ".p(), rt::va!());
                        data = data.offset(self.print_right_operand(data) as isize);
                    }
                }
                255 => {
                    data = data.add(1);
                    let mut mod_: i32 = 0;
                    let mut regop: i32 = 0;
                    let mut rm: i32 = 0;
                    self.get_modrm(*data, mod_.p(), regop.p(), rm.p());
                    let mnem: Ptr<i8> = match regop {
                        0 => c"inc".p(),
                        1 => c"dec".p(),
                        2 => c"call".p(),
                        4 => c"jmp".p(),
                        6 => c"push".p(),
                        _ => c"???".p(),
                    };
                    if regop <= 1 {
                        self.append_to_buffer(c"%s%c ".p(), rt::va!(mnem, self.operand_size_code() as i32));
                    } else {
                        self.append_to_buffer(c"%s ".p(), rt::va!(mnem));
                    }
                    data = data.offset(self.print_right_operand(data) as isize);
                }
                // imm32, fall through
                // imm8
                199 | 198 => {
                    let is_byte = *data == 0xC6;
                    data = data.add(1);
                    if is_byte {
                        self.append_to_buffer(c"movb ".p(), rt::va!());
                        data = data.offset(self.print_right_byte_operand(data) as isize);
                        let mut imm = *data as i32;
                        self.append_to_buffer(c",0x%x".p(), rt::va!(imm));
                        data = data.add(1);
                    } else {
                        self.append_to_buffer(c"mov%c ".p(), rt::va!(self.operand_size_code() as i32));
                        data = data.offset(self.print_right_operand(data) as isize);
                        if matches!(self.operand_size(), DisassemblerX64OperandSize::OPERAND_WORD_SIZE) {
                            self.append_to_buffer(c",0x%x".p(), rt::va!(imm16(data) as i32));
                            data = data.add(2);
                        } else {
                            self.append_to_buffer(c",0x%x".p(), rt::va!(imm32(data)));
                            data = data.add(4);
                        }
                    }
                }
                // 8bit, fall through
                // 32bit
                136 | 137 => {
                    let is_byte = *data == 0x88;
                    let mut mod_: i32 = 0;
                    let mut regop: i32 = 0;
                    let mut rm: i32 = 0;
                    data = data.add(1);
                    self.get_modrm(*data, mod_.p(), regop.p(), rm.p());
                    if is_byte {
                        self.append_to_buffer(c"movb ".p(), rt::va!());
                        data = data.offset(self.print_right_byte_operand(data) as isize);
                        self.append_to_buffer(c",%s".p(), rt::va!(self.name_of_byte_cpu_register(regop)));
                    } else {
                        self.append_to_buffer(c"mov%c ".p(), rt::va!(self.operand_size_code() as i32));
                        data = data.offset(self.print_right_operand(data) as isize);
                        self.append_to_buffer(c",%s".p(), rt::va!(self.name_of_cpu_register(regop)));
                    }
                }
                144 | 145 | 146 | 147 | 148 | 149 | 150 | 151 => {
                    let reg = (*data & 7) as i32 | if self.rex_b() { 8 } else { 0 };
                    if self.group_1_prefix == 0xF3 && *data == 0x90 {
                        self.append_to_buffer(c"pause".p(), rt::va!());
                    } else if reg == 0 {
                        self.append_to_buffer(c"nop".p(), rt::va!()); // Common name for xchg rax,rax.
                    } else {
                        self.append_to_buffer(
                            c"xchg%c rax,%s".p(),
                            rt::va!(self.operand_size_code() as i32, self.name_of_cpu_register(reg)),
                        );
                    }
                    data = data.add(1);
                }
                176 | 177 | 178 | 179 | 180 | 181 | 182 | 183 | 184 | 185 | 186 | 187 | 188 | 189 | 190 | 191 => {
                    // mov reg8,imm8 or mov reg32,imm32
                    let opcode = *data;
                    data = data.add(1);
                    let is_32bit = opcode >= 0xB8;
                    let reg = (opcode & 7) as i32 | if self.rex_b() { 8 } else { 0 };
                    if is_32bit {
                        self.append_to_buffer(
                            c"mov%c %s,".p(),
                            rt::va!(self.operand_size_code() as i32, self.name_of_cpu_register(reg)),
                        );
                        data = data
                            .offset(self.print_immediate(data, DisassemblerX64OperandSize::OPERAND_DOUBLEWORD_SIZE)
                                as isize);
                    } else {
                        self.append_to_buffer(c"movb %s,".p(), rt::va!(self.name_of_byte_cpu_register(reg)));
                        data = data
                            .offset(self.print_immediate(data, DisassemblerX64OperandSize::OPERAND_BYTE_SIZE) as isize);
                    }
                }
                254 => {
                    data = data.add(1);
                    let mut mod_: i32 = 0;
                    let mut regop: i32 = 0;
                    let mut rm: i32 = 0;
                    self.get_modrm(*data, mod_.p(), regop.p(), rm.p());
                    if regop == 1 {
                        self.append_to_buffer(c"decb ".p(), rt::va!());
                        data = data.offset(self.print_right_byte_operand(data) as isize);
                    } else {
                        self.unimplemented_instruction();
                    }
                }
                104 => {
                    self.append_to_buffer(c"push 0x%x".p(), rt::va!(imm32(data.add(1))));
                    data = data.add(5);
                }
                106 => {
                    self.append_to_buffer(c"push 0x%x".p(), rt::va!(imm8(data.add(1)) as i32));
                    data = data.add(2);
                }
                // Fall through.
                161 | 163 => {
                    match self.operand_size() {
                        DisassemblerX64OperandSize::OPERAND_DOUBLEWORD_SIZE => {
                            let memory_location =
                                self.name_of_address(Ptr::new(imm32(data.add(1)) as usize as *mut u8));
                            if *data == 0xA1 {
                                // Opcode 0xA1
                                self.append_to_buffer(c"movzxlq rax,(%s)".p(), rt::va!(memory_location));
                            } else {
                                // Opcode 0xA3
                                self.append_to_buffer(c"movzxlq (%s),rax".p(), rt::va!(memory_location));
                            }
                            data = data.add(5);
                        }
                        DisassemblerX64OperandSize::OPERAND_QUADWORD_SIZE => {
                            // New x64 instruction mov rax,(imm_64).
                            let memory_location =
                                self.name_of_address(Ptr::new(imm64(data.add(1)) as usize as *mut u8));
                            if *data == 0xA1 {
                                // Opcode 0xA1
                                self.append_to_buffer(c"movq rax,(%s)".p(), rt::va!(memory_location));
                            } else {
                                // Opcode 0xA3
                                self.append_to_buffer(c"movq (%s),rax".p(), rt::va!(memory_location));
                            }
                            data = data.add(9);
                        }
                        _ => {
                            self.unimplemented_instruction();
                            data = data.add(2);
                        }
                    }
                }
                168 => {
                    self.append_to_buffer(c"test al,0x%x".p(), rt::va!(imm8_u(data.add(1)) as i32));
                    data = data.add(2);
                }
                169 => {
                    let value: isize;
                    match self.operand_size() {
                        DisassemblerX64OperandSize::OPERAND_WORD_SIZE => {
                            value = imm16_u(data.add(1)) as isize;
                            data = data.add(3);
                        }
                        DisassemblerX64OperandSize::OPERAND_DOUBLEWORD_SIZE => {
                            value = imm32_u(data.add(1)) as isize;
                            data = data.add(5);
                        }
                        DisassemblerX64OperandSize::OPERAND_QUADWORD_SIZE => {
                            value = imm32(data.add(1)) as isize;
                            data = data.add(5);
                        }
                        _ => {
                            unreachable!();
                        }
                    }
                    self.append_to_buffer(c"test%c rax,0x%lx".p(), rt::va!(self.operand_size_code() as i32, value));
                }
                // fall through
                // fall through
                209 | 211 | 193 => {
                    data = data.offset(self.shift_instruction(data) as isize);
                }
                // fall through
                // fall through
                208 | 210 | 192 => {
                    self.m().byte_size_operand = true;
                    data = data.offset(self.shift_instruction(data) as isize);
                }
                // fall through
                // fall through
                // fall through
                // fall through
                // fall through
                // fall through
                217 | 218 | 219 | 220 | 221 | 222 | 223 => {
                    data = data.offset(self.fpu_instruction(data) as isize);
                }
                235 => {
                    data = data.offset(self.jump_short(data) as isize);
                }
                246 | 247 => {
                    if on == 246 {
                        self.m().byte_size_operand = true;
                    }
                    data = data.offset(self.f6_f7_instruction(data) as isize);
                }
                44 => {
                    self.append_to_buffer(c"subb al,0x%x".p(), rt::va!(imm8_u(data.add(1)) as i32));
                    data = data.add(2);
                }
                60 => {
                    self.append_to_buffer(c"cmpb al,0x%x".p(), rt::va!(imm8(data.add(1)) as i32));
                    data = data.add(2);
                }
                _ => {
                    self.unimplemented_instruction();
                    data = data.add(1);
                }
            }
        } // !processed
        if (self.tmp_buffer_pos as usize) < size_of::<array<i8, 128>>() {
            *self.tmp_buffer.index_mut(self.tmp_buffer_pos as usize).m() = 0;
        }
        let instr_len = rt::ptr_diff(data, instr) as i32;
        rt::dcheck!(instr_len > 0); // Ensure progress.
        let mut outp: i32 = 0;
        // Instruction bytes.
        let mut bp = instr;
        while bp < data {
            outp = outp.wrapping_add(snprintf(
                span::from_value(out_buffer.add(outp as usize)),
                c"%02x".p(),
                rt::va!(*bp as i32),
            ));
            bp = bp.add(1);
        }
        // Indent instruction, leaving space for 10 bytes, i.e. 20 characters in hex.
        // 10-byte mov is (probably) the largest we emit.
        while outp < 20 {
            outp = outp.wrapping_add(snprintf(span::from_value(out_buffer.add(outp as usize)), c"  ".p(), rt::va!()));
        }
        outp = outp.wrapping_add(snprintf(
            span::from_value(out_buffer.add(outp as usize)),
            c" %s".p(),
            rt::va!(self.tmp_buffer.data_mut()),
        ));
        instr_len
    }
}

// ------------------------------------------------------------------------------

pub static CPU_REGS: rt::Const<[Ptr<i8>; 16]> = rt::Const::new([
    Ptr::new(c"rax".as_ptr()),
    Ptr::new(c"rcx".as_ptr()),
    Ptr::new(c"rdx".as_ptr()),
    Ptr::new(c"rbx".as_ptr()),
    Ptr::new(c"rsp".as_ptr()),
    Ptr::new(c"rbp".as_ptr()),
    Ptr::new(c"rsi".as_ptr()),
    Ptr::new(c"rdi".as_ptr()),
    Ptr::new(c"r8".as_ptr()),
    Ptr::new(c"r9".as_ptr()),
    Ptr::new(c"r10".as_ptr()),
    Ptr::new(c"r11".as_ptr()),
    Ptr::new(c"r12".as_ptr()),
    Ptr::new(c"r13".as_ptr()),
    Ptr::new(c"r14".as_ptr()),
    Ptr::new(c"r15".as_ptr()),
]);

pub static BYTE_CPU_REGS: rt::Const<[Ptr<i8>; 16]> = rt::Const::new([
    Ptr::new(c"al".as_ptr()),
    Ptr::new(c"cl".as_ptr()),
    Ptr::new(c"dl".as_ptr()),
    Ptr::new(c"bl".as_ptr()),
    Ptr::new(c"spl".as_ptr()),
    Ptr::new(c"bpl".as_ptr()),
    Ptr::new(c"sil".as_ptr()),
    Ptr::new(c"dil".as_ptr()),
    Ptr::new(c"r8l".as_ptr()),
    Ptr::new(c"r9l".as_ptr()),
    Ptr::new(c"r10l".as_ptr()),
    Ptr::new(c"r11l".as_ptr()),
    Ptr::new(c"r12l".as_ptr()),
    Ptr::new(c"r13l".as_ptr()),
    Ptr::new(c"r14l".as_ptr()),
    Ptr::new(c"r15l".as_ptr()),
]);

pub static XMM_REGS: rt::Const<[Ptr<i8>; 32]> = rt::Const::new([
    Ptr::new(c"xmm0".as_ptr()),
    Ptr::new(c"xmm1".as_ptr()),
    Ptr::new(c"xmm2".as_ptr()),
    Ptr::new(c"xmm3".as_ptr()),
    Ptr::new(c"xmm4".as_ptr()),
    Ptr::new(c"xmm5".as_ptr()),
    Ptr::new(c"xmm6".as_ptr()),
    Ptr::new(c"xmm7".as_ptr()),
    Ptr::new(c"xmm8".as_ptr()),
    Ptr::new(c"xmm9".as_ptr()),
    Ptr::new(c"xmm10".as_ptr()),
    Ptr::new(c"xmm11".as_ptr()),
    Ptr::new(c"xmm12".as_ptr()),
    Ptr::new(c"xmm13".as_ptr()),
    Ptr::new(c"xmm14".as_ptr()),
    Ptr::new(c"xmm15".as_ptr()),
    Ptr::new(c"xmm16".as_ptr()),
    Ptr::new(c"xmm17".as_ptr()),
    Ptr::new(c"xmm18".as_ptr()),
    Ptr::new(c"xmm19".as_ptr()),
    Ptr::new(c"xmm20".as_ptr()),
    Ptr::new(c"xmm21".as_ptr()),
    Ptr::new(c"xmm22".as_ptr()),
    Ptr::new(c"xmm23".as_ptr()),
    Ptr::new(c"xmm24".as_ptr()),
    Ptr::new(c"xmm25".as_ptr()),
    Ptr::new(c"xmm26".as_ptr()),
    Ptr::new(c"xmm27".as_ptr()),
    Ptr::new(c"xmm28".as_ptr()),
    Ptr::new(c"xmm29".as_ptr()),
    Ptr::new(c"xmm30".as_ptr()),
    Ptr::new(c"xmm31".as_ptr()),
]);

pub static YMM_REGS: rt::Const<[Ptr<i8>; 32]> = rt::Const::new([
    Ptr::new(c"ymm0".as_ptr()),
    Ptr::new(c"ymm1".as_ptr()),
    Ptr::new(c"ymm2".as_ptr()),
    Ptr::new(c"ymm3".as_ptr()),
    Ptr::new(c"ymm4".as_ptr()),
    Ptr::new(c"ymm5".as_ptr()),
    Ptr::new(c"ymm6".as_ptr()),
    Ptr::new(c"ymm7".as_ptr()),
    Ptr::new(c"ymm8".as_ptr()),
    Ptr::new(c"ymm9".as_ptr()),
    Ptr::new(c"ymm10".as_ptr()),
    Ptr::new(c"ymm11".as_ptr()),
    Ptr::new(c"ymm12".as_ptr()),
    Ptr::new(c"ymm13".as_ptr()),
    Ptr::new(c"ymm14".as_ptr()),
    Ptr::new(c"ymm15".as_ptr()),
    Ptr::new(c"ymm16".as_ptr()),
    Ptr::new(c"ymm17".as_ptr()),
    Ptr::new(c"ymm18".as_ptr()),
    Ptr::new(c"ymm19".as_ptr()),
    Ptr::new(c"ymm20".as_ptr()),
    Ptr::new(c"ymm21".as_ptr()),
    Ptr::new(c"ymm22".as_ptr()),
    Ptr::new(c"ymm23".as_ptr()),
    Ptr::new(c"ymm24".as_ptr()),
    Ptr::new(c"ymm25".as_ptr()),
    Ptr::new(c"ymm26".as_ptr()),
    Ptr::new(c"ymm27".as_ptr()),
    Ptr::new(c"ymm28".as_ptr()),
    Ptr::new(c"ymm29".as_ptr()),
    Ptr::new(c"ymm30".as_ptr()),
    Ptr::new(c"ymm31".as_ptr()),
]);

pub static ZMM_REGS: rt::Const<[Ptr<i8>; 32]> = rt::Const::new([
    Ptr::new(c"zmm0".as_ptr()),
    Ptr::new(c"zmm1".as_ptr()),
    Ptr::new(c"zmm2".as_ptr()),
    Ptr::new(c"zmm3".as_ptr()),
    Ptr::new(c"zmm4".as_ptr()),
    Ptr::new(c"zmm5".as_ptr()),
    Ptr::new(c"zmm6".as_ptr()),
    Ptr::new(c"zmm7".as_ptr()),
    Ptr::new(c"zmm8".as_ptr()),
    Ptr::new(c"zmm9".as_ptr()),
    Ptr::new(c"zmm10".as_ptr()),
    Ptr::new(c"zmm11".as_ptr()),
    Ptr::new(c"zmm12".as_ptr()),
    Ptr::new(c"zmm13".as_ptr()),
    Ptr::new(c"zmm14".as_ptr()),
    Ptr::new(c"zmm15".as_ptr()),
    Ptr::new(c"zmm16".as_ptr()),
    Ptr::new(c"zmm17".as_ptr()),
    Ptr::new(c"zmm18".as_ptr()),
    Ptr::new(c"zmm19".as_ptr()),
    Ptr::new(c"zmm20".as_ptr()),
    Ptr::new(c"zmm21".as_ptr()),
    Ptr::new(c"zmm22".as_ptr()),
    Ptr::new(c"zmm23".as_ptr()),
    Ptr::new(c"zmm24".as_ptr()),
    Ptr::new(c"zmm25".as_ptr()),
    Ptr::new(c"zmm26".as_ptr()),
    Ptr::new(c"zmm27".as_ptr()),
    Ptr::new(c"zmm28".as_ptr()),
    Ptr::new(c"zmm29".as_ptr()),
    Ptr::new(c"zmm30".as_ptr()),
    Ptr::new(c"zmm31".as_ptr()),
]);

const _: () = assert!(rt::len(CPU_REGS.p()) == 16);

const _: () = assert!(rt::len(BYTE_CPU_REGS.p()) == 16);

const _: () = assert!(rt::len(XMM_REGS.p()) == 32);

const _: () = assert!(rt::len(YMM_REGS.p()) == 32);

const _: () = assert!(rt::len(ZMM_REGS.p()) == 32);

impl NameConverter {
    pub unsafe fn name_of_address(&self, addr: Ptr<u8>) -> Ptr<i8> {
        snprintf(span::from_array_mut(self.tmp_buffer.p()), c"%p".p(), rt::va!(addr.cast::<rt::c_void>()));
        self.tmp_buffer.data_mut()
    }

    pub unsafe fn name_of_constant(&self, addr: Ptr<u8>) -> Ptr<i8> { self.name_of_address(addr) }

    pub unsafe fn name_of_cpu_register(&self, reg: i32) -> Ptr<i8> {
        if 0 <= reg && reg < 16 {
            return *CPU_REGS.p().cast::<Ptr<i8>>().offset(reg as isize);
        }
        c"noreg".p()
    }

    pub unsafe fn name_of_byte_cpu_register(&self, reg: i32) -> Ptr<i8> {
        if 0 <= reg && reg < 16 {
            return *BYTE_CPU_REGS.p().cast::<Ptr<i8>>().offset(reg as isize);
        }
        c"noreg".p()
    }

    pub unsafe fn name_of_xmm_register(&self, reg: i32) -> Ptr<i8> {
        if 0 <= reg && reg < 32 {
            return *XMM_REGS.p().cast::<Ptr<i8>>().offset(reg as isize);
        }
        c"noxmmreg".p()
    }
}

// ------------------------------------------------------------------------------
// DisassemblerX64 implementation.

/// Forward-declare NameOfYMMRegister/NameOfZMMRegister to keep their
/// implementations with the NameConverter methods and register name arrays at
/// bottom.
pub unsafe fn name_of_ymm_register(reg: i32) -> Ptr<i8> {
    if 0 <= reg && reg < 32 {
        return *YMM_REGS.p().cast::<Ptr<i8>>().offset(reg as isize);
    }
    c"noymmreg".p()
}

pub unsafe fn name_of_zmm_register(reg: i32) -> Ptr<i8> {
    if 0 <= reg && reg < 32 {
        return *ZMM_REGS.p().cast::<Ptr<i8>>().offset(reg as isize);
    }
    c"nozmmreg".p()
}

impl NameConverter {
    pub unsafe fn name_in_code(&self, addr: Ptr<u8>) -> Ptr<i8> {
        // X64 does not embed debug strings at the moment.
        unreachable!()
    }
}

impl Disassembler {
    // ------------------------------------------------------------------------------

    pub unsafe fn instruction_decode(&self, buffer: Vector<i8>, instruction: Ptr<u8>) -> i32 {
        rt::local!(d = DisassemblerX64::construct(self.converter, self.unimplemented_opcode_action()));
        let result = d.instruction_decode(buffer, instruction);
        if d.hit_unimplemented_opcode() {
            self.m().hit_unimplemented_opcode = true;
        }
        result
    }

    /// Returns -1 if instruction does not mark the beginning of a constant pool,
    /// or the number of entries in the constant pool beginning here.
    /// The X64 assembler does not use constant pools.
    pub unsafe fn constant_pool_size_at(&self, instruction: Ptr<u8>) -> i32 { -1 }

    pub unsafe fn disassemble(
        f: Ptr<IOFILE>,
        begin: Ptr<u8>,
        end: Ptr<u8>,
        unimplemented_action: UnimplementedOpcodeAction,
    ) {
        rt::local!(converter = NameConverter::construct());
        let d = Self::new(converter, unimplemented_action);
        let mut pc = begin;
        while pc < end {
            rt::local!(buffer, array<i8, 128>);
            *buffer.index_mut(0).m() = 0;
            let prev_pc = pc;
            pc = pc.offset(d.instruction_decode(Vector::from_array(buffer), pc) as isize);
            rt::fprintf(f, c"%p".p(), rt::va!(prev_pc.cast::<rt::c_void>()));
            rt::fprintf(f, c"    ".p(), rt::va!());
            let mut bp = prev_pc;
            while bp < pc {
                rt::fprintf(f, c"%02x".p(), rt::va!(*bp as i32));
                bp = bp.add(1);
            }
            let mut i: i32 = 6i32.wrapping_sub(rt::ptr_diff(pc, prev_pc) as i32);
            while i >= 0 {
                rt::fprintf(f, c"  ".p(), rt::va!());
                i -= 1;
            }
            rt::fprintf(f, c"  %s\n".p(), rt::va!(buffer.data_mut()));
        }
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/diagnostics/x64/disasm_x64.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
