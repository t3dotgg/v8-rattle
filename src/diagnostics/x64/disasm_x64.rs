// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/diagnostics/x64/disasm-x64.cc

use std::ptr;
use crate::builtin::__va_list_tag;
use crate::lib::array::array;
use crate::lib::span::span;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::IOFILE;
use crate::src::base::lazy_instance::{Construct, LeakyObject};
use crate::src::base::logging::{fatal, unreachable};
use crate::src::base::memory::read_unaligned_value;
use crate::src::base::strings::{snprintf, vsnprintf};
use crate::src::base::vector::{Vector, vector_of};
use crate::src::codegen::x64::assembler_x64::{Assembler, AssemblerTupleType, VexW};
use crate::src::codegen::x64::register_x64::ROOT_REGISTER;
use crate::src::diagnostics::disasm::{Disassembler, NameConverter, UnimplementedOpcodeAction};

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
    pub mnem: *const i8,
}

pub static TWO_OPERANDS_INSTR: rt::Const<[ByteMnemonic; 43]> = rt::Const::new([
    ByteMnemonic { b: 0, op_order: BYTE_OPER_REG_OP_ORDER, mnem: c"add".as_ptr() },
    ByteMnemonic { b: 1, op_order: OPER_REG_OP_ORDER, mnem: c"add".as_ptr() },
    ByteMnemonic { b: 2, op_order: BYTE_REG_OPER_OP_ORDER, mnem: c"add".as_ptr() },
    ByteMnemonic { b: 3, op_order: REG_OPER_OP_ORDER, mnem: c"add".as_ptr() },
    ByteMnemonic { b: 8, op_order: BYTE_OPER_REG_OP_ORDER, mnem: c"or".as_ptr() },
    ByteMnemonic { b: 9, op_order: OPER_REG_OP_ORDER, mnem: c"or".as_ptr() },
    ByteMnemonic { b: 0x0A, op_order: BYTE_REG_OPER_OP_ORDER, mnem: c"or".as_ptr() },
    ByteMnemonic { b: 0x0B, op_order: REG_OPER_OP_ORDER, mnem: c"or".as_ptr() },
    ByteMnemonic { b: 0x10, op_order: BYTE_OPER_REG_OP_ORDER, mnem: c"adc".as_ptr() },
    ByteMnemonic { b: 0x11, op_order: OPER_REG_OP_ORDER, mnem: c"adc".as_ptr() },
    ByteMnemonic { b: 0x12, op_order: BYTE_REG_OPER_OP_ORDER, mnem: c"adc".as_ptr() },
    ByteMnemonic { b: 0x13, op_order: REG_OPER_OP_ORDER, mnem: c"adc".as_ptr() },
    ByteMnemonic { b: 0x18, op_order: BYTE_OPER_REG_OP_ORDER, mnem: c"sbb".as_ptr() },
    ByteMnemonic { b: 0x19, op_order: OPER_REG_OP_ORDER, mnem: c"sbb".as_ptr() },
    ByteMnemonic { b: 0x1A, op_order: BYTE_REG_OPER_OP_ORDER, mnem: c"sbb".as_ptr() },
    ByteMnemonic { b: 0x1B, op_order: REG_OPER_OP_ORDER, mnem: c"sbb".as_ptr() },
    ByteMnemonic { b: 0x20, op_order: BYTE_OPER_REG_OP_ORDER, mnem: c"and".as_ptr() },
    ByteMnemonic { b: 0x21, op_order: OPER_REG_OP_ORDER, mnem: c"and".as_ptr() },
    ByteMnemonic { b: 0x22, op_order: BYTE_REG_OPER_OP_ORDER, mnem: c"and".as_ptr() },
    ByteMnemonic { b: 0x23, op_order: REG_OPER_OP_ORDER, mnem: c"and".as_ptr() },
    ByteMnemonic { b: 0x28, op_order: BYTE_OPER_REG_OP_ORDER, mnem: c"sub".as_ptr() },
    ByteMnemonic { b: 0x29, op_order: OPER_REG_OP_ORDER, mnem: c"sub".as_ptr() },
    ByteMnemonic { b: 0x2A, op_order: BYTE_REG_OPER_OP_ORDER, mnem: c"sub".as_ptr() },
    ByteMnemonic { b: 0x2B, op_order: REG_OPER_OP_ORDER, mnem: c"sub".as_ptr() },
    ByteMnemonic { b: 0x30, op_order: BYTE_OPER_REG_OP_ORDER, mnem: c"xor".as_ptr() },
    ByteMnemonic { b: 0x31, op_order: OPER_REG_OP_ORDER, mnem: c"xor".as_ptr() },
    ByteMnemonic { b: 0x32, op_order: BYTE_REG_OPER_OP_ORDER, mnem: c"xor".as_ptr() },
    ByteMnemonic { b: 0x33, op_order: REG_OPER_OP_ORDER, mnem: c"xor".as_ptr() },
    ByteMnemonic { b: 0x38, op_order: BYTE_OPER_REG_OP_ORDER, mnem: c"cmp".as_ptr() },
    ByteMnemonic { b: 0x39, op_order: OPER_REG_OP_ORDER, mnem: c"cmp".as_ptr() },
    ByteMnemonic { b: 0x3A, op_order: BYTE_REG_OPER_OP_ORDER, mnem: c"cmp".as_ptr() },
    ByteMnemonic { b: 0x3B, op_order: REG_OPER_OP_ORDER, mnem: c"cmp".as_ptr() },
    ByteMnemonic { b: 0x63, op_order: REG_OPER_OP_ORDER, mnem: c"movsxl".as_ptr() },
    ByteMnemonic { b: 0x84, op_order: BYTE_REG_OPER_OP_ORDER, mnem: c"test".as_ptr() },
    ByteMnemonic { b: 0x85, op_order: REG_OPER_OP_ORDER, mnem: c"test".as_ptr() },
    ByteMnemonic { b: 0x86, op_order: BYTE_REG_OPER_OP_ORDER, mnem: c"xchg".as_ptr() },
    ByteMnemonic { b: 0x87, op_order: REG_OPER_OP_ORDER, mnem: c"xchg".as_ptr() },
    ByteMnemonic { b: 0x88, op_order: BYTE_OPER_REG_OP_ORDER, mnem: c"mov".as_ptr() },
    ByteMnemonic { b: 0x89, op_order: OPER_REG_OP_ORDER, mnem: c"mov".as_ptr() },
    ByteMnemonic { b: 0x8A, op_order: BYTE_REG_OPER_OP_ORDER, mnem: c"mov".as_ptr() },
    ByteMnemonic { b: 0x8B, op_order: REG_OPER_OP_ORDER, mnem: c"mov".as_ptr() },
    ByteMnemonic { b: 0x8D, op_order: REG_OPER_OP_ORDER, mnem: c"lea".as_ptr() },
    ByteMnemonic { b: -1, op_order: UNSET_OP_ORDER, mnem: rt::EMPTY.as_ptr() },
]);

pub static ZERO_OPERANDS_INSTR: rt::Const<[ByteMnemonic; 18]> = rt::Const::new([
    ByteMnemonic { b: 0xC3, op_order: UNSET_OP_ORDER, mnem: c"ret".as_ptr() },
    ByteMnemonic { b: 0xC9, op_order: UNSET_OP_ORDER, mnem: c"leave".as_ptr() },
    ByteMnemonic { b: 0xF4, op_order: UNSET_OP_ORDER, mnem: c"hlt".as_ptr() },
    ByteMnemonic { b: 0xFC, op_order: UNSET_OP_ORDER, mnem: c"cld".as_ptr() },
    ByteMnemonic { b: 0xCC, op_order: UNSET_OP_ORDER, mnem: c"int3".as_ptr() },
    ByteMnemonic { b: 0x60, op_order: UNSET_OP_ORDER, mnem: c"pushad".as_ptr() },
    ByteMnemonic { b: 0x61, op_order: UNSET_OP_ORDER, mnem: c"popad".as_ptr() },
    ByteMnemonic { b: 0x9C, op_order: UNSET_OP_ORDER, mnem: c"pushfd".as_ptr() },
    ByteMnemonic { b: 0x9D, op_order: UNSET_OP_ORDER, mnem: c"popfd".as_ptr() },
    ByteMnemonic { b: 0x9E, op_order: UNSET_OP_ORDER, mnem: c"sahf".as_ptr() },
    ByteMnemonic { b: 0x99, op_order: UNSET_OP_ORDER, mnem: c"cdq".as_ptr() },
    ByteMnemonic { b: 0x9B, op_order: UNSET_OP_ORDER, mnem: c"fwait".as_ptr() },
    ByteMnemonic { b: 0xAB, op_order: UNSET_OP_ORDER, mnem: c"stos".as_ptr() },
    ByteMnemonic { b: 0xA4, op_order: UNSET_OP_ORDER, mnem: c"movs".as_ptr() },
    ByteMnemonic { b: 0xA5, op_order: UNSET_OP_ORDER, mnem: c"movs".as_ptr() },
    ByteMnemonic { b: 0xA6, op_order: UNSET_OP_ORDER, mnem: c"cmps".as_ptr() },
    ByteMnemonic { b: 0xA7, op_order: UNSET_OP_ORDER, mnem: c"cmps".as_ptr() },
    ByteMnemonic { b: -1, op_order: UNSET_OP_ORDER, mnem: rt::EMPTY.as_ptr() },
]);

pub static CALL_JUMP_INSTR: rt::Const<[ByteMnemonic; 3]> = rt::Const::new([
    ByteMnemonic { b: 0xE8, op_order: UNSET_OP_ORDER, mnem: c"call".as_ptr() },
    ByteMnemonic { b: 0xE9, op_order: UNSET_OP_ORDER, mnem: c"jmp".as_ptr() },
    ByteMnemonic { b: -1, op_order: UNSET_OP_ORDER, mnem: rt::EMPTY.as_ptr() },
]);

pub static SHORT_IMMEDIATE_INSTR: rt::Const<[ByteMnemonic; 9]> = rt::Const::new([
    ByteMnemonic { b: 5, op_order: UNSET_OP_ORDER, mnem: c"add".as_ptr() },
    ByteMnemonic { b: 0x0D, op_order: UNSET_OP_ORDER, mnem: c"or".as_ptr() },
    ByteMnemonic { b: 0x15, op_order: UNSET_OP_ORDER, mnem: c"adc".as_ptr() },
    ByteMnemonic { b: 0x1D, op_order: UNSET_OP_ORDER, mnem: c"sbb".as_ptr() },
    ByteMnemonic { b: 0x25, op_order: UNSET_OP_ORDER, mnem: c"and".as_ptr() },
    ByteMnemonic { b: 0x2D, op_order: UNSET_OP_ORDER, mnem: c"sub".as_ptr() },
    ByteMnemonic { b: 0x35, op_order: UNSET_OP_ORDER, mnem: c"xor".as_ptr() },
    ByteMnemonic { b: 0x3D, op_order: UNSET_OP_ORDER, mnem: c"cmp".as_ptr() },
    ByteMnemonic { b: -1, op_order: UNSET_OP_ORDER, mnem: rt::EMPTY.as_ptr() },
]);

pub static CONDITIONAL_CODE_SUFFIX: rt::Const<[*const i8; 16]> = rt::Const::new([
    c"o".as_ptr(),
    c"no".as_ptr(),
    c"c".as_ptr(),
    c"nc".as_ptr(),
    c"z".as_ptr(),
    c"nz".as_ptr(),
    c"na".as_ptr(),
    c"a".as_ptr(),
    c"s".as_ptr(),
    c"ns".as_ptr(),
    c"pe".as_ptr(),
    c"po".as_ptr(),
    c"l".as_ptr(),
    c"ge".as_ptr(),
    c"le".as_ptr(),
    c"g".as_ptr(),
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
    pub mnem: *const i8,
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
    pub unsafe fn get(this: *const Self, x: u8) -> *const InstructionDesc {
        (&raw const (*this).instructions as *const InstructionDesc).offset(x as isize)
    }

    pub unsafe fn construct(this: *mut Self) {
        Self::clear(this);
        Self::init(this);
    }
}

rt::forward!(InstructionTable as Construct: construct(this: *mut Self) = Self::construct);

impl InstructionTable {
    pub unsafe fn clear(this: *mut Self) {
        for i in 0..256i32 {
            (*(&raw mut (*this).instructions as *mut InstructionDesc).offset(i as isize)).mnem = c"(bad)".as_ptr();
            (*(&raw mut (*this).instructions as *mut InstructionDesc).offset(i as isize)).type_ =
                InstructionType::NO_INSTR;
            (*(&raw mut (*this).instructions as *mut InstructionDesc).offset(i as isize)).op_order = UNSET_OP_ORDER;
            (*(&raw mut (*this).instructions as *mut InstructionDesc).offset(i as isize)).byte_size_operation = false;
        }
    }

    pub unsafe fn init(this: *mut Self) {
        Self::copy_table(this, TWO_OPERANDS_INSTR.p() as *const ByteMnemonic, InstructionType::TWO_OPERANDS_INSTR);
        Self::copy_table(this, ZERO_OPERANDS_INSTR.p() as *const ByteMnemonic, InstructionType::ZERO_OPERANDS_INSTR);
        Self::copy_table(this, CALL_JUMP_INSTR.p() as *const ByteMnemonic, InstructionType::CALL_JUMP_INSTR);
        Self::copy_table(
            this,
            SHORT_IMMEDIATE_INSTR.p() as *const ByteMnemonic,
            InstructionType::SHORT_IMMEDIATE_INSTR,
        );
        Self::add_jump_conditional_short(this);
        Self::set_table_range(this, InstructionType::PUSHPOP_INSTR, 0x50, 0x57, false, c"push".as_ptr());
        Self::set_table_range(this, InstructionType::PUSHPOP_INSTR, 0x58, 0x5F, false, c"pop".as_ptr());
        Self::set_table_range(this, InstructionType::MOVE_REG_INSTR, 0xB8, 0xBF, false, c"mov".as_ptr());
    }

    pub unsafe fn copy_table(this: *mut Self, bm: *const ByteMnemonic, type_: InstructionType) {
        let mut i: i32 = 0;
        while (*bm.offset(i as isize)).b >= 0 {
            let id =
                (&raw mut (*this).instructions as *mut InstructionDesc).offset((*bm.offset(i as isize)).b as isize);
            (*id).mnem = (*bm.offset(i as isize)).mnem;
            let op_order = (*bm.offset(i as isize)).op_order;
            (*id).op_order = op_order & !BYTE_SIZE_OPERAND_FLAG;
            rt::dcheck!(matches!((*id).type_, InstructionType::NO_INSTR)); // Information not already entered
            (*id).type_ = type_;
            (*id).byte_size_operation = (op_order & BYTE_SIZE_OPERAND_FLAG) != 0;
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn set_table_range(
        this: *mut Self,
        type_: InstructionType,
        start: u8,
        end: u8,
        byte_size: bool,
        mnem: *const i8,
    ) {
        let mut b = start;
        while b <= end {
            let id = (&raw mut (*this).instructions as *mut InstructionDesc).offset(b as isize);
            rt::dcheck!(matches!((*id).type_, InstructionType::NO_INSTR)); // Information not already entered
            (*id).mnem = mnem;
            (*id).type_ = type_;
            (*id).byte_size_operation = byte_size;
            b = b.wrapping_add(1);
        }
    }

    pub unsafe fn add_jump_conditional_short(this: *mut Self) {
        let mut b: u8 = 0x70;
        while b <= 0x7F {
            let id = (&raw mut (*this).instructions as *mut InstructionDesc).offset(b as isize);
            rt::dcheck!(matches!((*id).type_, InstructionType::NO_INSTR)); // Information not already entered
            (*id).mnem = ptr::null(); // Computed depending on condition code.
            (*id).type_ = InstructionType::JUMP_CONDITIONAL_SHORT_INSTR;
            b += 1;
        }
    }
}

pub unsafe fn get_instruction_table() -> *mut InstructionTable {
    if GET_INSTRUCTION_TABLE_OBJECT_GUARD.begin() {
        LeakyObject::<InstructionTable>::construct_2(GET_INSTRUCTION_TABLE_OBJECT.p());
        GET_INSTRUCTION_TABLE_OBJECT_GUARD.end();
    }
    LeakyObject::<InstructionTable>::get(GET_INSTRUCTION_TABLE_OBJECT.p())
}

pub static GET_INSTRUCTION_TABLE_OBJECT: rt::Global<LeakyObject<InstructionTable>> = rt::Global::zeroed();

pub static GET_INSTRUCTION_TABLE_OBJECT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static CMOV_INSTRUCTIONS: rt::Const<[InstructionDesc; 16]> = rt::Const::new([
    InstructionDesc {
        mnem: c"cmovo".as_ptr(),
        type_: InstructionType::TWO_OPERANDS_INSTR,
        op_order: REG_OPER_OP_ORDER,
        byte_size_operation: false,
    },
    InstructionDesc {
        mnem: c"cmovno".as_ptr(),
        type_: InstructionType::TWO_OPERANDS_INSTR,
        op_order: REG_OPER_OP_ORDER,
        byte_size_operation: false,
    },
    InstructionDesc {
        mnem: c"cmovc".as_ptr(),
        type_: InstructionType::TWO_OPERANDS_INSTR,
        op_order: REG_OPER_OP_ORDER,
        byte_size_operation: false,
    },
    InstructionDesc {
        mnem: c"cmovnc".as_ptr(),
        type_: InstructionType::TWO_OPERANDS_INSTR,
        op_order: REG_OPER_OP_ORDER,
        byte_size_operation: false,
    },
    InstructionDesc {
        mnem: c"cmovz".as_ptr(),
        type_: InstructionType::TWO_OPERANDS_INSTR,
        op_order: REG_OPER_OP_ORDER,
        byte_size_operation: false,
    },
    InstructionDesc {
        mnem: c"cmovnz".as_ptr(),
        type_: InstructionType::TWO_OPERANDS_INSTR,
        op_order: REG_OPER_OP_ORDER,
        byte_size_operation: false,
    },
    InstructionDesc {
        mnem: c"cmovna".as_ptr(),
        type_: InstructionType::TWO_OPERANDS_INSTR,
        op_order: REG_OPER_OP_ORDER,
        byte_size_operation: false,
    },
    InstructionDesc {
        mnem: c"cmova".as_ptr(),
        type_: InstructionType::TWO_OPERANDS_INSTR,
        op_order: REG_OPER_OP_ORDER,
        byte_size_operation: false,
    },
    InstructionDesc {
        mnem: c"cmovs".as_ptr(),
        type_: InstructionType::TWO_OPERANDS_INSTR,
        op_order: REG_OPER_OP_ORDER,
        byte_size_operation: false,
    },
    InstructionDesc {
        mnem: c"cmovns".as_ptr(),
        type_: InstructionType::TWO_OPERANDS_INSTR,
        op_order: REG_OPER_OP_ORDER,
        byte_size_operation: false,
    },
    InstructionDesc {
        mnem: c"cmovpe".as_ptr(),
        type_: InstructionType::TWO_OPERANDS_INSTR,
        op_order: REG_OPER_OP_ORDER,
        byte_size_operation: false,
    },
    InstructionDesc {
        mnem: c"cmovpo".as_ptr(),
        type_: InstructionType::TWO_OPERANDS_INSTR,
        op_order: REG_OPER_OP_ORDER,
        byte_size_operation: false,
    },
    InstructionDesc {
        mnem: c"cmovl".as_ptr(),
        type_: InstructionType::TWO_OPERANDS_INSTR,
        op_order: REG_OPER_OP_ORDER,
        byte_size_operation: false,
    },
    InstructionDesc {
        mnem: c"cmovge".as_ptr(),
        type_: InstructionType::TWO_OPERANDS_INSTR,
        op_order: REG_OPER_OP_ORDER,
        byte_size_operation: false,
    },
    InstructionDesc {
        mnem: c"cmovle".as_ptr(),
        type_: InstructionType::TWO_OPERANDS_INSTR,
        op_order: REG_OPER_OP_ORDER,
        byte_size_operation: false,
    },
    InstructionDesc {
        mnem: c"cmovg".as_ptr(),
        type_: InstructionType::TWO_OPERANDS_INSTR,
        op_order: REG_OPER_OP_ORDER,
        byte_size_operation: false,
    },
]);

pub static CMP_PSEUDO_OP: rt::Const<[*const i8; 16]> = rt::Const::new([
    c"eq".as_ptr(),
    c"lt".as_ptr(),
    c"le".as_ptr(),
    c"unord".as_ptr(),
    c"neq".as_ptr(),
    c"nlt".as_ptr(),
    c"nle".as_ptr(),
    c"ord".as_ptr(),
    c"eq_uq".as_ptr(),
    c"nge".as_ptr(),
    c"ngt".as_ptr(),
    c"false".as_ptr(),
    c"neq_oq".as_ptr(),
    c"ge".as_ptr(),
    c"gt".as_ptr(),
    c"true".as_ptr(),
]);

pub unsafe fn imm8(data: *const u8) -> i8 { *(data as *const i8) }

pub unsafe fn imm8_u(data: *const u8) -> u8 { *data }

pub unsafe fn imm16(data: *const u8) -> i16 { read_unaligned_value(data as usize) }

pub unsafe fn imm16_u(data: *const u8) -> u16 { read_unaligned_value(data as usize) }

pub unsafe fn imm32(data: *const u8) -> i32 { read_unaligned_value(data as usize) }

pub unsafe fn imm32_u(data: *const u8) -> u32 { read_unaligned_value(data as usize) }

pub unsafe fn imm64(data: *const u8) -> isize { read_unaligned_value(data as usize) }

/// A new DisassemblerX64 object is created to disassemble each instruction.
/// The object can only disassemble a single instruction.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisassemblerX64 {
    pub converter: *const NameConverter,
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
    pub instruction_table: *const InstructionTable,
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
    pub unsafe fn construct(
        this: *mut Self,
        converter: *const NameConverter,
        unimplemented_action: UnimplementedOpcodeAction,
    ) {
        (*this).converter = converter;
        (*this).tmp_buffer_pos = 0;
        (*this).abort_on_unimplemented =
            matches!(unimplemented_action, UnimplementedOpcodeAction::AbortOnUnimplementedOpcode);
        (*this).rex = 0;
        (*this).operand_size = 0;
        (*this).group_1_prefix = 0;
        (*this).segment_prefix = 0;
        (*this).address_size_prefix = 0;
        (*this).vex_byte0 = 0;
        (*this).vex_byte1 = 0;
        (*this).vex_byte2 = 0;
        (*this).evex_byte0 = 0;
        (*this).evex_byte1 = 0;
        (*this).evex_byte2 = 0;
        (*this).evex_byte3 = 0;
        (*this).rex2_byte0 = 0;
        (*this).rex2_byte1 = 0;
        (*this).byte_size_operand = false;
        (*this).hit_unimplemented_opcode = false;
        (*this).instruction_table = get_instruction_table();
        *array::index_mut(&raw mut (*this).tmp_buffer, 0) = 0;
    }

    #[inline]
    pub unsafe fn hit_unimplemented_opcode(this: *const Self) -> bool { (*this).hit_unimplemented_opcode }

    #[inline]
    pub unsafe fn set_rex(this: *mut Self, rex: u8) {
        rt::dcheck!(0x40 == (rex & 0xF0));
        (*this).rex = rex;
    }

    #[inline]
    pub unsafe fn rex_b(this: *mut Self) -> bool { ((*this).rex & 1) != 0 }

    /// Actual number of base register given the low bits and the rex.b state.
    #[inline]
    pub unsafe fn base_reg(this: *const Self, low_bits: i32) -> i32 { low_bits | ((((*this).rex & 1) as i32) << 3) }

    #[inline]
    pub unsafe fn rex_x(this: *const Self) -> bool { ((*this).rex & 2) != 0 }

    #[inline]
    pub unsafe fn rex_r(this: *const Self) -> bool { ((*this).rex & 4) != 0 }

    #[inline]
    pub unsafe fn rex_w(this: *const Self) -> bool { ((*this).rex & 8) != 0 }

    #[inline]
    pub unsafe fn vex_w(this: *const Self) -> bool {
        rt::dcheck!((*this).vex_byte0 as i32 == VEX3_PREFIX as i32 || (*this).vex_byte0 as i32 == VEX2_PREFIX as i32);
        if (*this).vex_byte0 as i32 == VEX3_PREFIX as i32 { ((*this).vex_byte2 & 0x80) != 0 } else { false }
    }

    #[inline]
    pub unsafe fn vex_256(this: *const Self) -> bool {
        rt::dcheck!((*this).vex_byte0 as i32 == VEX3_PREFIX as i32 || (*this).vex_byte0 as i32 == VEX2_PREFIX as i32);
        let checked: u8 =
            if (*this).vex_byte0 as i32 == VEX3_PREFIX as i32 { (*this).vex_byte2 } else { (*this).vex_byte1 };
        (checked & 4) != 0
    }

    #[inline]
    pub unsafe fn vex_none(this: *const Self) -> bool {
        rt::dcheck!((*this).vex_byte0 as i32 == VEX3_PREFIX as i32 || (*this).vex_byte0 as i32 == VEX2_PREFIX as i32);
        let checked: u8 =
            if (*this).vex_byte0 as i32 == VEX3_PREFIX as i32 { (*this).vex_byte2 } else { (*this).vex_byte1 };
        (checked & 3) == 0
    }

    #[inline]
    pub unsafe fn vex_66(this: *const Self) -> bool {
        rt::dcheck!((*this).vex_byte0 as i32 == VEX3_PREFIX as i32 || (*this).vex_byte0 as i32 == VEX2_PREFIX as i32);
        let checked: u8 =
            if (*this).vex_byte0 as i32 == VEX3_PREFIX as i32 { (*this).vex_byte2 } else { (*this).vex_byte1 };
        (checked & 3) == 1
    }

    #[inline]
    pub unsafe fn vex_f3(this: *const Self) -> bool {
        rt::dcheck!((*this).vex_byte0 as i32 == VEX3_PREFIX as i32 || (*this).vex_byte0 as i32 == VEX2_PREFIX as i32);
        let checked: u8 =
            if (*this).vex_byte0 as i32 == VEX3_PREFIX as i32 { (*this).vex_byte2 } else { (*this).vex_byte1 };
        (checked & 3) == 2
    }

    #[inline]
    pub unsafe fn vex_f2(this: *const Self) -> bool {
        rt::dcheck!((*this).vex_byte0 as i32 == VEX3_PREFIX as i32 || (*this).vex_byte0 as i32 == VEX2_PREFIX as i32);
        let checked: u8 =
            if (*this).vex_byte0 as i32 == VEX3_PREFIX as i32 { (*this).vex_byte2 } else { (*this).vex_byte1 };
        (checked & 3) == 3
    }

    #[inline]
    pub unsafe fn vex_0f(this: *const Self) -> bool {
        if (*this).vex_byte0 as i32 == VEX2_PREFIX as i32 {
            return true;
        }
        ((*this).vex_byte1 & 3) == 1
    }

    #[inline]
    pub unsafe fn vex_0f38(this: *const Self) -> bool {
        if (*this).vex_byte0 as i32 == VEX2_PREFIX as i32 {
            return false;
        }
        ((*this).vex_byte1 & 3) == 2
    }

    #[inline]
    pub unsafe fn vex_0f3a(this: *const Self) -> bool {
        if (*this).vex_byte0 as i32 == VEX2_PREFIX as i32 {
            return false;
        }
        ((*this).vex_byte1 & 3) == 3
    }

    #[inline]
    pub unsafe fn vex_vreg(this: *const Self) -> i32 {
        rt::dcheck!((*this).vex_byte0 as i32 == VEX3_PREFIX as i32 || (*this).vex_byte0 as i32 == VEX2_PREFIX as i32);
        let checked: u8 =
            if (*this).vex_byte0 as i32 == VEX3_PREFIX as i32 { (*this).vex_byte2 } else { (*this).vex_byte1 };
        !(checked as i32 >> 3) & 0xF
    }

    /// EVEX helpers.
    #[inline]
    pub unsafe fn is_evex(this: *const Self) -> bool { (*this).evex_byte0 as i32 == EVEX_PREFIX as i32 }

    #[inline]
    pub unsafe fn evex_map1(this: *const Self) -> bool { ((*this).evex_byte1 & 7) == 1 }

    #[inline]
    pub unsafe fn evex_map2(this: *const Self) -> bool { ((*this).evex_byte1 & 7) == 2 }

    #[inline]
    pub unsafe fn evex_map3(this: *const Self) -> bool { ((*this).evex_byte1 & 7) == 3 }

    #[inline]
    pub unsafe fn evex_map4(this: *const Self) -> bool { ((*this).evex_byte1 & 7) == 4 }

    #[inline]
    pub unsafe fn evex_map5(this: *const Self) -> bool { ((*this).evex_byte1 & 7) == 5 }

    #[inline]
    pub unsafe fn evex_map6(this: *const Self) -> bool { ((*this).evex_byte1 & 7) == 6 }

    #[inline]
    pub unsafe fn evex_w(this: *const Self) -> bool { ((*this).evex_byte2 & 0x80) != 0 }

    #[inline]
    pub unsafe fn evex_pp(this: *const Self) -> i32 { ((*this).evex_byte2 & 3) as i32 }

    #[inline]
    pub unsafe fn evex_pp_none(this: *const Self) -> bool { Self::evex_pp(this) == 0 }

    #[inline]
    pub unsafe fn evex_pp_66(this: *const Self) -> bool { Self::evex_pp(this) == 1 }

    #[inline]
    pub unsafe fn evex_pp_f3(this: *const Self) -> bool { Self::evex_pp(this) == 2 }

    #[inline]
    pub unsafe fn evex_pp_f2(this: *const Self) -> bool { Self::evex_pp(this) == 3 }

    #[inline]
    pub unsafe fn evex_vvvv(this: *const Self) -> i32 { (!((*this).evex_byte2 as i32) >> 3) & 0xF }

    /// Vector length in bytes decoded from EVEX.L'L (evex_byte3 bits 6:5):
    /// 0b00 = 16 (xmm), 0b01 = 32 (ymm), 0b10 = 64 (zmm). 0b11 is reserved (when
    /// EVEX.b selects embedded rounding the whole L'L field instead encodes the
    /// rounding mode); embedded rounding is not decoded here, so fall back to
    /// 128-bit for the reserved value.
    #[inline]
    pub unsafe fn evex_vector_length(this: *const Self) -> i32 {
        rt::dcheck!(Self::is_evex(this));
        match ((*this).evex_byte3 as i32 >> 5) & 3 {
            1 => 32,
            2 => 64,
            _ => {
                // 0b00, and the reserved 0b11 fallback.
                16
            }
        }
    }

    #[inline]
    pub unsafe fn evex_nd(this: *const Self) -> bool { ((*this).evex_byte3 & 0x10) != 0 }

    #[inline]
    pub unsafe fn evex_scc(this: *const Self) -> i32 { ((*this).evex_byte3 & 0x0F) as i32 }

    #[inline]
    pub unsafe fn evex_v4(this: *const Self) -> i32 { if ((*this).evex_byte3 & 8) != 0 { 0 } else { 16 } }

    #[inline]
    pub unsafe fn evex_ndd_reg(this: *const Self) -> i32 { Self::evex_vvvv(this) | Self::evex_v4(this) }

    #[inline]
    // DCHECK_EQ(evex_byte0, EVEX_PREFIX);
    pub unsafe fn evex_aaa(this: *const Self) -> i32 { ((*this).evex_byte3 & 7) as i32 }

    /// true: zeroing ({z}); false: merging.
    #[inline]
    // DCHECK_EQ(evex_byte0, EVEX_PREFIX);
    pub unsafe fn evex_z(this: *const Self) -> bool { ((*this).evex_byte3 & 0x80) != 0 }

    #[inline]
    pub unsafe fn evex_reg(this: *const Self, modrm_regop: i32) -> i32 {
        let r3: i32 = if ((*this).evex_byte1 & 0x80) != 0 { 0 } else { 8 };
        let r4: i32 = if ((*this).evex_byte1 & 0x10) != 0 { 0 } else { 16 };
        (modrm_regop & 7) | r3 | r4
    }

    /// ModRM.rm register number for an APX legacy-integer (map 4) instruction:
    /// the high bits are EVEX.B3 (byte1 bit 5) and EVEX.B4 (byte1 bit 3). This is
    /// the GPR convention; AVX10/AVX-512 vector operands instead extend rm with
    /// EVEX.X (byte1 bit 6) and are decoded by get_modrm.
    #[inline]
    pub unsafe fn evex_rm_gpr(this: *const Self, modrm_rm: i32) -> i32 {
        let b3: i32 = if ((*this).evex_byte1 & 0x20) != 0 { 0 } else { 8 };
        let b4: i32 = if ((*this).evex_byte1 & 8) != 0 { 16 } else { 0 };
        (modrm_rm & 7) | b3 | b4
    }

    #[inline]
    pub unsafe fn evex_operand_size(this: *mut Self) -> DisassemblerX64OperandSize {
        if Self::evex_pp_66(this) {
            return DisassemblerX64OperandSize::OPERAND_WORD_SIZE;
        }
        if Self::evex_w(this) {
            return DisassemblerX64OperandSize::OPERAND_QUADWORD_SIZE;
        }
        DisassemblerX64OperandSize::OPERAND_DOUBLEWORD_SIZE
    }

    #[inline]
    pub unsafe fn evex_operand_size_code(this: *mut Self) -> i8 {
        *c"bwlq".as_ptr().offset(Self::evex_operand_size(this) as isize)
    }

    /// REX2 helpers.
    #[inline]
    pub unsafe fn is_rex2(this: *mut Self) -> bool { (*this).rex2_byte0 as i32 == REX2_PREFIX as i32 }

    #[inline]
    pub unsafe fn rex2_m(this: *mut Self) -> bool { ((*this).rex2_byte1 & 0x80) != 0 }

    #[inline]
    pub unsafe fn rex2_w(this: *mut Self) -> bool { ((*this).rex2_byte1 & 8) != 0 }

    #[inline]
    pub unsafe fn rex2_base_reg(this: *mut Self, low_bits: i32) -> i32 {
        let b: i32 = if ((*this).rex2_byte1 & 1) != 0 { 8 } else { 0 };
        let b4: i32 = if ((*this).rex2_byte1 & 0x10) != 0 { 16 } else { 0 };
        low_bits | b | b4
    }

    /// Prefix/opcode-map/register accessors shared by VEX- and EVEX-encoded AVX
    /// instructions, so avx_vector_instruction can dispatch on both. For VEX these
    /// forward to the vex* helpers; for EVEX to the evex* helpers.
    #[inline]
    pub unsafe fn simd_prefix_none(this: *mut Self) -> bool {
        if Self::is_evex(this) { Self::evex_pp_none(this) } else { Self::vex_none(this) }
    }

    #[inline]
    pub unsafe fn simd_prefix_66(this: *mut Self) -> bool {
        if Self::is_evex(this) { Self::evex_pp_66(this) } else { Self::vex_66(this) }
    }

    #[inline]
    pub unsafe fn simd_prefix_f3(this: *mut Self) -> bool {
        if Self::is_evex(this) { Self::evex_pp_f3(this) } else { Self::vex_f3(this) }
    }

    #[inline]
    pub unsafe fn simd_prefix_f2(this: *mut Self) -> bool {
        if Self::is_evex(this) { Self::evex_pp_f2(this) } else { Self::vex_f2(this) }
    }

    #[inline]
    pub unsafe fn leading_0f(this: *mut Self) -> bool {
        if Self::is_evex(this) { Self::evex_map1(this) } else { Self::vex_0f(this) }
    }

    #[inline]
    pub unsafe fn leading_0f38(this: *mut Self) -> bool {
        if Self::is_evex(this) { Self::evex_map2(this) } else { Self::vex_0f38(this) }
    }

    #[inline]
    pub unsafe fn leading_0f3a(this: *mut Self) -> bool {
        if Self::is_evex(this) { Self::evex_map3(this) } else { Self::vex_0f3a(this) }
    }

    #[inline]
    pub unsafe fn get_vreg(this: *mut Self) -> i32 {
        if Self::is_evex(this) { Self::evex_vvvv(this) | Self::evex_v4(this) } else { Self::vex_vreg(this) }
    }

    #[inline]
    pub unsafe fn vector_w(this: *const Self) -> bool {
        if Self::is_evex(this) { Self::evex_w(this) } else { Self::vex_w(this) }
    }

    #[inline]
    pub unsafe fn operand_size(this: *mut Self) -> DisassemblerX64OperandSize {
        if (*this).byte_size_operand {
            return DisassemblerX64OperandSize::OPERAND_BYTE_SIZE;
        }
        if Self::rex_w(this) {
            return DisassemblerX64OperandSize::OPERAND_QUADWORD_SIZE;
        }
        if (*this).operand_size != 0 {
            return DisassemblerX64OperandSize::OPERAND_WORD_SIZE;
        }
        DisassemblerX64OperandSize::OPERAND_DOUBLEWORD_SIZE
    }

    #[inline]
    pub unsafe fn operand_size_code(this: *mut Self) -> i8 {
        *c"bwlq".as_ptr().offset(Self::operand_size(this) as isize)
    }

    #[inline]
    pub unsafe fn name_of_cpu_register(this: *const Self, reg: i32) -> *const i8 {
        NameConverter::name_of_cpu_register((*this).converter, reg)
    }

    #[inline]
    pub unsafe fn name_of_byte_cpu_register(this: *const Self, reg: i32) -> *const i8 {
        NameConverter::name_of_byte_cpu_register((*this).converter, reg)
    }

    #[inline]
    pub unsafe fn name_of_xmm_register(this: *const Self, reg: i32) -> *const i8 {
        NameConverter::name_of_xmm_register((*this).converter, reg)
    }

    #[inline]
    pub unsafe fn name_of_avx_register(this: *const Self, reg: i32) -> *const i8 {
        // EVEX carries the full vector length (xmm/ymm/zmm) in EVEX.L'L; VEX only
        // distinguishes 128/256-bit.
        if Self::is_evex(this) {
            match Self::evex_vector_length(this) {
                32 => return name_of_ymm_register(reg),
                64 => return name_of_zmm_register(reg),
                _ => return NameConverter::name_of_xmm_register((*this).converter, reg),
            }
        }
        if Self::vex_256(this) {
            name_of_ymm_register(reg)
        } else {
            NameConverter::name_of_xmm_register((*this).converter, reg)
        }
    }

    #[inline]
    // DCHECK_GE(reg, 0);
    // DCHECK_LT(reg, 8);
    pub unsafe fn name_of_k_register(this: *const Self, reg: i32) -> *const i8 {
        *(K_REGS.p() as *mut *const i8).offset(reg as isize)
    }
}

pub static K_REGS: rt::Global<[*const i8; 8]> = rt::Global::new([
    c"k0".as_ptr(),
    c"k1".as_ptr(),
    c"k2".as_ptr(),
    c"k3".as_ptr(),
    c"k4".as_ptr(),
    c"k5".as_ptr(),
    c"k6".as_ptr(),
    c"k7".as_ptr(),
]);

impl DisassemblerX64 {
    /// Returns the "{k1}" / "{k1}{z}" suffix for an EVEX-masked destination, or
    /// "" when there is no opmask (aaa == 0) or the instruction is not EVEX.
    #[inline]
    pub unsafe fn evex_masking(this: *const Self) -> *const i8 {
        if !Self::is_evex(this) || Self::evex_aaa(this) == 0 {
            return rt::EMPTY.as_ptr();
        }
        *((&raw const (*EVEX_MASKING_MASKING.p())[0]).offset(if Self::evex_z(this) { 1i32 } else { 0i32 } as isize)
            as *const *const i8)
            .offset(Self::evex_aaa(this) as isize)
    }
}

pub static EVEX_MASKING_MASKING: rt::Const<[[*const i8; 8]; 2]> = rt::Const::new([
    [
        rt::EMPTY.as_ptr(),
        c"{k1}".as_ptr(),
        c"{k2}".as_ptr(),
        c"{k3}".as_ptr(),
        c"{k4}".as_ptr(),
        c"{k5}".as_ptr(),
        c"{k6}".as_ptr(),
        c"{k7}".as_ptr(),
    ],
    [
        rt::EMPTY.as_ptr(),
        c"{k1}{z}".as_ptr(),
        c"{k2}{z}".as_ptr(),
        c"{k3}{z}".as_ptr(),
        c"{k4}{z}".as_ptr(),
        c"{k5}{z}".as_ptr(),
        c"{k6}{z}".as_ptr(),
        c"{k7}{z}".as_ptr(),
    ],
]);

impl DisassemblerX64 {
    #[inline]
    pub unsafe fn name_of_address(this: *const Self, addr: *mut u8) -> *const i8 {
        NameConverter::name_of_address((*this).converter, addr)
    }

    /// Disassembler helper functions.
    #[inline]
    pub unsafe fn get_modrm(this: *mut Self, data: u8, mod_: *mut i32, regop: *mut i32, rm: *mut i32) {
        *mod_ = (data as i32 >> 6) & 3;
        *regop = ((data & 0x38) as i32 >> 3) | if Self::rex_r(this) { 8 } else { 0 };
        *rm = (data & 7) as i32 | if Self::rex_b(this) { 8 } else { 0 };
        if Self::is_evex(this) && !Self::evex_map4(this) {
            // AVX10/AVX-512 vector register extension to xmm0-31: reg gets EVEX.R'
            // and a register-direct rm gets EVEX.X (synthesized into rex_x); rex_r/
            // rex_b already supplied the low extension bit above. Map 4 is APX, which
            // uses a different rm-extension bit and re-derives its own operands in
            // apx_instruction, so it keeps the plain rex_r/rex_b decode.
            *regop |= if ((*this).evex_byte1 & 0x10) != 0 { 0 } else { 16 }; // EVEX.R'
            if *mod_ == 3 {
                *rm |= if Self::rex_x(this) { 16 } else { 0 }; // EVEX.X (register-direct rm)
            }
        }
    }

    #[inline]
    pub unsafe fn get_sib(this: *mut Self, data: u8, scale: *mut i32, index: *mut i32, base: *mut i32) {
        *scale = (data as i32 >> 6) & 3;
        *index = ((data as i32 >> 3) & 7) | if Self::rex_x(this) { 8 } else { 0 };
        *base = (data & 7) as i32 | if Self::rex_b(this) { 8 } else { 0 };
    }

    #[inline]
    pub unsafe fn unimplemented_instruction(this: *mut Self) {
        (*this).hit_unimplemented_opcode = true;
        if (*this).abort_on_unimplemented {
            fatal!(c"'Unimplemented Instruction'");
        } else {
            Self::append_to_buffer(this, c"'Unimplemented Instruction'".as_ptr(), rt::va!());
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn append_to_buffer(this: *mut Self, format: *const i8, va_: rt::Varargs) {
        let buf = vector_of(&raw mut (*this).tmp_buffer).add((*this).tmp_buffer_pos as usize);
        let mut args = rt::room!([__va_list_tag; 1]);
        rt::va_start(&raw mut args as *mut rt::VaList, va_);
        let result = vsnprintf(<span<i8>>::from_value(buf), format, &raw mut args as *mut __va_list_tag);
        (*this).tmp_buffer_pos = (*this).tmp_buffer_pos.wrapping_add(result as u32);
    }

    pub unsafe fn try_append_root_relative_name(this: *mut Self, offset: i32) {
        let maybe_name = NameConverter::root_relative_name((*this).converter, offset);
        if !maybe_name.is_null() {
            Self::append_to_buffer(this, c" (%s)".as_ptr(), rt::va!(maybe_name));
        }
    }

    pub unsafe fn print_right_operand_helper(
        this: *mut Self,
        modrmp: *mut u8,
        direct_register_name: rt::MemberFn,
        cd8_scale: u8,
    ) -> i32 {
        let mut mod_: i32 = 0;
        let mut regop: i32 = 0;
        let mut rm: i32 = 0;
        Self::get_modrm(this, *modrmp, &raw mut mod_, &raw mut regop, &raw mut rm);
        let register_name: rt::MemberFn = if mod_ == 3 {
            direct_register_name
        } else {
            rt::MemberFn::new(Self::name_of_cpu_register as unsafe fn(*const Self, i32) -> *const i8)
        };
        match mod_ {
            0 => {
                if (rm & 7) == 5 {
                    Self::append_to_buffer(this, c"[rip+0x%x]".as_ptr(), rt::va!(imm32(modrmp.add(1))));
                    5
                } else if (rm & 7) == 4 {
                    // Codes for SIB byte.
                    let sib = *modrmp.add(1);
                    let mut scale: i32 = 0;
                    let mut index: i32 = 0;
                    let mut base: i32 = 0;
                    Self::get_sib(this, sib, &raw mut scale, &raw mut index, &raw mut base);
                    // times_1
                    if index == 4 && (base & 7) == 4 && scale == 0 {
                        // index == rsp means no index. Only use sib byte with no index for
                        // rsp and r12 base.
                        Self::append_to_buffer(this, c"[%s]".as_ptr(), rt::va!(Self::name_of_cpu_register(this, base)));
                        2
                    } else if base == 5 {
                        // base == rbp means no base register (when mod == 0).
                        let disp = imm32(modrmp.add(2));
                        Self::append_to_buffer(
                            this,
                            c"[%s*%d%s0x%x]".as_ptr(),
                            rt::va!(
                                Self::name_of_cpu_register(this, index),
                                1i32.wrapping_shl(scale as u32),
                                if disp < 0 { rt::literal(b"-\0") } else { rt::literal(b"+\0") } as *const i8,
                                if disp < 0 { disp.wrapping_neg() } else { disp }
                            ),
                        );
                        6
                    } else if index != 4 && base != 5 {
                        // [base+index*scale]
                        Self::append_to_buffer(
                            this,
                            c"[%s+%s*%d]".as_ptr(),
                            rt::va!(
                                Self::name_of_cpu_register(this, base),
                                Self::name_of_cpu_register(this, index),
                                1i32.wrapping_shl(scale as u32)
                            ),
                        );
                        2
                    } else {
                        Self::unimplemented_instruction(this);
                        1
                    }
                } else {
                    Self::append_to_buffer(this, c"[%s]".as_ptr(), rt::va!(Self::name_of_cpu_register(this, rm)));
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
                    Self::get_sib(this, sib, &raw mut scale, &raw mut index, &raw mut base);
                    // EVEX encodes the disp8 as a compressed displacement (disp8*N); for
                    // non-EVEX operands cd8_scale is 1.
                    let disp: i32 =
                        if mod_ == 2 { imm32(modrmp.add(2)) } else { imm8(modrmp.add(2)) as i32 * cd8_scale as i32 };
                    // times_1
                    if index == 4 && (base & 7) == 4 && scale == 0 {
                        Self::append_to_buffer(
                            this,
                            c"[%s%s0x%x]".as_ptr(),
                            rt::va!(
                                Self::name_of_cpu_register(this, base),
                                if disp < 0 { rt::literal(b"-\0") } else { rt::literal(b"+\0") } as *const i8,
                                if disp < 0 { disp.wrapping_neg() } else { disp }
                            ),
                        );
                    } else {
                        Self::append_to_buffer(
                            this,
                            c"[%s+%s*%d%s0x%x]".as_ptr(),
                            rt::va!(
                                Self::name_of_cpu_register(this, base),
                                Self::name_of_cpu_register(this, index),
                                1i32.wrapping_shl(scale as u32),
                                if disp < 0 { rt::literal(b"-\0") } else { rt::literal(b"+\0") } as *const i8,
                                if disp < 0 { disp.wrapping_neg() } else { disp }
                            ),
                        );
                    }
                    if mod_ == 2 { 6 } else { 3 }
                } else {
                    // No sib.
                    let disp: i32 =
                        if mod_ == 2 { imm32(modrmp.add(1)) } else { imm8(modrmp.add(1)) as i32 * cd8_scale as i32 };
                    Self::append_to_buffer(
                        this,
                        c"[%s%s0x%x]".as_ptr(),
                        rt::va!(
                            Self::name_of_cpu_register(this, rm),
                            if disp < 0 { rt::literal(b"-\0") } else { rt::literal(b"+\0") } as *const i8,
                            if disp < 0 { disp.wrapping_neg() } else { disp }
                        ),
                    );
                    if rm == ROOT_REGISTER.base.code() as i32 {
                        // For root-relative accesses, try to append a description.
                        Self::try_append_root_relative_name(this, disp);
                    }
                    if mod_ == 2 { 5 } else { 2 }
                }
            }
            3 => {
                Self::append_to_buffer(
                    this,
                    c"%s".as_ptr(),
                    rt::va!(register_name.get::<unsafe fn(*const Self, i32) -> *const i8, _>(this)(
                        register_name.adjust(this),
                        rm
                    )),
                );
                1
            }
            _ => {
                Self::unimplemented_instruction(this);
                1
            }
        }
    }

    pub unsafe fn print_immediate(this: *mut Self, data: *mut u8, size: DisassemblerX64OperandSize) -> i32 {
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
        Self::append_to_buffer(this, c"%lx".as_ptr(), rt::va!(value));
        count
    }

    pub unsafe fn print_right_operand(this: *mut Self, modrmp: *mut u8) -> i32 {
        Self::print_right_operand_helper(
            this,
            modrmp,
            rt::MemberFn::new(Self::name_of_cpu_register as unsafe fn(*const Self, i32) -> *const i8),
            1,
        )
    }

    pub unsafe fn print_right_byte_operand(this: *mut Self, modrmp: *mut u8) -> i32 {
        Self::print_right_operand_helper(
            this,
            modrmp,
            rt::MemberFn::new(Self::name_of_byte_cpu_register as unsafe fn(*const Self, i32) -> *const i8),
            1,
        )
    }

    pub unsafe fn print_right_xmm_operand(this: *mut Self, modrmp: *mut u8) -> i32 {
        Self::print_right_operand_helper(
            this,
            modrmp,
            rt::MemberFn::new(Self::name_of_xmm_register as unsafe fn(*const Self, i32) -> *const i8),
            1,
        )
    }

    pub unsafe fn print_right_avx_operand(this: *mut Self, modrmp: *mut u8) -> i32 {
        Self::print_right_operand_helper(
            this,
            modrmp,
            rt::MemberFn::new(Self::name_of_avx_register as unsafe fn(*const Self, i32) -> *const i8),
            1,
        )
    }

    /// Prints the ModR/M "right" operand of an EVEX-encoded (AVX10/AVX-512) vector
    /// instruction. Register-direct operands use the 5-bit register number
    /// {EVEX.X:EVEX.B:ModRM.rm} (rex_x/rex_b are synthesized from the EVEX prefix by
    /// the caller); memory operands are printed with disp8*N compressed-displacement
    /// scaling selected by |tuple_type|.
    pub unsafe fn print_right_evex_operand(
        this: *mut Self,
        modrmp: *mut u8,
        tuple_type: AssemblerTupleType,
        mapping: rt::MemberFn,
    ) -> i32 {
        let cd8_scale = Assembler::tuple_type_to_n(
            tuple_type,
            if Self::evex_w(this) { VexW::W1 } else { VexW::W0 },
            Self::evex_vector_length(this),
        );
        Self::print_right_operand_helper(this, modrmp, mapping, cd8_scale)
    }

    /// Returns number of bytes used including the current *data.
    /// Writes instruction's mnemonic, left and right operands to 'tmp_buffer_'.
    pub unsafe fn print_operands(this: *mut Self, mnem: *const i8, op_order: OperandType, data: *mut u8) -> i32 {
        let modrm = *data;
        let mut mod_: i32 = 0;
        let mut regop: i32 = 0;
        let mut rm: i32 = 0;
        Self::get_modrm(this, modrm, &raw mut mod_, &raw mut regop, &raw mut rm);
        let register_name: *const i8 = if (*this).byte_size_operand {
            Self::name_of_byte_cpu_register(this, regop)
        } else {
            Self::name_of_cpu_register(this, regop)
        };
        let advance: i32;
        match op_order {
            REG_OPER_OP_ORDER => {
                Self::append_to_buffer(
                    this,
                    c"%s%c %s,".as_ptr(),
                    rt::va!(mnem, Self::operand_size_code(this) as i32, register_name),
                );
                advance = if (*this).byte_size_operand {
                    Self::print_right_byte_operand(this, data)
                } else {
                    Self::print_right_operand(this, data)
                };
            }
            OPER_REG_OP_ORDER => {
                Self::append_to_buffer(this, c"%s%c ".as_ptr(), rt::va!(mnem, Self::operand_size_code(this) as i32));
                advance = if (*this).byte_size_operand {
                    Self::print_right_byte_operand(this, data)
                } else {
                    Self::print_right_operand(this, data)
                };
                Self::append_to_buffer(this, c",%s".as_ptr(), rt::va!(register_name));
            }
            XMMREG_XMMOPER_OP_ORDER => {
                Self::append_to_buffer(
                    this,
                    c"%s %s,".as_ptr(),
                    rt::va!(mnem, Self::name_of_xmm_register(this, regop)),
                );
                advance = Self::print_right_xmm_operand(this, data);
            }
            XMMOPER_XMMREG_OP_ORDER => {
                Self::append_to_buffer(this, c"%s ".as_ptr(), rt::va!(mnem));
                advance = Self::print_right_xmm_operand(this, data);
                Self::append_to_buffer(this, c",%s".as_ptr(), rt::va!(Self::name_of_xmm_register(this, regop)));
            }
            OPER_XMMREG_OP_ORDER => {
                Self::append_to_buffer(this, c"%s ".as_ptr(), rt::va!(mnem));
                advance = Self::print_right_operand(this, data);
                Self::append_to_buffer(this, c",%s".as_ptr(), rt::va!(Self::name_of_xmm_register(this, regop)));
            }
            XMMREG_OPER_OP_ORDER => {
                Self::append_to_buffer(
                    this,
                    c"%s %s,".as_ptr(),
                    rt::va!(mnem, Self::name_of_xmm_register(this, regop)),
                );
                advance = Self::print_right_operand(this, data);
            }
            _ => {
                unreachable!();
            }
        }
        advance
    }

    /// Returns number of bytes used by machine instruction, including *data byte.
    /// Writes immediate instructions to 'tmp_buffer_'.
    pub unsafe fn print_immediate_op(this: *mut Self, data: *mut u8) -> i32 {
        rt::dcheck!(*data == 0x80 || *data == 0x81 || *data == 0x83);
        let byte_size_immediate = *data != 0x81;
        let modrm = *data.add(1);
        let mut mod_: i32 = 0;
        let mut regop: i32 = 0;
        let mut rm: i32 = 0;
        Self::get_modrm(this, modrm, &raw mut mod_, &raw mut regop, &raw mut rm);
        let mut mnem: *const i8 = c"Imm???".as_ptr();
        match regop {
            0 => {
                mnem = c"add".as_ptr();
            }
            1 => {
                mnem = c"or".as_ptr();
            }
            2 => {
                mnem = c"adc".as_ptr();
            }
            3 => {
                mnem = c"sbb".as_ptr();
            }
            4 => {
                mnem = c"and".as_ptr();
            }
            5 => {
                mnem = c"sub".as_ptr();
            }
            6 => {
                mnem = c"xor".as_ptr();
            }
            7 => {
                mnem = c"cmp".as_ptr();
            }
            _ => {
                Self::unimplemented_instruction(this);
            }
        }
        Self::append_to_buffer(this, c"%s%c ".as_ptr(), rt::va!(mnem, Self::operand_size_code(this) as i32));
        let mut count: i32 = if (*this).byte_size_operand {
            Self::print_right_byte_operand(this, data.add(1))
        } else {
            Self::print_right_operand(this, data.add(1))
        };
        Self::append_to_buffer(this, c",0x".as_ptr(), rt::va!());
        let immediate_size: DisassemblerX64OperandSize =
            if byte_size_immediate { DisassemblerX64OperandSize::OPERAND_BYTE_SIZE } else { Self::operand_size(this) };
        count = count.wrapping_add(Self::print_immediate(this, data.add(1).offset(count as isize), immediate_size));
        1i32.wrapping_add(count)
    }

    /// Returns number of bytes used, including *data.
    pub unsafe fn f6_f7_instruction(this: *mut Self, data: *mut u8) -> i32 {
        rt::dcheck!(*data == 0xF7 || *data == 0xF6);
        let modrm = *data.add(1);
        let mut mod_: i32 = 0;
        let mut regop: i32 = 0;
        let mut rm: i32 = 0;
        Self::get_modrm(this, modrm, &raw mut mod_, &raw mut regop, &raw mut rm);
        if regop != 0 {
            let mut mnem: *const i8 = ptr::null();
            match regop {
                2 => {
                    mnem = c"not".as_ptr();
                }
                3 => {
                    mnem = c"neg".as_ptr();
                }
                4 => {
                    mnem = c"mul".as_ptr();
                }
                5 => {
                    mnem = c"imul".as_ptr();
                }
                6 => {
                    mnem = c"div".as_ptr();
                }
                7 => {
                    mnem = c"idiv".as_ptr();
                }
                _ => {
                    Self::unimplemented_instruction(this);
                }
            }
            if mod_ == 3 {
                Self::append_to_buffer(
                    this,
                    c"%s%c %s".as_ptr(),
                    rt::va!(mnem, Self::operand_size_code(this) as i32, Self::name_of_cpu_register(this, rm)),
                );
                2
            } else {
                Self::append_to_buffer(this, c"%s%c ".as_ptr(), rt::va!(mnem, Self::operand_size_code(this) as i32));
                let mut count = Self::print_right_operand(this, data.add(1)); // Use name of 64-bit register.
                1i32.wrapping_add(count)
            }
        } else if regop == 0 {
            Self::append_to_buffer(this, c"test%c ".as_ptr(), rt::va!(Self::operand_size_code(this) as i32));
            let mut count = Self::print_right_operand(this, data.add(1)); // Use name of 64-bit register.
            Self::append_to_buffer(this, c",0x".as_ptr(), rt::va!());
            count = count.wrapping_add(Self::print_immediate(
                this,
                data.add(1).offset(count as isize),
                Self::operand_size(this),
            ));
            1i32.wrapping_add(count)
        } else {
            Self::unimplemented_instruction(this);
            2
        }
    }

    pub unsafe fn shift_instruction(this: *mut Self, data: *mut u8) -> i32 {
        let op = *data & !1;
        let mut count: i32 = 1;
        if op != 0xD0 && op != 0xD2 && op != 0xC0 {
            Self::unimplemented_instruction(this);
            return count;
        }
        // Print mneumonic.
        let modrm = *data.offset(count as isize);
        let mut mod_: i32 = 0;
        let mut regop: i32 = 0;
        let mut rm: i32 = 0;
        Self::get_modrm(this, modrm, &raw mut mod_, &raw mut regop, &raw mut rm);
        regop &= 7; // The REX.R bit does not affect the operation.
        let mnem: *const i8 = match regop {
            0 => c"rol".as_ptr(),
            1 => c"ror".as_ptr(),
            2 => c"rcl".as_ptr(),
            3 => c"rcr".as_ptr(),
            4 => c"shl".as_ptr(),
            5 => c"shr".as_ptr(),
            7 => c"sar".as_ptr(),
            _ => {
                Self::unimplemented_instruction(this);
                return count.wrapping_add(1);
            }
        };
        rt::dcheck!(!mnem.is_null());
        Self::append_to_buffer(this, c"%s%c ".as_ptr(), rt::va!(mnem, Self::operand_size_code(this) as i32));
        count = count.wrapping_add(Self::print_right_operand(this, data.offset(count as isize)));
        if op == 0xD2 {
            Self::append_to_buffer(this, c",cl".as_ptr(), rt::va!());
        } else {
            let imm8: i32;
            if op == 0xD0 {
                imm8 = 1;
            } else {
                rt::dcheck!(0xC0 == op);
                imm8 = *data.offset(count as isize) as i32;
                count = count.wrapping_add(1);
            }
            Self::append_to_buffer(this, c",%d".as_ptr(), rt::va!(imm8));
        }
        count
    }

    /// Returns number of bytes used, including *data.
    pub unsafe fn jump_short(this: *mut Self, data: *mut u8) -> i32 {
        rt::dcheck!(0xEB == *data);
        let b = *data.add(1);
        let dest = data.offset(b as i8 as isize).add(2);
        Self::append_to_buffer(this, c"jmp %s".as_ptr(), rt::va!(Self::name_of_address(this, dest)));
        2
    }

    /// Returns number of bytes used, including *data.
    pub unsafe fn jump_conditional(this: *mut Self, data: *mut u8) -> i32 {
        rt::dcheck!(0x0F == *data);
        let cond = *data.add(1) & 0x0F;
        let dest = data.offset(imm32(data.add(2)) as isize).add(6);
        let mnem = *(CONDITIONAL_CODE_SUFFIX.p() as *const *const i8).offset(cond as isize);
        Self::append_to_buffer(this, c"j%s %s".as_ptr(), rt::va!(mnem, Self::name_of_address(this, dest)));
        // includes 0x0F
        6
    }

    /// Returns number of bytes used, including *data.
    pub unsafe fn jump_conditional_short(this: *mut Self, data: *mut u8) -> i32 {
        let cond = *data & 0x0F;
        let b = *data.add(1);
        let dest = data.offset(b as i8 as isize).add(2);
        let mnem = *(CONDITIONAL_CODE_SUFFIX.p() as *const *const i8).offset(cond as isize);
        Self::append_to_buffer(this, c"j%s %s".as_ptr(), rt::va!(mnem, Self::name_of_address(this, dest)));
        2
    }

    /// Returns number of bytes used, including *data.
    pub unsafe fn set_cc(this: *mut Self, data: *mut u8) -> i32 {
        rt::dcheck!(0x0F == *data);
        let cond = *data.add(1) & 0x0F;
        let mnem = *(CONDITIONAL_CODE_SUFFIX.p() as *const *const i8).offset(cond as isize);
        Self::append_to_buffer(this, c"set%s%c ".as_ptr(), rt::va!(mnem, Self::operand_size_code(this) as i32));
        Self::print_right_byte_operand(this, data.add(2));
        // includes 0x0F
        3
    }
}

pub static SF_STR: rt::Global<[*const i8; 4]> =
    rt::Global::new([rt::EMPTY.as_ptr(), c"rl".as_ptr(), c"ra".as_ptr(), c"ll".as_ptr()]);

impl DisassemblerX64 {
    /// TODO(v8:536954139): Audit shared VEX/EVEX opcode cases below. Cases using
    /// print_right_operand or print_right_avx_operand may require print_right_evex_operand
    /// to correctly decode EVEX memory instructions.
    pub unsafe fn avx_vector_instruction(this: *mut Self, data: *mut u8) -> i32 {
        let opcode = *data;
        let mut current = data.add(1);
        if Self::is_evex(this) {
            // Synthesize rex from the EVEX prefix (rex.r = ~EVEX.R, rex.x = ~EVEX.X,
            // rex.b = ~EVEX.B, rex.w = EVEX.W) so PrintRight{,EVEX}Operand decode
            // extended base/index and register operands.
            let mut synth_rex: u8 = 0x40;
            if ((*this).evex_byte1 & 0x80) == 0 {
                synth_rex |= 4;
            }
            if ((*this).evex_byte1 & 0x40) == 0 {
                synth_rex |= 2;
            }
            if ((*this).evex_byte1 & 0x20) == 0 {
                synth_rex |= 1;
            }
            if Self::evex_w(this) {
                synth_rex |= 8;
            }
            Self::set_rex(this, synth_rex);
        }
        let is_round = Self::is_evex(this) && Self::evex_map3(this) && Self::evex_pp_none(this) && opcode == 8;
        if Self::is_evex(this) && (Self::evex_map5(this) || Self::evex_map6(this) || is_round) {
            // Decode only the unmasked, non-broadcast XMM/YMM FP16 forms we emit.
            // Require EVEX.z, L', b and aaa to be zero; L and V' may be set.
            let mut mnemonic: *const i8 = ptr::null();
            let is_unary = is_round || (Self::evex_map5(this) && opcode == 0x51);
            if is_round {
                mnemonic = c"vrndscaleph".as_ptr();
            } else if Self::evex_map5(this) && Self::evex_pp_none(this) {
                if opcode == 0x51 {
                    mnemonic = c"vsqrtph".as_ptr();
                }
                if opcode == 0x58 {
                    mnemonic = c"vaddph".as_ptr();
                }
                if opcode == 0x59 {
                    mnemonic = c"vmulph".as_ptr();
                }
                if opcode == 0x5c {
                    mnemonic = c"vsubph".as_ptr();
                }
                if opcode == 0x5d {
                    mnemonic = c"vminph".as_ptr();
                }
                if opcode == 0x5e {
                    mnemonic = c"vdivph".as_ptr();
                }
                if opcode == 0x5f {
                    mnemonic = c"vmaxph".as_ptr();
                }
            } else if Self::evex_map6(this) && Self::evex_pp_66(this) {
                if opcode == 0xa8 {
                    mnemonic = c"vfmadd213ph".as_ptr();
                }
                if opcode == 0xac {
                    mnemonic = c"vfnmadd213ph".as_ptr();
                }
            }
            if !mnemonic.is_null()
                && !Self::evex_w(this)
                && ((*this).evex_byte3 & 0xd7) == 0
                && (!is_unary || Self::get_vreg(this) == 0)
            {
                let mut mod_: i32 = 0;
                let mut regop: i32 = 0;
                let mut rm: i32 = 0;
                Self::get_modrm(this, *current, &raw mut mod_, &raw mut regop, &raw mut rm);
                Self::append_to_buffer(
                    this,
                    c"%s %s,".as_ptr(),
                    rt::va!(mnemonic, Self::name_of_avx_register(this, regop)),
                );
                if !is_unary {
                    Self::append_to_buffer(
                        this,
                        c"%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, Self::get_vreg(this))),
                    );
                }
                current = current.offset(Self::print_right_evex_operand(
                    this,
                    current,
                    AssemblerTupleType::Full,
                    rt::MemberFn::new(Self::name_of_avx_register as unsafe fn(*const Self, i32) -> *const i8),
                ) as isize);
                if is_round {
                    Self::append_to_buffer(this, c",0x%x".as_ptr(), rt::va!(*current as i32));
                    current = current.add(1);
                }
            } else {
                Self::unimplemented_instruction(this);
            }
            return rt::ptr_diff(current, data) as i32;
        }
        if Self::simd_prefix_66(this) && Self::leading_0f38(this) {
            let mut mod_: i32 = 0;
            let mut regop: i32 = 0;
            let mut rm: i32 = 0;
            let vvvv = Self::get_vreg(this);
            Self::get_modrm(this, *current, &raw mut mod_, &raw mut regop, &raw mut rm);
            match opcode {
                19 => {
                    Self::append_to_buffer(
                        this,
                        c"vcvtph2ps %s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop)),
                    );
                    current = current.offset(Self::print_right_xmm_operand(this, current) as isize);
                }
                24 => {
                    Self::append_to_buffer(
                        this,
                        c"vbroadcastss %s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop)),
                    );
                    current = current.offset(Self::print_right_xmm_operand(this, current) as isize);
                }
                25 => {
                    Self::append_to_buffer(
                        this,
                        c"vbroadcastsd %s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop)),
                    );
                    current = current.offset(Self::print_right_xmm_operand(this, current) as isize);
                }
                31 => {
                    if Self::is_evex(this) && Self::evex_w(this) {
                        Self::append_to_buffer(
                            this,
                            c"vpabsq %s,".as_ptr(),
                            rt::va!(Self::name_of_avx_register(this, regop)),
                        );
                        current = current.offset(Self::print_right_evex_operand(
                            this,
                            current,
                            AssemblerTupleType::Full,
                            rt::MemberFn::new(Self::name_of_avx_register as unsafe fn(*const Self, i32) -> *const i8),
                        ) as isize);
                    } else {
                        Self::unimplemented_instruction(this);
                    }
                }
                84 => {
                    if Self::is_evex(this) && !Self::evex_w(this) {
                        Self::append_to_buffer(
                            this,
                            c"vpopcntb %s,".as_ptr(),
                            rt::va!(Self::name_of_avx_register(this, regop)),
                        );
                        current = current.offset(Self::print_right_evex_operand(
                            this,
                            current,
                            AssemblerTupleType::FullMem,
                            rt::MemberFn::new(Self::name_of_avx_register as unsafe fn(*const Self, i32) -> *const i8),
                        ) as isize);
                    } else {
                        Self::unimplemented_instruction(this);
                    }
                }
                247 => {
                    Self::append_to_buffer(
                        this,
                        c"shlx%c %s,".as_ptr(),
                        rt::va!(Self::operand_size_code(this) as i32, Self::name_of_cpu_register(this, regop)),
                    );
                    current = current.offset(Self::print_right_operand(this, current) as isize);
                    Self::append_to_buffer(this, c",%s".as_ptr(), rt::va!(Self::name_of_cpu_register(this, vvvv)));
                }
                80 => {
                    Self::append_to_buffer(
                        this,
                        c"vpdpbusd %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                0 => {
                    Self::append_to_buffer(
                        this,
                        c"vpshufb %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                1 => {
                    Self::append_to_buffer(
                        this,
                        c"vphaddw %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                2 => {
                    Self::append_to_buffer(
                        this,
                        c"vphaddd %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                4 => {
                    Self::append_to_buffer(
                        this,
                        c"vpmaddubsw %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                8 => {
                    Self::append_to_buffer(
                        this,
                        c"vpsignb %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                9 => {
                    Self::append_to_buffer(
                        this,
                        c"vpsignw %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                10 => {
                    Self::append_to_buffer(
                        this,
                        c"vpsignd %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                11 => {
                    Self::append_to_buffer(
                        this,
                        c"vpmulhrsw %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                40 => {
                    Self::append_to_buffer(
                        this,
                        c"vpmuldq %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                41 => {
                    Self::append_to_buffer(
                        this,
                        c"vpcmpeqq %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                43 => {
                    Self::append_to_buffer(
                        this,
                        c"vpackusdw %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                56 => {
                    Self::append_to_buffer(
                        this,
                        c"vpminsb %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                57 => {
                    if Self::is_evex(this) && Self::evex_w(this) {
                        Self::append_to_buffer(
                            this,
                            c"vpminsq %s,%s,".as_ptr(),
                            rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                        );
                        current = current.offset(Self::print_right_evex_operand(
                            this,
                            current,
                            AssemblerTupleType::Full,
                            rt::MemberFn::new(Self::name_of_avx_register as unsafe fn(*const Self, i32) -> *const i8),
                        ) as isize);
                    } else {
                        Self::append_to_buffer(
                            this,
                            c"vpminsd %s,%s,".as_ptr(),
                            rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                        );
                        current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                    }
                }
                58 => {
                    Self::append_to_buffer(
                        this,
                        c"vpminuw %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                59 => {
                    Self::append_to_buffer(
                        this,
                        c"vpminud %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                60 => {
                    Self::append_to_buffer(
                        this,
                        c"vpmaxsb %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                61 => {
                    Self::append_to_buffer(
                        this,
                        c"vpmaxsd %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                62 => {
                    Self::append_to_buffer(
                        this,
                        c"vpmaxuw %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                63 => {
                    Self::append_to_buffer(
                        this,
                        c"vpmaxud %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                64 => {
                    if Self::is_evex(this) && Self::evex_w(this) {
                        Self::append_to_buffer(
                            this,
                            c"vpmullq %s,%s,".as_ptr(),
                            rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                        );
                        current = current.offset(Self::print_right_evex_operand(
                            this,
                            current,
                            AssemblerTupleType::Full,
                            rt::MemberFn::new(Self::name_of_avx_register as unsafe fn(*const Self, i32) -> *const i8),
                        ) as isize);
                    } else {
                        Self::append_to_buffer(
                            this,
                            c"vpmulld %s,%s,".as_ptr(),
                            rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                        );
                        current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                    }
                }
                55 => {
                    Self::append_to_buffer(
                        this,
                        c"vpcmpgtq %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                28 => {
                    Self::append_to_buffer(
                        this,
                        c"vpabsb %s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                29 => {
                    Self::append_to_buffer(
                        this,
                        c"vpabsw %s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                30 => {
                    Self::append_to_buffer(
                        this,
                        c"vpabsd %s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                23 => {
                    Self::append_to_buffer(
                        this,
                        c"vptest %s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                32 => {
                    Self::append_to_buffer(
                        this,
                        c"vpmovsxbw %s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                35 => {
                    Self::append_to_buffer(
                        this,
                        c"vpmovsxwd %s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                37 => {
                    Self::append_to_buffer(
                        this,
                        c"vpmovsxdq %s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                48 => {
                    Self::append_to_buffer(
                        this,
                        c"vpmovzxbw %s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                49 => {
                    Self::append_to_buffer(
                        this,
                        c"vpmovzxbd %s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                51 => {
                    Self::append_to_buffer(
                        this,
                        c"vpmovzxwd %s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                53 => {
                    Self::append_to_buffer(
                        this,
                        c"vpmovzxdq %s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                120 => {
                    Self::append_to_buffer(
                        this,
                        c"vpbroadcastb %s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop)),
                    );
                    current = current.offset(Self::print_right_xmm_operand(this, current) as isize);
                }
                121 => {
                    Self::append_to_buffer(
                        this,
                        c"vpbroadcastw %s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop)),
                    );
                    current = current.offset(Self::print_right_xmm_operand(this, current) as isize);
                }
                88 => {
                    Self::append_to_buffer(
                        this,
                        c"vpbroadcastd %s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop)),
                    );
                    current = current.offset(Self::print_right_xmm_operand(this, current) as isize);
                }
                89 => {
                    Self::append_to_buffer(
                        this,
                        c"vpbroadcastq %s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop)),
                    );
                    current = current.offset(Self::print_right_xmm_operand(this, current) as isize);
                }
                _ => {
                    // Handle all the fma instructions here in the default branch since they
                    // have the same opcodes but differ by rex_w.
                    if Self::rex_w(this) {
                        match opcode {
                            153 => {
                                Self::append_to_buffer(
                                    this,
                                    c"vfmadd132sd %s,%s,".as_ptr(),
                                    rt::va!(
                                        Self::name_of_avx_register(this, regop),
                                        Self::name_of_avx_register(this, vvvv)
                                    ),
                                );
                                current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                            }
                            169 => {
                                Self::append_to_buffer(
                                    this,
                                    c"vfmadd213sd %s,%s,".as_ptr(),
                                    rt::va!(
                                        Self::name_of_avx_register(this, regop),
                                        Self::name_of_avx_register(this, vvvv)
                                    ),
                                );
                                current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                            }
                            185 => {
                                Self::append_to_buffer(
                                    this,
                                    c"vfmadd231sd %s,%s,".as_ptr(),
                                    rt::va!(
                                        Self::name_of_avx_register(this, regop),
                                        Self::name_of_avx_register(this, vvvv)
                                    ),
                                );
                                current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                            }
                            155 => {
                                Self::append_to_buffer(
                                    this,
                                    c"vfmsub132sd %s,%s,".as_ptr(),
                                    rt::va!(
                                        Self::name_of_avx_register(this, regop),
                                        Self::name_of_avx_register(this, vvvv)
                                    ),
                                );
                                current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                            }
                            171 => {
                                Self::append_to_buffer(
                                    this,
                                    c"vfmsub213sd %s,%s,".as_ptr(),
                                    rt::va!(
                                        Self::name_of_avx_register(this, regop),
                                        Self::name_of_avx_register(this, vvvv)
                                    ),
                                );
                                current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                            }
                            187 => {
                                Self::append_to_buffer(
                                    this,
                                    c"vfmsub231sd %s,%s,".as_ptr(),
                                    rt::va!(
                                        Self::name_of_avx_register(this, regop),
                                        Self::name_of_avx_register(this, vvvv)
                                    ),
                                );
                                current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                            }
                            157 => {
                                Self::append_to_buffer(
                                    this,
                                    c"vfnmadd132sd %s,%s,".as_ptr(),
                                    rt::va!(
                                        Self::name_of_avx_register(this, regop),
                                        Self::name_of_avx_register(this, vvvv)
                                    ),
                                );
                                current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                            }
                            173 => {
                                Self::append_to_buffer(
                                    this,
                                    c"vfnmadd213sd %s,%s,".as_ptr(),
                                    rt::va!(
                                        Self::name_of_avx_register(this, regop),
                                        Self::name_of_avx_register(this, vvvv)
                                    ),
                                );
                                current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                            }
                            189 => {
                                Self::append_to_buffer(
                                    this,
                                    c"vfnmadd231sd %s,%s,".as_ptr(),
                                    rt::va!(
                                        Self::name_of_avx_register(this, regop),
                                        Self::name_of_avx_register(this, vvvv)
                                    ),
                                );
                                current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                            }
                            159 => {
                                Self::append_to_buffer(
                                    this,
                                    c"vfnmsub132sd %s,%s,".as_ptr(),
                                    rt::va!(
                                        Self::name_of_avx_register(this, regop),
                                        Self::name_of_avx_register(this, vvvv)
                                    ),
                                );
                                current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                            }
                            175 => {
                                Self::append_to_buffer(
                                    this,
                                    c"vfnmsub213sd %s,%s,".as_ptr(),
                                    rt::va!(
                                        Self::name_of_avx_register(this, regop),
                                        Self::name_of_avx_register(this, vvvv)
                                    ),
                                );
                                current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                            }
                            191 => {
                                Self::append_to_buffer(
                                    this,
                                    c"vfnmsub231sd %s,%s,".as_ptr(),
                                    rt::va!(
                                        Self::name_of_avx_register(this, regop),
                                        Self::name_of_avx_register(this, vvvv)
                                    ),
                                );
                                current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                            }
                            152 => {
                                Self::append_to_buffer(
                                    this,
                                    c"vfmadd132pd %s,%s,".as_ptr(),
                                    rt::va!(
                                        Self::name_of_avx_register(this, regop),
                                        Self::name_of_avx_register(this, vvvv)
                                    ),
                                );
                                current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                            }
                            168 => {
                                Self::append_to_buffer(
                                    this,
                                    c"vfmadd213pd %s,%s,".as_ptr(),
                                    rt::va!(
                                        Self::name_of_avx_register(this, regop),
                                        Self::name_of_avx_register(this, vvvv)
                                    ),
                                );
                                current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                            }
                            184 => {
                                Self::append_to_buffer(
                                    this,
                                    c"vfmadd231pd %s,%s,".as_ptr(),
                                    rt::va!(
                                        Self::name_of_avx_register(this, regop),
                                        Self::name_of_avx_register(this, vvvv)
                                    ),
                                );
                                current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                            }
                            156 => {
                                Self::append_to_buffer(
                                    this,
                                    c"vfnmadd132pd %s,%s,".as_ptr(),
                                    rt::va!(
                                        Self::name_of_avx_register(this, regop),
                                        Self::name_of_avx_register(this, vvvv)
                                    ),
                                );
                                current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                            }
                            172 => {
                                Self::append_to_buffer(
                                    this,
                                    c"vfnmadd213pd %s,%s,".as_ptr(),
                                    rt::va!(
                                        Self::name_of_avx_register(this, regop),
                                        Self::name_of_avx_register(this, vvvv)
                                    ),
                                );
                                current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                            }
                            188 => {
                                Self::append_to_buffer(
                                    this,
                                    c"vfnmadd231pd %s,%s,".as_ptr(),
                                    rt::va!(
                                        Self::name_of_avx_register(this, regop),
                                        Self::name_of_avx_register(this, vvvv)
                                    ),
                                );
                                current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                            }
                            _ => {
                                Self::unimplemented_instruction(this);
                            }
                        }
                    } else {
                        match opcode {
                            153 => {
                                Self::append_to_buffer(
                                    this,
                                    c"vfmadd132ss %s,%s,".as_ptr(),
                                    rt::va!(
                                        Self::name_of_avx_register(this, regop),
                                        Self::name_of_avx_register(this, vvvv)
                                    ),
                                );
                                current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                            }
                            169 => {
                                Self::append_to_buffer(
                                    this,
                                    c"vfmadd213ss %s,%s,".as_ptr(),
                                    rt::va!(
                                        Self::name_of_avx_register(this, regop),
                                        Self::name_of_avx_register(this, vvvv)
                                    ),
                                );
                                current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                            }
                            185 => {
                                Self::append_to_buffer(
                                    this,
                                    c"vfmadd231ss %s,%s,".as_ptr(),
                                    rt::va!(
                                        Self::name_of_avx_register(this, regop),
                                        Self::name_of_avx_register(this, vvvv)
                                    ),
                                );
                                current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                            }
                            155 => {
                                Self::append_to_buffer(
                                    this,
                                    c"vfmsub132ss %s,%s,".as_ptr(),
                                    rt::va!(
                                        Self::name_of_avx_register(this, regop),
                                        Self::name_of_avx_register(this, vvvv)
                                    ),
                                );
                                current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                            }
                            171 => {
                                Self::append_to_buffer(
                                    this,
                                    c"vfmsub213ss %s,%s,".as_ptr(),
                                    rt::va!(
                                        Self::name_of_avx_register(this, regop),
                                        Self::name_of_avx_register(this, vvvv)
                                    ),
                                );
                                current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                            }
                            187 => {
                                Self::append_to_buffer(
                                    this,
                                    c"vfmsub231ss %s,%s,".as_ptr(),
                                    rt::va!(
                                        Self::name_of_avx_register(this, regop),
                                        Self::name_of_avx_register(this, vvvv)
                                    ),
                                );
                                current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                            }
                            157 => {
                                Self::append_to_buffer(
                                    this,
                                    c"vfnmadd132ss %s,%s,".as_ptr(),
                                    rt::va!(
                                        Self::name_of_avx_register(this, regop),
                                        Self::name_of_avx_register(this, vvvv)
                                    ),
                                );
                                current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                            }
                            173 => {
                                Self::append_to_buffer(
                                    this,
                                    c"vfnmadd213ss %s,%s,".as_ptr(),
                                    rt::va!(
                                        Self::name_of_avx_register(this, regop),
                                        Self::name_of_avx_register(this, vvvv)
                                    ),
                                );
                                current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                            }
                            189 => {
                                Self::append_to_buffer(
                                    this,
                                    c"vfnmadd231ss %s,%s,".as_ptr(),
                                    rt::va!(
                                        Self::name_of_avx_register(this, regop),
                                        Self::name_of_avx_register(this, vvvv)
                                    ),
                                );
                                current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                            }
                            159 => {
                                Self::append_to_buffer(
                                    this,
                                    c"vfnmsub132ss %s,%s,".as_ptr(),
                                    rt::va!(
                                        Self::name_of_avx_register(this, regop),
                                        Self::name_of_avx_register(this, vvvv)
                                    ),
                                );
                                current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                            }
                            175 => {
                                Self::append_to_buffer(
                                    this,
                                    c"vfnmsub213ss %s,%s,".as_ptr(),
                                    rt::va!(
                                        Self::name_of_avx_register(this, regop),
                                        Self::name_of_avx_register(this, vvvv)
                                    ),
                                );
                                current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                            }
                            191 => {
                                Self::append_to_buffer(
                                    this,
                                    c"vfnmsub231ss %s,%s,".as_ptr(),
                                    rt::va!(
                                        Self::name_of_avx_register(this, regop),
                                        Self::name_of_avx_register(this, vvvv)
                                    ),
                                );
                                current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                            }
                            152 => {
                                Self::append_to_buffer(
                                    this,
                                    c"vfmadd132ps %s,%s,".as_ptr(),
                                    rt::va!(
                                        Self::name_of_avx_register(this, regop),
                                        Self::name_of_avx_register(this, vvvv)
                                    ),
                                );
                                current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                            }
                            168 => {
                                Self::append_to_buffer(
                                    this,
                                    c"vfmadd213ps %s,%s,".as_ptr(),
                                    rt::va!(
                                        Self::name_of_avx_register(this, regop),
                                        Self::name_of_avx_register(this, vvvv)
                                    ),
                                );
                                current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                            }
                            184 => {
                                Self::append_to_buffer(
                                    this,
                                    c"vfmadd231ps %s,%s,".as_ptr(),
                                    rt::va!(
                                        Self::name_of_avx_register(this, regop),
                                        Self::name_of_avx_register(this, vvvv)
                                    ),
                                );
                                current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                            }
                            156 => {
                                Self::append_to_buffer(
                                    this,
                                    c"vfnmadd132ps %s,%s,".as_ptr(),
                                    rt::va!(
                                        Self::name_of_avx_register(this, regop),
                                        Self::name_of_avx_register(this, vvvv)
                                    ),
                                );
                                current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                            }
                            172 => {
                                Self::append_to_buffer(
                                    this,
                                    c"vfnmadd213ps %s,%s,".as_ptr(),
                                    rt::va!(
                                        Self::name_of_avx_register(this, regop),
                                        Self::name_of_avx_register(this, vvvv)
                                    ),
                                );
                                current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                            }
                            188 => {
                                Self::append_to_buffer(
                                    this,
                                    c"vfnmadd231ps %s,%s,".as_ptr(),
                                    rt::va!(
                                        Self::name_of_avx_register(this, regop),
                                        Self::name_of_avx_register(this, vvvv)
                                    ),
                                );
                                current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                            }
                            _ => {
                                Self::unimplemented_instruction(this);
                            }
                        }
                    }
                }
            }
        } else if Self::simd_prefix_66(this) && Self::leading_0f3a(this) {
            let mut mod_: i32 = 0;
            let mut regop: i32 = 0;
            let mut rm: i32 = 0;
            let vvvv = Self::get_vreg(this);
            Self::get_modrm(this, *current, &raw mut mod_, &raw mut regop, &raw mut rm);
            match opcode {
                0 => {
                    Self::append_to_buffer(
                        this,
                        c"vpermq %s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                    Self::append_to_buffer(this, c",0x%x".as_ptr(), rt::va!(*current as i32));
                    current = current.add(1);
                }
                6 => {
                    Self::append_to_buffer(
                        this,
                        c"vperm2f128 %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                    Self::append_to_buffer(this, c",0x%x".as_ptr(), rt::va!(*current as i32));
                    current = current.add(1);
                }
                8 => {
                    Self::append_to_buffer(
                        this,
                        c"vroundps %s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                    Self::append_to_buffer(this, c",0x%x".as_ptr(), rt::va!(*current as i32));
                    current = current.add(1);
                }
                9 => {
                    Self::append_to_buffer(
                        this,
                        c"vroundpd %s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                    Self::append_to_buffer(this, c",0x%x".as_ptr(), rt::va!(*current as i32));
                    current = current.add(1);
                }
                10 => {
                    Self::append_to_buffer(
                        this,
                        c"vroundss %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                    Self::append_to_buffer(this, c",0x%x".as_ptr(), rt::va!(*current as i32));
                    current = current.add(1);
                }
                11 => {
                    Self::append_to_buffer(
                        this,
                        c"vroundsd %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                    Self::append_to_buffer(this, c",0x%x".as_ptr(), rt::va!(*current as i32));
                    current = current.add(1);
                }
                14 => {
                    Self::append_to_buffer(
                        this,
                        c"vpblendw %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                    Self::append_to_buffer(this, c",0x%x".as_ptr(), rt::va!(*current as i32));
                    current = current.add(1);
                }
                15 => {
                    Self::append_to_buffer(
                        this,
                        c"vpalignr %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                    Self::append_to_buffer(this, c",0x%x".as_ptr(), rt::va!(*current as i32));
                    current = current.add(1);
                }
                20 => {
                    Self::append_to_buffer(this, c"vpextrb ".as_ptr(), rt::va!());
                    current = current.offset(Self::print_right_byte_operand(this, current) as isize);
                    Self::append_to_buffer(
                        this,
                        c",%s,0x%x".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), *current as i32),
                    );
                    current = current.add(1);
                }
                21 => {
                    Self::append_to_buffer(this, c"vpextrw ".as_ptr(), rt::va!());
                    current = current.offset(Self::print_right_operand(this, current) as isize);
                    Self::append_to_buffer(
                        this,
                        c",%s,0x%x".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), *current as i32),
                    );
                    current = current.add(1);
                }
                22 => {
                    Self::append_to_buffer(
                        this,
                        c"vpextr%c ".as_ptr(),
                        rt::va!(if Self::rex_w(this) { b'q' as i8 } else { b'd' as i8 } as i32),
                    );
                    current = current.offset(Self::print_right_operand(this, current) as isize);
                    Self::append_to_buffer(
                        this,
                        c",%s,0x%x".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), *current as i32),
                    );
                    current = current.add(1);
                }
                23 => {
                    Self::append_to_buffer(this, c"vextractps ".as_ptr(), rt::va!());
                    current = current.offset(Self::print_right_operand(this, current) as isize);
                    Self::append_to_buffer(
                        this,
                        c",%s,0x%x".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), *current as i32),
                    );
                    current = current.add(1);
                }
                25 => {
                    Self::append_to_buffer(this, c"vextractf128 ".as_ptr(), rt::va!());
                    current = current.offset(Self::print_right_xmm_operand(this, current) as isize);
                    Self::append_to_buffer(
                        this,
                        c",%s,0x%x".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), *current as i32),
                    );
                    current = current.add(1);
                }
                29 => {
                    Self::append_to_buffer(this, c"vcvtps2ph ".as_ptr(), rt::va!());
                    current = current.offset(Self::print_right_xmm_operand(this, current) as isize);
                    Self::append_to_buffer(
                        this,
                        c",%s,0x%x".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), *current as i32),
                    );
                    current = current.add(1);
                }
                32 => {
                    Self::append_to_buffer(
                        this,
                        c"vpinsrb %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_byte_operand(this, current) as isize);
                    Self::append_to_buffer(this, c",0x%x".as_ptr(), rt::va!(*current as i32));
                    current = current.add(1);
                }
                33 => {
                    Self::append_to_buffer(
                        this,
                        c"vinsertps %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                    Self::append_to_buffer(this, c",0x%x".as_ptr(), rt::va!(*current as i32));
                    current = current.add(1);
                }
                34 => {
                    Self::append_to_buffer(
                        this,
                        c"vpinsr%c %s,%s,".as_ptr(),
                        rt::va!(
                            if Self::rex_w(this) { b'q' as i8 } else { b'd' as i8 } as i32,
                            Self::name_of_avx_register(this, regop),
                            Self::name_of_avx_register(this, vvvv)
                        ),
                    );
                    current = current.offset(Self::print_right_operand(this, current) as isize);
                    Self::append_to_buffer(this, c",0x%x".as_ptr(), rt::va!(*current as i32));
                    current = current.add(1);
                }
                37 => {
                    if Self::is_evex(this) {
                        Self::append_to_buffer(
                            this,
                            c"vpternlog%c %s%s,%s,".as_ptr(),
                            rt::va!(
                                if Self::evex_w(this) { b'q' as i8 } else { b'd' as i8 } as i32,
                                Self::name_of_avx_register(this, regop),
                                Self::evex_masking(this),
                                Self::name_of_avx_register(this, vvvv)
                            ),
                        );
                        current = current.offset(Self::print_right_evex_operand(
                            this,
                            current,
                            AssemblerTupleType::Full,
                            rt::MemberFn::new(Self::name_of_avx_register as unsafe fn(*const Self, i32) -> *const i8),
                        ) as isize);
                        Self::append_to_buffer(this, c",0x%x".as_ptr(), rt::va!(*current as i32));
                        current = current.add(1);
                    } else {
                        Self::unimplemented_instruction(this);
                    }
                }
                56 => {
                    Self::append_to_buffer(
                        this,
                        c"vinserti128 %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_xmm_operand(this, current) as isize);
                    Self::append_to_buffer(this, c",0x%x".as_ptr(), rt::va!(*current as i32));
                    current = current.add(1);
                }
                63 => {
                    if Self::is_evex(this) {
                        Self::append_to_buffer(
                            this,
                            c"vpcmpb %s,%s,".as_ptr(),
                            rt::va!(Self::name_of_k_register(this, regop & 7), Self::name_of_avx_register(this, vvvv)),
                        );
                        current = current.offset(Self::print_right_evex_operand(
                            this,
                            current,
                            AssemblerTupleType::FullMem,
                            rt::MemberFn::new(Self::name_of_avx_register as unsafe fn(*const Self, i32) -> *const i8),
                        ) as isize);
                        Self::append_to_buffer(this, c",0x%x".as_ptr(), rt::va!(*current as i32));
                        current = current.add(1);
                    } else {
                        Self::unimplemented_instruction(this);
                    }
                }
                74 => {
                    Self::append_to_buffer(
                        this,
                        c"vblendvps %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                    Self::append_to_buffer(
                        this,
                        c",%s".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, *current as i32 >> 4)),
                    );
                    current = current.add(1);
                }
                75 => {
                    Self::append_to_buffer(
                        this,
                        c"vblendvpd %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                    Self::append_to_buffer(
                        this,
                        c",%s".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, *current as i32 >> 4)),
                    );
                    current = current.add(1);
                }
                76 => {
                    Self::append_to_buffer(
                        this,
                        c"vpblendvb %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                    Self::append_to_buffer(
                        this,
                        c",%s".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, *current as i32 >> 4)),
                    );
                    current = current.add(1);
                }
                _ => {
                    Self::unimplemented_instruction(this);
                }
            }
        } else if Self::simd_prefix_f3(this) && Self::leading_0f(this) {
            let mut mod_: i32 = 0;
            let mut regop: i32 = 0;
            let mut rm: i32 = 0;
            let vvvv = Self::get_vreg(this);
            Self::get_modrm(this, *current, &raw mut mod_, &raw mut regop, &raw mut rm);
            match opcode {
                16 => {
                    Self::append_to_buffer(
                        this,
                        c"vmovss %s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop)),
                    );
                    if mod_ == 3 {
                        Self::append_to_buffer(this, c"%s,".as_ptr(), rt::va!(Self::name_of_avx_register(this, vvvv)));
                    }
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                17 => {
                    Self::append_to_buffer(this, c"vmovss ".as_ptr(), rt::va!());
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                    if mod_ == 3 {
                        Self::append_to_buffer(this, c",%s".as_ptr(), rt::va!(Self::name_of_avx_register(this, vvvv)));
                    }
                    Self::append_to_buffer(this, c",%s".as_ptr(), rt::va!(Self::name_of_avx_register(this, regop)));
                }
                22 => {
                    Self::append_to_buffer(
                        this,
                        c"vmovshdup %s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                42 => {
                    Self::append_to_buffer(
                        this,
                        c"%s %s,%s,".as_ptr(),
                        rt::va!(
                            if Self::vector_w(this) {
                                rt::literal(b"vcvtqsi2ss\0")
                            } else {
                                rt::literal(b"vcvtlsi2ss\0")
                            } as *const i8,
                            Self::name_of_avx_register(this, regop),
                            Self::name_of_avx_register(this, vvvv)
                        ),
                    );
                    current = current.offset(Self::print_right_operand(this, current) as isize);
                }
                44 => {
                    Self::append_to_buffer(
                        this,
                        c"vcvttss2si%s %s,".as_ptr(),
                        rt::va!(
                            if Self::vector_w(this) { c"q".as_ptr() } else { rt::EMPTY.as_ptr() },
                            Self::name_of_cpu_register(this, regop)
                        ),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                81 => {
                    Self::append_to_buffer(
                        this,
                        c"vsqrtss %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                88 => {
                    Self::append_to_buffer(
                        this,
                        c"vaddss %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                89 => {
                    Self::append_to_buffer(
                        this,
                        c"vmulss %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                90 => {
                    Self::append_to_buffer(
                        this,
                        c"vcvtss2sd %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                91 => {
                    Self::append_to_buffer(
                        this,
                        c"vcvttps2dq %s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                92 => {
                    Self::append_to_buffer(
                        this,
                        c"vsubss %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                93 => {
                    Self::append_to_buffer(
                        this,
                        c"vminss %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                94 => {
                    Self::append_to_buffer(
                        this,
                        c"vdivss %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                95 => {
                    Self::append_to_buffer(
                        this,
                        c"vmaxss %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                111 => {
                    Self::append_to_buffer(
                        this,
                        c"vmovdqu %s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                112 => {
                    Self::append_to_buffer(
                        this,
                        c"vpshufhw %s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                    Self::append_to_buffer(this, c",0x%x".as_ptr(), rt::va!(*current as i32));
                    current = current.add(1);
                }
                127 => {
                    Self::append_to_buffer(this, c"vmovdqu ".as_ptr(), rt::va!());
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                    Self::append_to_buffer(this, c",%s".as_ptr(), rt::va!(Self::name_of_avx_register(this, regop)));
                }
                230 => {
                    Self::append_to_buffer(
                        this,
                        c"vcvtdq2pd %s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop)),
                    );
                    current = current.offset(Self::print_right_xmm_operand(this, current) as isize);
                }
                194 => {
                    Self::append_to_buffer(
                        this,
                        c"vcmpss %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                    Self::append_to_buffer(
                        this,
                        c",(%s)".as_ptr(),
                        rt::va!(*(CMP_PSEUDO_OP.p() as *const *const i8).offset(*current as isize)),
                    );
                    current = current.add(1);
                }
                _ => {
                    Self::unimplemented_instruction(this);
                }
            }
        } else if Self::simd_prefix_f2(this) && Self::leading_0f(this) {
            let mut mod_: i32 = 0;
            let mut regop: i32 = 0;
            let mut rm: i32 = 0;
            let vvvv = Self::get_vreg(this);
            Self::get_modrm(this, *current, &raw mut mod_, &raw mut regop, &raw mut rm);
            match opcode {
                16 => {
                    Self::append_to_buffer(
                        this,
                        c"vmovsd %s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop)),
                    );
                    if mod_ == 3 {
                        Self::append_to_buffer(this, c"%s,".as_ptr(), rt::va!(Self::name_of_avx_register(this, vvvv)));
                    }
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                17 => {
                    Self::append_to_buffer(this, c"vmovsd ".as_ptr(), rt::va!());
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                    if mod_ == 3 {
                        Self::append_to_buffer(this, c",%s".as_ptr(), rt::va!(Self::name_of_avx_register(this, vvvv)));
                    }
                    Self::append_to_buffer(this, c",%s".as_ptr(), rt::va!(Self::name_of_avx_register(this, regop)));
                }
                18 => {
                    Self::append_to_buffer(
                        this,
                        c"vmovddup %s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                42 => {
                    Self::append_to_buffer(
                        this,
                        c"%s %s,%s,".as_ptr(),
                        rt::va!(
                            if Self::vector_w(this) {
                                rt::literal(b"vcvtqsi2sd\0")
                            } else {
                                rt::literal(b"vcvtlsi2sd\0")
                            } as *const i8,
                            Self::name_of_avx_register(this, regop),
                            Self::name_of_avx_register(this, vvvv)
                        ),
                    );
                    current = current.offset(Self::print_right_operand(this, current) as isize);
                }
                44 => {
                    Self::append_to_buffer(
                        this,
                        c"vcvttsd2si%s %s,".as_ptr(),
                        rt::va!(
                            if Self::vector_w(this) { c"q".as_ptr() } else { rt::EMPTY.as_ptr() },
                            Self::name_of_cpu_register(this, regop)
                        ),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                45 => {
                    Self::append_to_buffer(
                        this,
                        c"vcvtsd2si%s %s,".as_ptr(),
                        rt::va!(
                            if Self::vector_w(this) { c"q".as_ptr() } else { rt::EMPTY.as_ptr() },
                            Self::name_of_cpu_register(this, regop)
                        ),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                240 => {
                    Self::append_to_buffer(
                        this,
                        c"vlddqu %s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                112 => {
                    Self::append_to_buffer(
                        this,
                        c"vpshuflw %s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                    Self::append_to_buffer(this, c",0x%x".as_ptr(), rt::va!(*current as i32));
                    current = current.add(1);
                }
                124 => {
                    Self::append_to_buffer(
                        this,
                        c"vhaddps %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                194 => {
                    Self::append_to_buffer(
                        this,
                        c"vcmpsd %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                    Self::append_to_buffer(
                        this,
                        c",(%s)".as_ptr(),
                        rt::va!(*(CMP_PSEUDO_OP.p() as *const *const i8).offset(*current as isize)),
                    );
                    current = current.add(1);
                }
                146 => {
                    Self::append_to_buffer(
                        this,
                        c"kmovd %s,%s".as_ptr(),
                        rt::va!(Self::name_of_k_register(this, regop & 7), Self::name_of_cpu_register(this, rm)),
                    );
                    current = current.add(1);
                }
                147 => {
                    Self::append_to_buffer(
                        this,
                        c"kmovd %s,%s".as_ptr(),
                        rt::va!(Self::name_of_cpu_register(this, rm), Self::name_of_k_register(this, regop & 7)),
                    );
                    current = current.add(1);
                }
                81 => {
                    Self::append_to_buffer(
                        this,
                        c"vsqrtsd %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                88 => {
                    Self::append_to_buffer(
                        this,
                        c"vaddsd %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                89 => {
                    Self::append_to_buffer(
                        this,
                        c"vmulsd %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                90 => {
                    Self::append_to_buffer(
                        this,
                        c"vcvtsd2ss %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                92 => {
                    Self::append_to_buffer(
                        this,
                        c"vsubsd %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                93 => {
                    Self::append_to_buffer(
                        this,
                        c"vminsd %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                94 => {
                    Self::append_to_buffer(
                        this,
                        c"vdivsd %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                95 => {
                    Self::append_to_buffer(
                        this,
                        c"vmaxsd %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                _ => {
                    Self::unimplemented_instruction(this);
                }
            }
        } else if Self::simd_prefix_none(this) && Self::leading_0f38(this) {
            let mut mod_: i32 = 0;
            let mut regop: i32 = 0;
            let mut rm: i32 = 0;
            let vvvv = Self::get_vreg(this);
            Self::get_modrm(this, *current, &raw mut mod_, &raw mut regop, &raw mut rm);
            let mut mnem: *const i8 = c"?".as_ptr();
            match opcode {
                242 => {
                    Self::append_to_buffer(
                        this,
                        c"andn%c %s,%s,".as_ptr(),
                        rt::va!(
                            Self::operand_size_code(this) as i32,
                            Self::name_of_cpu_register(this, regop),
                            Self::name_of_cpu_register(this, vvvv)
                        ),
                    );
                    current = current.offset(Self::print_right_operand(this, current) as isize);
                }
                245 => {
                    Self::append_to_buffer(
                        this,
                        c"bzhi%c %s,".as_ptr(),
                        rt::va!(Self::operand_size_code(this) as i32, Self::name_of_cpu_register(this, regop)),
                    );
                    current = current.offset(Self::print_right_operand(this, current) as isize);
                    Self::append_to_buffer(this, c",%s".as_ptr(), rt::va!(Self::name_of_cpu_register(this, vvvv)));
                }
                247 => {
                    Self::append_to_buffer(
                        this,
                        c"bextr%c %s,".as_ptr(),
                        rt::va!(Self::operand_size_code(this) as i32, Self::name_of_cpu_register(this, regop)),
                    );
                    current = current.offset(Self::print_right_operand(this, current) as isize);
                    Self::append_to_buffer(this, c",%s".as_ptr(), rt::va!(Self::name_of_cpu_register(this, vvvv)));
                }
                243 => {
                    match regop {
                        1 => {
                            mnem = c"blsr".as_ptr();
                        }
                        2 => {
                            mnem = c"blsmsk".as_ptr();
                        }
                        3 => {
                            mnem = c"blsi".as_ptr();
                        }
                        _ => {
                            Self::unimplemented_instruction(this);
                        }
                    }
                    Self::append_to_buffer(
                        this,
                        c"%s%c %s,".as_ptr(),
                        rt::va!(mnem, Self::operand_size_code(this) as i32, Self::name_of_cpu_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_operand(this, current) as isize);
                    mnem = c"?".as_ptr();
                }
                _ => {
                    Self::unimplemented_instruction(this);
                }
            }
        } else if Self::simd_prefix_f2(this) && Self::leading_0f38(this) {
            let mut mod_: i32 = 0;
            let mut regop: i32 = 0;
            let mut rm: i32 = 0;
            let vvvv = Self::get_vreg(this);
            Self::get_modrm(this, *current, &raw mut mod_, &raw mut regop, &raw mut rm);
            match opcode {
                245 => {
                    Self::append_to_buffer(
                        this,
                        c"pdep%c %s,%s,".as_ptr(),
                        rt::va!(
                            Self::operand_size_code(this) as i32,
                            Self::name_of_cpu_register(this, regop),
                            Self::name_of_cpu_register(this, vvvv)
                        ),
                    );
                    current = current.offset(Self::print_right_operand(this, current) as isize);
                }
                246 => {
                    Self::append_to_buffer(
                        this,
                        c"mulx%c %s,%s,".as_ptr(),
                        rt::va!(
                            Self::operand_size_code(this) as i32,
                            Self::name_of_cpu_register(this, regop),
                            Self::name_of_cpu_register(this, vvvv)
                        ),
                    );
                    current = current.offset(Self::print_right_operand(this, current) as isize);
                }
                247 => {
                    Self::append_to_buffer(
                        this,
                        c"shrx%c %s,".as_ptr(),
                        rt::va!(Self::operand_size_code(this) as i32, Self::name_of_cpu_register(this, regop)),
                    );
                    current = current.offset(Self::print_right_operand(this, current) as isize);
                    Self::append_to_buffer(this, c",%s".as_ptr(), rt::va!(Self::name_of_cpu_register(this, vvvv)));
                }
                80 => {
                    Self::append_to_buffer(
                        this,
                        c"vpdpbssd %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                _ => {
                    Self::unimplemented_instruction(this);
                }
            }
        } else if Self::simd_prefix_f3(this) && Self::leading_0f38(this) {
            let mut mod_: i32 = 0;
            let mut regop: i32 = 0;
            let mut rm: i32 = 0;
            let vvvv = Self::get_vreg(this);
            Self::get_modrm(this, *current, &raw mut mod_, &raw mut regop, &raw mut rm);
            match opcode {
                245 => {
                    Self::append_to_buffer(
                        this,
                        c"pext%c %s,%s,".as_ptr(),
                        rt::va!(
                            Self::operand_size_code(this) as i32,
                            Self::name_of_cpu_register(this, regop),
                            Self::name_of_cpu_register(this, vvvv)
                        ),
                    );
                    current = current.offset(Self::print_right_operand(this, current) as isize);
                }
                247 => {
                    Self::append_to_buffer(
                        this,
                        c"sarx%c %s,".as_ptr(),
                        rt::va!(Self::operand_size_code(this) as i32, Self::name_of_cpu_register(this, regop)),
                    );
                    current = current.offset(Self::print_right_operand(this, current) as isize);
                    Self::append_to_buffer(this, c",%s".as_ptr(), rt::va!(Self::name_of_cpu_register(this, vvvv)));
                }
                _ => {
                    Self::unimplemented_instruction(this);
                }
            }
        } else if Self::simd_prefix_f2(this) && Self::leading_0f3a(this) {
            let mut mod_: i32 = 0;
            let mut regop: i32 = 0;
            let mut rm: i32 = 0;
            Self::get_modrm(this, *current, &raw mut mod_, &raw mut regop, &raw mut rm);
            match opcode {
                240 => {
                    Self::append_to_buffer(
                        this,
                        c"rorx%c %s,".as_ptr(),
                        rt::va!(Self::operand_size_code(this) as i32, Self::name_of_cpu_register(this, regop)),
                    );
                    current = current.offset(Self::print_right_operand(this, current) as isize);
                    match Self::operand_size(this) {
                        DisassemblerX64OperandSize::OPERAND_DOUBLEWORD_SIZE => {
                            Self::append_to_buffer(this, c",%d".as_ptr(), rt::va!((*current & 0x1F) as i32));
                        }
                        DisassemblerX64OperandSize::OPERAND_QUADWORD_SIZE => {
                            Self::append_to_buffer(this, c",%d".as_ptr(), rt::va!((*current & 0x3F) as i32));
                        }
                        _ => {
                            Self::unimplemented_instruction(this);
                        }
                    }
                    current = current.add(1);
                }
                _ => {
                    Self::unimplemented_instruction(this);
                }
            }
        } else if Self::simd_prefix_none(this) && Self::leading_0f(this) {
            let mut mod_: i32 = 0;
            let mut regop: i32 = 0;
            let mut rm: i32 = 0;
            let vvvv = Self::get_vreg(this);
            Self::get_modrm(this, *current, &raw mut mod_, &raw mut regop, &raw mut rm);
            match opcode {
                16 => {
                    Self::append_to_buffer(
                        this,
                        c"vmovups %s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                17 => {
                    Self::append_to_buffer(this, c"vmovups ".as_ptr(), rt::va!());
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                    Self::append_to_buffer(this, c",%s".as_ptr(), rt::va!(Self::name_of_avx_register(this, regop)));
                }
                18 => {
                    if mod_ == 3 {
                        Self::append_to_buffer(
                            this,
                            c"vmovhlps %s,%s,".as_ptr(),
                            rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                        );
                        current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                    } else {
                        Self::append_to_buffer(
                            this,
                            c"vmovlps %s,%s,".as_ptr(),
                            rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                        );
                        current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                    }
                }
                19 => {
                    Self::append_to_buffer(this, c"vmovlps ".as_ptr(), rt::va!());
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                    Self::append_to_buffer(this, c",%s".as_ptr(), rt::va!(Self::name_of_avx_register(this, regop)));
                }
                22 => {
                    if mod_ == 3 {
                        Self::append_to_buffer(
                            this,
                            c"vmovlhps %s,%s,".as_ptr(),
                            rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                        );
                        current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                    } else {
                        Self::append_to_buffer(
                            this,
                            c"vmovhps %s,%s,".as_ptr(),
                            rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                        );
                        current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                    }
                }
                23 => {
                    Self::append_to_buffer(this, c"vmovhps ".as_ptr(), rt::va!());
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                    Self::append_to_buffer(this, c",%s".as_ptr(), rt::va!(Self::name_of_avx_register(this, regop)));
                }
                40 => {
                    Self::append_to_buffer(
                        this,
                        c"vmovaps %s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                41 => {
                    Self::append_to_buffer(this, c"vmovaps ".as_ptr(), rt::va!());
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                    Self::append_to_buffer(this, c",%s".as_ptr(), rt::va!(Self::name_of_avx_register(this, regop)));
                }
                46 => {
                    Self::append_to_buffer(
                        this,
                        c"vucomiss %s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                80 => {
                    Self::append_to_buffer(
                        this,
                        c"vmovmskps %s,".as_ptr(),
                        rt::va!(Self::name_of_cpu_register(this, regop)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                194 => {
                    Self::append_to_buffer(
                        this,
                        c"vcmpps %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                    Self::append_to_buffer(
                        this,
                        c",(%s)".as_ptr(),
                        rt::va!(*(CMP_PSEUDO_OP.p() as *const *const i8).offset(*current as isize)),
                    );
                    current = current.add(1);
                }
                198 => {
                    Self::append_to_buffer(
                        this,
                        c"vshufps %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                    Self::append_to_buffer(this, c",0x%x".as_ptr(), rt::va!(*current as i32));
                    current = current.add(1);
                }
                81 => {
                    Self::append_to_buffer(
                        this,
                        c"vsqrtps %s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                82 => {
                    Self::append_to_buffer(
                        this,
                        c"vrsqrtps %s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                83 => {
                    Self::append_to_buffer(
                        this,
                        c"vrcpps %s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                90 => {
                    Self::append_to_buffer(
                        this,
                        c"vcvtps2pd %s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                91 => {
                    Self::append_to_buffer(
                        this,
                        c"vcvtdq2ps %s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                20 => {
                    Self::append_to_buffer(
                        this,
                        c"vunpcklps %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                84 => {
                    Self::append_to_buffer(
                        this,
                        c"vandps %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                85 => {
                    Self::append_to_buffer(
                        this,
                        c"vandnps %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                86 => {
                    Self::append_to_buffer(
                        this,
                        c"vorps %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                87 => {
                    Self::append_to_buffer(
                        this,
                        c"vxorps %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                88 => {
                    Self::append_to_buffer(
                        this,
                        c"vaddps %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                89 => {
                    Self::append_to_buffer(
                        this,
                        c"vmulps %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                92 => {
                    Self::append_to_buffer(
                        this,
                        c"vsubps %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                93 => {
                    Self::append_to_buffer(
                        this,
                        c"vminps %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                94 => {
                    Self::append_to_buffer(
                        this,
                        c"vdivps %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                95 => {
                    Self::append_to_buffer(
                        this,
                        c"vmaxps %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                _ => {
                    Self::unimplemented_instruction(this);
                }
            }
        } else if Self::simd_prefix_66(this) && Self::leading_0f(this) {
            let mut mod_: i32 = 0;
            let mut regop: i32 = 0;
            let mut rm: i32 = 0;
            let vvvv = Self::get_vreg(this);
            Self::get_modrm(this, *current, &raw mut mod_, &raw mut regop, &raw mut rm);
            match opcode {
                16 => {
                    Self::append_to_buffer(
                        this,
                        c"vmovupd %s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                17 => {
                    Self::append_to_buffer(this, c"vmovupd ".as_ptr(), rt::va!());
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                    Self::append_to_buffer(this, c",%s".as_ptr(), rt::va!(Self::name_of_avx_register(this, regop)));
                }
                40 => {
                    Self::append_to_buffer(
                        this,
                        c"vmovapd %s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                41 => {
                    Self::append_to_buffer(this, c"vmovapd ".as_ptr(), rt::va!());
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                    Self::append_to_buffer(this, c",%s".as_ptr(), rt::va!(Self::name_of_avx_register(this, regop)));
                }
                80 => {
                    Self::append_to_buffer(
                        this,
                        c"vmovmskpd %s,".as_ptr(),
                        rt::va!(Self::name_of_cpu_register(this, regop)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                110 => {
                    Self::append_to_buffer(
                        this,
                        c"vmov%c %s,".as_ptr(),
                        rt::va!(
                            if Self::vector_w(this) { b'q' as i8 } else { b'd' as i8 } as i32,
                            Self::name_of_avx_register(this, regop)
                        ),
                    );
                    current = current.offset(Self::print_right_operand(this, current) as isize);
                }
                111 => {
                    Self::append_to_buffer(
                        this,
                        c"vmovdqa %s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                112 => {
                    Self::append_to_buffer(
                        this,
                        c"vpshufd %s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                    Self::append_to_buffer(this, c",0x%x".as_ptr(), rt::va!(*current as i32));
                    current = current.add(1);
                }
                113 => {
                    Self::append_to_buffer(
                        this,
                        c"vps%sw %s,".as_ptr(),
                        rt::va!(
                            *(SF_STR.p() as *mut *const i8).offset((regop / 2) as isize),
                            Self::name_of_avx_register(this, vvvv)
                        ),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                    Self::append_to_buffer(this, c",%u".as_ptr(), rt::va!(*current as i32));
                    current = current.add(1);
                }
                114 => {
                    if Self::is_evex(this) && Self::evex_w(this) && regop == 4 {
                        Self::append_to_buffer(
                            this,
                            c"vpsraq %s,".as_ptr(),
                            rt::va!(Self::name_of_avx_register(this, vvvv)),
                        );
                        current = current.offset(Self::print_right_evex_operand(
                            this,
                            current,
                            AssemblerTupleType::Full,
                            rt::MemberFn::new(Self::name_of_avx_register as unsafe fn(*const Self, i32) -> *const i8),
                        ) as isize);
                        Self::append_to_buffer(this, c",%u".as_ptr(), rt::va!(*current as i32));
                        current = current.add(1);
                    } else {
                        Self::append_to_buffer(
                            this,
                            c"vps%sd %s,".as_ptr(),
                            rt::va!(
                                *(SF_STR.p() as *mut *const i8).offset((regop / 2) as isize),
                                Self::name_of_avx_register(this, vvvv)
                            ),
                        );
                        current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                        Self::append_to_buffer(this, c",%u".as_ptr(), rt::va!(*current as i32));
                        current = current.add(1);
                    }
                }
                115 => {
                    Self::append_to_buffer(
                        this,
                        c"vps%sq %s,".as_ptr(),
                        rt::va!(
                            *(SF_STR.p() as *mut *const i8).offset((regop / 2) as isize),
                            Self::name_of_avx_register(this, vvvv)
                        ),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                    Self::append_to_buffer(this, c",%u".as_ptr(), rt::va!(*current as i32));
                    current = current.add(1);
                }
                126 => {
                    Self::append_to_buffer(
                        this,
                        c"vmov%c ".as_ptr(),
                        rt::va!(if Self::vector_w(this) { b'q' as i8 } else { b'd' as i8 } as i32),
                    );
                    current = current.offset(Self::print_right_operand(this, current) as isize);
                    Self::append_to_buffer(this, c",%s".as_ptr(), rt::va!(Self::name_of_avx_register(this, regop)));
                }
                194 => {
                    Self::append_to_buffer(
                        this,
                        c"vcmppd %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                    Self::append_to_buffer(
                        this,
                        c",(%s)".as_ptr(),
                        rt::va!(*(CMP_PSEUDO_OP.p() as *const *const i8).offset(*current as isize)),
                    );
                    current = current.add(1);
                }
                196 => {
                    Self::append_to_buffer(
                        this,
                        c"vpinsrw %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_operand(this, current) as isize);
                    Self::append_to_buffer(this, c",0x%x".as_ptr(), rt::va!(*current as i32));
                    current = current.add(1);
                }
                197 => {
                    Self::append_to_buffer(
                        this,
                        c"vpextrw %s,".as_ptr(),
                        rt::va!(Self::name_of_cpu_register(this, regop)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                    Self::append_to_buffer(this, c",0x%x".as_ptr(), rt::va!(*current as i32));
                    current = current.add(1);
                }
                215 => {
                    Self::append_to_buffer(
                        this,
                        c"vpmovmskb %s,".as_ptr(),
                        rt::va!(Self::name_of_cpu_register(this, regop)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                84 => {
                    Self::append_to_buffer(
                        this,
                        c"vandpd %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                85 => {
                    Self::append_to_buffer(
                        this,
                        c"vandnpd %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                86 => {
                    Self::append_to_buffer(
                        this,
                        c"vorpd %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                87 => {
                    Self::append_to_buffer(
                        this,
                        c"vxorpd %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                88 => {
                    Self::append_to_buffer(
                        this,
                        c"vaddpd %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                89 => {
                    Self::append_to_buffer(
                        this,
                        c"vmulpd %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                92 => {
                    Self::append_to_buffer(
                        this,
                        c"vsubpd %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                93 => {
                    Self::append_to_buffer(
                        this,
                        c"vminpd %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                94 => {
                    Self::append_to_buffer(
                        this,
                        c"vdivpd %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                95 => {
                    Self::append_to_buffer(
                        this,
                        c"vmaxpd %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                96 => {
                    Self::append_to_buffer(
                        this,
                        c"vpunpcklbw %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                97 => {
                    Self::append_to_buffer(
                        this,
                        c"vpunpcklwd %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                98 => {
                    Self::append_to_buffer(
                        this,
                        c"vpunpckldq %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                99 => {
                    Self::append_to_buffer(
                        this,
                        c"vpacksswb %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                100 => {
                    Self::append_to_buffer(
                        this,
                        c"vpcmpgtb %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                101 => {
                    Self::append_to_buffer(
                        this,
                        c"vpcmpgtw %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                102 => {
                    Self::append_to_buffer(
                        this,
                        c"vpcmpgtd %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                103 => {
                    Self::append_to_buffer(
                        this,
                        c"vpackuswb %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                104 => {
                    Self::append_to_buffer(
                        this,
                        c"vpunpckhbw %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                105 => {
                    Self::append_to_buffer(
                        this,
                        c"vpunpckhwd %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                106 => {
                    Self::append_to_buffer(
                        this,
                        c"vpunpckhdq %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                107 => {
                    Self::append_to_buffer(
                        this,
                        c"vpackssdw %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                108 => {
                    Self::append_to_buffer(
                        this,
                        c"vpunpcklqdq %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                109 => {
                    Self::append_to_buffer(
                        this,
                        c"vpunpckhqdq %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                116 => {
                    Self::append_to_buffer(
                        this,
                        c"vpcmpeqb %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                117 => {
                    Self::append_to_buffer(
                        this,
                        c"vpcmpeqw %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                118 => {
                    Self::append_to_buffer(
                        this,
                        c"vpcmpeqd %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                212 => {
                    Self::append_to_buffer(
                        this,
                        c"vpaddq %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                213 => {
                    Self::append_to_buffer(
                        this,
                        c"vpmullw %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                216 => {
                    Self::append_to_buffer(
                        this,
                        c"vpsubusb %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                217 => {
                    Self::append_to_buffer(
                        this,
                        c"vpsubusw %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                218 => {
                    Self::append_to_buffer(
                        this,
                        c"vpminub %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                219 => {
                    Self::append_to_buffer(
                        this,
                        c"vpand %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                220 => {
                    Self::append_to_buffer(
                        this,
                        c"vpaddusb %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                221 => {
                    Self::append_to_buffer(
                        this,
                        c"vpaddusw %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                222 => {
                    Self::append_to_buffer(
                        this,
                        c"vpmaxub %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                223 => {
                    Self::append_to_buffer(
                        this,
                        c"vpandn %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                224 => {
                    Self::append_to_buffer(
                        this,
                        c"vpavgb %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                227 => {
                    Self::append_to_buffer(
                        this,
                        c"vpavgw %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                228 => {
                    Self::append_to_buffer(
                        this,
                        c"vpmulhuw %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                229 => {
                    Self::append_to_buffer(
                        this,
                        c"vpmulhw %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                232 => {
                    Self::append_to_buffer(
                        this,
                        c"vpsubsb %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                233 => {
                    Self::append_to_buffer(
                        this,
                        c"vpsubsw %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                234 => {
                    Self::append_to_buffer(
                        this,
                        c"vpminsw %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                235 => {
                    Self::append_to_buffer(
                        this,
                        c"vpor %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                236 => {
                    Self::append_to_buffer(
                        this,
                        c"vpaddsb %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                237 => {
                    Self::append_to_buffer(
                        this,
                        c"vpaddsw %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                238 => {
                    Self::append_to_buffer(
                        this,
                        c"vpmaxsw %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                239 => {
                    Self::append_to_buffer(
                        this,
                        c"vpxor %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                244 => {
                    Self::append_to_buffer(
                        this,
                        c"vpmuludq %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                245 => {
                    Self::append_to_buffer(
                        this,
                        c"vpmaddwd %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                248 => {
                    Self::append_to_buffer(
                        this,
                        c"vpsubb %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                249 => {
                    Self::append_to_buffer(
                        this,
                        c"vpsubw %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                250 => {
                    Self::append_to_buffer(
                        this,
                        c"vpsubd %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                251 => {
                    Self::append_to_buffer(
                        this,
                        c"vpsubq %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                252 => {
                    Self::append_to_buffer(
                        this,
                        c"vpaddb %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                253 => {
                    Self::append_to_buffer(
                        this,
                        c"vpaddw %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                254 => {
                    Self::append_to_buffer(
                        this,
                        c"vpaddd %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                209 => {
                    Self::append_to_buffer(
                        this,
                        c"vpsrlw %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                210 => {
                    Self::append_to_buffer(
                        this,
                        c"vpsrld %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                211 => {
                    Self::append_to_buffer(
                        this,
                        c"vpsrlq %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                225 => {
                    Self::append_to_buffer(
                        this,
                        c"vpsraw %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                226 => {
                    if Self::is_evex(this) && Self::evex_w(this) {
                        Self::append_to_buffer(
                            this,
                            c"vpsraq %s,%s,".as_ptr(),
                            rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                        );
                        current = current.offset(Self::print_right_evex_operand(
                            this,
                            current,
                            AssemblerTupleType::Mem128,
                            rt::MemberFn::new(Self::name_of_avx_register as unsafe fn(*const Self, i32) -> *const i8),
                        ) as isize);
                    } else {
                        Self::append_to_buffer(
                            this,
                            c"vpsrad %s,%s,".as_ptr(),
                            rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                        );
                        current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                    }
                }
                241 => {
                    Self::append_to_buffer(
                        this,
                        c"vpsllw %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                242 => {
                    Self::append_to_buffer(
                        this,
                        c"vpslld %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                243 => {
                    Self::append_to_buffer(
                        this,
                        c"vpsllq %s,%s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop), Self::name_of_avx_register(this, vvvv)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                46 => {
                    Self::append_to_buffer(
                        this,
                        c"vucomisd %s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                81 => {
                    Self::append_to_buffer(
                        this,
                        c"vsqrtpd %s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                90 => {
                    Self::append_to_buffer(
                        this,
                        c"vcvtpd2ps %s,".as_ptr(),
                        rt::va!(Self::name_of_xmm_register(this, regop)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                91 => {
                    Self::append_to_buffer(
                        this,
                        c"vcvtps2dq %s,".as_ptr(),
                        rt::va!(Self::name_of_avx_register(this, regop)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                230 => {
                    Self::append_to_buffer(
                        this,
                        c"vcvttpd2dq %s,".as_ptr(),
                        rt::va!(Self::name_of_xmm_register(this, regop)),
                    );
                    current = current.offset(Self::print_right_avx_operand(this, current) as isize);
                }
                _ => {
                    Self::unimplemented_instruction(this);
                }
            }
        } else {
            Self::unimplemented_instruction(this);
        }
        rt::ptr_diff(current, data) as i32
    }

    /// Returns number of bytes used, including *data.
    pub unsafe fn fpu_instruction(this: *mut Self, data: *mut u8) -> i32 {
        let escape_opcode = *data;
        rt::dcheck!(0xD8 == (escape_opcode & 0xF8));
        let modrm_byte = *data.add(1);
        if modrm_byte >= 0xC0 {
            Self::register_fpu_instruction(this, escape_opcode as i32, modrm_byte)
        } else {
            Self::memory_fpu_instruction(this, escape_opcode as i32, modrm_byte as i32, data.add(1))
        }
    }

    pub unsafe fn memory_fpu_instruction(
        this: *mut Self,
        escape_opcode: i32,
        modrm_byte: i32,
        modrm_start: *mut u8,
    ) -> i32 {
        let mut mnem: *const i8 = c"?".as_ptr();
        let regop = (modrm_byte >> 3) & 7; // reg/op field of modrm byte.
        match escape_opcode {
            217 => match regop {
                0 => {
                    mnem = c"fld_s".as_ptr();
                }
                3 => {
                    mnem = c"fstp_s".as_ptr();
                }
                7 => {
                    mnem = c"fstcw".as_ptr();
                }
                _ => {
                    Self::unimplemented_instruction(this);
                }
            },
            219 => match regop {
                0 => {
                    mnem = c"fild_s".as_ptr();
                }
                1 => {
                    mnem = c"fisttp_s".as_ptr();
                }
                2 => {
                    mnem = c"fist_s".as_ptr();
                }
                3 => {
                    mnem = c"fistp_s".as_ptr();
                }
                _ => {
                    Self::unimplemented_instruction(this);
                }
            },
            221 => match regop {
                0 => {
                    mnem = c"fld_d".as_ptr();
                }
                3 => {
                    mnem = c"fstp_d".as_ptr();
                }
                _ => {
                    Self::unimplemented_instruction(this);
                }
            },
            223 => match regop {
                5 => {
                    mnem = c"fild_d".as_ptr();
                }
                7 => {
                    mnem = c"fistp_d".as_ptr();
                }
                _ => {
                    Self::unimplemented_instruction(this);
                }
            },
            _ => {
                Self::unimplemented_instruction(this);
            }
        }
        Self::append_to_buffer(this, c"%s ".as_ptr(), rt::va!(mnem));
        let count = Self::print_right_operand(this, modrm_start);
        count.wrapping_add(1)
    }

    pub unsafe fn register_fpu_instruction(this: *mut Self, escape_opcode: i32, modrm_byte: u8) -> i32 {
        let mut has_register = false; // Is the FPU register encoded in modrm_byte?
        let mut mnem: *const i8 = c"?".as_ptr();
        match escape_opcode {
            216 => {
                Self::unimplemented_instruction(this);
            }
            217 => match (modrm_byte & 0xF8) as i32 {
                192 => {
                    mnem = c"fld".as_ptr();
                    has_register = true;
                }
                200 => {
                    mnem = c"fxch".as_ptr();
                    has_register = true;
                }
                _ => match modrm_byte {
                    224 => {
                        mnem = c"fchs".as_ptr();
                    }
                    225 => {
                        mnem = c"fabs".as_ptr();
                    }
                    227 => {
                        mnem = c"fninit".as_ptr();
                    }
                    228 => {
                        mnem = c"ftst".as_ptr();
                    }
                    232 => {
                        mnem = c"fld1".as_ptr();
                    }
                    235 => {
                        mnem = c"fldpi".as_ptr();
                    }
                    237 => {
                        mnem = c"fldln2".as_ptr();
                    }
                    238 => {
                        mnem = c"fldz".as_ptr();
                    }
                    240 => {
                        mnem = c"f2xm1".as_ptr();
                    }
                    241 => {
                        mnem = c"fyl2x".as_ptr();
                    }
                    242 => {
                        mnem = c"fptan".as_ptr();
                    }
                    245 => {
                        mnem = c"fprem1".as_ptr();
                    }
                    247 => {
                        mnem = c"fincstp".as_ptr();
                    }
                    248 => {
                        mnem = c"fprem".as_ptr();
                    }
                    252 => {
                        mnem = c"frndint".as_ptr();
                    }
                    253 => {
                        mnem = c"fscale".as_ptr();
                    }
                    254 => {
                        mnem = c"fsin".as_ptr();
                    }
                    255 => {
                        mnem = c"fcos".as_ptr();
                    }
                    _ => {
                        Self::unimplemented_instruction(this);
                    }
                },
            },
            218 => {
                if modrm_byte == 0xE9 {
                    mnem = c"fucompp".as_ptr();
                } else {
                    Self::unimplemented_instruction(this);
                }
            }
            219 => {
                if (modrm_byte & 0xF8) == 0xE8 {
                    mnem = c"fucomi".as_ptr();
                    has_register = true;
                } else if modrm_byte == 0xE2 {
                    mnem = c"fclex".as_ptr();
                } else if modrm_byte == 0xE3 {
                    mnem = c"fninit".as_ptr();
                } else {
                    Self::unimplemented_instruction(this);
                }
            }
            220 => {
                has_register = true;
                match (modrm_byte & 0xF8) as i32 {
                    192 => {
                        mnem = c"fadd".as_ptr();
                    }
                    232 => {
                        mnem = c"fsub".as_ptr();
                    }
                    200 => {
                        mnem = c"fmul".as_ptr();
                    }
                    248 => {
                        mnem = c"fdiv".as_ptr();
                    }
                    _ => {
                        Self::unimplemented_instruction(this);
                    }
                }
            }
            221 => {
                has_register = true;
                match (modrm_byte & 0xF8) as i32 {
                    192 => {
                        mnem = c"ffree".as_ptr();
                    }
                    216 => {
                        mnem = c"fstp".as_ptr();
                    }
                    _ => {
                        Self::unimplemented_instruction(this);
                    }
                }
            }
            222 => {
                if modrm_byte == 0xD9 {
                    mnem = c"fcompp".as_ptr();
                } else {
                    has_register = true;
                    match (modrm_byte & 0xF8) as i32 {
                        192 => {
                            mnem = c"faddp".as_ptr();
                        }
                        232 => {
                            mnem = c"fsubp".as_ptr();
                        }
                        200 => {
                            mnem = c"fmulp".as_ptr();
                        }
                        248 => {
                            mnem = c"fdivp".as_ptr();
                        }
                        _ => {
                            Self::unimplemented_instruction(this);
                        }
                    }
                }
            }
            223 => {
                if modrm_byte == 0xE0 {
                    mnem = c"fnstsw_ax".as_ptr();
                } else if (modrm_byte & 0xF8) == 0xE8 {
                    mnem = c"fucomip".as_ptr();
                    has_register = true;
                }
            }
            _ => {
                Self::unimplemented_instruction(this);
            }
        }
        if has_register {
            Self::append_to_buffer(this, c"%s st%d".as_ptr(), rt::va!(mnem, (modrm_byte & 7) as i32));
        } else {
            Self::append_to_buffer(this, c"%s".as_ptr(), rt::va!(mnem));
        }
        2
    }

    /// Handle all two-byte opcodes, which start with 0x0F.
    /// These instructions may be affected by an 0x66, 0xF2, or 0xF3 prefix.
    pub unsafe fn two_byte_opcode_instruction(this: *mut Self, data: *mut u8) -> i32 {
        let opcode = *data.add(1);
        let mut current = data.add(2);
        // At return, "current" points to the start of the next instruction.
        let mut mnemonic = Self::two_byte_mnemonic(this, opcode);
        // Not every instruction will use this, but it doesn't hurt to figure it out
        // here, since it doesn't update any pointers.
        let mut mod_: i32 = 0;
        let mut regop: i32 = 0;
        let mut rm: i32 = 0;
        Self::get_modrm(this, *current, &raw mut mod_, &raw mut regop, &raw mut rm);
        if (*this).operand_size == 0x66 {
            // These are three-byte opcodes, see three_byte_opcode_instruction.
            rt::dcheck!(0x38 != opcode);
            rt::dcheck!(0x3A != opcode);
            // 0x66 0x0F prefix.
            if opcode == 0xC1 {
                current =
                    current.offset(Self::print_operands(this, c"xadd".as_ptr(), OPER_REG_OP_ORDER, current) as isize);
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
                Self::append_to_buffer(this, c"nop".as_ptr(), rt::va!());
            } else if opcode == 0x10 {
                current =
                    current.offset(
                        Self::print_operands(this, c"movupd".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize
                    );
            } else if opcode == 0x11 {
                current =
                    current.offset(
                        Self::print_operands(this, c"movupd".as_ptr(), XMMOPER_XMMREG_OP_ORDER, current) as isize
                    );
            } else if opcode == 0x28 {
                current =
                    current.offset(
                        Self::print_operands(this, c"movapd".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize
                    );
            } else if opcode == 0x29 {
                current =
                    current.offset(
                        Self::print_operands(this, c"movapd".as_ptr(), XMMOPER_XMMREG_OP_ORDER, current) as isize
                    );
            } else if opcode == 0x6E {
                current = current.offset(Self::print_operands(
                    this,
                    if Self::rex_w(this) { rt::literal(b"movq\0") } else { rt::literal(b"movd\0") } as *const i8,
                    XMMREG_OPER_OP_ORDER,
                    current,
                ) as isize);
            } else if opcode == 0x6F {
                current =
                    current.offset(
                        Self::print_operands(this, c"movdqa".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize
                    );
            } else if opcode == 0x7E {
                current = current.offset(Self::print_operands(
                    this,
                    if Self::rex_w(this) { rt::literal(b"movq\0") } else { rt::literal(b"movd\0") } as *const i8,
                    OPER_XMMREG_OP_ORDER,
                    current,
                ) as isize);
            } else if opcode == 0x7F {
                current =
                    current.offset(
                        Self::print_operands(this, c"movdqa".as_ptr(), XMMOPER_XMMREG_OP_ORDER, current) as isize
                    );
            } else if opcode == 0xD6 {
                current = current
                    .offset(Self::print_operands(this, c"movq".as_ptr(), XMMOPER_XMMREG_OP_ORDER, current) as isize);
            } else if opcode == 0x50 {
                Self::append_to_buffer(
                    this,
                    c"movmskpd %s,".as_ptr(),
                    rt::va!(Self::name_of_cpu_register(this, regop)),
                );
                current = current.offset(Self::print_right_xmm_operand(this, current) as isize);
            } else if opcode == 0x70 {
                current =
                    current.offset(
                        Self::print_operands(this, c"pshufd".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize
                    );
                Self::append_to_buffer(this, c",0x%x".as_ptr(), rt::va!(*current as i32));
                current = current.add(1);
            } else if opcode == 0x71 {
                current = current.add(1);
                Self::append_to_buffer(
                    this,
                    c"ps%sw %s,%d".as_ptr(),
                    rt::va!(
                        *(SF_STR.p() as *mut *const i8).offset((regop / 2) as isize),
                        Self::name_of_xmm_register(this, rm),
                        (*current & 0x7F) as i32
                    ),
                );
                current = current.add(1);
            } else if opcode == 0x72 {
                current = current.add(1);
                Self::append_to_buffer(
                    this,
                    c"ps%sd %s,%d".as_ptr(),
                    rt::va!(
                        *(SF_STR.p() as *mut *const i8).offset((regop / 2) as isize),
                        Self::name_of_xmm_register(this, rm),
                        (*current & 0x7F) as i32
                    ),
                );
                current = current.add(1);
            } else if opcode == 0x73 {
                current = current.add(1);
                Self::append_to_buffer(
                    this,
                    c"ps%sq %s,%d".as_ptr(),
                    rt::va!(
                        *(SF_STR.p() as *mut *const i8).offset((regop / 2) as isize),
                        Self::name_of_xmm_register(this, rm),
                        (*current & 0x7F) as i32
                    ),
                );
                current = current.add(1);
            } else if opcode == 0xB1 {
                current = current
                    .offset(Self::print_operands(this, c"cmpxchg".as_ptr(), OPER_REG_OP_ORDER, current) as isize);
            } else if opcode == 0xC2 {
                Self::append_to_buffer(this, c"cmppd %s,".as_ptr(), rt::va!(Self::name_of_xmm_register(this, regop)));
                current = current.offset(Self::print_right_xmm_operand(this, current) as isize);
                Self::append_to_buffer(
                    this,
                    c",(%s)".as_ptr(),
                    rt::va!(*(CMP_PSEUDO_OP.p() as *const *const i8).offset(*current as isize)),
                );
                current = current.add(1);
            } else if opcode == 0xC4 {
                current = current
                    .offset(Self::print_operands(this, c"pinsrw".as_ptr(), XMMREG_OPER_OP_ORDER, current) as isize);
                Self::append_to_buffer(this, c",0x%x".as_ptr(), rt::va!((*current & 7) as i32));
                current = current.add(1);
            } else if opcode == 0xD7 {
                current = current
                    .offset(Self::print_operands(this, c"pmovmskb".as_ptr(), OPER_XMMREG_OP_ORDER, current) as isize);
            } else {
                match opcode {
                    84 => {
                        mnemonic = c"andpd".as_ptr();
                    }
                    85 => {
                        mnemonic = c"andnpd".as_ptr();
                    }
                    86 => {
                        mnemonic = c"orpd".as_ptr();
                    }
                    87 => {
                        mnemonic = c"xorpd".as_ptr();
                    }
                    88 => {
                        mnemonic = c"addpd".as_ptr();
                    }
                    89 => {
                        mnemonic = c"mulpd".as_ptr();
                    }
                    92 => {
                        mnemonic = c"subpd".as_ptr();
                    }
                    93 => {
                        mnemonic = c"minpd".as_ptr();
                    }
                    94 => {
                        mnemonic = c"divpd".as_ptr();
                    }
                    95 => {
                        mnemonic = c"maxpd".as_ptr();
                    }
                    96 => {
                        mnemonic = c"punpcklbw".as_ptr();
                    }
                    97 => {
                        mnemonic = c"punpcklwd".as_ptr();
                    }
                    98 => {
                        mnemonic = c"punpckldq".as_ptr();
                    }
                    99 => {
                        mnemonic = c"packsswb".as_ptr();
                    }
                    100 => {
                        mnemonic = c"pcmpgtb".as_ptr();
                    }
                    101 => {
                        mnemonic = c"pcmpgtw".as_ptr();
                    }
                    102 => {
                        mnemonic = c"pcmpgtd".as_ptr();
                    }
                    103 => {
                        mnemonic = c"packuswb".as_ptr();
                    }
                    104 => {
                        mnemonic = c"punpckhbw".as_ptr();
                    }
                    105 => {
                        mnemonic = c"punpckhwd".as_ptr();
                    }
                    106 => {
                        mnemonic = c"punpckhdq".as_ptr();
                    }
                    107 => {
                        mnemonic = c"packssdw".as_ptr();
                    }
                    108 => {
                        mnemonic = c"punpcklqdq".as_ptr();
                    }
                    109 => {
                        mnemonic = c"punpckhqdq".as_ptr();
                    }
                    116 => {
                        mnemonic = c"pcmpeqb".as_ptr();
                    }
                    117 => {
                        mnemonic = c"pcmpeqw".as_ptr();
                    }
                    118 => {
                        mnemonic = c"pcmpeqd".as_ptr();
                    }
                    212 => {
                        mnemonic = c"paddq".as_ptr();
                    }
                    213 => {
                        mnemonic = c"pmullw".as_ptr();
                    }
                    216 => {
                        mnemonic = c"psubusb".as_ptr();
                    }
                    217 => {
                        mnemonic = c"psubusw".as_ptr();
                    }
                    218 => {
                        mnemonic = c"pminub".as_ptr();
                    }
                    219 => {
                        mnemonic = c"pand".as_ptr();
                    }
                    220 => {
                        mnemonic = c"paddusb".as_ptr();
                    }
                    221 => {
                        mnemonic = c"paddusw".as_ptr();
                    }
                    222 => {
                        mnemonic = c"pmaxub".as_ptr();
                    }
                    223 => {
                        mnemonic = c"pandn".as_ptr();
                    }
                    224 => {
                        mnemonic = c"pavgb".as_ptr();
                    }
                    227 => {
                        mnemonic = c"pavgw".as_ptr();
                    }
                    228 => {
                        mnemonic = c"pmulhuw".as_ptr();
                    }
                    229 => {
                        mnemonic = c"pmulhw".as_ptr();
                    }
                    232 => {
                        mnemonic = c"psubsb".as_ptr();
                    }
                    233 => {
                        mnemonic = c"psubsw".as_ptr();
                    }
                    234 => {
                        mnemonic = c"pminsw".as_ptr();
                    }
                    235 => {
                        mnemonic = c"por".as_ptr();
                    }
                    236 => {
                        mnemonic = c"paddsb".as_ptr();
                    }
                    237 => {
                        mnemonic = c"paddsw".as_ptr();
                    }
                    238 => {
                        mnemonic = c"pmaxsw".as_ptr();
                    }
                    239 => {
                        mnemonic = c"pxor".as_ptr();
                    }
                    244 => {
                        mnemonic = c"pmuludq".as_ptr();
                    }
                    245 => {
                        mnemonic = c"pmaddwd".as_ptr();
                    }
                    248 => {
                        mnemonic = c"psubb".as_ptr();
                    }
                    249 => {
                        mnemonic = c"psubw".as_ptr();
                    }
                    250 => {
                        mnemonic = c"psubd".as_ptr();
                    }
                    251 => {
                        mnemonic = c"psubq".as_ptr();
                    }
                    252 => {
                        mnemonic = c"paddb".as_ptr();
                    }
                    253 => {
                        mnemonic = c"paddw".as_ptr();
                    }
                    254 => {
                        mnemonic = c"paddd".as_ptr();
                    }
                    209 => {
                        mnemonic = c"psrlw".as_ptr();
                    }
                    210 => {
                        mnemonic = c"psrld".as_ptr();
                    }
                    211 => {
                        mnemonic = c"psrlq".as_ptr();
                    }
                    225 => {
                        mnemonic = c"psraw".as_ptr();
                    }
                    226 => {
                        mnemonic = c"psrad".as_ptr();
                    }
                    241 => {
                        mnemonic = c"psllw".as_ptr();
                    }
                    242 => {
                        mnemonic = c"pslld".as_ptr();
                    }
                    243 => {
                        mnemonic = c"psllq".as_ptr();
                    }
                    46 => {
                        mnemonic = c"ucomisd".as_ptr();
                    }
                    81 => {
                        mnemonic = c"sqrtpd".as_ptr();
                    }
                    90 => {
                        mnemonic = c"cvtpd2ps".as_ptr();
                    }
                    91 => {
                        mnemonic = c"cvtps2dq".as_ptr();
                    }
                    230 => {
                        mnemonic = c"cvttpd2dq".as_ptr();
                    }
                    _ => {}
                }
                Self::append_to_buffer(
                    this,
                    c"%s %s,".as_ptr(),
                    rt::va!(mnemonic, Self::name_of_xmm_register(this, regop)),
                );
                current = current.offset(Self::print_right_xmm_operand(this, current) as isize);
            }
        } else if (*this).group_1_prefix == 0xF2 {
            // Beginning of instructions with prefix 0xF2.
            if opcode == 0x10 {
                // MOVSD: Move scalar double-precision fp to/from/between XMM registers.
                current = current
                    .offset(Self::print_operands(this, c"movsd".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
            } else if opcode == 0x11 {
                current = current
                    .offset(Self::print_operands(this, c"movsd".as_ptr(), XMMOPER_XMMREG_OP_ORDER, current) as isize);
            } else if opcode == 0x12 {
                current =
                    current.offset(
                        Self::print_operands(this, c"movddup".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize
                    );
            } else if opcode == 0x2A {
                // CVTSI2SD: integer to XMM double conversion.
                current = current.offset(Self::print_operands(this, mnemonic, XMMREG_OPER_OP_ORDER, current) as isize);
            } else if opcode == 0x2C {
                // CVTTSD2SI:
                // Convert with truncation scalar double-precision FP to integer.
                Self::append_to_buffer(
                    this,
                    c"cvttsd2si%c %s,".as_ptr(),
                    rt::va!(Self::operand_size_code(this) as i32, Self::name_of_cpu_register(this, regop)),
                );
                current = current.offset(Self::print_right_xmm_operand(this, current) as isize);
            } else if opcode == 0x2D {
                // CVTSD2SI: Convert scalar double-precision FP to integer.
                Self::append_to_buffer(
                    this,
                    c"cvtsd2si%c %s,".as_ptr(),
                    rt::va!(Self::operand_size_code(this) as i32, Self::name_of_cpu_register(this, regop)),
                );
                current = current.offset(Self::print_right_xmm_operand(this, current) as isize);
            } else if opcode == 0x5B {
                // CVTTPS2DQ: Convert packed single-precision FP values to packed signed
                // doubleword integer values
                Self::append_to_buffer(
                    this,
                    c"cvttps2dq%c %s,".as_ptr(),
                    rt::va!(Self::operand_size_code(this) as i32, Self::name_of_cpu_register(this, regop)),
                );
                current = current.offset(Self::print_right_xmm_operand(this, current) as isize);
            } else if (opcode & 0xF8) == 0x58 || opcode == 0x51 {
                // XMM arithmetic. Mnemonic was retrieved at the start of this function.
                current =
                    current.offset(Self::print_operands(this, mnemonic, XMMREG_XMMOPER_OP_ORDER, current) as isize);
            } else if opcode == 0x70 {
                current =
                    current.offset(
                        Self::print_operands(this, c"pshuflw".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize
                    );
                Self::append_to_buffer(this, c",%d".as_ptr(), rt::va!(*current as i32));
                current = current.add(1);
            } else if opcode == 0xC2 {
                Self::append_to_buffer(
                    this,
                    c"cmp%ssd %s,%s".as_ptr(),
                    rt::va!(
                        *(CMP_PSEUDO_OP.p() as *const *const i8).offset(*current.add(1) as isize),
                        Self::name_of_xmm_register(this, regop),
                        Self::name_of_xmm_register(this, rm)
                    ),
                );
                current = current.add(2);
            } else if opcode == 0xF0 {
                current = current
                    .offset(Self::print_operands(this, c"lddqu".as_ptr(), XMMREG_OPER_OP_ORDER, current) as isize);
            } else if opcode == 0x7C {
                current =
                    current.offset(
                        Self::print_operands(this, c"haddps".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize
                    );
            } else {
                Self::unimplemented_instruction(this);
            }
        } else if (*this).group_1_prefix == 0xF3 {
            // Instructions with prefix 0xF3.
            if opcode == 0x10 {
                // MOVSS: Move scalar double-precision fp to/from/between XMM registers.
                current = current
                    .offset(Self::print_operands(this, c"movss".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
            } else if opcode == 0x11 {
                current = current
                    .offset(Self::print_operands(this, c"movss".as_ptr(), OPER_XMMREG_OP_ORDER, current) as isize);
            } else if opcode == 0x16 {
                current =
                    current.offset(
                        Self::print_operands(this, c"movshdup".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize
                    );
            } else if opcode == 0x2A {
                // CVTSI2SS: integer to XMM single conversion.
                current = current.offset(Self::print_operands(this, mnemonic, XMMREG_OPER_OP_ORDER, current) as isize);
            } else if opcode == 0x2C {
                // CVTTSS2SI:
                // Convert with truncation scalar single-precision FP to dword integer.
                Self::append_to_buffer(
                    this,
                    c"cvttss2si%c %s,".as_ptr(),
                    rt::va!(Self::operand_size_code(this) as i32, Self::name_of_cpu_register(this, regop)),
                );
                current = current.offset(Self::print_right_xmm_operand(this, current) as isize);
            } else if opcode == 0x70 {
                current =
                    current.offset(
                        Self::print_operands(this, c"pshufhw".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize
                    );
                Self::append_to_buffer(this, c",%d".as_ptr(), rt::va!(*current as i32));
                current = current.add(1);
            } else if opcode == 0x6F {
                current =
                    current.offset(
                        Self::print_operands(this, c"movdqu".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize
                    );
            } else if opcode == 0x7E {
                current = current
                    .offset(Self::print_operands(this, c"movq".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
            } else if opcode == 0x7F {
                current =
                    current.offset(
                        Self::print_operands(this, c"movdqu".as_ptr(), XMMOPER_XMMREG_OP_ORDER, current) as isize
                    );
            } else if (opcode & 0xF8) == 0x58 || opcode == 0x51 {
                // XMM arithmetic. Mnemonic was retrieved at the start of this function.
                current =
                    current.offset(Self::print_operands(this, mnemonic, XMMREG_XMMOPER_OP_ORDER, current) as isize);
            } else if opcode == 0xB8 {
                Self::append_to_buffer(
                    this,
                    c"popcnt%c %s,".as_ptr(),
                    rt::va!(Self::operand_size_code(this) as i32, Self::name_of_cpu_register(this, regop)),
                );
                current = current.offset(Self::print_right_operand(this, current) as isize);
            } else if opcode == 0xBC {
                Self::append_to_buffer(
                    this,
                    c"tzcnt%c %s,".as_ptr(),
                    rt::va!(Self::operand_size_code(this) as i32, Self::name_of_cpu_register(this, regop)),
                );
                current = current.offset(Self::print_right_operand(this, current) as isize);
            } else if opcode == 0xBD {
                Self::append_to_buffer(
                    this,
                    c"lzcnt%c %s,".as_ptr(),
                    rt::va!(Self::operand_size_code(this) as i32, Self::name_of_cpu_register(this, regop)),
                );
                current = current.offset(Self::print_right_operand(this, current) as isize);
            } else if opcode == 0xC2 {
                Self::append_to_buffer(
                    this,
                    c"cmp%sss %s,%s".as_ptr(),
                    rt::va!(
                        *(CMP_PSEUDO_OP.p() as *const *const i8).offset(*current.add(1) as isize),
                        Self::name_of_xmm_register(this, regop),
                        Self::name_of_xmm_register(this, rm)
                    ),
                );
                current = current.add(2);
            } else if opcode == 0xE6 {
                current =
                    current.offset(
                        Self::print_operands(this, c"cvtdq2pd".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize
                    );
            } else if opcode == 0xAE {
                // incssp[d|q]
                Self::append_to_buffer(this, c"incssp%c ".as_ptr(), rt::va!(Self::operand_size_code(this) as i32));
                current = current.offset(Self::print_right_operand(this, current) as isize);
            } else {
                Self::unimplemented_instruction(this);
            }
        } else if opcode == 0x10 {
            // movups xmm, xmm/m128
            current = current
                .offset(Self::print_operands(this, c"movups".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
        } else if opcode == 0x11 {
            // movups xmm/m128, xmm
            current = current
                .offset(Self::print_operands(this, c"movups".as_ptr(), XMMOPER_XMMREG_OP_ORDER, current) as isize);
        } else if opcode == 0x12 {
            // movhlps xmm1, xmm2
            // movlps xmm1, m64
            if mod_ == 3 {
                current =
                    current.offset(
                        Self::print_operands(this, c"movhlps".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize
                    );
            } else {
                current = current
                    .offset(Self::print_operands(this, c"movlps".as_ptr(), XMMREG_OPER_OP_ORDER, current) as isize);
            }
        } else if opcode == 0x13 {
            // movlps m64, xmm1
            current = current
                .offset(Self::print_operands(this, c"movlps".as_ptr(), XMMOPER_XMMREG_OP_ORDER, current) as isize);
        } else if opcode == 0x16 {
            if mod_ == 3 {
                current =
                    current.offset(
                        Self::print_operands(this, c"movlhps".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize
                    );
            } else {
                current =
                    current.offset(
                        Self::print_operands(this, c"movhps".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize
                    );
            }
        } else if opcode == 0x17 {
            current = current
                .offset(Self::print_operands(this, c"movhps".as_ptr(), XMMOPER_XMMREG_OP_ORDER, current) as isize);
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
            Self::append_to_buffer(this, c"nop".as_ptr(), rt::va!());
        } else if opcode == 0x28 {
            current = current
                .offset(Self::print_operands(this, c"movaps".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
        } else if opcode == 0x29 {
            current = current
                .offset(Self::print_operands(this, c"movaps".as_ptr(), XMMOPER_XMMREG_OP_ORDER, current) as isize);
        } else if opcode == 0x2E {
            current = current
                .offset(Self::print_operands(this, c"ucomiss".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
        } else if opcode == 0xA2 {
            // CPUID
            Self::append_to_buffer(this, c"%s".as_ptr(), rt::va!(mnemonic));
        } else if (opcode & 0xF0) == 0x40 {
            // CMOVcc: conditional move.
            let condition = (opcode & 0x0F) as i32;
            let idesc = (CMOV_INSTRUCTIONS.p() as *const InstructionDesc).offset(condition as isize);
            (*this).byte_size_operand = (*idesc).byte_size_operation;
            current = current.offset(Self::print_operands(this, (*idesc).mnem, (*idesc).op_order, current) as isize);
        } else if opcode == 0xC0 {
            (*this).byte_size_operand = true;
            current = current.offset(Self::print_operands(this, c"xadd".as_ptr(), OPER_REG_OP_ORDER, current) as isize);
        } else if opcode == 0xC1 {
            current = current.offset(Self::print_operands(this, c"xadd".as_ptr(), OPER_REG_OP_ORDER, current) as isize);
        } else if opcode == 0xC2 {
            // cmpps xmm, xmm/m128, imm8
            Self::append_to_buffer(this, c"cmpps %s,".as_ptr(), rt::va!(Self::name_of_xmm_register(this, regop)));
            current = current.offset(Self::print_right_xmm_operand(this, current) as isize);
            Self::append_to_buffer(
                this,
                c",%s".as_ptr(),
                rt::va!(*(CMP_PSEUDO_OP.p() as *const *const i8).offset(*current as isize)),
            );
            current = current.add(1);
        } else if opcode == 0xC6 {
            // shufps xmm, xmm/m128, imm8
            Self::append_to_buffer(this, c"shufps %s,".as_ptr(), rt::va!(Self::name_of_xmm_register(this, regop)));
            current = current.offset(Self::print_right_xmm_operand(this, current) as isize);
            Self::append_to_buffer(this, c",%d".as_ptr(), rt::va!(*current as i32));
            current = current.add(1);
        } else if opcode >= 0xC8 && opcode <= 0xCF {
            // bswap
            let reg = (opcode as i32 - 0xC8) | if Self::rex_b(this) { 8 } else { 0 };
            Self::append_to_buffer(
                this,
                c"bswap%c %s".as_ptr(),
                rt::va!(Self::operand_size_code(this) as i32, Self::name_of_cpu_register(this, reg)),
            );
        } else if opcode == 0x50 {
            // movmskps reg, xmm
            Self::append_to_buffer(this, c"movmskps %s,".as_ptr(), rt::va!(Self::name_of_cpu_register(this, regop)));
            current = current.offset(Self::print_right_xmm_operand(this, current) as isize);
        } else if (opcode & 0xF0) == 0x80 {
            // Jcc: Conditional jump (branch).
            current = data.offset(Self::jump_conditional(this, data) as isize);
        } else if opcode == 0xBE || opcode == 0xBF || opcode == 0xB6 || opcode == 0xB7 || opcode == 0xAF {
            // Size-extending moves, IMUL.
            current = current.offset(Self::print_operands(this, mnemonic, REG_OPER_OP_ORDER, current) as isize);
        } else if (opcode & 0xF0) == 0x90 {
            // SETcc: Set byte on condition. Needs pointer to beginning of instruction.
            current = data.offset(Self::set_cc(this, data) as isize);
        } else if opcode == 0xA3 || opcode == 0xA5 || opcode == 0xAB || opcode == 0xAD {
            // BT (bit test), SHLD, BTS (bit test and set),
            // SHRD (double-precision shift)
            Self::append_to_buffer(this, c"%s ".as_ptr(), rt::va!(mnemonic));
            current = current.offset(Self::print_right_operand(this, current) as isize);
            if opcode == 0xAB || opcode == 0xA3 {
                // bt and bts don't use the cl register.
                Self::append_to_buffer(this, c",%s".as_ptr(), rt::va!(Self::name_of_cpu_register(this, regop)));
            } else {
                Self::append_to_buffer(this, c",%s,cl".as_ptr(), rt::va!(Self::name_of_cpu_register(this, regop)));
            }
        } else if opcode == 0xBA {
            // BTS / BTR (bit test and set/reset) with immediate
            mnemonic = if regop == 5 {
                c"bts".as_ptr()
            } else if regop == 6 {
                c"btr".as_ptr()
            } else {
                c"?".as_ptr()
            };
            Self::append_to_buffer(this, c"%s ".as_ptr(), rt::va!(mnemonic));
            current = current.offset(Self::print_right_operand(this, current) as isize);
            Self::append_to_buffer(this, c",%d".as_ptr(), rt::va!(*current as i32));
            current = current.add(1);
        } else if opcode == 0xB8 || opcode == 0xBC || opcode == 0xBD {
            // POPCNT, CTZ, CLZ.
            Self::append_to_buffer(this, c"%s%c ".as_ptr(), rt::va!(mnemonic, Self::operand_size_code(this) as i32));
            Self::append_to_buffer(this, c"%s,".as_ptr(), rt::va!(Self::name_of_cpu_register(this, regop)));
            current = current.offset(Self::print_right_operand(this, current) as isize);
        } else if opcode == 0x0B {
            Self::append_to_buffer(this, c"ud2".as_ptr(), rt::va!());
        } else if opcode == 0xB0 || opcode == 0xB1 {
            // CMPXCHG.
            if opcode == 0xB0 {
                (*this).byte_size_operand = true;
            }
            current = current.offset(Self::print_operands(this, mnemonic, OPER_REG_OP_ORDER, current) as isize);
        } else if opcode == 0xAE && (*data.add(2) & 0xF8) == 0xF0 {
            Self::append_to_buffer(this, c"mfence".as_ptr(), rt::va!());
            current = data.add(3);
        } else if opcode == 0xAE && (*data.add(2) & 0xF8) == 0xE8 {
            Self::append_to_buffer(this, c"lfence".as_ptr(), rt::va!());
            current = data.add(3);
        } else if opcode == 0xAE && regop == 3 && mod_ != 3 {
            Self::append_to_buffer(this, c"stmxcsr ".as_ptr(), rt::va!());
            current = current.offset(Self::print_right_operand(this, current) as isize);
        } else if opcode == 0x51 {
            current = current
                .offset(Self::print_operands(this, c"sqrtps".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
        } else if opcode == 0x52 {
            current = current
                .offset(Self::print_operands(this, c"rsqrtps".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
        } else if opcode == 0x53 {
            current = current
                .offset(Self::print_operands(this, c"rcpps".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
        } else if opcode == 0x5A {
            current = current
                .offset(Self::print_operands(this, c"cvtps2pd".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
        } else if opcode == 0x5B {
            current = current
                .offset(Self::print_operands(this, c"cvtdq2ps".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
        } else if opcode == 0x14 {
            current = current
                .offset(Self::print_operands(this, c"unpcklps".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
        } else if opcode == 0x54 {
            current = current
                .offset(Self::print_operands(this, c"andps".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
        } else if opcode == 0x55 {
            current = current
                .offset(Self::print_operands(this, c"andnps".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
        } else if opcode == 0x56 {
            current =
                current.offset(Self::print_operands(this, c"orps".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
        } else if opcode == 0x57 {
            current = current
                .offset(Self::print_operands(this, c"xorps".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
        } else if opcode == 0x58 {
            current = current
                .offset(Self::print_operands(this, c"addps".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
        } else if opcode == 0x59 {
            current = current
                .offset(Self::print_operands(this, c"mulps".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
        } else if opcode == 0x5C {
            current = current
                .offset(Self::print_operands(this, c"subps".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
        } else if opcode == 0x5D {
            current = current
                .offset(Self::print_operands(this, c"minps".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
        } else if opcode == 0x5E {
            current = current
                .offset(Self::print_operands(this, c"divps".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
        } else if opcode == 0x5F {
            current = current
                .offset(Self::print_operands(this, c"maxps".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
            // clang-format on
        } else {
            Self::unimplemented_instruction(this);
        }
        rt::ptr_diff(current, data) as i32
    }

    /// Handle all three-byte opcodes, which start with 0x0F38 or 0x0F3A.
    /// These instructions may be affected by an 0x66, 0xF2, or 0xF3 prefix, but we
    /// only have instructions prefixed with 0x66 for now.
    pub unsafe fn three_byte_opcode_instruction(this: *mut Self, data: *mut u8) -> i32 {
        rt::dcheck!(0x0F == *data);
        // Only support 3-byte opcodes prefixed with 0x66 for now.
        rt::dcheck!(0x66 == (*this).operand_size);
        let second_byte = *data.add(1);
        let third_byte = *data.add(2);
        let mut current = data.add(3);
        let mut mod_: i32 = 0;
        let mut regop: i32 = 0;
        let mut rm: i32 = 0;
        Self::get_modrm(this, *current, &raw mut mod_, &raw mut regop, &raw mut rm);
        if second_byte == 0x38 {
            match third_byte {
                16 => {
                    current = current.offset(Self::print_operands(
                        this,
                        c"pblendvb".as_ptr(),
                        XMMREG_XMMOPER_OP_ORDER,
                        current,
                    ) as isize);
                    Self::append_to_buffer(this, c",<xmm0>".as_ptr(), rt::va!());
                }
                20 => {
                    current = current.offset(Self::print_operands(
                        this,
                        c"blendvps".as_ptr(),
                        XMMREG_XMMOPER_OP_ORDER,
                        current,
                    ) as isize);
                    Self::append_to_buffer(this, c",<xmm0>".as_ptr(), rt::va!());
                }
                21 => {
                    current = current.offset(Self::print_operands(
                        this,
                        c"blendvpd".as_ptr(),
                        XMMREG_XMMOPER_OP_ORDER,
                        current,
                    ) as isize);
                    Self::append_to_buffer(this, c",<xmm0>".as_ptr(), rt::va!());
                }
                0 => {
                    current =
                        current
                            .offset(Self::print_operands(this, c"pshufb".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current)
                                as isize);
                }
                1 => {
                    current =
                        current
                            .offset(Self::print_operands(this, c"phaddw".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current)
                                as isize);
                }
                2 => {
                    current =
                        current
                            .offset(Self::print_operands(this, c"phaddd".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current)
                                as isize);
                }
                4 => {
                    current = current.offset(Self::print_operands(
                        this,
                        c"pmaddubsw".as_ptr(),
                        XMMREG_XMMOPER_OP_ORDER,
                        current,
                    ) as isize);
                }
                8 => {
                    current =
                        current
                            .offset(Self::print_operands(this, c"psignb".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current)
                                as isize);
                }
                9 => {
                    current =
                        current
                            .offset(Self::print_operands(this, c"psignw".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current)
                                as isize);
                }
                10 => {
                    current =
                        current
                            .offset(Self::print_operands(this, c"psignd".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current)
                                as isize);
                }
                11 => {
                    current = current.offset(Self::print_operands(
                        this,
                        c"pmulhrsw".as_ptr(),
                        XMMREG_XMMOPER_OP_ORDER,
                        current,
                    ) as isize);
                }
                28 => {
                    current =
                        current
                            .offset(Self::print_operands(this, c"pabsb".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current)
                                as isize);
                }
                29 => {
                    current =
                        current
                            .offset(Self::print_operands(this, c"pabsw".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current)
                                as isize);
                }
                30 => {
                    current =
                        current
                            .offset(Self::print_operands(this, c"pabsd".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current)
                                as isize);
                }
                40 => {
                    current =
                        current
                            .offset(Self::print_operands(this, c"pmuldq".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current)
                                as isize);
                }
                41 => {
                    current =
                        current
                            .offset(Self::print_operands(this, c"pcmpeqq".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current)
                                as isize);
                }
                43 => {
                    current = current.offset(Self::print_operands(
                        this,
                        c"packusdw".as_ptr(),
                        XMMREG_XMMOPER_OP_ORDER,
                        current,
                    ) as isize);
                }
                56 => {
                    current =
                        current
                            .offset(Self::print_operands(this, c"pminsb".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current)
                                as isize);
                }
                57 => {
                    current =
                        current
                            .offset(Self::print_operands(this, c"pminsd".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current)
                                as isize);
                }
                58 => {
                    current =
                        current
                            .offset(Self::print_operands(this, c"pminuw".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current)
                                as isize);
                }
                59 => {
                    current =
                        current
                            .offset(Self::print_operands(this, c"pminud".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current)
                                as isize);
                }
                60 => {
                    current =
                        current
                            .offset(Self::print_operands(this, c"pmaxsb".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current)
                                as isize);
                }
                61 => {
                    current =
                        current
                            .offset(Self::print_operands(this, c"pmaxsd".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current)
                                as isize);
                }
                62 => {
                    current =
                        current
                            .offset(Self::print_operands(this, c"pmaxuw".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current)
                                as isize);
                }
                63 => {
                    current =
                        current
                            .offset(Self::print_operands(this, c"pmaxud".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current)
                                as isize);
                }
                64 => {
                    current =
                        current
                            .offset(Self::print_operands(this, c"pmulld".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current)
                                as isize);
                }
                23 => {
                    current =
                        current
                            .offset(Self::print_operands(this, c"ptest".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current)
                                as isize);
                }
                32 => {
                    current = current.offset(Self::print_operands(
                        this,
                        c"pmovsxbw".as_ptr(),
                        XMMREG_XMMOPER_OP_ORDER,
                        current,
                    ) as isize);
                }
                35 => {
                    current = current.offset(Self::print_operands(
                        this,
                        c"pmovsxwd".as_ptr(),
                        XMMREG_XMMOPER_OP_ORDER,
                        current,
                    ) as isize);
                }
                37 => {
                    current = current.offset(Self::print_operands(
                        this,
                        c"pmovsxdq".as_ptr(),
                        XMMREG_XMMOPER_OP_ORDER,
                        current,
                    ) as isize);
                }
                48 => {
                    current = current.offset(Self::print_operands(
                        this,
                        c"pmovzxbw".as_ptr(),
                        XMMREG_XMMOPER_OP_ORDER,
                        current,
                    ) as isize);
                }
                49 => {
                    current = current.offset(Self::print_operands(
                        this,
                        c"pmovzxbd".as_ptr(),
                        XMMREG_XMMOPER_OP_ORDER,
                        current,
                    ) as isize);
                }
                51 => {
                    current = current.offset(Self::print_operands(
                        this,
                        c"pmovzxwd".as_ptr(),
                        XMMREG_XMMOPER_OP_ORDER,
                        current,
                    ) as isize);
                }
                53 => {
                    current = current.offset(Self::print_operands(
                        this,
                        c"pmovzxdq".as_ptr(),
                        XMMREG_XMMOPER_OP_ORDER,
                        current,
                    ) as isize);
                }
                55 => {
                    current =
                        current
                            .offset(Self::print_operands(this, c"pcmpgtq".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current)
                                as isize);
                }
                _ => {
                    Self::unimplemented_instruction(this);
                }
            }
        } else if third_byte == 0x17 {
            current = current
                .offset(Self::print_operands(this, c"extractps".as_ptr(), OPER_XMMREG_OP_ORDER, current) as isize);
            Self::append_to_buffer(this, c",%d".as_ptr(), rt::va!((*current & 3) as i32));
            current = current.add(1);
        } else if third_byte == 8 {
            current = current
                .offset(Self::print_operands(this, c"roundps".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
            Self::append_to_buffer(this, c",0x%x".as_ptr(), rt::va!((*current & 3) as i32));
            current = current.add(1);
        } else if third_byte == 9 {
            current = current
                .offset(Self::print_operands(this, c"roundpd".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
            Self::append_to_buffer(this, c",0x%x".as_ptr(), rt::va!((*current & 3) as i32));
            current = current.add(1);
        } else if third_byte == 0x0A {
            current = current
                .offset(Self::print_operands(this, c"roundss".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
            Self::append_to_buffer(this, c",0x%x".as_ptr(), rt::va!((*current & 3) as i32));
            current = current.add(1);
        } else if third_byte == 0x0B {
            current = current
                .offset(Self::print_operands(this, c"roundsd".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
            Self::append_to_buffer(this, c",0x%x".as_ptr(), rt::va!((*current & 3) as i32));
            current = current.add(1);
        } else if third_byte == 0x0E {
            current = current
                .offset(Self::print_operands(this, c"pblendw".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
            Self::append_to_buffer(this, c",0x%x".as_ptr(), rt::va!(*current as i32));
            current = current.add(1);
        } else if third_byte == 0x0F {
            current = current
                .offset(Self::print_operands(this, c"palignr".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
            Self::append_to_buffer(this, c",0x%x".as_ptr(), rt::va!(*current as i32));
            current = current.add(1);
        } else if third_byte == 0x14 {
            current =
                current.offset(Self::print_operands(this, c"pextrb".as_ptr(), OPER_XMMREG_OP_ORDER, current) as isize);
            Self::append_to_buffer(this, c",%d".as_ptr(), rt::va!((*current & 0xf) as i32));
            current = current.add(1);
        } else if third_byte == 0x15 {
            current =
                current.offset(Self::print_operands(this, c"pextrw".as_ptr(), OPER_XMMREG_OP_ORDER, current) as isize);
            Self::append_to_buffer(this, c",%d".as_ptr(), rt::va!((*current & 7) as i32));
            current = current.add(1);
        } else if third_byte == 0x16 {
            let mnem = if Self::rex_w(this) { rt::literal(b"pextrq\0") } else { rt::literal(b"pextrd\0") } as *const i8;
            current = current.offset(Self::print_operands(this, mnem, OPER_XMMREG_OP_ORDER, current) as isize);
            Self::append_to_buffer(this, c",%d".as_ptr(), rt::va!((*current & 3) as i32));
            current = current.add(1);
        } else if third_byte == 0x20 {
            current =
                current.offset(Self::print_operands(this, c"pinsrb".as_ptr(), XMMREG_OPER_OP_ORDER, current) as isize);
            Self::append_to_buffer(this, c",%d".as_ptr(), rt::va!((*current & 0xf) as i32));
            current = current.add(1);
        } else if third_byte == 0x21 {
            current = current
                .offset(Self::print_operands(this, c"insertps".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
            Self::append_to_buffer(this, c",0x%x".as_ptr(), rt::va!(*current as i32));
            current = current.add(1);
        } else if third_byte == 0x22 {
            let mnem = if Self::rex_w(this) { rt::literal(b"pinsrq\0") } else { rt::literal(b"pinsrd\0") } as *const i8;
            current = current.offset(Self::print_operands(this, mnem, XMMREG_OPER_OP_ORDER, current) as isize);
            Self::append_to_buffer(this, c",%d".as_ptr(), rt::va!((*current & 3) as i32));
            current = current.add(1);
        } else {
            Self::unimplemented_instruction(this);
        }
        rt::ptr_diff(current, data) as i32
    }

    /// Mnemonics for two-byte opcode instructions starting with 0x0F.
    /// The argument is the second byte of the two-byte opcode.
    /// Returns nullptr if the instruction is not handled here.
    pub unsafe fn two_byte_mnemonic(this: *mut Self, opcode: u8) -> *const i8 {
        if opcode >= 0xC8 && opcode <= 0xCF {
            return c"bswap".as_ptr();
        }
        match opcode {
            31 => c"nop".as_ptr(),
            // F2/F3 prefix.
            42 => {
                (if (*this).group_1_prefix == 0xF2 { rt::literal(b"cvtsi2sd\0") } else { rt::literal(b"cvtsi2ss\0") })
                    as *const i8
            }
            // F2/F3 prefix.
            81 => {
                (if (*this).group_1_prefix == 0xF2 { rt::literal(b"sqrtsd\0") } else { rt::literal(b"sqrtss\0") })
                    as *const i8
            }
            // F2/F3 prefix.
            88 => {
                (if (*this).group_1_prefix == 0xF2 { rt::literal(b"addsd\0") } else { rt::literal(b"addss\0") })
                    as *const i8
            }
            // F2/F3 prefix.
            89 => {
                (if (*this).group_1_prefix == 0xF2 { rt::literal(b"mulsd\0") } else { rt::literal(b"mulss\0") })
                    as *const i8
            }
            // F2/F3 prefix.
            90 => {
                (if (*this).group_1_prefix == 0xF2 { rt::literal(b"cvtsd2ss\0") } else { rt::literal(b"cvtss2sd\0") })
                    as *const i8
            }
            // F2/F3 prefix.
            91 => c"cvttps2dq".as_ptr(),
            // F2/F3 prefix.
            93 => {
                (if (*this).group_1_prefix == 0xF2 { rt::literal(b"minsd\0") } else { rt::literal(b"minss\0") })
                    as *const i8
            }
            // F2/F3 prefix.
            92 => {
                (if (*this).group_1_prefix == 0xF2 { rt::literal(b"subsd\0") } else { rt::literal(b"subss\0") })
                    as *const i8
            }
            // F2/F3 prefix.
            94 => {
                (if (*this).group_1_prefix == 0xF2 { rt::literal(b"divsd\0") } else { rt::literal(b"divss\0") })
                    as *const i8
            }
            // F2/F3 prefix.
            95 => {
                (if (*this).group_1_prefix == 0xF2 { rt::literal(b"maxsd\0") } else { rt::literal(b"maxss\0") })
                    as *const i8
            }
            162 => c"cpuid".as_ptr(),
            163 => c"bt".as_ptr(),
            165 => c"shld".as_ptr(),
            171 => c"bts".as_ptr(),
            173 => c"shrd".as_ptr(),
            175 => c"imul".as_ptr(),
            176 | 177 => c"cmpxchg".as_ptr(),
            182 => c"movzxb".as_ptr(),
            183 => c"movzxw".as_ptr(),
            188 => c"bsf".as_ptr(),
            189 => c"bsr".as_ptr(),
            190 => c"movsxb".as_ptr(),
            191 => c"movsxw".as_ptr(),
            194 => c"cmpss".as_ptr(),
            _ => ptr::null(),
        }
    }

    /// Returns number of bytes used, including *data.
    pub unsafe fn apx_instruction(this: *mut Self, mut data: *mut u8) -> i32 {
        let start = data;
        let opcode = *data;
        data = data.add(1);
        let size_code = Self::evex_operand_size_code(this);
        let is_w = Self::evex_w(this);
        let has_nd = Self::evex_nd(this);
        let mut mod_: i32 = 0;
        let mut regop: i32 = 0;
        let mut rm: i32 = 0;
        Self::get_modrm(this, *data, &raw mut mod_, &raw mut regop, &raw mut rm);
        let full_regop = Self::evex_reg(this, regop);
        let full_rm = Self::evex_rm_gpr(this, rm);
        let ndd_reg = Self::evex_ndd_reg(this);
        // Synthesize rex for print_right_operand.
        let mut synth_rex: u8 = 0x40;
        if ((*this).evex_byte1 & 0x80) == 0 {
            synth_rex |= 4;
        }
        if ((*this).evex_byte1 & 0x40) == 0 {
            synth_rex |= 2;
        }
        if ((*this).evex_byte1 & 0x20) == 0 {
            synth_rex |= 1;
        }
        if is_w {
            synth_rex |= 8;
        }
        Self::set_rex(this, synth_rex);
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
            let scc = Self::evex_scc(this);
            let cc_suffix = *(CONDITIONAL_CODE_SUFFIX.p() as *const *const i8).offset(scc as isize);
            match opcode {
                56 => {
                    Self::append_to_buffer(this, c"ccmpb%s ".as_ptr(), rt::va!(cc_suffix));
                    data = data.offset(Self::print_right_byte_operand(this, data) as isize);
                    Self::append_to_buffer(
                        this,
                        c",%s".as_ptr(),
                        rt::va!(Self::name_of_byte_cpu_register(this, full_regop & 0xF)),
                    );
                }
                57 => {
                    Self::append_to_buffer(this, c"ccmp%s%c ".as_ptr(), rt::va!(cc_suffix, size_code as i32));
                    data = data.offset(Self::print_right_operand(this, data) as isize);
                    Self::append_to_buffer(
                        this,
                        c",%s".as_ptr(),
                        rt::va!(Self::name_of_cpu_register(this, full_regop & 0xF)),
                    );
                }
                58 => {
                    Self::append_to_buffer(
                        this,
                        c"ccmpb%s %s,".as_ptr(),
                        rt::va!(cc_suffix, Self::name_of_byte_cpu_register(this, full_regop & 0xF)),
                    );
                    data = data.offset(Self::print_right_byte_operand(this, data) as isize);
                }
                59 => {
                    Self::append_to_buffer(
                        this,
                        c"ccmp%s%c %s,".as_ptr(),
                        rt::va!(cc_suffix, size_code as i32, Self::name_of_cpu_register(this, full_regop & 0xF)),
                    );
                    data = data.offset(Self::print_right_operand(this, data) as isize);
                }
                128 => {
                    Self::append_to_buffer(this, c"ccmpb%s ".as_ptr(), rt::va!(cc_suffix));
                    data = data.offset(Self::print_right_byte_operand(this, data) as isize);
                    Self::append_to_buffer(this, c",0x%x".as_ptr(), rt::va!(*data as i32));
                    data = data.add(1);
                }
                129 => {
                    Self::append_to_buffer(this, c"ccmp%s%c ".as_ptr(), rt::va!(cc_suffix, size_code as i32));
                    data = data.offset(Self::print_right_operand(this, data) as isize);
                    if Self::evex_pp_66(this) {
                        Self::append_to_buffer(this, c",0x%x".as_ptr(), rt::va!(imm16(data) as i32));
                        data = data.add(2);
                    } else {
                        Self::append_to_buffer(this, c",0x%x".as_ptr(), rt::va!(imm32(data)));
                        data = data.add(4);
                    }
                }
                131 => {
                    Self::append_to_buffer(this, c"ccmp%s%c ".as_ptr(), rt::va!(cc_suffix, size_code as i32));
                    data = data.offset(Self::print_right_operand(this, data) as isize);
                    Self::append_to_buffer(this, c",0x%x".as_ptr(), rt::va!(imm8(data) as i32));
                    data = data.add(1);
                }
                132 => {
                    Self::append_to_buffer(this, c"ctestb%s ".as_ptr(), rt::va!(cc_suffix));
                    data = data.offset(Self::print_right_byte_operand(this, data) as isize);
                    Self::append_to_buffer(
                        this,
                        c",%s".as_ptr(),
                        rt::va!(Self::name_of_byte_cpu_register(this, full_regop & 0xF)),
                    );
                }
                133 => {
                    Self::append_to_buffer(this, c"ctest%s%c ".as_ptr(), rt::va!(cc_suffix, size_code as i32));
                    data = data.offset(Self::print_right_operand(this, data) as isize);
                    Self::append_to_buffer(
                        this,
                        c",%s".as_ptr(),
                        rt::va!(Self::name_of_cpu_register(this, full_regop & 0xF)),
                    );
                }
                246 => {
                    Self::append_to_buffer(this, c"ctestb%s ".as_ptr(), rt::va!(cc_suffix));
                    data = data.offset(Self::print_right_byte_operand(this, data) as isize);
                    Self::append_to_buffer(this, c",0x%x".as_ptr(), rt::va!(*data as i32));
                    data = data.add(1);
                }
                247 => {
                    Self::append_to_buffer(this, c"ctest%s%c ".as_ptr(), rt::va!(cc_suffix, size_code as i32));
                    data = data.offset(Self::print_right_operand(this, data) as isize);
                    if Self::evex_pp_66(this) {
                        Self::append_to_buffer(this, c",0x%x".as_ptr(), rt::va!(imm16(data) as i32));
                        data = data.add(2);
                    } else {
                        Self::append_to_buffer(this, c",0x%x".as_ptr(), rt::va!(imm32(data)));
                        data = data.add(4);
                    }
                }
                _ => {
                    Self::unimplemented_instruction(this);
                    data = data.add(1);
                }
            }
            return rt::ptr_diff(data, start) as i32;
        }
        // SETZUCC.
        if Self::evex_pp_f2(this) && has_nd && opcode >= 0x40 && opcode <= 0x4F {
            let cc = opcode as i32 - 0x40;
            let cc_suffix = *(CONDITIONAL_CODE_SUFFIX.p() as *const *const i8).offset(cc as isize);
            Self::append_to_buffer(this, c"setzu%s ".as_ptr(), rt::va!(cc_suffix));
            data = data.offset(Self::print_right_operand(this, data) as isize);
            return rt::ptr_diff(data, start) as i32;
        }
        // CMOVcc and CFCMOVcc.
        if opcode >= 0x40 && opcode <= 0x4F {
            let cc = opcode as i32 - 0x40;
            let cc_suffix = *(CONDITIONAL_CODE_SUFFIX.p() as *const *const i8).offset(cc as isize);
            let nf_set = ((*this).evex_byte3 & 4) != 0;
            if !has_nd && nf_set {
                Self::append_to_buffer(
                    this,
                    c"cmov%s%c %s,%s,".as_ptr(),
                    rt::va!(
                        cc_suffix,
                        size_code as i32,
                        Self::name_of_cpu_register(this, ndd_reg & 0xF),
                        Self::name_of_cpu_register(this, full_regop & 0xF)
                    ),
                );
                data = data.offset(Self::print_right_operand(this, data) as isize);
            } else if !has_nd && !nf_set {
                Self::append_to_buffer(
                    this,
                    c"cfcmov%s%c %s,".as_ptr(),
                    rt::va!(cc_suffix, size_code as i32, Self::name_of_cpu_register(this, full_regop & 0xF)),
                );
                data = data.offset(Self::print_right_operand(this, data) as isize);
            } else if has_nd && !nf_set {
                Self::append_to_buffer(this, c"cfcmov%s%c ".as_ptr(), rt::va!(cc_suffix, size_code as i32));
                data = data.offset(Self::print_right_operand(this, data) as isize);
                Self::append_to_buffer(
                    this,
                    c",%s".as_ptr(),
                    rt::va!(Self::name_of_cpu_register(this, full_regop & 0xF)),
                );
            } else {
                Self::append_to_buffer(
                    this,
                    c"cfcmov%s%c %s,%s,".as_ptr(),
                    rt::va!(
                        cc_suffix,
                        size_code as i32,
                        Self::name_of_cpu_register(this, ndd_reg & 0xF),
                        Self::name_of_cpu_register(this, full_regop & 0xF)
                    ),
                );
                data = data.offset(Self::print_right_operand(this, data) as isize);
            }
            return rt::ptr_diff(data, start) as i32;
        }
        // NDD arithmetic.
        if has_nd {
            let mut mnem: *const i8 = ptr::null();
            match opcode {
                0 | 1 | 2 | 3 => {
                    mnem = c"add".as_ptr();
                }
                8 | 9 | 10 | 11 => {
                    mnem = c"or".as_ptr();
                }
                16 | 17 | 18 | 19 => {
                    mnem = c"adc".as_ptr();
                }
                24 | 25 | 26 | 27 => {
                    mnem = c"sbb".as_ptr();
                }
                32 | 33 | 34 | 35 => {
                    mnem = c"and".as_ptr();
                }
                40 | 41 | 42 | 43 => {
                    mnem = c"sub".as_ptr();
                }
                48 | 49 | 50 | 51 => {
                    mnem = c"xor".as_ptr();
                }
                _ => {}
            }
            if !mnem.is_null() {
                let is_byte = (opcode & 1) == 0;
                let reg_is_dst = (opcode & 2) != 0;
                if is_byte {
                    if reg_is_dst {
                        Self::append_to_buffer(
                            this,
                            c"%sb %s,%s,".as_ptr(),
                            rt::va!(
                                mnem,
                                Self::name_of_byte_cpu_register(this, ndd_reg & 0xF),
                                Self::name_of_byte_cpu_register(this, full_regop & 0xF)
                            ),
                        );
                        data = data.offset(Self::print_right_byte_operand(this, data) as isize);
                    } else {
                        Self::append_to_buffer(
                            this,
                            c"%sb %s,".as_ptr(),
                            rt::va!(mnem, Self::name_of_byte_cpu_register(this, ndd_reg & 0xF)),
                        );
                        data = data.offset(Self::print_right_byte_operand(this, data) as isize);
                        Self::append_to_buffer(
                            this,
                            c",%s".as_ptr(),
                            rt::va!(Self::name_of_byte_cpu_register(this, full_regop & 0xF)),
                        );
                    }
                } else if reg_is_dst {
                    Self::append_to_buffer(
                        this,
                        c"%s%c %s,%s,".as_ptr(),
                        rt::va!(
                            mnem,
                            size_code as i32,
                            Self::name_of_cpu_register(this, ndd_reg & 0xF),
                            Self::name_of_cpu_register(this, full_regop & 0xF)
                        ),
                    );
                    data = data.offset(Self::print_right_operand(this, data) as isize);
                } else {
                    Self::append_to_buffer(
                        this,
                        c"%s%c %s,".as_ptr(),
                        rt::va!(mnem, size_code as i32, Self::name_of_cpu_register(this, ndd_reg & 0xF)),
                    );
                    data = data.offset(Self::print_right_operand(this, data) as isize);
                    Self::append_to_buffer(
                        this,
                        c",%s".as_ptr(),
                        rt::va!(Self::name_of_cpu_register(this, full_regop & 0xF)),
                    );
                }
                return rt::ptr_diff(data, start) as i32;
            }
            // NDD immediate arithmetic.
            if opcode == 0x80 || opcode == 0x81 || opcode == 0x83 {
                let mut imm_mnem: *const i8 = ptr::null();
                let subcode = regop & 7;
                match subcode {
                    0 => {
                        imm_mnem = c"add".as_ptr();
                    }
                    1 => {
                        imm_mnem = c"or".as_ptr();
                    }
                    2 => {
                        imm_mnem = c"adc".as_ptr();
                    }
                    3 => {
                        imm_mnem = c"sbb".as_ptr();
                    }
                    4 => {
                        imm_mnem = c"and".as_ptr();
                    }
                    5 => {
                        imm_mnem = c"sub".as_ptr();
                    }
                    6 => {
                        imm_mnem = c"xor".as_ptr();
                    }
                    7 => {
                        imm_mnem = c"cmp".as_ptr();
                    }
                    _ => {}
                }
                if opcode == 0x80 {
                    Self::append_to_buffer(
                        this,
                        c"%sb %s,".as_ptr(),
                        rt::va!(imm_mnem, Self::name_of_byte_cpu_register(this, ndd_reg & 0xF)),
                    );
                    data = data.offset(Self::print_right_byte_operand(this, data) as isize);
                    Self::append_to_buffer(this, c",0x%x".as_ptr(), rt::va!(*data as i32));
                    data = data.add(1);
                } else if opcode == 0x83 {
                    Self::append_to_buffer(
                        this,
                        c"%s%c %s,".as_ptr(),
                        rt::va!(imm_mnem, size_code as i32, Self::name_of_cpu_register(this, ndd_reg & 0xF)),
                    );
                    data = data.offset(Self::print_right_operand(this, data) as isize);
                    Self::append_to_buffer(this, c",0x%x".as_ptr(), rt::va!(imm8(data) as i32));
                    data = data.add(1);
                } else {
                    // 0x81
                    Self::append_to_buffer(
                        this,
                        c"%s%c %s,".as_ptr(),
                        rt::va!(imm_mnem, size_code as i32, Self::name_of_cpu_register(this, ndd_reg & 0xF)),
                    );
                    data = data.offset(Self::print_right_operand(this, data) as isize);
                    if Self::evex_pp_66(this) {
                        Self::append_to_buffer(this, c",0x%x".as_ptr(), rt::va!(imm16(data) as i32));
                        data = data.add(2);
                    } else {
                        Self::append_to_buffer(this, c",0x%x".as_ptr(), rt::va!(imm32(data)));
                        data = data.add(4);
                    }
                }
                return rt::ptr_diff(data, start) as i32;
            }
            // NDD NOT/NEG.
            if opcode == 0xF7 || opcode == 0xF6 {
                let subcode = regop & 7;
                let mut f7_mnem: *const i8 = ptr::null();
                match subcode {
                    2 => {
                        f7_mnem = c"not".as_ptr();
                    }
                    3 => {
                        f7_mnem = c"neg".as_ptr();
                    }
                    _ => {}
                }
                if !f7_mnem.is_null() {
                    if opcode == 0xF6 {
                        Self::append_to_buffer(
                            this,
                            c"%sb %s,".as_ptr(),
                            rt::va!(f7_mnem, Self::name_of_byte_cpu_register(this, ndd_reg & 0xF)),
                        );
                        data = data.offset(Self::print_right_byte_operand(this, data) as isize);
                    } else {
                        Self::append_to_buffer(
                            this,
                            c"%s%c %s,".as_ptr(),
                            rt::va!(f7_mnem, size_code as i32, Self::name_of_cpu_register(this, ndd_reg & 0xF)),
                        );
                        data = data.offset(Self::print_right_operand(this, data) as isize);
                    }
                    return rt::ptr_diff(data, start) as i32;
                }
            }
            // NDD shift.
            if opcode == 0xC1 || opcode == 0xD1 || opcode == 0xD3 {
                let mut shift_mnem: *const i8 = ptr::null();
                let subcode = regop & 7;
                match subcode {
                    0 => {
                        shift_mnem = c"rol".as_ptr();
                    }
                    1 => {
                        shift_mnem = c"ror".as_ptr();
                    }
                    2 => {
                        shift_mnem = c"rcl".as_ptr();
                    }
                    3 => {
                        shift_mnem = c"rcr".as_ptr();
                    }
                    4 => {
                        shift_mnem = c"shl".as_ptr();
                    }
                    5 => {
                        shift_mnem = c"shr".as_ptr();
                    }
                    7 => {
                        shift_mnem = c"sar".as_ptr();
                    }
                    _ => {}
                }
                if !shift_mnem.is_null() {
                    Self::append_to_buffer(
                        this,
                        c"%s%c %s,".as_ptr(),
                        rt::va!(shift_mnem, size_code as i32, Self::name_of_cpu_register(this, ndd_reg & 0xF)),
                    );
                    data = data.offset(Self::print_right_operand(this, data) as isize);
                    if opcode == 0xC1 {
                        Self::append_to_buffer(this, c",0x%x".as_ptr(), rt::va!(*data as i32));
                        data = data.add(1);
                    } else if opcode == 0xD1 {
                        Self::append_to_buffer(this, c",1".as_ptr(), rt::va!());
                    } else {
                        Self::append_to_buffer(this, c",cl".as_ptr(), rt::va!());
                    }
                    return rt::ptr_diff(data, start) as i32;
                }
            }
            // NDD imul.
            if opcode == 0xAF {
                Self::append_to_buffer(
                    this,
                    c"imul%c %s,%s,".as_ptr(),
                    rt::va!(
                        size_code as i32,
                        Self::name_of_cpu_register(this, ndd_reg & 0xF),
                        Self::name_of_cpu_register(this, full_regop & 0xF)
                    ),
                );
                data = data.offset(Self::print_right_operand(this, data) as isize);
                return rt::ptr_diff(data, start) as i32;
            }
            // Push2/Pop2.
            if opcode == 0xFF {
                let subcode = regop & 7;
                if subcode == 6 {
                    let is_pq = is_w;
                    Self::append_to_buffer(
                        this,
                        c"%s %s,%s".as_ptr(),
                        rt::va!(
                            if is_pq { c"push2pq".as_ptr() } else { c"push2q".as_ptr() },
                            Self::name_of_cpu_register(this, ndd_reg & 0xF),
                            Self::name_of_cpu_register(this, full_rm & 0xF)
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
                    Self::append_to_buffer(
                        this,
                        c"%s %s,%s".as_ptr(),
                        rt::va!(
                            if is_pq { c"pop2pq".as_ptr() } else { c"pop2q".as_ptr() },
                            Self::name_of_cpu_register(this, ndd_reg & 0xF),
                            Self::name_of_cpu_register(this, full_rm & 0xF)
                        ),
                    );
                    data = data.add(1); // modrm
                    return rt::ptr_diff(data, start) as i32;
                }
            }
        }
        Self::unimplemented_instruction(this);
        rt::ptr_diff(data, start) as i32
    }

    /// Returns number of bytes used, including *data.
    pub unsafe fn rex2_instruction(this: *mut Self, mut data: *mut u8) -> i32 {
        let start = data;
        let is_map1 = Self::rex2_m(this);
        let is_w = Self::rex2_w(this);
        // Synthesize rex for print_right_operand.
        let mut synth_rex: u8 = 0x40;
        if ((*this).rex2_byte1 & 4) != 0 {
            synth_rex |= 4;
        }
        if ((*this).rex2_byte1 & 2) != 0 {
            synth_rex |= 2;
        }
        if ((*this).rex2_byte1 & 1) != 0 {
            synth_rex |= 1;
        }
        if is_w {
            synth_rex |= 8;
        }
        Self::set_rex(this, synth_rex);
        let opcode = *data;
        data = data.add(1);
        if !is_map1 {
            if opcode >= 0x50 && opcode <= 0x57 {
                let reg = Self::rex2_base_reg(this, (opcode & 7) as i32);
                Self::append_to_buffer(
                    this,
                    c"pushpq %s".as_ptr(),
                    rt::va!(Self::name_of_cpu_register(this, reg & 0xF)),
                );
                return rt::ptr_diff(data, start) as i32;
            }
            if opcode >= 0x58 && opcode <= 0x5F {
                let reg = Self::rex2_base_reg(this, (opcode & 7) as i32);
                Self::append_to_buffer(
                    this,
                    c"poppq %s".as_ptr(),
                    rt::va!(Self::name_of_cpu_register(this, reg & 0xF)),
                );
                return rt::ptr_diff(data, start) as i32;
            }
            if opcode == 0xA1 {
                let target = imm64(data);
                Self::append_to_buffer(this, c"jmpabs 0x%lx".as_ptr(), rt::va!(target));
                data = data.add(8);
                return rt::ptr_diff(data, start) as i32;
            }
        }
        Self::unimplemented_instruction(this);
        rt::ptr_diff(data, start) as i32
    }

    /// Writes one disassembled instruction into 'buffer' (0-terminated).
    /// Returns the length of the disassembled machine instruction in bytes.
    /// Disassembles the instruction at instr, and writes it into out_buffer.
    pub unsafe fn instruction_decode(this: *mut Self, out_buffer: Vector<i8>, instr: *mut u8) -> i32 {
        (*this).tmp_buffer_pos = 0; // starting to write as position 0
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
                (*this).operand_size = current;
            } else if (current & 0xF0) == 0x40 {
                // REX prefix.
                Self::set_rex(this, current);
                if Self::rex_w(this) {
                    Self::append_to_buffer(this, c"REX.W ".as_ptr(), rt::va!());
                }
            } else if (current & 0xFE) == 0xF2 {
                // Group 1 prefix (0xF2 or 0xF3).
                (*this).group_1_prefix = current;
            } else if current as i32 == LOCK_PREFIX as i32 {
                Self::append_to_buffer(this, c"lock ".as_ptr(), rt::va!());
            } else if current as i32 == VEX3_PREFIX as i32 {
                (*this).vex_byte0 = current;
                (*this).vex_byte1 = *data.add(1);
                (*this).vex_byte2 = *data.add(2);
                Self::set_rex(
                    this,
                    (0x40 | (!((*this).vex_byte1 as i32 >> 5) & 7) | (((*this).vex_byte2 as i32 >> 4) & 8)) as u8,
                );
                data = data.add(3);
                // Vex is the last prefix.
                break;
            } else if current as i32 == VEX2_PREFIX as i32 {
                (*this).vex_byte0 = current;
                (*this).vex_byte1 = *data.add(1);
                Self::set_rex(this, (0x40 | (!((*this).vex_byte1 as i32 >> 5) & 4)) as u8);
                data = data.add(2);
                // Vex is the last prefix.
                break;
            } else if current as i32 == EVEX_PREFIX as i32 {
                (*this).evex_byte0 = current;
                (*this).evex_byte1 = *data.add(1);
                (*this).evex_byte2 = *data.add(2);
                (*this).evex_byte3 = *data.add(3);
                data = data.add(4);
                // EVEX is the last prefix.
                break;
            } else if current as i32 == REX2_PREFIX as i32 {
                (*this).rex2_byte0 = current;
                (*this).rex2_byte1 = *data.add(1);
                data = data.add(2);
                // REX2 is the last prefix.
                break;
            } else if current as i32 == SEGMENT_FS_OVERRIDE_PREFIX as i32 {
                (*this).segment_prefix = current;
            } else if current as i32 == ADDRESS_SIZE_OVERRIDE_PREFIX as i32 {
                (*this).address_size_prefix = current;
            } else {
                // Not a prefix - an opcode.
                break;
            }
            data = data.add(1);
        }
        // Decode AVX instructions.
        if (*this).vex_byte0 != 0 {
            processed = true;
            data = data.offset(Self::avx_vector_instruction(this, data) as isize);
        } else if Self::is_evex(this) {
            processed = true;
            // Route EVEX by opcode map. APX promotes legacy-integer instructions into
            // map 4, which apx_instruction decodes; every other map is an AVX10/AVX-512
            // vector instruction and shares avx_vector_instruction with the VEX forms.
            if Self::evex_map4(this) {
                data = data.offset(Self::apx_instruction(this, data) as isize);
            } else {
                data = data.offset(Self::avx_vector_instruction(this, data) as isize);
            }
        } else if Self::is_rex2(this) {
            processed = true;
            data = data.offset(Self::rex2_instruction(this, data) as isize);
        } else if (*this).segment_prefix != 0 && (*this).address_size_prefix != 0 {
            if *data == 0x90 && *data.add(1) == 0x90 && *data.add(2) == 0x90 {
                Self::append_to_buffer(this, c"sscmark".as_ptr(), rt::va!());
                processed = true;
                data = data.add(3);
            }
        } else {
            let idesc = InstructionTable::get((*this).instruction_table, current);
            (*this).byte_size_operand = (*idesc).byte_size_operation;
            match (*idesc).type_ {
                InstructionType::ZERO_OPERANDS_INSTR => {
                    if (current >= 0xA4 && current <= 0xA7) || (current >= 0xAA && current <= 0xAD) {
                        // String move or compare operations.
                        if (*this).group_1_prefix as i32 == REP_PREFIX as i32 {
                            // REP.
                            Self::append_to_buffer(this, c"rep ".as_ptr(), rt::va!());
                        }
                        Self::append_to_buffer(
                            this,
                            c"%s%c".as_ptr(),
                            rt::va!((*idesc).mnem, Self::operand_size_code(this) as i32),
                        );
                    } else {
                        Self::append_to_buffer(
                            this,
                            c"%s%c".as_ptr(),
                            rt::va!((*idesc).mnem, Self::operand_size_code(this) as i32),
                        );
                    }
                    data = data.add(1);
                }
                InstructionType::TWO_OPERANDS_INSTR => {
                    data = data.add(1);
                    data = data.offset(Self::print_operands(this, (*idesc).mnem, (*idesc).op_order, data) as isize);
                }
                InstructionType::JUMP_CONDITIONAL_SHORT_INSTR => {
                    data = data.offset(Self::jump_conditional_short(this, data) as isize);
                }
                InstructionType::REGISTER_INSTR => {
                    Self::append_to_buffer(
                        this,
                        c"%s%c %s".as_ptr(),
                        rt::va!(
                            (*idesc).mnem,
                            Self::operand_size_code(this) as i32,
                            Self::name_of_cpu_register(this, Self::base_reg(this, (current & 7) as i32))
                        ),
                    );
                    data = data.add(1);
                }
                InstructionType::PUSHPOP_INSTR => {
                    Self::append_to_buffer(
                        this,
                        c"%s %s".as_ptr(),
                        rt::va!(
                            (*idesc).mnem,
                            Self::name_of_cpu_register(this, Self::base_reg(this, (current & 7) as i32))
                        ),
                    );
                    data = data.add(1);
                }
                InstructionType::MOVE_REG_INSTR => {
                    let addr: *mut u8;
                    match Self::operand_size(this) {
                        DisassemblerX64OperandSize::OPERAND_WORD_SIZE => {
                            addr = imm16(data.add(1)) as usize as *mut u8;
                            data = data.add(3);
                        }
                        DisassemblerX64OperandSize::OPERAND_DOUBLEWORD_SIZE => {
                            addr = imm32_u(data.add(1)) as usize as *mut u8;
                            data = data.add(5);
                        }
                        DisassemblerX64OperandSize::OPERAND_QUADWORD_SIZE => {
                            addr = imm64(data.add(1)) as usize as *mut u8;
                            data = data.add(9);
                        }
                        _ => {
                            unreachable!();
                        }
                    }
                    Self::append_to_buffer(
                        this,
                        c"mov%c %s,%s".as_ptr(),
                        rt::va!(
                            Self::operand_size_code(this) as i32,
                            Self::name_of_cpu_register(this, Self::base_reg(this, (current & 7) as i32)),
                            Self::name_of_address(this, addr)
                        ),
                    );
                }
                InstructionType::CALL_JUMP_INSTR => {
                    let mut addr = data.offset(imm32(data.add(1)) as isize).add(5);
                    Self::append_to_buffer(
                        this,
                        c"%s %s".as_ptr(),
                        rt::va!((*idesc).mnem, Self::name_of_address(this, addr)),
                    );
                    data = data.add(5);
                }
                InstructionType::SHORT_IMMEDIATE_INSTR => {
                    let imm: i32;
                    if matches!(Self::operand_size(this), DisassemblerX64OperandSize::OPERAND_WORD_SIZE) {
                        imm = imm16(data.add(1)) as i32;
                        data = data.add(3);
                    } else {
                        imm = imm32(data.add(1));
                        data = data.add(5);
                    }
                    Self::append_to_buffer(this, c"%s rax,0x%x".as_ptr(), rt::va!((*idesc).mnem, imm));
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
                    Self::append_to_buffer(this, c"ret 0x%x".as_ptr(), rt::va!(imm16_u(data.add(1)) as i32));
                    data = data.add(3);
                }
                // fall through
                105 | 107 => {
                    let mut count: i32 = 1;
                    count = count.wrapping_add(Self::print_operands(
                        this,
                        c"imul".as_ptr(),
                        REG_OPER_OP_ORDER,
                        data.offset(count as isize),
                    ));
                    Self::append_to_buffer(this, c",0x".as_ptr(), rt::va!());
                    if *data == 0x69 {
                        count = count.wrapping_add(Self::print_immediate(
                            this,
                            data.offset(count as isize),
                            Self::operand_size(this),
                        ));
                    } else {
                        count = count.wrapping_add(Self::print_immediate(
                            this,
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
                        (*this).byte_size_operand = true;
                    }
                    data = data.offset(Self::print_immediate_op(this, data) as isize);
                }
                15 => {
                    // Check for three-byte opcodes, 0x0F38 or 0x0F3A.
                    if *data.add(1) == 0x38 || *data.add(1) == 0x3A {
                        data = data.offset(Self::three_byte_opcode_instruction(this, data) as isize);
                    } else {
                        data = data.offset(Self::two_byte_opcode_instruction(this, data) as isize);
                    }
                }
                143 => {
                    data = data.add(1);
                    let mut mod_: i32 = 0;
                    let mut regop: i32 = 0;
                    let mut rm: i32 = 0;
                    Self::get_modrm(this, *data, &raw mut mod_, &raw mut regop, &raw mut rm);
                    if regop == 0 {
                        Self::append_to_buffer(this, c"pop ".as_ptr(), rt::va!());
                        data = data.offset(Self::print_right_operand(this, data) as isize);
                    }
                }
                255 => {
                    data = data.add(1);
                    let mut mod_: i32 = 0;
                    let mut regop: i32 = 0;
                    let mut rm: i32 = 0;
                    Self::get_modrm(this, *data, &raw mut mod_, &raw mut regop, &raw mut rm);
                    let mnem: *const i8 = match regop {
                        0 => c"inc".as_ptr(),
                        1 => c"dec".as_ptr(),
                        2 => c"call".as_ptr(),
                        4 => c"jmp".as_ptr(),
                        6 => c"push".as_ptr(),
                        _ => c"???".as_ptr(),
                    };
                    if regop <= 1 {
                        Self::append_to_buffer(
                            this,
                            c"%s%c ".as_ptr(),
                            rt::va!(mnem, Self::operand_size_code(this) as i32),
                        );
                    } else {
                        Self::append_to_buffer(this, c"%s ".as_ptr(), rt::va!(mnem));
                    }
                    data = data.offset(Self::print_right_operand(this, data) as isize);
                }
                // imm32, fall through
                // imm8
                199 | 198 => {
                    let is_byte = *data == 0xC6;
                    data = data.add(1);
                    if is_byte {
                        Self::append_to_buffer(this, c"movb ".as_ptr(), rt::va!());
                        data = data.offset(Self::print_right_byte_operand(this, data) as isize);
                        let mut imm = *data as i32;
                        Self::append_to_buffer(this, c",0x%x".as_ptr(), rt::va!(imm));
                        data = data.add(1);
                    } else {
                        Self::append_to_buffer(this, c"mov%c ".as_ptr(), rt::va!(Self::operand_size_code(this) as i32));
                        data = data.offset(Self::print_right_operand(this, data) as isize);
                        if matches!(Self::operand_size(this), DisassemblerX64OperandSize::OPERAND_WORD_SIZE) {
                            Self::append_to_buffer(this, c",0x%x".as_ptr(), rt::va!(imm16(data) as i32));
                            data = data.add(2);
                        } else {
                            Self::append_to_buffer(this, c",0x%x".as_ptr(), rt::va!(imm32(data)));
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
                    Self::get_modrm(this, *data, &raw mut mod_, &raw mut regop, &raw mut rm);
                    if is_byte {
                        Self::append_to_buffer(this, c"movb ".as_ptr(), rt::va!());
                        data = data.offset(Self::print_right_byte_operand(this, data) as isize);
                        Self::append_to_buffer(
                            this,
                            c",%s".as_ptr(),
                            rt::va!(Self::name_of_byte_cpu_register(this, regop)),
                        );
                    } else {
                        Self::append_to_buffer(this, c"mov%c ".as_ptr(), rt::va!(Self::operand_size_code(this) as i32));
                        data = data.offset(Self::print_right_operand(this, data) as isize);
                        Self::append_to_buffer(this, c",%s".as_ptr(), rt::va!(Self::name_of_cpu_register(this, regop)));
                    }
                }
                144 | 145 | 146 | 147 | 148 | 149 | 150 | 151 => {
                    let reg = (*data & 7) as i32 | if Self::rex_b(this) { 8 } else { 0 };
                    if (*this).group_1_prefix == 0xF3 && *data == 0x90 {
                        Self::append_to_buffer(this, c"pause".as_ptr(), rt::va!());
                    } else if reg == 0 {
                        Self::append_to_buffer(this, c"nop".as_ptr(), rt::va!()); // Common name for xchg rax,rax.
                    } else {
                        Self::append_to_buffer(
                            this,
                            c"xchg%c rax,%s".as_ptr(),
                            rt::va!(Self::operand_size_code(this) as i32, Self::name_of_cpu_register(this, reg)),
                        );
                    }
                    data = data.add(1);
                }
                176 | 177 | 178 | 179 | 180 | 181 | 182 | 183 | 184 | 185 | 186 | 187 | 188 | 189 | 190 | 191 => {
                    // mov reg8,imm8 or mov reg32,imm32
                    let opcode = *data;
                    data = data.add(1);
                    let is_32bit = opcode >= 0xB8;
                    let reg = (opcode & 7) as i32 | if Self::rex_b(this) { 8 } else { 0 };
                    if is_32bit {
                        Self::append_to_buffer(
                            this,
                            c"mov%c %s,".as_ptr(),
                            rt::va!(Self::operand_size_code(this) as i32, Self::name_of_cpu_register(this, reg)),
                        );
                        data = data.offset(Self::print_immediate(
                            this,
                            data,
                            DisassemblerX64OperandSize::OPERAND_DOUBLEWORD_SIZE,
                        ) as isize);
                    } else {
                        Self::append_to_buffer(
                            this,
                            c"movb %s,".as_ptr(),
                            rt::va!(Self::name_of_byte_cpu_register(this, reg)),
                        );
                        data = data.offset(Self::print_immediate(
                            this,
                            data,
                            DisassemblerX64OperandSize::OPERAND_BYTE_SIZE,
                        ) as isize);
                    }
                }
                254 => {
                    data = data.add(1);
                    let mut mod_: i32 = 0;
                    let mut regop: i32 = 0;
                    let mut rm: i32 = 0;
                    Self::get_modrm(this, *data, &raw mut mod_, &raw mut regop, &raw mut rm);
                    if regop == 1 {
                        Self::append_to_buffer(this, c"decb ".as_ptr(), rt::va!());
                        data = data.offset(Self::print_right_byte_operand(this, data) as isize);
                    } else {
                        Self::unimplemented_instruction(this);
                    }
                }
                104 => {
                    Self::append_to_buffer(this, c"push 0x%x".as_ptr(), rt::va!(imm32(data.add(1))));
                    data = data.add(5);
                }
                106 => {
                    Self::append_to_buffer(this, c"push 0x%x".as_ptr(), rt::va!(imm8(data.add(1)) as i32));
                    data = data.add(2);
                }
                // Fall through.
                161 | 163 => {
                    match Self::operand_size(this) {
                        DisassemblerX64OperandSize::OPERAND_DOUBLEWORD_SIZE => {
                            let memory_location = Self::name_of_address(this, imm32(data.add(1)) as usize as *mut u8);
                            if *data == 0xA1 {
                                // Opcode 0xA1
                                Self::append_to_buffer(this, c"movzxlq rax,(%s)".as_ptr(), rt::va!(memory_location));
                            } else {
                                // Opcode 0xA3
                                Self::append_to_buffer(this, c"movzxlq (%s),rax".as_ptr(), rt::va!(memory_location));
                            }
                            data = data.add(5);
                        }
                        DisassemblerX64OperandSize::OPERAND_QUADWORD_SIZE => {
                            // New x64 instruction mov rax,(imm_64).
                            let memory_location = Self::name_of_address(this, imm64(data.add(1)) as usize as *mut u8);
                            if *data == 0xA1 {
                                // Opcode 0xA1
                                Self::append_to_buffer(this, c"movq rax,(%s)".as_ptr(), rt::va!(memory_location));
                            } else {
                                // Opcode 0xA3
                                Self::append_to_buffer(this, c"movq (%s),rax".as_ptr(), rt::va!(memory_location));
                            }
                            data = data.add(9);
                        }
                        _ => {
                            Self::unimplemented_instruction(this);
                            data = data.add(2);
                        }
                    }
                }
                168 => {
                    Self::append_to_buffer(this, c"test al,0x%x".as_ptr(), rt::va!(imm8_u(data.add(1)) as i32));
                    data = data.add(2);
                }
                169 => {
                    let value: isize;
                    match Self::operand_size(this) {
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
                    Self::append_to_buffer(
                        this,
                        c"test%c rax,0x%lx".as_ptr(),
                        rt::va!(Self::operand_size_code(this) as i32, value),
                    );
                }
                // fall through
                // fall through
                209 | 211 | 193 => {
                    data = data.offset(Self::shift_instruction(this, data) as isize);
                }
                // fall through
                // fall through
                208 | 210 | 192 => {
                    (*this).byte_size_operand = true;
                    data = data.offset(Self::shift_instruction(this, data) as isize);
                }
                // fall through
                // fall through
                // fall through
                // fall through
                // fall through
                // fall through
                217 | 218 | 219 | 220 | 221 | 222 | 223 => {
                    data = data.offset(Self::fpu_instruction(this, data) as isize);
                }
                235 => {
                    data = data.offset(Self::jump_short(this, data) as isize);
                }
                246 | 247 => {
                    if on == 246 {
                        (*this).byte_size_operand = true;
                    }
                    data = data.offset(Self::f6_f7_instruction(this, data) as isize);
                }
                44 => {
                    Self::append_to_buffer(this, c"subb al,0x%x".as_ptr(), rt::va!(imm8_u(data.add(1)) as i32));
                    data = data.add(2);
                }
                60 => {
                    Self::append_to_buffer(this, c"cmpb al,0x%x".as_ptr(), rt::va!(imm8(data.add(1)) as i32));
                    data = data.add(2);
                }
                _ => {
                    Self::unimplemented_instruction(this);
                    data = data.add(1);
                }
            }
        } // !processed
        if ((*this).tmp_buffer_pos as usize) < size_of::<array<i8, 128>>() {
            *array::index_mut(&raw mut (*this).tmp_buffer, (*this).tmp_buffer_pos as usize) = 0;
        }
        let instr_len = rt::ptr_diff(data, instr) as i32;
        rt::dcheck!(instr_len > 0); // Ensure progress.
        let mut outp: i32 = 0;
        // Instruction bytes.
        let mut bp = instr;
        while bp < data {
            outp = outp.wrapping_add(snprintf(
                <span<i8>>::from_value(out_buffer.add(outp as usize)),
                c"%02x".as_ptr(),
                rt::va!(*bp as i32),
            ));
            bp = bp.add(1);
        }
        // Indent instruction, leaving space for 10 bytes, i.e. 20 characters in hex.
        // 10-byte mov is (probably) the largest we emit.
        while outp < 20 {
            outp = outp.wrapping_add(snprintf(
                <span<i8>>::from_value(out_buffer.add(outp as usize)),
                c"  ".as_ptr(),
                rt::va!(),
            ));
        }
        outp = outp.wrapping_add(snprintf(
            <span<i8>>::from_value(out_buffer.add(outp as usize)),
            c" %s".as_ptr(),
            rt::va!(array::data_mut(&raw mut (*this).tmp_buffer)),
        ));
        instr_len
    }
}

// ------------------------------------------------------------------------------

pub static CPU_REGS: rt::Const<[*const i8; 16]> = rt::Const::new([
    c"rax".as_ptr(),
    c"rcx".as_ptr(),
    c"rdx".as_ptr(),
    c"rbx".as_ptr(),
    c"rsp".as_ptr(),
    c"rbp".as_ptr(),
    c"rsi".as_ptr(),
    c"rdi".as_ptr(),
    c"r8".as_ptr(),
    c"r9".as_ptr(),
    c"r10".as_ptr(),
    c"r11".as_ptr(),
    c"r12".as_ptr(),
    c"r13".as_ptr(),
    c"r14".as_ptr(),
    c"r15".as_ptr(),
]);

pub static BYTE_CPU_REGS: rt::Const<[*const i8; 16]> = rt::Const::new([
    c"al".as_ptr(),
    c"cl".as_ptr(),
    c"dl".as_ptr(),
    c"bl".as_ptr(),
    c"spl".as_ptr(),
    c"bpl".as_ptr(),
    c"sil".as_ptr(),
    c"dil".as_ptr(),
    c"r8l".as_ptr(),
    c"r9l".as_ptr(),
    c"r10l".as_ptr(),
    c"r11l".as_ptr(),
    c"r12l".as_ptr(),
    c"r13l".as_ptr(),
    c"r14l".as_ptr(),
    c"r15l".as_ptr(),
]);

pub static XMM_REGS: rt::Const<[*const i8; 32]> = rt::Const::new([
    c"xmm0".as_ptr(),
    c"xmm1".as_ptr(),
    c"xmm2".as_ptr(),
    c"xmm3".as_ptr(),
    c"xmm4".as_ptr(),
    c"xmm5".as_ptr(),
    c"xmm6".as_ptr(),
    c"xmm7".as_ptr(),
    c"xmm8".as_ptr(),
    c"xmm9".as_ptr(),
    c"xmm10".as_ptr(),
    c"xmm11".as_ptr(),
    c"xmm12".as_ptr(),
    c"xmm13".as_ptr(),
    c"xmm14".as_ptr(),
    c"xmm15".as_ptr(),
    c"xmm16".as_ptr(),
    c"xmm17".as_ptr(),
    c"xmm18".as_ptr(),
    c"xmm19".as_ptr(),
    c"xmm20".as_ptr(),
    c"xmm21".as_ptr(),
    c"xmm22".as_ptr(),
    c"xmm23".as_ptr(),
    c"xmm24".as_ptr(),
    c"xmm25".as_ptr(),
    c"xmm26".as_ptr(),
    c"xmm27".as_ptr(),
    c"xmm28".as_ptr(),
    c"xmm29".as_ptr(),
    c"xmm30".as_ptr(),
    c"xmm31".as_ptr(),
]);

pub static YMM_REGS: rt::Const<[*const i8; 32]> = rt::Const::new([
    c"ymm0".as_ptr(),
    c"ymm1".as_ptr(),
    c"ymm2".as_ptr(),
    c"ymm3".as_ptr(),
    c"ymm4".as_ptr(),
    c"ymm5".as_ptr(),
    c"ymm6".as_ptr(),
    c"ymm7".as_ptr(),
    c"ymm8".as_ptr(),
    c"ymm9".as_ptr(),
    c"ymm10".as_ptr(),
    c"ymm11".as_ptr(),
    c"ymm12".as_ptr(),
    c"ymm13".as_ptr(),
    c"ymm14".as_ptr(),
    c"ymm15".as_ptr(),
    c"ymm16".as_ptr(),
    c"ymm17".as_ptr(),
    c"ymm18".as_ptr(),
    c"ymm19".as_ptr(),
    c"ymm20".as_ptr(),
    c"ymm21".as_ptr(),
    c"ymm22".as_ptr(),
    c"ymm23".as_ptr(),
    c"ymm24".as_ptr(),
    c"ymm25".as_ptr(),
    c"ymm26".as_ptr(),
    c"ymm27".as_ptr(),
    c"ymm28".as_ptr(),
    c"ymm29".as_ptr(),
    c"ymm30".as_ptr(),
    c"ymm31".as_ptr(),
]);

pub static ZMM_REGS: rt::Const<[*const i8; 32]> = rt::Const::new([
    c"zmm0".as_ptr(),
    c"zmm1".as_ptr(),
    c"zmm2".as_ptr(),
    c"zmm3".as_ptr(),
    c"zmm4".as_ptr(),
    c"zmm5".as_ptr(),
    c"zmm6".as_ptr(),
    c"zmm7".as_ptr(),
    c"zmm8".as_ptr(),
    c"zmm9".as_ptr(),
    c"zmm10".as_ptr(),
    c"zmm11".as_ptr(),
    c"zmm12".as_ptr(),
    c"zmm13".as_ptr(),
    c"zmm14".as_ptr(),
    c"zmm15".as_ptr(),
    c"zmm16".as_ptr(),
    c"zmm17".as_ptr(),
    c"zmm18".as_ptr(),
    c"zmm19".as_ptr(),
    c"zmm20".as_ptr(),
    c"zmm21".as_ptr(),
    c"zmm22".as_ptr(),
    c"zmm23".as_ptr(),
    c"zmm24".as_ptr(),
    c"zmm25".as_ptr(),
    c"zmm26".as_ptr(),
    c"zmm27".as_ptr(),
    c"zmm28".as_ptr(),
    c"zmm29".as_ptr(),
    c"zmm30".as_ptr(),
    c"zmm31".as_ptr(),
]);

const _: () = assert!(rt::len(CPU_REGS.p()) == 16);

const _: () = assert!(rt::len(BYTE_CPU_REGS.p()) == 16);

const _: () = assert!(rt::len(XMM_REGS.p()) == 32);

const _: () = assert!(rt::len(YMM_REGS.p()) == 32);

const _: () = assert!(rt::len(ZMM_REGS.p()) == 32);

impl NameConverter {
    pub unsafe fn name_of_address(this: *const Self, addr: *mut u8) -> *const i8 {
        snprintf(
            <span<i8>>::from_array_mut::<128, _>(&raw mut (*(this as *mut Self)).tmp_buffer),
            c"%p".as_ptr(),
            rt::va!(addr as *mut rt::c_void),
        );
        array::data_mut(&raw mut (*(this as *mut Self)).tmp_buffer)
    }

    pub unsafe fn name_of_constant(this: *const Self, addr: *mut u8) -> *const i8 { Self::name_of_address(this, addr) }

    pub unsafe fn name_of_cpu_register(this: *const Self, reg: i32) -> *const i8 {
        if 0 <= reg && reg < 16 {
            return *(CPU_REGS.p() as *const *const i8).offset(reg as isize);
        }
        c"noreg".as_ptr()
    }

    pub unsafe fn name_of_byte_cpu_register(this: *const Self, reg: i32) -> *const i8 {
        if 0 <= reg && reg < 16 {
            return *(BYTE_CPU_REGS.p() as *const *const i8).offset(reg as isize);
        }
        c"noreg".as_ptr()
    }

    pub unsafe fn name_of_xmm_register(this: *const Self, reg: i32) -> *const i8 {
        if 0 <= reg && reg < 32 {
            return *(XMM_REGS.p() as *const *const i8).offset(reg as isize);
        }
        c"noxmmreg".as_ptr()
    }
}

// ------------------------------------------------------------------------------
// DisassemblerX64 implementation.

/// Forward-declare NameOfYMMRegister/NameOfZMMRegister to keep their
/// implementations with the NameConverter methods and register name arrays at
/// bottom.
pub unsafe fn name_of_ymm_register(reg: i32) -> *const i8 {
    if 0 <= reg && reg < 32 {
        return *(YMM_REGS.p() as *const *const i8).offset(reg as isize);
    }
    c"noymmreg".as_ptr()
}

pub unsafe fn name_of_zmm_register(reg: i32) -> *const i8 {
    if 0 <= reg && reg < 32 {
        return *(ZMM_REGS.p() as *const *const i8).offset(reg as isize);
    }
    c"nozmmreg".as_ptr()
}

impl NameConverter {
    pub unsafe fn name_in_code(this: *const Self, addr: *mut u8) -> *const i8 {
        // X64 does not embed debug strings at the moment.
        unreachable!()
    }
}

impl Disassembler {
    // ------------------------------------------------------------------------------

    pub unsafe fn instruction_decode(this: *mut Self, buffer: Vector<i8>, instruction: *mut u8) -> i32 {
        rt::local!(d = DisassemblerX64::construct((*this).converter, Self::unimplemented_opcode_action(this)));
        let result = DisassemblerX64::instruction_decode(d, buffer, instruction);
        if DisassemblerX64::hit_unimplemented_opcode(d) {
            (*this).hit_unimplemented_opcode = true;
        }
        result
    }

    /// Returns -1 if instruction does not mark the beginning of a constant pool,
    /// or the number of entries in the constant pool beginning here.
    /// The X64 assembler does not use constant pools.
    pub unsafe fn constant_pool_size_at(this: *mut Self, instruction: *mut u8) -> i32 { -1 }

    pub unsafe fn disassemble(
        f: *mut IOFILE,
        begin: *mut u8,
        end: *mut u8,
        unimplemented_action: UnimplementedOpcodeAction,
    ) {
        rt::local!(converter = NameConverter::construct());
        let mut d = Self::new(converter, unimplemented_action);
        let mut pc = begin;
        while pc < end {
            rt::local!(buffer, array<i8, 128>);
            *array::index_mut(buffer, 0) = 0;
            let prev_pc = pc;
            pc = pc.offset(Self::instruction_decode(&raw mut d, Vector::from_array(buffer), pc) as isize);
            rt::fprintf(f, c"%p".as_ptr(), rt::va!(prev_pc as *mut rt::c_void));
            rt::fprintf(f, c"    ".as_ptr(), rt::va!());
            let mut bp = prev_pc;
            while bp < pc {
                rt::fprintf(f, c"%02x".as_ptr(), rt::va!(*bp as i32));
                bp = bp.add(1);
            }
            let mut i: i32 = 6i32.wrapping_sub(rt::ptr_diff(pc, prev_pc) as i32);
            while i >= 0 {
                rt::fprintf(f, c"  ".as_ptr(), rt::va!());
                i -= 1;
            }
            rt::fprintf(f, c"  %s\n".as_ptr(), rt::va!(array::data_mut(buffer)));
        }
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/diagnostics/x64/disasm_x64.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
