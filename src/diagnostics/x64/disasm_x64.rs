// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/diagnostics/x64/disasm-x64.cc

use crate::builtin::__va_list_tag;
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::_IO_FILE;
use crate::src::base::lazy_instance::LeakyObject;
use crate::src::base::logging::{FatalNoSecurityImpact, V8_Fatal, kUnimplementedCodeMessage};
use crate::src::base::memory::base_ReadUnalignedValue_usize_28_77a81;
use crate::src::base::strings::{SNPrintF, VSNPrintF};
use crate::src::base::vector::{base_VectorOf_T_256_59981, base_Vector_02473};
use crate::src::codegen::x64::assembler_x64::{Assembler, Assembler_TupleType};
use crate::src::codegen::x64::register_x64::kRootRegister;
use crate::src::diagnostics::disasm::{Disassembler, Disassembler_UnimplementedOpcodeAction, NameConverter};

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
    pub op_order_: OperandType,
    pub mnem: *const i8,
}

pub static two_operands_instr: rt::Const<[ByteMnemonic; 43]> = rt::Const::new([
    ByteMnemonic { b: 0, op_order_: BYTE_OPER_REG_OP_ORDER, mnem: c"add".as_ptr() },
    ByteMnemonic { b: 1, op_order_: OPER_REG_OP_ORDER, mnem: c"add".as_ptr() },
    ByteMnemonic { b: 2, op_order_: BYTE_REG_OPER_OP_ORDER, mnem: c"add".as_ptr() },
    ByteMnemonic { b: 3, op_order_: REG_OPER_OP_ORDER, mnem: c"add".as_ptr() },
    ByteMnemonic { b: 8, op_order_: BYTE_OPER_REG_OP_ORDER, mnem: c"or".as_ptr() },
    ByteMnemonic { b: 9, op_order_: OPER_REG_OP_ORDER, mnem: c"or".as_ptr() },
    ByteMnemonic { b: 0x0A, op_order_: BYTE_REG_OPER_OP_ORDER, mnem: c"or".as_ptr() },
    ByteMnemonic { b: 0x0B, op_order_: REG_OPER_OP_ORDER, mnem: c"or".as_ptr() },
    ByteMnemonic { b: 0x10, op_order_: BYTE_OPER_REG_OP_ORDER, mnem: c"adc".as_ptr() },
    ByteMnemonic { b: 0x11, op_order_: OPER_REG_OP_ORDER, mnem: c"adc".as_ptr() },
    ByteMnemonic { b: 0x12, op_order_: BYTE_REG_OPER_OP_ORDER, mnem: c"adc".as_ptr() },
    ByteMnemonic { b: 0x13, op_order_: REG_OPER_OP_ORDER, mnem: c"adc".as_ptr() },
    ByteMnemonic { b: 0x18, op_order_: BYTE_OPER_REG_OP_ORDER, mnem: c"sbb".as_ptr() },
    ByteMnemonic { b: 0x19, op_order_: OPER_REG_OP_ORDER, mnem: c"sbb".as_ptr() },
    ByteMnemonic { b: 0x1A, op_order_: BYTE_REG_OPER_OP_ORDER, mnem: c"sbb".as_ptr() },
    ByteMnemonic { b: 0x1B, op_order_: REG_OPER_OP_ORDER, mnem: c"sbb".as_ptr() },
    ByteMnemonic { b: 0x20, op_order_: BYTE_OPER_REG_OP_ORDER, mnem: c"and".as_ptr() },
    ByteMnemonic { b: 0x21, op_order_: OPER_REG_OP_ORDER, mnem: c"and".as_ptr() },
    ByteMnemonic { b: 0x22, op_order_: BYTE_REG_OPER_OP_ORDER, mnem: c"and".as_ptr() },
    ByteMnemonic { b: 0x23, op_order_: REG_OPER_OP_ORDER, mnem: c"and".as_ptr() },
    ByteMnemonic { b: 0x28, op_order_: BYTE_OPER_REG_OP_ORDER, mnem: c"sub".as_ptr() },
    ByteMnemonic { b: 0x29, op_order_: OPER_REG_OP_ORDER, mnem: c"sub".as_ptr() },
    ByteMnemonic { b: 0x2A, op_order_: BYTE_REG_OPER_OP_ORDER, mnem: c"sub".as_ptr() },
    ByteMnemonic { b: 0x2B, op_order_: REG_OPER_OP_ORDER, mnem: c"sub".as_ptr() },
    ByteMnemonic { b: 0x30, op_order_: BYTE_OPER_REG_OP_ORDER, mnem: c"xor".as_ptr() },
    ByteMnemonic { b: 0x31, op_order_: OPER_REG_OP_ORDER, mnem: c"xor".as_ptr() },
    ByteMnemonic { b: 0x32, op_order_: BYTE_REG_OPER_OP_ORDER, mnem: c"xor".as_ptr() },
    ByteMnemonic { b: 0x33, op_order_: REG_OPER_OP_ORDER, mnem: c"xor".as_ptr() },
    ByteMnemonic { b: 0x38, op_order_: BYTE_OPER_REG_OP_ORDER, mnem: c"cmp".as_ptr() },
    ByteMnemonic { b: 0x39, op_order_: OPER_REG_OP_ORDER, mnem: c"cmp".as_ptr() },
    ByteMnemonic { b: 0x3A, op_order_: BYTE_REG_OPER_OP_ORDER, mnem: c"cmp".as_ptr() },
    ByteMnemonic { b: 0x3B, op_order_: REG_OPER_OP_ORDER, mnem: c"cmp".as_ptr() },
    ByteMnemonic { b: 0x63, op_order_: REG_OPER_OP_ORDER, mnem: c"movsxl".as_ptr() },
    ByteMnemonic { b: 0x84, op_order_: BYTE_REG_OPER_OP_ORDER, mnem: c"test".as_ptr() },
    ByteMnemonic { b: 0x85, op_order_: REG_OPER_OP_ORDER, mnem: c"test".as_ptr() },
    ByteMnemonic { b: 0x86, op_order_: BYTE_REG_OPER_OP_ORDER, mnem: c"xchg".as_ptr() },
    ByteMnemonic { b: 0x87, op_order_: REG_OPER_OP_ORDER, mnem: c"xchg".as_ptr() },
    ByteMnemonic { b: 0x88, op_order_: BYTE_OPER_REG_OP_ORDER, mnem: c"mov".as_ptr() },
    ByteMnemonic { b: 0x89, op_order_: OPER_REG_OP_ORDER, mnem: c"mov".as_ptr() },
    ByteMnemonic { b: 0x8A, op_order_: BYTE_REG_OPER_OP_ORDER, mnem: c"mov".as_ptr() },
    ByteMnemonic { b: 0x8B, op_order_: REG_OPER_OP_ORDER, mnem: c"mov".as_ptr() },
    ByteMnemonic { b: 0x8D, op_order_: REG_OPER_OP_ORDER, mnem: c"lea".as_ptr() },
    ByteMnemonic { b: -1, op_order_: UNSET_OP_ORDER, mnem: rt::EMPTY.as_ptr() },
]);

pub static zero_operands_instr: rt::Const<[ByteMnemonic; 18]> = rt::Const::new([
    ByteMnemonic { b: 0xC3, op_order_: UNSET_OP_ORDER, mnem: c"ret".as_ptr() },
    ByteMnemonic { b: 0xC9, op_order_: UNSET_OP_ORDER, mnem: c"leave".as_ptr() },
    ByteMnemonic { b: 0xF4, op_order_: UNSET_OP_ORDER, mnem: c"hlt".as_ptr() },
    ByteMnemonic { b: 0xFC, op_order_: UNSET_OP_ORDER, mnem: c"cld".as_ptr() },
    ByteMnemonic { b: 0xCC, op_order_: UNSET_OP_ORDER, mnem: c"int3".as_ptr() },
    ByteMnemonic { b: 0x60, op_order_: UNSET_OP_ORDER, mnem: c"pushad".as_ptr() },
    ByteMnemonic { b: 0x61, op_order_: UNSET_OP_ORDER, mnem: c"popad".as_ptr() },
    ByteMnemonic { b: 0x9C, op_order_: UNSET_OP_ORDER, mnem: c"pushfd".as_ptr() },
    ByteMnemonic { b: 0x9D, op_order_: UNSET_OP_ORDER, mnem: c"popfd".as_ptr() },
    ByteMnemonic { b: 0x9E, op_order_: UNSET_OP_ORDER, mnem: c"sahf".as_ptr() },
    ByteMnemonic { b: 0x99, op_order_: UNSET_OP_ORDER, mnem: c"cdq".as_ptr() },
    ByteMnemonic { b: 0x9B, op_order_: UNSET_OP_ORDER, mnem: c"fwait".as_ptr() },
    ByteMnemonic { b: 0xAB, op_order_: UNSET_OP_ORDER, mnem: c"stos".as_ptr() },
    ByteMnemonic { b: 0xA4, op_order_: UNSET_OP_ORDER, mnem: c"movs".as_ptr() },
    ByteMnemonic { b: 0xA5, op_order_: UNSET_OP_ORDER, mnem: c"movs".as_ptr() },
    ByteMnemonic { b: 0xA6, op_order_: UNSET_OP_ORDER, mnem: c"cmps".as_ptr() },
    ByteMnemonic { b: 0xA7, op_order_: UNSET_OP_ORDER, mnem: c"cmps".as_ptr() },
    ByteMnemonic { b: -1, op_order_: UNSET_OP_ORDER, mnem: rt::EMPTY.as_ptr() },
]);

pub static call_jump_instr: rt::Const<[ByteMnemonic; 3]> = rt::Const::new([
    ByteMnemonic { b: 0xE8, op_order_: UNSET_OP_ORDER, mnem: c"call".as_ptr() },
    ByteMnemonic { b: 0xE9, op_order_: UNSET_OP_ORDER, mnem: c"jmp".as_ptr() },
    ByteMnemonic { b: -1, op_order_: UNSET_OP_ORDER, mnem: rt::EMPTY.as_ptr() },
]);

pub static short_immediate_instr: rt::Const<[ByteMnemonic; 9]> = rt::Const::new([
    ByteMnemonic { b: 5, op_order_: UNSET_OP_ORDER, mnem: c"add".as_ptr() },
    ByteMnemonic { b: 0x0D, op_order_: UNSET_OP_ORDER, mnem: c"or".as_ptr() },
    ByteMnemonic { b: 0x15, op_order_: UNSET_OP_ORDER, mnem: c"adc".as_ptr() },
    ByteMnemonic { b: 0x1D, op_order_: UNSET_OP_ORDER, mnem: c"sbb".as_ptr() },
    ByteMnemonic { b: 0x25, op_order_: UNSET_OP_ORDER, mnem: c"and".as_ptr() },
    ByteMnemonic { b: 0x2D, op_order_: UNSET_OP_ORDER, mnem: c"sub".as_ptr() },
    ByteMnemonic { b: 0x35, op_order_: UNSET_OP_ORDER, mnem: c"xor".as_ptr() },
    ByteMnemonic { b: 0x3D, op_order_: UNSET_OP_ORDER, mnem: c"cmp".as_ptr() },
    ByteMnemonic { b: -1, op_order_: UNSET_OP_ORDER, mnem: rt::EMPTY.as_ptr() },
]);

pub static conditional_code_suffix: rt::Const<[*const i8; 16]> = rt::Const::new([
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

pub type InstructionType = u32;
pub const NO_INSTR: InstructionType = 0;
pub const ZERO_OPERANDS_INSTR: InstructionType = 1;
pub const TWO_OPERANDS_INSTR: InstructionType = 2;
pub const JUMP_CONDITIONAL_SHORT_INSTR: InstructionType = 3;
pub const REGISTER_INSTR: InstructionType = 4;
/// Has implicit 64-bit operand size.
pub const PUSHPOP_INSTR: InstructionType = 5;
pub const MOVE_REG_INSTR: InstructionType = 6;
pub const CALL_JUMP_INSTR: InstructionType = 7;
pub const SHORT_IMMEDIATE_INSTR: InstructionType = 8;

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
    pub op_order_: OperandType,
    /// Fixed 8-bit operation.
    pub byte_size_operation: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionTable {
    pub instructions_: [InstructionDesc; 256],
}

impl InstructionTable {
    #[inline]
    pub unsafe fn Get(this: *const Self, x: u8) -> *const InstructionDesc {
        (&raw const (*this).instructions_ as *const InstructionDesc).offset(x as isize)
    }

    pub unsafe fn ctor(this: *mut Self) {
        Self::Clear(this);
        Self::Init(this);
    }

    pub unsafe fn Clear(this: *mut Self) {
        for i in 0..256i32 {
            (*(&raw mut (*this).instructions_ as *mut InstructionDesc).offset(i as isize)).mnem = c"(bad)".as_ptr();
            (*(&raw mut (*this).instructions_ as *mut InstructionDesc).offset(i as isize)).type_ = NO_INSTR;
            (*(&raw mut (*this).instructions_ as *mut InstructionDesc).offset(i as isize)).op_order_ = UNSET_OP_ORDER;
            (*(&raw mut (*this).instructions_ as *mut InstructionDesc).offset(i as isize)).byte_size_operation = false;
        }
    }

    pub unsafe fn Init(this: *mut Self) {
        Self::CopyTable(this, two_operands_instr.p() as *const ByteMnemonic, TWO_OPERANDS_INSTR);
        Self::CopyTable(this, zero_operands_instr.p() as *const ByteMnemonic, ZERO_OPERANDS_INSTR);
        Self::CopyTable(this, call_jump_instr.p() as *const ByteMnemonic, CALL_JUMP_INSTR);
        Self::CopyTable(this, short_immediate_instr.p() as *const ByteMnemonic, SHORT_IMMEDIATE_INSTR);
        Self::AddJumpConditionalShort(this);
        Self::SetTableRange(this, PUSHPOP_INSTR, 0x50, 0x57, false, c"push".as_ptr());
        Self::SetTableRange(this, PUSHPOP_INSTR, 0x58, 0x5F, false, c"pop".as_ptr());
        Self::SetTableRange(this, MOVE_REG_INSTR, 0xB8, 0xBF, false, c"mov".as_ptr());
    }

    pub unsafe fn CopyTable(this: *mut Self, bm: *const ByteMnemonic, type_: InstructionType) {
        let mut i: i32 = 0;
        while (*bm.offset(i as isize)).b >= 0 {
            let id =
                (&raw mut (*this).instructions_ as *mut InstructionDesc).offset((*bm.offset(i as isize)).b as isize);
            (*id).mnem = (*bm.offset(i as isize)).mnem;
            let op_order = (*bm.offset(i as isize)).op_order_;
            (*id).op_order_ = op_order & !BYTE_SIZE_OPERAND_FLAG;
            (*id).type_ = type_;
            (*id).byte_size_operation = (op_order & BYTE_SIZE_OPERAND_FLAG) != 0;
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn SetTableRange(
        this: *mut Self,
        type_: InstructionType,
        start: u8,
        end: u8,
        byte_size: bool,
        mnem: *const i8,
    ) {
        let mut b = start;
        while b <= end {
            let id = (&raw mut (*this).instructions_ as *mut InstructionDesc).offset(b as isize);
            (*id).mnem = mnem;
            (*id).type_ = type_;
            (*id).byte_size_operation = byte_size;
            b = b.wrapping_add(1);
        }
    }

    pub unsafe fn AddJumpConditionalShort(this: *mut Self) {
        let mut b: u8 = 0x70;
        while b <= 0x7F {
            let id = (&raw mut (*this).instructions_ as *mut InstructionDesc).offset(b as isize);
            (*id).mnem = std::ptr::null::<i8>(); // Computed depending on condition code.
            (*id).type_ = JUMP_CONDITIONAL_SHORT_INSTR;
            b = b.wrapping_add(1);
        }
    }
}

pub unsafe fn GetInstructionTable() -> *mut InstructionTable {
    if GetInstructionTable_object_guard.begin() {
        LeakyObject::<InstructionTable, 6144>::base_ctor_233_1b9ab(GetInstructionTable_object.p());
        GetInstructionTable_object_guard.end();
    }
    LeakyObject::<InstructionTable, 6144>::base_get_79fc9(GetInstructionTable_object.p())
}

pub static GetInstructionTable_object: rt::Global<LeakyObject<InstructionTable, 6144>> = rt::Global::zeroed();

pub static GetInstructionTable_object_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static cmov_instructions: rt::Const<[InstructionDesc; 16]> = rt::Const::new([
    InstructionDesc {
        mnem: c"cmovo".as_ptr(),
        type_: TWO_OPERANDS_INSTR,
        op_order_: REG_OPER_OP_ORDER,
        byte_size_operation: false,
    },
    InstructionDesc {
        mnem: c"cmovno".as_ptr(),
        type_: TWO_OPERANDS_INSTR,
        op_order_: REG_OPER_OP_ORDER,
        byte_size_operation: false,
    },
    InstructionDesc {
        mnem: c"cmovc".as_ptr(),
        type_: TWO_OPERANDS_INSTR,
        op_order_: REG_OPER_OP_ORDER,
        byte_size_operation: false,
    },
    InstructionDesc {
        mnem: c"cmovnc".as_ptr(),
        type_: TWO_OPERANDS_INSTR,
        op_order_: REG_OPER_OP_ORDER,
        byte_size_operation: false,
    },
    InstructionDesc {
        mnem: c"cmovz".as_ptr(),
        type_: TWO_OPERANDS_INSTR,
        op_order_: REG_OPER_OP_ORDER,
        byte_size_operation: false,
    },
    InstructionDesc {
        mnem: c"cmovnz".as_ptr(),
        type_: TWO_OPERANDS_INSTR,
        op_order_: REG_OPER_OP_ORDER,
        byte_size_operation: false,
    },
    InstructionDesc {
        mnem: c"cmovna".as_ptr(),
        type_: TWO_OPERANDS_INSTR,
        op_order_: REG_OPER_OP_ORDER,
        byte_size_operation: false,
    },
    InstructionDesc {
        mnem: c"cmova".as_ptr(),
        type_: TWO_OPERANDS_INSTR,
        op_order_: REG_OPER_OP_ORDER,
        byte_size_operation: false,
    },
    InstructionDesc {
        mnem: c"cmovs".as_ptr(),
        type_: TWO_OPERANDS_INSTR,
        op_order_: REG_OPER_OP_ORDER,
        byte_size_operation: false,
    },
    InstructionDesc {
        mnem: c"cmovns".as_ptr(),
        type_: TWO_OPERANDS_INSTR,
        op_order_: REG_OPER_OP_ORDER,
        byte_size_operation: false,
    },
    InstructionDesc {
        mnem: c"cmovpe".as_ptr(),
        type_: TWO_OPERANDS_INSTR,
        op_order_: REG_OPER_OP_ORDER,
        byte_size_operation: false,
    },
    InstructionDesc {
        mnem: c"cmovpo".as_ptr(),
        type_: TWO_OPERANDS_INSTR,
        op_order_: REG_OPER_OP_ORDER,
        byte_size_operation: false,
    },
    InstructionDesc {
        mnem: c"cmovl".as_ptr(),
        type_: TWO_OPERANDS_INSTR,
        op_order_: REG_OPER_OP_ORDER,
        byte_size_operation: false,
    },
    InstructionDesc {
        mnem: c"cmovge".as_ptr(),
        type_: TWO_OPERANDS_INSTR,
        op_order_: REG_OPER_OP_ORDER,
        byte_size_operation: false,
    },
    InstructionDesc {
        mnem: c"cmovle".as_ptr(),
        type_: TWO_OPERANDS_INSTR,
        op_order_: REG_OPER_OP_ORDER,
        byte_size_operation: false,
    },
    InstructionDesc {
        mnem: c"cmovg".as_ptr(),
        type_: TWO_OPERANDS_INSTR,
        op_order_: REG_OPER_OP_ORDER,
        byte_size_operation: false,
    },
]);

pub static cmp_pseudo_op: rt::Const<[*const i8; 16]> = rt::Const::new([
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

pub unsafe fn Imm8(data: *const u8) -> i8 { *(data as *const i8) }

pub unsafe fn Imm8_U(data: *const u8) -> u8 { *data }

pub unsafe fn Imm16(data: *const u8) -> i16 { base_ReadUnalignedValue_usize_28_77a81::<i16>(data as usize) }

pub unsafe fn Imm16_U(data: *const u8) -> u16 { base_ReadUnalignedValue_usize_28_77a81::<u16>(data as usize) }

pub unsafe fn Imm32(data: *const u8) -> i32 { base_ReadUnalignedValue_usize_28_77a81::<i32>(data as usize) }

pub unsafe fn Imm32_U(data: *const u8) -> u32 { base_ReadUnalignedValue_usize_28_77a81::<u32>(data as usize) }

pub unsafe fn Imm64(data: *const u8) -> isize { base_ReadUnalignedValue_usize_28_77a81::<isize>(data as usize) }

/// A new DisassemblerX64 object is created to disassemble each instruction.
/// The object can only disassemble a single instruction.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisassemblerX64 {
    pub converter_: *const NameConverter,
    pub tmp_buffer_: __Cr_array_b7f31<i8, 128>,
    pub tmp_buffer_pos_: u32,
    pub abort_on_unimplemented_: bool,
    /// Prefixes parsed.
    pub rex_: u8,
    /// 0x66 or (without group 3 prefix) 0x0.
    pub operand_size_: u8,
    /// 0xF2, 0xF3, or (without group 1 prefix) 0.
    pub group_1_prefix_: u8,
    /// 0x64 or (without group 2 prefix) 0.
    pub segment_prefix_: u8,
    /// 0x67 or (without group 4 prefix) 0.
    pub address_size_prefix_: u8,
    /// 0xC4 or 0xC5.
    pub vex_byte0_: u8,
    pub vex_byte1_: u8,
    /// only for 3 bytes vex prefix.
    pub vex_byte2_: u8,
    /// 0x62 if EVEX prefix.
    pub evex_byte0_: u8,
    pub evex_byte1_: u8,
    pub evex_byte2_: u8,
    pub evex_byte3_: u8,
    /// 0xD5 if REX2 prefix.
    pub rex2_byte0_: u8,
    pub rex2_byte1_: u8,
    /// Byte size operand override.
    pub byte_size_operand_: bool,
    pub hit_unimplemented_opcode_: bool,
    pub instruction_table_: *const InstructionTable,
}

impl DisassemblerX64 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        converter: *const NameConverter,
        unimplemented_action: Disassembler_UnimplementedOpcodeAction,
    ) {
        (*this).converter_ = converter;
        (*this).tmp_buffer_pos_ = 0;
        (*this).abort_on_unimplemented_ = unimplemented_action == Disassembler::kAbortOnUnimplementedOpcode;
        (*this).rex_ = 0;
        (*this).operand_size_ = 0;
        (*this).group_1_prefix_ = 0;
        (*this).segment_prefix_ = 0;
        (*this).address_size_prefix_ = 0;
        (*this).vex_byte0_ = 0;
        (*this).vex_byte1_ = 0;
        (*this).vex_byte2_ = 0;
        (*this).evex_byte0_ = 0;
        (*this).evex_byte1_ = 0;
        (*this).evex_byte2_ = 0;
        (*this).evex_byte3_ = 0;
        (*this).rex2_byte0_ = 0;
        (*this).rex2_byte1_ = 0;
        (*this).byte_size_operand_ = false;
        (*this).hit_unimplemented_opcode_ = false;
        (*this).instruction_table_ = GetInstructionTable();
        *__Cr_array_b7f31::<i8, 128>::op_index(&raw mut (*this).tmp_buffer_, 0) = 0;
    }

    #[inline]
    pub unsafe fn hit_unimplemented_opcode(this: *const Self) -> bool { (*this).hit_unimplemented_opcode_ }
}

pub type DisassemblerX64_OperandSize = u32;
impl DisassemblerX64 {
    pub const OPERAND_BYTE_SIZE: DisassemblerX64_OperandSize = 0;
    pub const OPERAND_WORD_SIZE: DisassemblerX64_OperandSize = 1;
    pub const OPERAND_DOUBLEWORD_SIZE: DisassemblerX64_OperandSize = 2;
    pub const OPERAND_QUADWORD_SIZE: DisassemblerX64_OperandSize = 3;

    #[inline]
    pub unsafe fn setRex(this: *mut Self, rex: u8) { (*this).rex_ = rex; }

    #[inline]
    pub unsafe fn rex_b(this: *mut Self) -> bool { ((*this).rex_ & 1) != 0 }

    /// Actual number of base register given the low bits and the rex.b state.
    #[inline]
    pub unsafe fn base_reg(this: *const Self, low_bits: i32) -> i32 { low_bits | ((((*this).rex_ & 1) as i32) << 3) }

    #[inline]
    pub unsafe fn rex_x(this: *const Self) -> bool { ((*this).rex_ & 2) != 0 }

    #[inline]
    pub unsafe fn rex_r(this: *const Self) -> bool { ((*this).rex_ & 4) != 0 }

    #[inline]
    pub unsafe fn rex_w(this: *const Self) -> bool { ((*this).rex_ & 8) != 0 }

    #[inline]
    pub unsafe fn vex_w(this: *const Self) -> bool {
        if (*this).vex_byte0_ as i32 == VEX3_PREFIX as i32 { ((*this).vex_byte2_ & 0x80) != 0 } else { false }
    }

    #[inline]
    pub unsafe fn vex_256(this: *const Self) -> bool {
        let checked: u8 =
            if (*this).vex_byte0_ as i32 == VEX3_PREFIX as i32 { (*this).vex_byte2_ } else { (*this).vex_byte1_ };
        (checked & 4) != 0
    }

    #[inline]
    pub unsafe fn vex_none(this: *const Self) -> bool {
        let checked: u8 =
            if (*this).vex_byte0_ as i32 == VEX3_PREFIX as i32 { (*this).vex_byte2_ } else { (*this).vex_byte1_ };
        (checked & 3) == 0
    }

    #[inline]
    pub unsafe fn vex_66(this: *const Self) -> bool {
        let checked: u8 =
            if (*this).vex_byte0_ as i32 == VEX3_PREFIX as i32 { (*this).vex_byte2_ } else { (*this).vex_byte1_ };
        (checked & 3) == 1
    }

    #[inline]
    pub unsafe fn vex_f3(this: *const Self) -> bool {
        let checked: u8 =
            if (*this).vex_byte0_ as i32 == VEX3_PREFIX as i32 { (*this).vex_byte2_ } else { (*this).vex_byte1_ };
        (checked & 3) == 2
    }

    #[inline]
    pub unsafe fn vex_f2(this: *const Self) -> bool {
        let checked: u8 =
            if (*this).vex_byte0_ as i32 == VEX3_PREFIX as i32 { (*this).vex_byte2_ } else { (*this).vex_byte1_ };
        (checked & 3) == 3
    }

    #[inline]
    pub unsafe fn vex_0f(this: *const Self) -> bool {
        if (*this).vex_byte0_ as i32 == VEX2_PREFIX as i32 {
            return true;
        }
        ((*this).vex_byte1_ & 3) == 1
    }

    #[inline]
    pub unsafe fn vex_0f38(this: *const Self) -> bool {
        if (*this).vex_byte0_ as i32 == VEX2_PREFIX as i32 {
            return false;
        }
        ((*this).vex_byte1_ & 3) == 2
    }

    #[inline]
    pub unsafe fn vex_0f3a(this: *const Self) -> bool {
        if (*this).vex_byte0_ as i32 == VEX2_PREFIX as i32 {
            return false;
        }
        ((*this).vex_byte1_ & 3) == 3
    }

    #[inline]
    pub unsafe fn vex_vreg(this: *const Self) -> i32 {
        let checked: u8 =
            if (*this).vex_byte0_ as i32 == VEX3_PREFIX as i32 { (*this).vex_byte2_ } else { (*this).vex_byte1_ };
        !(checked as i32 >> 3) & 0xF
    }

    /// EVEX helpers.
    #[inline]
    pub unsafe fn is_evex(this: *const Self) -> bool { (*this).evex_byte0_ as i32 == EVEX_PREFIX as i32 }

    #[inline]
    pub unsafe fn evex_map1(this: *const Self) -> bool { ((*this).evex_byte1_ & 7) == 1 }

    #[inline]
    pub unsafe fn evex_map2(this: *const Self) -> bool { ((*this).evex_byte1_ & 7) == 2 }

    #[inline]
    pub unsafe fn evex_map3(this: *const Self) -> bool { ((*this).evex_byte1_ & 7) == 3 }

    #[inline]
    pub unsafe fn evex_map4(this: *const Self) -> bool { ((*this).evex_byte1_ & 7) == 4 }

    #[inline]
    pub unsafe fn evex_map5(this: *const Self) -> bool { ((*this).evex_byte1_ & 7) == 5 }

    #[inline]
    pub unsafe fn evex_map6(this: *const Self) -> bool { ((*this).evex_byte1_ & 7) == 6 }

    #[inline]
    pub unsafe fn evex_w(this: *const Self) -> bool { ((*this).evex_byte2_ & 0x80) != 0 }

    #[inline]
    pub unsafe fn evex_pp(this: *const Self) -> i32 { ((*this).evex_byte2_ & 3) as i32 }

    #[inline]
    pub unsafe fn evex_pp_none(this: *const Self) -> bool { Self::evex_pp(this) == 0 }

    #[inline]
    pub unsafe fn evex_pp_66(this: *const Self) -> bool { Self::evex_pp(this) == 1 }

    #[inline]
    pub unsafe fn evex_pp_f3(this: *const Self) -> bool { Self::evex_pp(this) == 2 }

    #[inline]
    pub unsafe fn evex_pp_f2(this: *const Self) -> bool { Self::evex_pp(this) == 3 }

    #[inline]
    pub unsafe fn evex_vvvv(this: *const Self) -> i32 { (!((*this).evex_byte2_ as i32) >> 3) & 0xF }

    /// Vector length in bytes decoded from EVEX.L'L (evex_byte3 bits 6:5):
    /// 0b00 = 16 (xmm), 0b01 = 32 (ymm), 0b10 = 64 (zmm). 0b11 is reserved (when
    /// EVEX.b selects embedded rounding the whole L'L field instead encodes the
    /// rounding mode); embedded rounding is not decoded here, so fall back to
    /// 128-bit for the reserved value.
    #[inline]
    pub unsafe fn evex_vector_length(this: *const Self) -> i32 {
        match ((*this).evex_byte3_ as i32 >> 5) & 3 {
            1 => 32,
            2 => 64,
            _ => {
                // 0b00, and the reserved 0b11 fallback.
                16
            }
        }
    }

    #[inline]
    pub unsafe fn evex_nd(this: *const Self) -> bool { ((*this).evex_byte3_ & 0x10) != 0 }

    #[inline]
    pub unsafe fn evex_scc(this: *const Self) -> i32 { ((*this).evex_byte3_ & 0x0F) as i32 }

    #[inline]
    pub unsafe fn evex_v4(this: *const Self) -> i32 { if ((*this).evex_byte3_ & 8) != 0 { 0 } else { 16 } }

    #[inline]
    pub unsafe fn evex_ndd_reg(this: *const Self) -> i32 { Self::evex_vvvv(this) | Self::evex_v4(this) }

    #[inline]
    pub unsafe fn evex_aaa(this: *const Self) -> i32 { ((*this).evex_byte3_ & 7) as i32 }

    /// true: zeroing ({z}); false: merging.
    #[inline]
    pub unsafe fn evex_z(this: *const Self) -> bool { ((*this).evex_byte3_ & 0x80) != 0 }

    #[inline]
    pub unsafe fn evex_reg(this: *const Self, modrm_regop: i32) -> i32 {
        let r3: i32 = if ((*this).evex_byte1_ & 0x80) != 0 { 0 } else { 8 };
        let r4: i32 = if ((*this).evex_byte1_ & 0x10) != 0 { 0 } else { 16 };
        (modrm_regop & 7) | r3 | r4
    }

    /// ModRM.rm register number for an APX legacy-integer (map 4) instruction:
    /// the high bits are EVEX.B3 (byte1 bit 5) and EVEX.B4 (byte1 bit 3). This is
    /// the GPR convention; AVX10/AVX-512 vector operands instead extend rm with
    /// EVEX.X (byte1 bit 6) and are decoded by get_modrm.
    #[inline]
    pub unsafe fn evex_rm_gpr(this: *const Self, modrm_rm: i32) -> i32 {
        let b3: i32 = if ((*this).evex_byte1_ & 0x20) != 0 { 0 } else { 8 };
        let b4: i32 = if ((*this).evex_byte1_ & 8) != 0 { 16 } else { 0 };
        (modrm_rm & 7) | b3 | b4
    }

    #[inline]
    pub unsafe fn evex_operand_size(this: *mut Self) -> DisassemblerX64_OperandSize {
        if Self::evex_pp_66(this) {
            return Self::OPERAND_WORD_SIZE;
        }
        if Self::evex_w(this) {
            return Self::OPERAND_QUADWORD_SIZE;
        }
        Self::OPERAND_DOUBLEWORD_SIZE
    }

    #[inline]
    pub unsafe fn evex_operand_size_code(this: *mut Self) -> i8 {
        *c"bwlq".as_ptr().offset(Self::evex_operand_size(this) as isize)
    }

    /// REX2 helpers.
    #[inline]
    pub unsafe fn is_rex2(this: *mut Self) -> bool { (*this).rex2_byte0_ as i32 == REX2_PREFIX as i32 }

    #[inline]
    pub unsafe fn rex2_m(this: *mut Self) -> bool { ((*this).rex2_byte1_ & 0x80) != 0 }

    #[inline]
    pub unsafe fn rex2_w(this: *mut Self) -> bool { ((*this).rex2_byte1_ & 8) != 0 }

    #[inline]
    pub unsafe fn rex2_base_reg(this: *mut Self, low_bits: i32) -> i32 {
        let b: i32 = if ((*this).rex2_byte1_ & 1) != 0 { 8 } else { 0 };
        let b4: i32 = if ((*this).rex2_byte1_ & 0x10) != 0 { 16 } else { 0 };
        low_bits | b | b4
    }

    /// Prefix/opcode-map/register accessors shared by VEX- and EVEX-encoded AVX
    /// instructions, so AVXVectorInstruction can dispatch on both. For VEX these
    /// forward to the vex_* helpers; for EVEX to the evex_* helpers.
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
    pub unsafe fn operand_size(this: *mut Self) -> DisassemblerX64_OperandSize {
        if (*this).byte_size_operand_ {
            return Self::OPERAND_BYTE_SIZE;
        }
        if Self::rex_w(this) {
            return Self::OPERAND_QUADWORD_SIZE;
        }
        if (*this).operand_size_ != 0 {
            return Self::OPERAND_WORD_SIZE;
        }
        Self::OPERAND_DOUBLEWORD_SIZE
    }

    #[inline]
    pub unsafe fn operand_size_code(this: *mut Self) -> i8 {
        *c"bwlq".as_ptr().offset(Self::operand_size(this) as isize)
    }

    #[inline]
    pub unsafe fn NameOfCPURegister(this: *const Self, reg: i32) -> *const i8 {
        NameConverter::NameOfCPURegister((*this).converter_, reg)
    }

    #[inline]
    pub unsafe fn NameOfByteCPURegister(this: *const Self, reg: i32) -> *const i8 {
        NameConverter::NameOfByteCPURegister((*this).converter_, reg)
    }

    #[inline]
    pub unsafe fn NameOfXMMRegister(this: *const Self, reg: i32) -> *const i8 {
        NameConverter::NameOfXMMRegister((*this).converter_, reg)
    }

    #[inline]
    pub unsafe fn NameOfAVXRegister(this: *const Self, reg: i32) -> *const i8 {
        // EVEX carries the full vector length (xmm/ymm/zmm) in EVEX.L'L; VEX only
        // distinguishes 128/256-bit.
        if Self::is_evex(this) {
            match Self::evex_vector_length(this) {
                32 => return NameOfYMMRegister(reg),
                64 => return NameOfZMMRegister(reg),
                _ => return NameConverter::NameOfXMMRegister((*this).converter_, reg),
            }
        }
        if Self::vex_256(this) {
            NameOfYMMRegister(reg)
        } else {
            NameConverter::NameOfXMMRegister((*this).converter_, reg)
        }
    }

    #[inline]
    pub unsafe fn NameOfKRegister(this: *const Self, reg: i32) -> *const i8 {
        *(DisassemblerX64_NameOfKRegister_k_regs.p() as *mut *const i8).offset(reg as isize)
    }
}

pub static DisassemblerX64_NameOfKRegister_k_regs: rt::Global<[*const i8; 8]> = rt::Global::new([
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
    pub unsafe fn EVEXMasking(this: *const Self) -> *const i8 {
        if !Self::is_evex(this) || Self::evex_aaa(this) == 0 {
            return rt::EMPTY.as_ptr();
        }
        *((DisassemblerX64_EVEXMasking_kMasking.p() as *const [*const i8; 8]).offset(if Self::evex_z(this) {
            1i32
        } else {
            0i32
        } as isize) as *const *const i8)
            .offset(Self::evex_aaa(this) as isize)
    }
}

pub static DisassemblerX64_EVEXMasking_kMasking: rt::Const<[[*const i8; 8]; 2]> = rt::Const::new([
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
    pub unsafe fn NameOfAddress(this: *const Self, addr: *mut u8) -> *const i8 {
        NameConverter::NameOfAddress((*this).converter_, addr)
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
            // APXInstruction, so it keeps the plain rex_r/rex_b decode.
            *regop |= if ((*this).evex_byte1_ & 0x10) != 0 { 0 } else { 16 }; // EVEX.R'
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
    pub unsafe fn UnimplementedInstruction(this: *mut Self) {
        (*this).hit_unimplemented_opcode_ = true;
        if (*this).abort_on_unimplemented_ {
            rt::fatal!(V8_Fatal, c"'Unimplemented Instruction'");
        } else {
            Self::AppendToBuffer(this, c"'Unimplemented Instruction'".as_ptr(), rt::va!());
        }
    }

    pub unsafe fn AppendToBuffer(this: *mut Self, format: *const i8, va_: rt::Varargs) {
        let buf =
            base_VectorOf_T_256_59981::<i8, 128>(&raw mut (*this).tmp_buffer_).op_add((*this).tmp_buffer_pos_ as usize);
        let mut args = rt::room!([__va_list_tag; 1]);
        rt::va_start(&raw mut args as *mut rt::VaList, va_);
        let result =
            VSNPrintF(<__Cr_span_af3c9<i8>>::__Cr_new_T_465_20c53(buf), format, &raw mut args as *mut __va_list_tag);
        (*this).tmp_buffer_pos_ = (*this).tmp_buffer_pos_.wrapping_add(result as u32);
    }

    pub unsafe fn TryAppendRootRelativeName(this: *mut Self, offset: i32) {
        let maybe_name: *const i8 = NameConverter::RootRelativeName((*this).converter_, offset);
        if !maybe_name.is_null() {
            Self::AppendToBuffer(this, c" (%s)".as_ptr(), rt::va!(maybe_name));
        }
    }

    pub unsafe fn PrintRightOperandHelper(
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
            rt::MemberFn::new(Self::NameOfCPURegister as unsafe fn(*const Self, i32) -> *const i8)
        };
        match mod_ {
            0 => {
                if (rm & 7) == 5 {
                    Self::AppendToBuffer(this, c"[rip+0x%x]".as_ptr(), rt::va!(Imm32(modrmp.add(1))));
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
                        Self::AppendToBuffer(this, c"[%s]".as_ptr(), rt::va!(Self::NameOfCPURegister(this, base)));
                        2
                    } else if base == 5 {
                        // base == rbp means no base register (when mod == 0).
                        let disp = Imm32(modrmp.add(2));
                        Self::AppendToBuffer(
                            this,
                            c"[%s*%d%s0x%x]".as_ptr(),
                            rt::va!(
                                Self::NameOfCPURegister(this, index),
                                1i32.wrapping_shl(scale as u32),
                                if disp < 0 { c"-".as_ptr() as *const [i8; 2] } else { c"+".as_ptr() as *const [i8; 2] }
                                    as *const i8,
                                if disp < 0 { disp.wrapping_neg() } else { disp }
                            ),
                        );
                        6
                    } else if index != 4 && base != 5 {
                        // [base+index*scale]
                        Self::AppendToBuffer(
                            this,
                            c"[%s+%s*%d]".as_ptr(),
                            rt::va!(
                                Self::NameOfCPURegister(this, base),
                                Self::NameOfCPURegister(this, index),
                                1i32.wrapping_shl(scale as u32)
                            ),
                        );
                        2
                    } else {
                        Self::UnimplementedInstruction(this);
                        1
                    }
                } else {
                    Self::AppendToBuffer(this, c"[%s]".as_ptr(), rt::va!(Self::NameOfCPURegister(this, rm)));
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
                    let disp: i32 = if mod_ == 2 {
                        Imm32(modrmp.add(2))
                    } else {
                        (Imm8(modrmp.add(2)) as i32).wrapping_mul(cd8_scale as i32)
                    };
                    // times_1
                    if index == 4 && (base & 7) == 4 && scale == 0 {
                        Self::AppendToBuffer(
                            this,
                            c"[%s%s0x%x]".as_ptr(),
                            rt::va!(
                                Self::NameOfCPURegister(this, base),
                                if disp < 0 { c"-".as_ptr() as *const [i8; 2] } else { c"+".as_ptr() as *const [i8; 2] }
                                    as *const i8,
                                if disp < 0 { disp.wrapping_neg() } else { disp }
                            ),
                        );
                    } else {
                        Self::AppendToBuffer(
                            this,
                            c"[%s+%s*%d%s0x%x]".as_ptr(),
                            rt::va!(
                                Self::NameOfCPURegister(this, base),
                                Self::NameOfCPURegister(this, index),
                                1i32.wrapping_shl(scale as u32),
                                if disp < 0 { c"-".as_ptr() as *const [i8; 2] } else { c"+".as_ptr() as *const [i8; 2] }
                                    as *const i8,
                                if disp < 0 { disp.wrapping_neg() } else { disp }
                            ),
                        );
                    }
                    if mod_ == 2 { 6 } else { 3 }
                } else {
                    // No sib.
                    let disp: i32 = if mod_ == 2 {
                        Imm32(modrmp.add(1))
                    } else {
                        (Imm8(modrmp.add(1)) as i32).wrapping_mul(cd8_scale as i32)
                    };
                    Self::AppendToBuffer(
                        this,
                        c"[%s%s0x%x]".as_ptr(),
                        rt::va!(
                            Self::NameOfCPURegister(this, rm),
                            if disp < 0 { c"-".as_ptr() as *const [i8; 2] } else { c"+".as_ptr() as *const [i8; 2] }
                                as *const i8,
                            if disp < 0 { disp.wrapping_neg() } else { disp }
                        ),
                    );
                    if rm == kRootRegister.base.code() as i32 {
                        // For root-relative accesses, try to append a description.
                        Self::TryAppendRootRelativeName(this, disp);
                    }
                    if mod_ == 2 { 5 } else { 2 }
                }
            }
            3 => {
                Self::AppendToBuffer(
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
                Self::UnimplementedInstruction(this);
                1
            }
        }
    }

    pub unsafe fn PrintImmediate(this: *mut Self, data: *mut u8, size: DisassemblerX64_OperandSize) -> i32 {
        let value: isize;
        let count: i32;
        match size {
            Self::OPERAND_BYTE_SIZE => {
                value = *data as isize;
                count = 1;
            }
            Self::OPERAND_WORD_SIZE => {
                value = Imm16(data) as isize;
                count = 2;
            }
            Self::OPERAND_DOUBLEWORD_SIZE => {
                value = Imm32_U(data) as isize;
                count = 4;
            }
            Self::OPERAND_QUADWORD_SIZE => {
                value = Imm32(data) as isize;
                count = 4;
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
        Self::AppendToBuffer(this, c"%lx".as_ptr(), rt::va!(value));
        count
    }

    pub unsafe fn PrintRightOperand(this: *mut Self, modrmp: *mut u8) -> i32 {
        Self::PrintRightOperandHelper(
            this,
            modrmp,
            rt::MemberFn::new(Self::NameOfCPURegister as unsafe fn(*const Self, i32) -> *const i8),
            1,
        )
    }

    pub unsafe fn PrintRightByteOperand(this: *mut Self, modrmp: *mut u8) -> i32 {
        Self::PrintRightOperandHelper(
            this,
            modrmp,
            rt::MemberFn::new(Self::NameOfByteCPURegister as unsafe fn(*const Self, i32) -> *const i8),
            1,
        )
    }

    pub unsafe fn PrintRightXMMOperand(this: *mut Self, modrmp: *mut u8) -> i32 {
        Self::PrintRightOperandHelper(
            this,
            modrmp,
            rt::MemberFn::new(Self::NameOfXMMRegister as unsafe fn(*const Self, i32) -> *const i8),
            1,
        )
    }

    pub unsafe fn PrintRightAVXOperand(this: *mut Self, modrmp: *mut u8) -> i32 {
        Self::PrintRightOperandHelper(
            this,
            modrmp,
            rt::MemberFn::new(Self::NameOfAVXRegister as unsafe fn(*const Self, i32) -> *const i8),
            1,
        )
    }

    /// Prints the ModR/M "right" operand of an EVEX-encoded (AVX10/AVX-512) vector
    /// instruction. Register-direct operands use the 5-bit register number
    /// {EVEX.X:EVEX.B:ModRM.rm} (rex_x/rex_b are synthesized from the EVEX prefix by
    /// the caller); memory operands are printed with disp8*N compressed-displacement
    /// scaling selected by |tuple_type|.
    pub unsafe fn PrintRightEVEXOperand(
        this: *mut Self,
        modrmp: *mut u8,
        tuple_type: Assembler_TupleType,
        mapping: rt::MemberFn,
    ) -> i32 {
        let cd8_scale = Assembler::TupleTypeToN(
            tuple_type,
            if Self::evex_w(this) { Assembler::kW1 } else { Assembler::kW0 },
            Self::evex_vector_length(this),
        );
        Self::PrintRightOperandHelper(this, modrmp, mapping, cd8_scale)
    }

    /// Returns number of bytes used including the current *data.
    /// Writes instruction's mnemonic, left and right operands to 'tmp_buffer_'.
    pub unsafe fn PrintOperands(this: *mut Self, mnem: *const i8, op_order: OperandType, data: *mut u8) -> i32 {
        let modrm = *data;
        let mut mod_: i32 = 0;
        let mut regop: i32 = 0;
        let mut rm: i32 = 0;
        Self::get_modrm(this, modrm, &raw mut mod_, &raw mut regop, &raw mut rm);
        let register_name: *const i8 = if (*this).byte_size_operand_ {
            Self::NameOfByteCPURegister(this, regop)
        } else {
            Self::NameOfCPURegister(this, regop)
        };
        let advance: i32;
        match op_order {
            REG_OPER_OP_ORDER => {
                Self::AppendToBuffer(
                    this,
                    c"%s%c %s,".as_ptr(),
                    rt::va!(mnem, Self::operand_size_code(this) as i32, register_name),
                );
                advance = if (*this).byte_size_operand_ {
                    Self::PrintRightByteOperand(this, data)
                } else {
                    Self::PrintRightOperand(this, data)
                };
            }
            OPER_REG_OP_ORDER => {
                Self::AppendToBuffer(this, c"%s%c ".as_ptr(), rt::va!(mnem, Self::operand_size_code(this) as i32));
                advance = if (*this).byte_size_operand_ {
                    Self::PrintRightByteOperand(this, data)
                } else {
                    Self::PrintRightOperand(this, data)
                };
                Self::AppendToBuffer(this, c",%s".as_ptr(), rt::va!(register_name));
            }
            XMMREG_XMMOPER_OP_ORDER => {
                Self::AppendToBuffer(this, c"%s %s,".as_ptr(), rt::va!(mnem, Self::NameOfXMMRegister(this, regop)));
                advance = Self::PrintRightXMMOperand(this, data);
            }
            XMMOPER_XMMREG_OP_ORDER => {
                Self::AppendToBuffer(this, c"%s ".as_ptr(), rt::va!(mnem));
                advance = Self::PrintRightXMMOperand(this, data);
                Self::AppendToBuffer(this, c",%s".as_ptr(), rt::va!(Self::NameOfXMMRegister(this, regop)));
            }
            OPER_XMMREG_OP_ORDER => {
                Self::AppendToBuffer(this, c"%s ".as_ptr(), rt::va!(mnem));
                advance = Self::PrintRightOperand(this, data);
                Self::AppendToBuffer(this, c",%s".as_ptr(), rt::va!(Self::NameOfXMMRegister(this, regop)));
            }
            XMMREG_OPER_OP_ORDER => {
                Self::AppendToBuffer(this, c"%s %s,".as_ptr(), rt::va!(mnem, Self::NameOfXMMRegister(this, regop)));
                advance = Self::PrintRightOperand(this, data);
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
        advance
    }

    /// Returns number of bytes used by machine instruction, including *data byte.
    /// Writes immediate instructions to 'tmp_buffer_'.
    pub unsafe fn PrintImmediateOp(this: *mut Self, data: *mut u8) -> i32 {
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
                Self::UnimplementedInstruction(this);
            }
        }
        Self::AppendToBuffer(this, c"%s%c ".as_ptr(), rt::va!(mnem, Self::operand_size_code(this) as i32));
        let mut count: i32 = if (*this).byte_size_operand_ {
            Self::PrintRightByteOperand(this, data.add(1))
        } else {
            Self::PrintRightOperand(this, data.add(1))
        };
        Self::AppendToBuffer(this, c",0x".as_ptr(), rt::va!());
        let immediate_size: DisassemblerX64_OperandSize =
            if byte_size_immediate { Self::OPERAND_BYTE_SIZE } else { Self::operand_size(this) };
        count = count.wrapping_add(Self::PrintImmediate(this, data.add(1).offset(count as isize), immediate_size));
        1i32.wrapping_add(count)
    }

    /// Returns number of bytes used, including *data.
    pub unsafe fn F6F7Instruction(this: *mut Self, data: *mut u8) -> i32 {
        let modrm = *data.add(1);
        let mut mod_: i32 = 0;
        let mut regop: i32 = 0;
        let mut rm: i32 = 0;
        Self::get_modrm(this, modrm, &raw mut mod_, &raw mut regop, &raw mut rm);
        if regop != 0 {
            let mut mnem: *const i8 = std::ptr::null::<i8>();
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
                    Self::UnimplementedInstruction(this);
                }
            }
            if mod_ == 3 {
                Self::AppendToBuffer(
                    this,
                    c"%s%c %s".as_ptr(),
                    rt::va!(mnem, Self::operand_size_code(this) as i32, Self::NameOfCPURegister(this, rm)),
                );
                2
            } else {
                Self::AppendToBuffer(this, c"%s%c ".as_ptr(), rt::va!(mnem, Self::operand_size_code(this) as i32));
                let mut count = Self::PrintRightOperand(this, data.add(1)); // Use name of 64-bit register.
                1i32.wrapping_add(count)
            }
        } else if regop == 0 {
            Self::AppendToBuffer(this, c"test%c ".as_ptr(), rt::va!(Self::operand_size_code(this) as i32));
            let mut count = Self::PrintRightOperand(this, data.add(1)); // Use name of 64-bit register.
            Self::AppendToBuffer(this, c",0x".as_ptr(), rt::va!());
            count = count.wrapping_add(Self::PrintImmediate(
                this,
                data.add(1).offset(count as isize),
                Self::operand_size(this),
            ));
            1i32.wrapping_add(count)
        } else {
            Self::UnimplementedInstruction(this);
            2
        }
    }

    pub unsafe fn ShiftInstruction(this: *mut Self, data: *mut u8) -> i32 {
        let op = *data & !1;
        let mut count: i32 = 1;
        if op != 0xD0 && op != 0xD2 && op != 0xC0 {
            Self::UnimplementedInstruction(this);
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
                Self::UnimplementedInstruction(this);
                return count.wrapping_add(1);
            }
        };
        Self::AppendToBuffer(this, c"%s%c ".as_ptr(), rt::va!(mnem, Self::operand_size_code(this) as i32));
        count = count.wrapping_add(Self::PrintRightOperand(this, data.offset(count as isize)));
        if op == 0xD2 {
            Self::AppendToBuffer(this, c",cl".as_ptr(), rt::va!());
        } else {
            let imm8: i32;
            if op == 0xD0 {
                imm8 = 1;
            } else {
                imm8 = *data.offset(count as isize) as i32;
                count = count.wrapping_add(1);
            }
            Self::AppendToBuffer(this, c",%d".as_ptr(), rt::va!(imm8));
        }
        count
    }

    /// Returns number of bytes used, including *data.
    pub unsafe fn JumpShort(this: *mut Self, data: *mut u8) -> i32 {
        let b = *data.add(1);
        let dest = data.offset(b as i8 as isize).add(2);
        Self::AppendToBuffer(this, c"jmp %s".as_ptr(), rt::va!(Self::NameOfAddress(this, dest)));
        2
    }

    /// Returns number of bytes used, including *data.
    pub unsafe fn JumpConditional(this: *mut Self, data: *mut u8) -> i32 {
        let cond = *data.add(1) & 0x0F;
        let dest = data.offset(Imm32(data.add(2)) as isize).add(6);
        let mnem = *(conditional_code_suffix.p() as *const *const i8).offset(cond as isize);
        Self::AppendToBuffer(this, c"j%s %s".as_ptr(), rt::va!(mnem, Self::NameOfAddress(this, dest)));
        // includes 0x0F
        6
    }

    /// Returns number of bytes used, including *data.
    pub unsafe fn JumpConditionalShort(this: *mut Self, data: *mut u8) -> i32 {
        let cond = *data & 0x0F;
        let b = *data.add(1);
        let dest = data.offset(b as i8 as isize).add(2);
        let mnem = *(conditional_code_suffix.p() as *const *const i8).offset(cond as isize);
        Self::AppendToBuffer(this, c"j%s %s".as_ptr(), rt::va!(mnem, Self::NameOfAddress(this, dest)));
        2
    }

    /// Returns number of bytes used, including *data.
    pub unsafe fn SetCC(this: *mut Self, data: *mut u8) -> i32 {
        let cond = *data.add(1) & 0x0F;
        let mnem = *(conditional_code_suffix.p() as *const *const i8).offset(cond as isize);
        Self::AppendToBuffer(this, c"set%s%c ".as_ptr(), rt::va!(mnem, Self::operand_size_code(this) as i32));
        Self::PrintRightByteOperand(this, data.add(2));
        // includes 0x0F
        3
    }
}

pub static sf_str: rt::Global<[*const i8; 4]> =
    rt::Global::new([rt::EMPTY.as_ptr(), c"rl".as_ptr(), c"ra".as_ptr(), c"ll".as_ptr()]);

impl DisassemblerX64 {
    /// TODO(v8:536954139): Audit shared VEX/EVEX opcode cases below. Cases using
    /// PrintRightOperand or PrintRightAVXOperand may require PrintRightEVEXOperand
    /// to correctly decode EVEX memory instructions.
    pub unsafe fn AVXVectorInstruction(this: *mut Self, data: *mut u8) -> i32 {
        let opcode = *data;
        let mut current = data.add(1);
        if Self::is_evex(this) {
            // Synthesize rex_ from the EVEX prefix (rex.r = ~EVEX.R, rex.x = ~EVEX.X,
            // rex.b = ~EVEX.B, rex.w = EVEX.W) so PrintRight{,EVEX}Operand decode
            // extended base/index and register operands.
            let mut synth_rex: u8 = 0x40;
            if ((*this).evex_byte1_ & 0x80) == 0 {
                synth_rex |= 4;
            }
            if ((*this).evex_byte1_ & 0x40) == 0 {
                synth_rex |= 2;
            }
            if ((*this).evex_byte1_ & 0x20) == 0 {
                synth_rex |= 1;
            }
            if Self::evex_w(this) {
                synth_rex |= 8;
            }
            Self::setRex(this, synth_rex);
        }
        let is_round = Self::is_evex(this) && Self::evex_map3(this) && Self::evex_pp_none(this) && opcode == 8;
        if Self::is_evex(this) && (Self::evex_map5(this) || Self::evex_map6(this) || is_round) {
            // Decode only the unmasked, non-broadcast XMM/YMM FP16 forms we emit.
            // Require EVEX.z, L', b and aaa to be zero; L and V' may be set.
            let mut mnemonic: *const i8 = std::ptr::null::<i8>();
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
                && ((*this).evex_byte3_ & 0xd7) == 0
                && (!is_unary || Self::get_vreg(this) == 0)
            {
                let mut mod_: i32 = 0;
                let mut regop: i32 = 0;
                let mut rm: i32 = 0;
                Self::get_modrm(this, *current, &raw mut mod_, &raw mut regop, &raw mut rm);
                Self::AppendToBuffer(this, c"%s %s,".as_ptr(), rt::va!(mnemonic, Self::NameOfAVXRegister(this, regop)));
                if !is_unary {
                    Self::AppendToBuffer(
                        this,
                        c"%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, Self::get_vreg(this))),
                    );
                }
                current = current.offset(Self::PrintRightEVEXOperand(
                    this,
                    current,
                    Assembler::kFull,
                    rt::MemberFn::new(Self::NameOfAVXRegister as unsafe fn(*const Self, i32) -> *const i8),
                ) as isize);
                if is_round {
                    Self::AppendToBuffer(this, c",0x%x".as_ptr(), rt::va!(*current as i32));
                    current = current.add(1);
                }
            } else {
                Self::UnimplementedInstruction(this);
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
                    Self::AppendToBuffer(
                        this,
                        c"vcvtph2ps %s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop)),
                    );
                    current = current.offset(Self::PrintRightXMMOperand(this, current) as isize);
                }
                24 => {
                    Self::AppendToBuffer(
                        this,
                        c"vbroadcastss %s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop)),
                    );
                    current = current.offset(Self::PrintRightXMMOperand(this, current) as isize);
                }
                25 => {
                    Self::AppendToBuffer(
                        this,
                        c"vbroadcastsd %s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop)),
                    );
                    current = current.offset(Self::PrintRightXMMOperand(this, current) as isize);
                }
                31 => {
                    if Self::is_evex(this) && Self::evex_w(this) {
                        Self::AppendToBuffer(
                            this,
                            c"vpabsq %s,".as_ptr(),
                            rt::va!(Self::NameOfAVXRegister(this, regop)),
                        );
                        current = current.offset(Self::PrintRightEVEXOperand(
                            this,
                            current,
                            Assembler::kFull,
                            rt::MemberFn::new(Self::NameOfAVXRegister as unsafe fn(*const Self, i32) -> *const i8),
                        ) as isize);
                    } else {
                        Self::UnimplementedInstruction(this);
                    }
                }
                84 => {
                    if Self::is_evex(this) && !Self::evex_w(this) {
                        Self::AppendToBuffer(
                            this,
                            c"vpopcntb %s,".as_ptr(),
                            rt::va!(Self::NameOfAVXRegister(this, regop)),
                        );
                        current = current.offset(Self::PrintRightEVEXOperand(
                            this,
                            current,
                            Assembler::kFullMem,
                            rt::MemberFn::new(Self::NameOfAVXRegister as unsafe fn(*const Self, i32) -> *const i8),
                        ) as isize);
                    } else {
                        Self::UnimplementedInstruction(this);
                    }
                }
                247 => {
                    Self::AppendToBuffer(
                        this,
                        c"shlx%c %s,".as_ptr(),
                        rt::va!(Self::operand_size_code(this) as i32, Self::NameOfCPURegister(this, regop)),
                    );
                    current = current.offset(Self::PrintRightOperand(this, current) as isize);
                    Self::AppendToBuffer(this, c",%s".as_ptr(), rt::va!(Self::NameOfCPURegister(this, vvvv)));
                }
                80 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpdpbusd %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                0 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpshufb %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                1 => {
                    Self::AppendToBuffer(
                        this,
                        c"vphaddw %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                2 => {
                    Self::AppendToBuffer(
                        this,
                        c"vphaddd %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                4 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpmaddubsw %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                8 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpsignb %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                9 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpsignw %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                10 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpsignd %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                11 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpmulhrsw %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                40 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpmuldq %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                41 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpcmpeqq %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                43 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpackusdw %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                56 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpminsb %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                57 => {
                    if Self::is_evex(this) && Self::evex_w(this) {
                        Self::AppendToBuffer(
                            this,
                            c"vpminsq %s,%s,".as_ptr(),
                            rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                        );
                        current = current.offset(Self::PrintRightEVEXOperand(
                            this,
                            current,
                            Assembler::kFull,
                            rt::MemberFn::new(Self::NameOfAVXRegister as unsafe fn(*const Self, i32) -> *const i8),
                        ) as isize);
                    } else {
                        Self::AppendToBuffer(
                            this,
                            c"vpminsd %s,%s,".as_ptr(),
                            rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                        );
                        current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                    }
                }
                58 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpminuw %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                59 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpminud %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                60 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpmaxsb %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                61 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpmaxsd %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                62 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpmaxuw %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                63 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpmaxud %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                64 => {
                    if Self::is_evex(this) && Self::evex_w(this) {
                        Self::AppendToBuffer(
                            this,
                            c"vpmullq %s,%s,".as_ptr(),
                            rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                        );
                        current = current.offset(Self::PrintRightEVEXOperand(
                            this,
                            current,
                            Assembler::kFull,
                            rt::MemberFn::new(Self::NameOfAVXRegister as unsafe fn(*const Self, i32) -> *const i8),
                        ) as isize);
                    } else {
                        Self::AppendToBuffer(
                            this,
                            c"vpmulld %s,%s,".as_ptr(),
                            rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                        );
                        current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                    }
                }
                55 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpcmpgtq %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                28 => {
                    Self::AppendToBuffer(this, c"vpabsb %s,".as_ptr(), rt::va!(Self::NameOfAVXRegister(this, regop)));
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                29 => {
                    Self::AppendToBuffer(this, c"vpabsw %s,".as_ptr(), rt::va!(Self::NameOfAVXRegister(this, regop)));
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                30 => {
                    Self::AppendToBuffer(this, c"vpabsd %s,".as_ptr(), rt::va!(Self::NameOfAVXRegister(this, regop)));
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                23 => {
                    Self::AppendToBuffer(this, c"vptest %s,".as_ptr(), rt::va!(Self::NameOfAVXRegister(this, regop)));
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                32 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpmovsxbw %s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                35 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpmovsxwd %s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                37 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpmovsxdq %s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                48 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpmovzxbw %s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                49 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpmovzxbd %s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                51 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpmovzxwd %s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                53 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpmovzxdq %s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                120 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpbroadcastb %s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop)),
                    );
                    current = current.offset(Self::PrintRightXMMOperand(this, current) as isize);
                }
                121 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpbroadcastw %s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop)),
                    );
                    current = current.offset(Self::PrintRightXMMOperand(this, current) as isize);
                }
                88 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpbroadcastd %s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop)),
                    );
                    current = current.offset(Self::PrintRightXMMOperand(this, current) as isize);
                }
                89 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpbroadcastq %s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop)),
                    );
                    current = current.offset(Self::PrintRightXMMOperand(this, current) as isize);
                }
                _ => {
                    // Handle all the fma instructions here in the default branch since they
                    // have the same opcodes but differ by rex_w.
                    if Self::rex_w(this) {
                        match opcode {
                            153 => {
                                Self::AppendToBuffer(
                                    this,
                                    c"vfmadd132sd %s,%s,".as_ptr(),
                                    rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                                );
                                current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                            }
                            169 => {
                                Self::AppendToBuffer(
                                    this,
                                    c"vfmadd213sd %s,%s,".as_ptr(),
                                    rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                                );
                                current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                            }
                            185 => {
                                Self::AppendToBuffer(
                                    this,
                                    c"vfmadd231sd %s,%s,".as_ptr(),
                                    rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                                );
                                current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                            }
                            155 => {
                                Self::AppendToBuffer(
                                    this,
                                    c"vfmsub132sd %s,%s,".as_ptr(),
                                    rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                                );
                                current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                            }
                            171 => {
                                Self::AppendToBuffer(
                                    this,
                                    c"vfmsub213sd %s,%s,".as_ptr(),
                                    rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                                );
                                current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                            }
                            187 => {
                                Self::AppendToBuffer(
                                    this,
                                    c"vfmsub231sd %s,%s,".as_ptr(),
                                    rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                                );
                                current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                            }
                            157 => {
                                Self::AppendToBuffer(
                                    this,
                                    c"vfnmadd132sd %s,%s,".as_ptr(),
                                    rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                                );
                                current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                            }
                            173 => {
                                Self::AppendToBuffer(
                                    this,
                                    c"vfnmadd213sd %s,%s,".as_ptr(),
                                    rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                                );
                                current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                            }
                            189 => {
                                Self::AppendToBuffer(
                                    this,
                                    c"vfnmadd231sd %s,%s,".as_ptr(),
                                    rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                                );
                                current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                            }
                            159 => {
                                Self::AppendToBuffer(
                                    this,
                                    c"vfnmsub132sd %s,%s,".as_ptr(),
                                    rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                                );
                                current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                            }
                            175 => {
                                Self::AppendToBuffer(
                                    this,
                                    c"vfnmsub213sd %s,%s,".as_ptr(),
                                    rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                                );
                                current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                            }
                            191 => {
                                Self::AppendToBuffer(
                                    this,
                                    c"vfnmsub231sd %s,%s,".as_ptr(),
                                    rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                                );
                                current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                            }
                            152 => {
                                Self::AppendToBuffer(
                                    this,
                                    c"vfmadd132pd %s,%s,".as_ptr(),
                                    rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                                );
                                current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                            }
                            168 => {
                                Self::AppendToBuffer(
                                    this,
                                    c"vfmadd213pd %s,%s,".as_ptr(),
                                    rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                                );
                                current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                            }
                            184 => {
                                Self::AppendToBuffer(
                                    this,
                                    c"vfmadd231pd %s,%s,".as_ptr(),
                                    rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                                );
                                current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                            }
                            156 => {
                                Self::AppendToBuffer(
                                    this,
                                    c"vfnmadd132pd %s,%s,".as_ptr(),
                                    rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                                );
                                current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                            }
                            172 => {
                                Self::AppendToBuffer(
                                    this,
                                    c"vfnmadd213pd %s,%s,".as_ptr(),
                                    rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                                );
                                current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                            }
                            188 => {
                                Self::AppendToBuffer(
                                    this,
                                    c"vfnmadd231pd %s,%s,".as_ptr(),
                                    rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                                );
                                current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                            }
                            _ => {
                                Self::UnimplementedInstruction(this);
                            }
                        }
                    } else {
                        match opcode {
                            153 => {
                                Self::AppendToBuffer(
                                    this,
                                    c"vfmadd132ss %s,%s,".as_ptr(),
                                    rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                                );
                                current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                            }
                            169 => {
                                Self::AppendToBuffer(
                                    this,
                                    c"vfmadd213ss %s,%s,".as_ptr(),
                                    rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                                );
                                current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                            }
                            185 => {
                                Self::AppendToBuffer(
                                    this,
                                    c"vfmadd231ss %s,%s,".as_ptr(),
                                    rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                                );
                                current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                            }
                            155 => {
                                Self::AppendToBuffer(
                                    this,
                                    c"vfmsub132ss %s,%s,".as_ptr(),
                                    rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                                );
                                current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                            }
                            171 => {
                                Self::AppendToBuffer(
                                    this,
                                    c"vfmsub213ss %s,%s,".as_ptr(),
                                    rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                                );
                                current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                            }
                            187 => {
                                Self::AppendToBuffer(
                                    this,
                                    c"vfmsub231ss %s,%s,".as_ptr(),
                                    rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                                );
                                current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                            }
                            157 => {
                                Self::AppendToBuffer(
                                    this,
                                    c"vfnmadd132ss %s,%s,".as_ptr(),
                                    rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                                );
                                current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                            }
                            173 => {
                                Self::AppendToBuffer(
                                    this,
                                    c"vfnmadd213ss %s,%s,".as_ptr(),
                                    rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                                );
                                current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                            }
                            189 => {
                                Self::AppendToBuffer(
                                    this,
                                    c"vfnmadd231ss %s,%s,".as_ptr(),
                                    rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                                );
                                current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                            }
                            159 => {
                                Self::AppendToBuffer(
                                    this,
                                    c"vfnmsub132ss %s,%s,".as_ptr(),
                                    rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                                );
                                current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                            }
                            175 => {
                                Self::AppendToBuffer(
                                    this,
                                    c"vfnmsub213ss %s,%s,".as_ptr(),
                                    rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                                );
                                current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                            }
                            191 => {
                                Self::AppendToBuffer(
                                    this,
                                    c"vfnmsub231ss %s,%s,".as_ptr(),
                                    rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                                );
                                current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                            }
                            152 => {
                                Self::AppendToBuffer(
                                    this,
                                    c"vfmadd132ps %s,%s,".as_ptr(),
                                    rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                                );
                                current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                            }
                            168 => {
                                Self::AppendToBuffer(
                                    this,
                                    c"vfmadd213ps %s,%s,".as_ptr(),
                                    rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                                );
                                current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                            }
                            184 => {
                                Self::AppendToBuffer(
                                    this,
                                    c"vfmadd231ps %s,%s,".as_ptr(),
                                    rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                                );
                                current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                            }
                            156 => {
                                Self::AppendToBuffer(
                                    this,
                                    c"vfnmadd132ps %s,%s,".as_ptr(),
                                    rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                                );
                                current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                            }
                            172 => {
                                Self::AppendToBuffer(
                                    this,
                                    c"vfnmadd213ps %s,%s,".as_ptr(),
                                    rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                                );
                                current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                            }
                            188 => {
                                Self::AppendToBuffer(
                                    this,
                                    c"vfnmadd231ps %s,%s,".as_ptr(),
                                    rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                                );
                                current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                            }
                            _ => {
                                Self::UnimplementedInstruction(this);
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
                    Self::AppendToBuffer(this, c"vpermq %s,".as_ptr(), rt::va!(Self::NameOfAVXRegister(this, regop)));
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                    Self::AppendToBuffer(this, c",0x%x".as_ptr(), rt::va!(*current as i32));
                    current = current.add(1);
                }
                6 => {
                    Self::AppendToBuffer(
                        this,
                        c"vperm2f128 %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                    Self::AppendToBuffer(this, c",0x%x".as_ptr(), rt::va!(*current as i32));
                    current = current.add(1);
                }
                8 => {
                    Self::AppendToBuffer(this, c"vroundps %s,".as_ptr(), rt::va!(Self::NameOfAVXRegister(this, regop)));
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                    Self::AppendToBuffer(this, c",0x%x".as_ptr(), rt::va!(*current as i32));
                    current = current.add(1);
                }
                9 => {
                    Self::AppendToBuffer(this, c"vroundpd %s,".as_ptr(), rt::va!(Self::NameOfAVXRegister(this, regop)));
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                    Self::AppendToBuffer(this, c",0x%x".as_ptr(), rt::va!(*current as i32));
                    current = current.add(1);
                }
                10 => {
                    Self::AppendToBuffer(
                        this,
                        c"vroundss %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                    Self::AppendToBuffer(this, c",0x%x".as_ptr(), rt::va!(*current as i32));
                    current = current.add(1);
                }
                11 => {
                    Self::AppendToBuffer(
                        this,
                        c"vroundsd %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                    Self::AppendToBuffer(this, c",0x%x".as_ptr(), rt::va!(*current as i32));
                    current = current.add(1);
                }
                14 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpblendw %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                    Self::AppendToBuffer(this, c",0x%x".as_ptr(), rt::va!(*current as i32));
                    current = current.add(1);
                }
                15 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpalignr %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                    Self::AppendToBuffer(this, c",0x%x".as_ptr(), rt::va!(*current as i32));
                    current = current.add(1);
                }
                20 => {
                    Self::AppendToBuffer(this, c"vpextrb ".as_ptr(), rt::va!());
                    current = current.offset(Self::PrintRightByteOperand(this, current) as isize);
                    Self::AppendToBuffer(
                        this,
                        c",%s,0x%x".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), *current as i32),
                    );
                    current = current.add(1);
                }
                21 => {
                    Self::AppendToBuffer(this, c"vpextrw ".as_ptr(), rt::va!());
                    current = current.offset(Self::PrintRightOperand(this, current) as isize);
                    Self::AppendToBuffer(
                        this,
                        c",%s,0x%x".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), *current as i32),
                    );
                    current = current.add(1);
                }
                22 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpextr%c ".as_ptr(),
                        rt::va!(if Self::rex_w(this) { b'q' as i8 } else { b'd' as i8 } as i32),
                    );
                    current = current.offset(Self::PrintRightOperand(this, current) as isize);
                    Self::AppendToBuffer(
                        this,
                        c",%s,0x%x".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), *current as i32),
                    );
                    current = current.add(1);
                }
                23 => {
                    Self::AppendToBuffer(this, c"vextractps ".as_ptr(), rt::va!());
                    current = current.offset(Self::PrintRightOperand(this, current) as isize);
                    Self::AppendToBuffer(
                        this,
                        c",%s,0x%x".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), *current as i32),
                    );
                    current = current.add(1);
                }
                25 => {
                    Self::AppendToBuffer(this, c"vextractf128 ".as_ptr(), rt::va!());
                    current = current.offset(Self::PrintRightXMMOperand(this, current) as isize);
                    Self::AppendToBuffer(
                        this,
                        c",%s,0x%x".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), *current as i32),
                    );
                    current = current.add(1);
                }
                29 => {
                    Self::AppendToBuffer(this, c"vcvtps2ph ".as_ptr(), rt::va!());
                    current = current.offset(Self::PrintRightXMMOperand(this, current) as isize);
                    Self::AppendToBuffer(
                        this,
                        c",%s,0x%x".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), *current as i32),
                    );
                    current = current.add(1);
                }
                32 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpinsrb %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightByteOperand(this, current) as isize);
                    Self::AppendToBuffer(this, c",0x%x".as_ptr(), rt::va!(*current as i32));
                    current = current.add(1);
                }
                33 => {
                    Self::AppendToBuffer(
                        this,
                        c"vinsertps %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                    Self::AppendToBuffer(this, c",0x%x".as_ptr(), rt::va!(*current as i32));
                    current = current.add(1);
                }
                34 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpinsr%c %s,%s,".as_ptr(),
                        rt::va!(
                            if Self::rex_w(this) { b'q' as i8 } else { b'd' as i8 } as i32,
                            Self::NameOfAVXRegister(this, regop),
                            Self::NameOfAVXRegister(this, vvvv)
                        ),
                    );
                    current = current.offset(Self::PrintRightOperand(this, current) as isize);
                    Self::AppendToBuffer(this, c",0x%x".as_ptr(), rt::va!(*current as i32));
                    current = current.add(1);
                }
                37 => {
                    if Self::is_evex(this) {
                        Self::AppendToBuffer(
                            this,
                            c"vpternlog%c %s%s,%s,".as_ptr(),
                            rt::va!(
                                if Self::evex_w(this) { b'q' as i8 } else { b'd' as i8 } as i32,
                                Self::NameOfAVXRegister(this, regop),
                                Self::EVEXMasking(this),
                                Self::NameOfAVXRegister(this, vvvv)
                            ),
                        );
                        current = current.offset(Self::PrintRightEVEXOperand(
                            this,
                            current,
                            Assembler::kFull,
                            rt::MemberFn::new(Self::NameOfAVXRegister as unsafe fn(*const Self, i32) -> *const i8),
                        ) as isize);
                        Self::AppendToBuffer(this, c",0x%x".as_ptr(), rt::va!(*current as i32));
                        current = current.add(1);
                    } else {
                        Self::UnimplementedInstruction(this);
                    }
                }
                56 => {
                    Self::AppendToBuffer(
                        this,
                        c"vinserti128 %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightXMMOperand(this, current) as isize);
                    Self::AppendToBuffer(this, c",0x%x".as_ptr(), rt::va!(*current as i32));
                    current = current.add(1);
                }
                63 => {
                    if Self::is_evex(this) {
                        Self::AppendToBuffer(
                            this,
                            c"vpcmpb %s,%s,".as_ptr(),
                            rt::va!(Self::NameOfKRegister(this, regop & 7), Self::NameOfAVXRegister(this, vvvv)),
                        );
                        current = current.offset(Self::PrintRightEVEXOperand(
                            this,
                            current,
                            Assembler::kFullMem,
                            rt::MemberFn::new(Self::NameOfAVXRegister as unsafe fn(*const Self, i32) -> *const i8),
                        ) as isize);
                        Self::AppendToBuffer(this, c",0x%x".as_ptr(), rt::va!(*current as i32));
                        current = current.add(1);
                    } else {
                        Self::UnimplementedInstruction(this);
                    }
                }
                74 => {
                    Self::AppendToBuffer(
                        this,
                        c"vblendvps %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                    Self::AppendToBuffer(
                        this,
                        c",%s".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, *current as i32 >> 4)),
                    );
                    current = current.add(1);
                }
                75 => {
                    Self::AppendToBuffer(
                        this,
                        c"vblendvpd %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                    Self::AppendToBuffer(
                        this,
                        c",%s".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, *current as i32 >> 4)),
                    );
                    current = current.add(1);
                }
                76 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpblendvb %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                    Self::AppendToBuffer(
                        this,
                        c",%s".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, *current as i32 >> 4)),
                    );
                    current = current.add(1);
                }
                _ => {
                    Self::UnimplementedInstruction(this);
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
                    Self::AppendToBuffer(this, c"vmovss %s,".as_ptr(), rt::va!(Self::NameOfAVXRegister(this, regop)));
                    if mod_ == 3 {
                        Self::AppendToBuffer(this, c"%s,".as_ptr(), rt::va!(Self::NameOfAVXRegister(this, vvvv)));
                    }
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                17 => {
                    Self::AppendToBuffer(this, c"vmovss ".as_ptr(), rt::va!());
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                    if mod_ == 3 {
                        Self::AppendToBuffer(this, c",%s".as_ptr(), rt::va!(Self::NameOfAVXRegister(this, vvvv)));
                    }
                    Self::AppendToBuffer(this, c",%s".as_ptr(), rt::va!(Self::NameOfAVXRegister(this, regop)));
                }
                22 => {
                    Self::AppendToBuffer(
                        this,
                        c"vmovshdup %s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                42 => {
                    Self::AppendToBuffer(
                        this,
                        c"%s %s,%s,".as_ptr(),
                        rt::va!(
                            if Self::vector_w(this) {
                                c"vcvtqsi2ss".as_ptr() as *const [i8; 11]
                            } else {
                                c"vcvtlsi2ss".as_ptr() as *const [i8; 11]
                            } as *const i8,
                            Self::NameOfAVXRegister(this, regop),
                            Self::NameOfAVXRegister(this, vvvv)
                        ),
                    );
                    current = current.offset(Self::PrintRightOperand(this, current) as isize);
                }
                44 => {
                    Self::AppendToBuffer(
                        this,
                        c"vcvttss2si%s %s,".as_ptr(),
                        rt::va!(
                            if Self::vector_w(this) { c"q".as_ptr() } else { rt::EMPTY.as_ptr() },
                            Self::NameOfCPURegister(this, regop)
                        ),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                81 => {
                    Self::AppendToBuffer(
                        this,
                        c"vsqrtss %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                88 => {
                    Self::AppendToBuffer(
                        this,
                        c"vaddss %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                89 => {
                    Self::AppendToBuffer(
                        this,
                        c"vmulss %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                90 => {
                    Self::AppendToBuffer(
                        this,
                        c"vcvtss2sd %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                91 => {
                    Self::AppendToBuffer(
                        this,
                        c"vcvttps2dq %s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                92 => {
                    Self::AppendToBuffer(
                        this,
                        c"vsubss %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                93 => {
                    Self::AppendToBuffer(
                        this,
                        c"vminss %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                94 => {
                    Self::AppendToBuffer(
                        this,
                        c"vdivss %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                95 => {
                    Self::AppendToBuffer(
                        this,
                        c"vmaxss %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                111 => {
                    Self::AppendToBuffer(this, c"vmovdqu %s,".as_ptr(), rt::va!(Self::NameOfAVXRegister(this, regop)));
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                112 => {
                    Self::AppendToBuffer(this, c"vpshufhw %s,".as_ptr(), rt::va!(Self::NameOfAVXRegister(this, regop)));
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                    Self::AppendToBuffer(this, c",0x%x".as_ptr(), rt::va!(*current as i32));
                    current = current.add(1);
                }
                127 => {
                    Self::AppendToBuffer(this, c"vmovdqu ".as_ptr(), rt::va!());
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                    Self::AppendToBuffer(this, c",%s".as_ptr(), rt::va!(Self::NameOfAVXRegister(this, regop)));
                }
                230 => {
                    Self::AppendToBuffer(
                        this,
                        c"vcvtdq2pd %s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop)),
                    );
                    current = current.offset(Self::PrintRightXMMOperand(this, current) as isize);
                }
                194 => {
                    Self::AppendToBuffer(
                        this,
                        c"vcmpss %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                    Self::AppendToBuffer(
                        this,
                        c",(%s)".as_ptr(),
                        rt::va!(*(cmp_pseudo_op.p() as *const *const i8).offset(*current as isize)),
                    );
                    current = current.add(1);
                }
                _ => {
                    Self::UnimplementedInstruction(this);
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
                    Self::AppendToBuffer(this, c"vmovsd %s,".as_ptr(), rt::va!(Self::NameOfAVXRegister(this, regop)));
                    if mod_ == 3 {
                        Self::AppendToBuffer(this, c"%s,".as_ptr(), rt::va!(Self::NameOfAVXRegister(this, vvvv)));
                    }
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                17 => {
                    Self::AppendToBuffer(this, c"vmovsd ".as_ptr(), rt::va!());
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                    if mod_ == 3 {
                        Self::AppendToBuffer(this, c",%s".as_ptr(), rt::va!(Self::NameOfAVXRegister(this, vvvv)));
                    }
                    Self::AppendToBuffer(this, c",%s".as_ptr(), rt::va!(Self::NameOfAVXRegister(this, regop)));
                }
                18 => {
                    Self::AppendToBuffer(this, c"vmovddup %s,".as_ptr(), rt::va!(Self::NameOfAVXRegister(this, regop)));
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                42 => {
                    Self::AppendToBuffer(
                        this,
                        c"%s %s,%s,".as_ptr(),
                        rt::va!(
                            if Self::vector_w(this) {
                                c"vcvtqsi2sd".as_ptr() as *const [i8; 11]
                            } else {
                                c"vcvtlsi2sd".as_ptr() as *const [i8; 11]
                            } as *const i8,
                            Self::NameOfAVXRegister(this, regop),
                            Self::NameOfAVXRegister(this, vvvv)
                        ),
                    );
                    current = current.offset(Self::PrintRightOperand(this, current) as isize);
                }
                44 => {
                    Self::AppendToBuffer(
                        this,
                        c"vcvttsd2si%s %s,".as_ptr(),
                        rt::va!(
                            if Self::vector_w(this) { c"q".as_ptr() } else { rt::EMPTY.as_ptr() },
                            Self::NameOfCPURegister(this, regop)
                        ),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                45 => {
                    Self::AppendToBuffer(
                        this,
                        c"vcvtsd2si%s %s,".as_ptr(),
                        rt::va!(
                            if Self::vector_w(this) { c"q".as_ptr() } else { rt::EMPTY.as_ptr() },
                            Self::NameOfCPURegister(this, regop)
                        ),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                240 => {
                    Self::AppendToBuffer(this, c"vlddqu %s,".as_ptr(), rt::va!(Self::NameOfAVXRegister(this, regop)));
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                112 => {
                    Self::AppendToBuffer(this, c"vpshuflw %s,".as_ptr(), rt::va!(Self::NameOfAVXRegister(this, regop)));
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                    Self::AppendToBuffer(this, c",0x%x".as_ptr(), rt::va!(*current as i32));
                    current = current.add(1);
                }
                124 => {
                    Self::AppendToBuffer(
                        this,
                        c"vhaddps %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                194 => {
                    Self::AppendToBuffer(
                        this,
                        c"vcmpsd %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                    Self::AppendToBuffer(
                        this,
                        c",(%s)".as_ptr(),
                        rt::va!(*(cmp_pseudo_op.p() as *const *const i8).offset(*current as isize)),
                    );
                    current = current.add(1);
                }
                146 => {
                    Self::AppendToBuffer(
                        this,
                        c"kmovd %s,%s".as_ptr(),
                        rt::va!(Self::NameOfKRegister(this, regop & 7), Self::NameOfCPURegister(this, rm)),
                    );
                    current = current.add(1);
                }
                147 => {
                    Self::AppendToBuffer(
                        this,
                        c"kmovd %s,%s".as_ptr(),
                        rt::va!(Self::NameOfCPURegister(this, rm), Self::NameOfKRegister(this, regop & 7)),
                    );
                    current = current.add(1);
                }
                81 => {
                    Self::AppendToBuffer(
                        this,
                        c"vsqrtsd %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                88 => {
                    Self::AppendToBuffer(
                        this,
                        c"vaddsd %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                89 => {
                    Self::AppendToBuffer(
                        this,
                        c"vmulsd %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                90 => {
                    Self::AppendToBuffer(
                        this,
                        c"vcvtsd2ss %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                92 => {
                    Self::AppendToBuffer(
                        this,
                        c"vsubsd %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                93 => {
                    Self::AppendToBuffer(
                        this,
                        c"vminsd %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                94 => {
                    Self::AppendToBuffer(
                        this,
                        c"vdivsd %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                95 => {
                    Self::AppendToBuffer(
                        this,
                        c"vmaxsd %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                _ => {
                    Self::UnimplementedInstruction(this);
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
                    Self::AppendToBuffer(
                        this,
                        c"andn%c %s,%s,".as_ptr(),
                        rt::va!(
                            Self::operand_size_code(this) as i32,
                            Self::NameOfCPURegister(this, regop),
                            Self::NameOfCPURegister(this, vvvv)
                        ),
                    );
                    current = current.offset(Self::PrintRightOperand(this, current) as isize);
                }
                245 => {
                    Self::AppendToBuffer(
                        this,
                        c"bzhi%c %s,".as_ptr(),
                        rt::va!(Self::operand_size_code(this) as i32, Self::NameOfCPURegister(this, regop)),
                    );
                    current = current.offset(Self::PrintRightOperand(this, current) as isize);
                    Self::AppendToBuffer(this, c",%s".as_ptr(), rt::va!(Self::NameOfCPURegister(this, vvvv)));
                }
                247 => {
                    Self::AppendToBuffer(
                        this,
                        c"bextr%c %s,".as_ptr(),
                        rt::va!(Self::operand_size_code(this) as i32, Self::NameOfCPURegister(this, regop)),
                    );
                    current = current.offset(Self::PrintRightOperand(this, current) as isize);
                    Self::AppendToBuffer(this, c",%s".as_ptr(), rt::va!(Self::NameOfCPURegister(this, vvvv)));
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
                            Self::UnimplementedInstruction(this);
                        }
                    }
                    Self::AppendToBuffer(
                        this,
                        c"%s%c %s,".as_ptr(),
                        rt::va!(mnem, Self::operand_size_code(this) as i32, Self::NameOfCPURegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightOperand(this, current) as isize);
                    mnem = c"?".as_ptr();
                }
                _ => {
                    Self::UnimplementedInstruction(this);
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
                    Self::AppendToBuffer(
                        this,
                        c"pdep%c %s,%s,".as_ptr(),
                        rt::va!(
                            Self::operand_size_code(this) as i32,
                            Self::NameOfCPURegister(this, regop),
                            Self::NameOfCPURegister(this, vvvv)
                        ),
                    );
                    current = current.offset(Self::PrintRightOperand(this, current) as isize);
                }
                246 => {
                    Self::AppendToBuffer(
                        this,
                        c"mulx%c %s,%s,".as_ptr(),
                        rt::va!(
                            Self::operand_size_code(this) as i32,
                            Self::NameOfCPURegister(this, regop),
                            Self::NameOfCPURegister(this, vvvv)
                        ),
                    );
                    current = current.offset(Self::PrintRightOperand(this, current) as isize);
                }
                247 => {
                    Self::AppendToBuffer(
                        this,
                        c"shrx%c %s,".as_ptr(),
                        rt::va!(Self::operand_size_code(this) as i32, Self::NameOfCPURegister(this, regop)),
                    );
                    current = current.offset(Self::PrintRightOperand(this, current) as isize);
                    Self::AppendToBuffer(this, c",%s".as_ptr(), rt::va!(Self::NameOfCPURegister(this, vvvv)));
                }
                80 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpdpbssd %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                _ => {
                    Self::UnimplementedInstruction(this);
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
                    Self::AppendToBuffer(
                        this,
                        c"pext%c %s,%s,".as_ptr(),
                        rt::va!(
                            Self::operand_size_code(this) as i32,
                            Self::NameOfCPURegister(this, regop),
                            Self::NameOfCPURegister(this, vvvv)
                        ),
                    );
                    current = current.offset(Self::PrintRightOperand(this, current) as isize);
                }
                247 => {
                    Self::AppendToBuffer(
                        this,
                        c"sarx%c %s,".as_ptr(),
                        rt::va!(Self::operand_size_code(this) as i32, Self::NameOfCPURegister(this, regop)),
                    );
                    current = current.offset(Self::PrintRightOperand(this, current) as isize);
                    Self::AppendToBuffer(this, c",%s".as_ptr(), rt::va!(Self::NameOfCPURegister(this, vvvv)));
                }
                _ => {
                    Self::UnimplementedInstruction(this);
                }
            }
        } else if Self::simd_prefix_f2(this) && Self::leading_0f3a(this) {
            let mut mod_: i32 = 0;
            let mut regop: i32 = 0;
            let mut rm: i32 = 0;
            Self::get_modrm(this, *current, &raw mut mod_, &raw mut regop, &raw mut rm);
            match opcode {
                240 => {
                    Self::AppendToBuffer(
                        this,
                        c"rorx%c %s,".as_ptr(),
                        rt::va!(Self::operand_size_code(this) as i32, Self::NameOfCPURegister(this, regop)),
                    );
                    current = current.offset(Self::PrintRightOperand(this, current) as isize);
                    match Self::operand_size(this) {
                        Self::OPERAND_DOUBLEWORD_SIZE => {
                            Self::AppendToBuffer(this, c",%d".as_ptr(), rt::va!((*current & 0x1F) as i32));
                        }
                        Self::OPERAND_QUADWORD_SIZE => {
                            Self::AppendToBuffer(this, c",%d".as_ptr(), rt::va!((*current & 0x3F) as i32));
                        }
                        _ => {
                            Self::UnimplementedInstruction(this);
                        }
                    }
                    current = current.add(1);
                }
                _ => {
                    Self::UnimplementedInstruction(this);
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
                    Self::AppendToBuffer(this, c"vmovups %s,".as_ptr(), rt::va!(Self::NameOfAVXRegister(this, regop)));
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                17 => {
                    Self::AppendToBuffer(this, c"vmovups ".as_ptr(), rt::va!());
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                    Self::AppendToBuffer(this, c",%s".as_ptr(), rt::va!(Self::NameOfAVXRegister(this, regop)));
                }
                18 => {
                    if mod_ == 3 {
                        Self::AppendToBuffer(
                            this,
                            c"vmovhlps %s,%s,".as_ptr(),
                            rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                        );
                        current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                    } else {
                        Self::AppendToBuffer(
                            this,
                            c"vmovlps %s,%s,".as_ptr(),
                            rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                        );
                        current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                    }
                }
                19 => {
                    Self::AppendToBuffer(this, c"vmovlps ".as_ptr(), rt::va!());
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                    Self::AppendToBuffer(this, c",%s".as_ptr(), rt::va!(Self::NameOfAVXRegister(this, regop)));
                }
                22 => {
                    if mod_ == 3 {
                        Self::AppendToBuffer(
                            this,
                            c"vmovlhps %s,%s,".as_ptr(),
                            rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                        );
                        current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                    } else {
                        Self::AppendToBuffer(
                            this,
                            c"vmovhps %s,%s,".as_ptr(),
                            rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                        );
                        current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                    }
                }
                23 => {
                    Self::AppendToBuffer(this, c"vmovhps ".as_ptr(), rt::va!());
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                    Self::AppendToBuffer(this, c",%s".as_ptr(), rt::va!(Self::NameOfAVXRegister(this, regop)));
                }
                40 => {
                    Self::AppendToBuffer(this, c"vmovaps %s,".as_ptr(), rt::va!(Self::NameOfAVXRegister(this, regop)));
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                41 => {
                    Self::AppendToBuffer(this, c"vmovaps ".as_ptr(), rt::va!());
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                    Self::AppendToBuffer(this, c",%s".as_ptr(), rt::va!(Self::NameOfAVXRegister(this, regop)));
                }
                46 => {
                    Self::AppendToBuffer(this, c"vucomiss %s,".as_ptr(), rt::va!(Self::NameOfAVXRegister(this, regop)));
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                80 => {
                    Self::AppendToBuffer(
                        this,
                        c"vmovmskps %s,".as_ptr(),
                        rt::va!(Self::NameOfCPURegister(this, regop)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                194 => {
                    Self::AppendToBuffer(
                        this,
                        c"vcmpps %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                    Self::AppendToBuffer(
                        this,
                        c",(%s)".as_ptr(),
                        rt::va!(*(cmp_pseudo_op.p() as *const *const i8).offset(*current as isize)),
                    );
                    current = current.add(1);
                }
                198 => {
                    Self::AppendToBuffer(
                        this,
                        c"vshufps %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                    Self::AppendToBuffer(this, c",0x%x".as_ptr(), rt::va!(*current as i32));
                    current = current.add(1);
                }
                81 => {
                    Self::AppendToBuffer(this, c"vsqrtps %s,".as_ptr(), rt::va!(Self::NameOfAVXRegister(this, regop)));
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                82 => {
                    Self::AppendToBuffer(this, c"vrsqrtps %s,".as_ptr(), rt::va!(Self::NameOfAVXRegister(this, regop)));
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                83 => {
                    Self::AppendToBuffer(this, c"vrcpps %s,".as_ptr(), rt::va!(Self::NameOfAVXRegister(this, regop)));
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                90 => {
                    Self::AppendToBuffer(
                        this,
                        c"vcvtps2pd %s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                91 => {
                    Self::AppendToBuffer(
                        this,
                        c"vcvtdq2ps %s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                20 => {
                    Self::AppendToBuffer(
                        this,
                        c"vunpcklps %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                84 => {
                    Self::AppendToBuffer(
                        this,
                        c"vandps %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                85 => {
                    Self::AppendToBuffer(
                        this,
                        c"vandnps %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                86 => {
                    Self::AppendToBuffer(
                        this,
                        c"vorps %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                87 => {
                    Self::AppendToBuffer(
                        this,
                        c"vxorps %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                88 => {
                    Self::AppendToBuffer(
                        this,
                        c"vaddps %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                89 => {
                    Self::AppendToBuffer(
                        this,
                        c"vmulps %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                92 => {
                    Self::AppendToBuffer(
                        this,
                        c"vsubps %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                93 => {
                    Self::AppendToBuffer(
                        this,
                        c"vminps %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                94 => {
                    Self::AppendToBuffer(
                        this,
                        c"vdivps %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                95 => {
                    Self::AppendToBuffer(
                        this,
                        c"vmaxps %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                _ => {
                    Self::UnimplementedInstruction(this);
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
                    Self::AppendToBuffer(this, c"vmovupd %s,".as_ptr(), rt::va!(Self::NameOfAVXRegister(this, regop)));
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                17 => {
                    Self::AppendToBuffer(this, c"vmovupd ".as_ptr(), rt::va!());
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                    Self::AppendToBuffer(this, c",%s".as_ptr(), rt::va!(Self::NameOfAVXRegister(this, regop)));
                }
                40 => {
                    Self::AppendToBuffer(this, c"vmovapd %s,".as_ptr(), rt::va!(Self::NameOfAVXRegister(this, regop)));
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                41 => {
                    Self::AppendToBuffer(this, c"vmovapd ".as_ptr(), rt::va!());
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                    Self::AppendToBuffer(this, c",%s".as_ptr(), rt::va!(Self::NameOfAVXRegister(this, regop)));
                }
                80 => {
                    Self::AppendToBuffer(
                        this,
                        c"vmovmskpd %s,".as_ptr(),
                        rt::va!(Self::NameOfCPURegister(this, regop)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                110 => {
                    Self::AppendToBuffer(
                        this,
                        c"vmov%c %s,".as_ptr(),
                        rt::va!(
                            if Self::vector_w(this) { b'q' as i8 } else { b'd' as i8 } as i32,
                            Self::NameOfAVXRegister(this, regop)
                        ),
                    );
                    current = current.offset(Self::PrintRightOperand(this, current) as isize);
                }
                111 => {
                    Self::AppendToBuffer(this, c"vmovdqa %s,".as_ptr(), rt::va!(Self::NameOfAVXRegister(this, regop)));
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                112 => {
                    Self::AppendToBuffer(this, c"vpshufd %s,".as_ptr(), rt::va!(Self::NameOfAVXRegister(this, regop)));
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                    Self::AppendToBuffer(this, c",0x%x".as_ptr(), rt::va!(*current as i32));
                    current = current.add(1);
                }
                113 => {
                    Self::AppendToBuffer(
                        this,
                        c"vps%sw %s,".as_ptr(),
                        rt::va!(
                            *(sf_str.p() as *mut *const i8).offset((regop / 2) as isize),
                            Self::NameOfAVXRegister(this, vvvv)
                        ),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                    Self::AppendToBuffer(this, c",%u".as_ptr(), rt::va!(*current as i32));
                    current = current.add(1);
                }
                114 => {
                    if Self::is_evex(this) && Self::evex_w(this) && regop == 4 {
                        Self::AppendToBuffer(
                            this,
                            c"vpsraq %s,".as_ptr(),
                            rt::va!(Self::NameOfAVXRegister(this, vvvv)),
                        );
                        current = current.offset(Self::PrintRightEVEXOperand(
                            this,
                            current,
                            Assembler::kFull,
                            rt::MemberFn::new(Self::NameOfAVXRegister as unsafe fn(*const Self, i32) -> *const i8),
                        ) as isize);
                        Self::AppendToBuffer(this, c",%u".as_ptr(), rt::va!(*current as i32));
                        current = current.add(1);
                    } else {
                        Self::AppendToBuffer(
                            this,
                            c"vps%sd %s,".as_ptr(),
                            rt::va!(
                                *(sf_str.p() as *mut *const i8).offset((regop / 2) as isize),
                                Self::NameOfAVXRegister(this, vvvv)
                            ),
                        );
                        current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                        Self::AppendToBuffer(this, c",%u".as_ptr(), rt::va!(*current as i32));
                        current = current.add(1);
                    }
                }
                115 => {
                    Self::AppendToBuffer(
                        this,
                        c"vps%sq %s,".as_ptr(),
                        rt::va!(
                            *(sf_str.p() as *mut *const i8).offset((regop / 2) as isize),
                            Self::NameOfAVXRegister(this, vvvv)
                        ),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                    Self::AppendToBuffer(this, c",%u".as_ptr(), rt::va!(*current as i32));
                    current = current.add(1);
                }
                126 => {
                    Self::AppendToBuffer(
                        this,
                        c"vmov%c ".as_ptr(),
                        rt::va!(if Self::vector_w(this) { b'q' as i8 } else { b'd' as i8 } as i32),
                    );
                    current = current.offset(Self::PrintRightOperand(this, current) as isize);
                    Self::AppendToBuffer(this, c",%s".as_ptr(), rt::va!(Self::NameOfAVXRegister(this, regop)));
                }
                194 => {
                    Self::AppendToBuffer(
                        this,
                        c"vcmppd %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                    Self::AppendToBuffer(
                        this,
                        c",(%s)".as_ptr(),
                        rt::va!(*(cmp_pseudo_op.p() as *const *const i8).offset(*current as isize)),
                    );
                    current = current.add(1);
                }
                196 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpinsrw %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightOperand(this, current) as isize);
                    Self::AppendToBuffer(this, c",0x%x".as_ptr(), rt::va!(*current as i32));
                    current = current.add(1);
                }
                197 => {
                    Self::AppendToBuffer(this, c"vpextrw %s,".as_ptr(), rt::va!(Self::NameOfCPURegister(this, regop)));
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                    Self::AppendToBuffer(this, c",0x%x".as_ptr(), rt::va!(*current as i32));
                    current = current.add(1);
                }
                215 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpmovmskb %s,".as_ptr(),
                        rt::va!(Self::NameOfCPURegister(this, regop)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                84 => {
                    Self::AppendToBuffer(
                        this,
                        c"vandpd %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                85 => {
                    Self::AppendToBuffer(
                        this,
                        c"vandnpd %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                86 => {
                    Self::AppendToBuffer(
                        this,
                        c"vorpd %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                87 => {
                    Self::AppendToBuffer(
                        this,
                        c"vxorpd %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                88 => {
                    Self::AppendToBuffer(
                        this,
                        c"vaddpd %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                89 => {
                    Self::AppendToBuffer(
                        this,
                        c"vmulpd %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                92 => {
                    Self::AppendToBuffer(
                        this,
                        c"vsubpd %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                93 => {
                    Self::AppendToBuffer(
                        this,
                        c"vminpd %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                94 => {
                    Self::AppendToBuffer(
                        this,
                        c"vdivpd %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                95 => {
                    Self::AppendToBuffer(
                        this,
                        c"vmaxpd %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                96 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpunpcklbw %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                97 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpunpcklwd %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                98 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpunpckldq %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                99 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpacksswb %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                100 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpcmpgtb %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                101 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpcmpgtw %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                102 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpcmpgtd %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                103 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpackuswb %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                104 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpunpckhbw %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                105 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpunpckhwd %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                106 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpunpckhdq %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                107 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpackssdw %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                108 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpunpcklqdq %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                109 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpunpckhqdq %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                116 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpcmpeqb %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                117 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpcmpeqw %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                118 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpcmpeqd %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                212 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpaddq %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                213 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpmullw %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                216 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpsubusb %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                217 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpsubusw %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                218 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpminub %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                219 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpand %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                220 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpaddusb %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                221 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpaddusw %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                222 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpmaxub %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                223 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpandn %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                224 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpavgb %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                227 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpavgw %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                228 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpmulhuw %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                229 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpmulhw %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                232 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpsubsb %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                233 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpsubsw %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                234 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpminsw %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                235 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpor %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                236 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpaddsb %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                237 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpaddsw %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                238 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpmaxsw %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                239 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpxor %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                244 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpmuludq %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                245 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpmaddwd %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                248 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpsubb %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                249 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpsubw %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                250 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpsubd %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                251 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpsubq %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                252 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpaddb %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                253 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpaddw %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                254 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpaddd %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                209 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpsrlw %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                210 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpsrld %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                211 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpsrlq %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                225 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpsraw %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                226 => {
                    if Self::is_evex(this) && Self::evex_w(this) {
                        Self::AppendToBuffer(
                            this,
                            c"vpsraq %s,%s,".as_ptr(),
                            rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                        );
                        current = current.offset(Self::PrintRightEVEXOperand(
                            this,
                            current,
                            Assembler::kMem128,
                            rt::MemberFn::new(Self::NameOfAVXRegister as unsafe fn(*const Self, i32) -> *const i8),
                        ) as isize);
                    } else {
                        Self::AppendToBuffer(
                            this,
                            c"vpsrad %s,%s,".as_ptr(),
                            rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                        );
                        current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                    }
                }
                241 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpsllw %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                242 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpslld %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                243 => {
                    Self::AppendToBuffer(
                        this,
                        c"vpsllq %s,%s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop), Self::NameOfAVXRegister(this, vvvv)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                46 => {
                    Self::AppendToBuffer(this, c"vucomisd %s,".as_ptr(), rt::va!(Self::NameOfAVXRegister(this, regop)));
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                81 => {
                    Self::AppendToBuffer(this, c"vsqrtpd %s,".as_ptr(), rt::va!(Self::NameOfAVXRegister(this, regop)));
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                90 => {
                    Self::AppendToBuffer(
                        this,
                        c"vcvtpd2ps %s,".as_ptr(),
                        rt::va!(Self::NameOfXMMRegister(this, regop)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                91 => {
                    Self::AppendToBuffer(
                        this,
                        c"vcvtps2dq %s,".as_ptr(),
                        rt::va!(Self::NameOfAVXRegister(this, regop)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                230 => {
                    Self::AppendToBuffer(
                        this,
                        c"vcvttpd2dq %s,".as_ptr(),
                        rt::va!(Self::NameOfXMMRegister(this, regop)),
                    );
                    current = current.offset(Self::PrintRightAVXOperand(this, current) as isize);
                }
                _ => {
                    Self::UnimplementedInstruction(this);
                }
            }
        } else {
            Self::UnimplementedInstruction(this);
        }
        rt::ptr_diff(current, data) as i32
    }

    /// Returns number of bytes used, including *data.
    pub unsafe fn FPUInstruction(this: *mut Self, data: *mut u8) -> i32 {
        let escape_opcode = *data;
        let modrm_byte = *data.add(1);
        if modrm_byte >= 0xC0 {
            Self::RegisterFPUInstruction(this, escape_opcode as i32, modrm_byte)
        } else {
            Self::MemoryFPUInstruction(this, escape_opcode as i32, modrm_byte as i32, data.add(1))
        }
    }

    pub unsafe fn MemoryFPUInstruction(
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
                    Self::UnimplementedInstruction(this);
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
                    Self::UnimplementedInstruction(this);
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
                    Self::UnimplementedInstruction(this);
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
                    Self::UnimplementedInstruction(this);
                }
            },
            _ => {
                Self::UnimplementedInstruction(this);
            }
        }
        Self::AppendToBuffer(this, c"%s ".as_ptr(), rt::va!(mnem));
        let count = Self::PrintRightOperand(this, modrm_start);
        count.wrapping_add(1)
    }

    pub unsafe fn RegisterFPUInstruction(this: *mut Self, escape_opcode: i32, modrm_byte: u8) -> i32 {
        let mut has_register = false; // Is the FPU register encoded in modrm_byte?
        let mut mnem: *const i8 = c"?".as_ptr();
        match escape_opcode {
            216 => {
                Self::UnimplementedInstruction(this);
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
                        Self::UnimplementedInstruction(this);
                    }
                },
            },
            218 => {
                if modrm_byte == 0xE9 {
                    mnem = c"fucompp".as_ptr();
                } else {
                    Self::UnimplementedInstruction(this);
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
                    Self::UnimplementedInstruction(this);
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
                        Self::UnimplementedInstruction(this);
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
                        Self::UnimplementedInstruction(this);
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
                            Self::UnimplementedInstruction(this);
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
                Self::UnimplementedInstruction(this);
            }
        }
        if has_register {
            Self::AppendToBuffer(this, c"%s st%d".as_ptr(), rt::va!(mnem, (modrm_byte & 7) as i32));
        } else {
            Self::AppendToBuffer(this, c"%s".as_ptr(), rt::va!(mnem));
        }
        2
    }

    /// Handle all two-byte opcodes, which start with 0x0F.
    /// These instructions may be affected by an 0x66, 0xF2, or 0xF3 prefix.
    pub unsafe fn TwoByteOpcodeInstruction(this: *mut Self, data: *mut u8) -> i32 {
        let opcode = *data.add(1);
        let mut current = data.add(2);
        // At return, "current" points to the start of the next instruction.
        let mut mnemonic = Self::TwoByteMnemonic(this, opcode);
        // Not every instruction will use this, but it doesn't hurt to figure it out
        // here, since it doesn't update any pointers.
        let mut mod_: i32 = 0;
        let mut regop: i32 = 0;
        let mut rm: i32 = 0;
        Self::get_modrm(this, *current, &raw mut mod_, &raw mut regop, &raw mut rm);
        if (*this).operand_size_ == 0x66 {
            // These are three-byte opcodes, see ThreeByteOpcodeInstruction.
            // 0x66 0x0F prefix.
            if opcode == 0xC1 {
                current =
                    current.offset(Self::PrintOperands(this, c"xadd".as_ptr(), OPER_REG_OP_ORDER, current) as isize);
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
                Self::AppendToBuffer(this, c"nop".as_ptr(), rt::va!());
            } else if opcode == 0x10 {
                current = current
                    .offset(Self::PrintOperands(this, c"movupd".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
            } else if opcode == 0x11 {
                current = current
                    .offset(Self::PrintOperands(this, c"movupd".as_ptr(), XMMOPER_XMMREG_OP_ORDER, current) as isize);
            } else if opcode == 0x28 {
                current = current
                    .offset(Self::PrintOperands(this, c"movapd".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
            } else if opcode == 0x29 {
                current = current
                    .offset(Self::PrintOperands(this, c"movapd".as_ptr(), XMMOPER_XMMREG_OP_ORDER, current) as isize);
            } else if opcode == 0x6E {
                current = current.offset(Self::PrintOperands(
                    this,
                    if Self::rex_w(this) {
                        c"movq".as_ptr() as *const [i8; 5]
                    } else {
                        c"movd".as_ptr() as *const [i8; 5]
                    } as *const i8,
                    XMMREG_OPER_OP_ORDER,
                    current,
                ) as isize);
            } else if opcode == 0x6F {
                current = current
                    .offset(Self::PrintOperands(this, c"movdqa".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
            } else if opcode == 0x7E {
                current = current.offset(Self::PrintOperands(
                    this,
                    if Self::rex_w(this) {
                        c"movq".as_ptr() as *const [i8; 5]
                    } else {
                        c"movd".as_ptr() as *const [i8; 5]
                    } as *const i8,
                    OPER_XMMREG_OP_ORDER,
                    current,
                ) as isize);
            } else if opcode == 0x7F {
                current = current
                    .offset(Self::PrintOperands(this, c"movdqa".as_ptr(), XMMOPER_XMMREG_OP_ORDER, current) as isize);
            } else if opcode == 0xD6 {
                current = current
                    .offset(Self::PrintOperands(this, c"movq".as_ptr(), XMMOPER_XMMREG_OP_ORDER, current) as isize);
            } else if opcode == 0x50 {
                Self::AppendToBuffer(this, c"movmskpd %s,".as_ptr(), rt::va!(Self::NameOfCPURegister(this, regop)));
                current = current.offset(Self::PrintRightXMMOperand(this, current) as isize);
            } else if opcode == 0x70 {
                current = current
                    .offset(Self::PrintOperands(this, c"pshufd".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
                Self::AppendToBuffer(this, c",0x%x".as_ptr(), rt::va!(*current as i32));
                current = current.add(1);
            } else if opcode == 0x71 {
                current = current.add(1);
                Self::AppendToBuffer(
                    this,
                    c"ps%sw %s,%d".as_ptr(),
                    rt::va!(
                        *(sf_str.p() as *mut *const i8).offset((regop / 2) as isize),
                        Self::NameOfXMMRegister(this, rm),
                        (*current & 0x7F) as i32
                    ),
                );
                current = current.add(1);
            } else if opcode == 0x72 {
                current = current.add(1);
                Self::AppendToBuffer(
                    this,
                    c"ps%sd %s,%d".as_ptr(),
                    rt::va!(
                        *(sf_str.p() as *mut *const i8).offset((regop / 2) as isize),
                        Self::NameOfXMMRegister(this, rm),
                        (*current & 0x7F) as i32
                    ),
                );
                current = current.add(1);
            } else if opcode == 0x73 {
                current = current.add(1);
                Self::AppendToBuffer(
                    this,
                    c"ps%sq %s,%d".as_ptr(),
                    rt::va!(
                        *(sf_str.p() as *mut *const i8).offset((regop / 2) as isize),
                        Self::NameOfXMMRegister(this, rm),
                        (*current & 0x7F) as i32
                    ),
                );
                current = current.add(1);
            } else if opcode == 0xB1 {
                current =
                    current.offset(Self::PrintOperands(this, c"cmpxchg".as_ptr(), OPER_REG_OP_ORDER, current) as isize);
            } else if opcode == 0xC2 {
                Self::AppendToBuffer(this, c"cmppd %s,".as_ptr(), rt::va!(Self::NameOfXMMRegister(this, regop)));
                current = current.offset(Self::PrintRightXMMOperand(this, current) as isize);
                Self::AppendToBuffer(
                    this,
                    c",(%s)".as_ptr(),
                    rt::va!(*(cmp_pseudo_op.p() as *const *const i8).offset(*current as isize)),
                );
                current = current.add(1);
            } else if opcode == 0xC4 {
                current = current
                    .offset(Self::PrintOperands(this, c"pinsrw".as_ptr(), XMMREG_OPER_OP_ORDER, current) as isize);
                Self::AppendToBuffer(this, c",0x%x".as_ptr(), rt::va!((*current & 7) as i32));
                current = current.add(1);
            } else if opcode == 0xD7 {
                current = current
                    .offset(Self::PrintOperands(this, c"pmovmskb".as_ptr(), OPER_XMMREG_OP_ORDER, current) as isize);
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
                Self::AppendToBuffer(this, c"%s %s,".as_ptr(), rt::va!(mnemonic, Self::NameOfXMMRegister(this, regop)));
                current = current.offset(Self::PrintRightXMMOperand(this, current) as isize);
            }
        } else if (*this).group_1_prefix_ == 0xF2 {
            // Beginning of instructions with prefix 0xF2.
            if opcode == 0x10 {
                // MOVSD: Move scalar double-precision fp to/from/between XMM registers.
                current = current
                    .offset(Self::PrintOperands(this, c"movsd".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
            } else if opcode == 0x11 {
                current = current
                    .offset(Self::PrintOperands(this, c"movsd".as_ptr(), XMMOPER_XMMREG_OP_ORDER, current) as isize);
            } else if opcode == 0x12 {
                current =
                    current.offset(
                        Self::PrintOperands(this, c"movddup".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize
                    );
            } else if opcode == 0x2A {
                // CVTSI2SD: integer to XMM double conversion.
                current = current.offset(Self::PrintOperands(this, mnemonic, XMMREG_OPER_OP_ORDER, current) as isize);
            } else if opcode == 0x2C {
                // CVTTSD2SI:
                // Convert with truncation scalar double-precision FP to integer.
                Self::AppendToBuffer(
                    this,
                    c"cvttsd2si%c %s,".as_ptr(),
                    rt::va!(Self::operand_size_code(this) as i32, Self::NameOfCPURegister(this, regop)),
                );
                current = current.offset(Self::PrintRightXMMOperand(this, current) as isize);
            } else if opcode == 0x2D {
                // CVTSD2SI: Convert scalar double-precision FP to integer.
                Self::AppendToBuffer(
                    this,
                    c"cvtsd2si%c %s,".as_ptr(),
                    rt::va!(Self::operand_size_code(this) as i32, Self::NameOfCPURegister(this, regop)),
                );
                current = current.offset(Self::PrintRightXMMOperand(this, current) as isize);
            } else if opcode == 0x5B {
                // CVTTPS2DQ: Convert packed single-precision FP values to packed signed
                // doubleword integer values
                Self::AppendToBuffer(
                    this,
                    c"cvttps2dq%c %s,".as_ptr(),
                    rt::va!(Self::operand_size_code(this) as i32, Self::NameOfCPURegister(this, regop)),
                );
                current = current.offset(Self::PrintRightXMMOperand(this, current) as isize);
            } else if (opcode & 0xF8) == 0x58 || opcode == 0x51 {
                // XMM arithmetic. Mnemonic was retrieved at the start of this function.
                current =
                    current.offset(Self::PrintOperands(this, mnemonic, XMMREG_XMMOPER_OP_ORDER, current) as isize);
            } else if opcode == 0x70 {
                current =
                    current.offset(
                        Self::PrintOperands(this, c"pshuflw".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize
                    );
                Self::AppendToBuffer(this, c",%d".as_ptr(), rt::va!(*current as i32));
                current = current.add(1);
            } else if opcode == 0xC2 {
                Self::AppendToBuffer(
                    this,
                    c"cmp%ssd %s,%s".as_ptr(),
                    rt::va!(
                        *(cmp_pseudo_op.p() as *const *const i8).offset(*current.add(1) as isize),
                        Self::NameOfXMMRegister(this, regop),
                        Self::NameOfXMMRegister(this, rm)
                    ),
                );
                current = current.add(2);
            } else if opcode == 0xF0 {
                current = current
                    .offset(Self::PrintOperands(this, c"lddqu".as_ptr(), XMMREG_OPER_OP_ORDER, current) as isize);
            } else if opcode == 0x7C {
                current = current
                    .offset(Self::PrintOperands(this, c"haddps".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
            } else {
                Self::UnimplementedInstruction(this);
            }
        } else if (*this).group_1_prefix_ == 0xF3 {
            // Instructions with prefix 0xF3.
            if opcode == 0x10 {
                // MOVSS: Move scalar double-precision fp to/from/between XMM registers.
                current = current
                    .offset(Self::PrintOperands(this, c"movss".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
            } else if opcode == 0x11 {
                current = current
                    .offset(Self::PrintOperands(this, c"movss".as_ptr(), OPER_XMMREG_OP_ORDER, current) as isize);
            } else if opcode == 0x16 {
                current =
                    current.offset(
                        Self::PrintOperands(this, c"movshdup".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize
                    );
            } else if opcode == 0x2A {
                // CVTSI2SS: integer to XMM single conversion.
                current = current.offset(Self::PrintOperands(this, mnemonic, XMMREG_OPER_OP_ORDER, current) as isize);
            } else if opcode == 0x2C {
                // CVTTSS2SI:
                // Convert with truncation scalar single-precision FP to dword integer.
                Self::AppendToBuffer(
                    this,
                    c"cvttss2si%c %s,".as_ptr(),
                    rt::va!(Self::operand_size_code(this) as i32, Self::NameOfCPURegister(this, regop)),
                );
                current = current.offset(Self::PrintRightXMMOperand(this, current) as isize);
            } else if opcode == 0x70 {
                current =
                    current.offset(
                        Self::PrintOperands(this, c"pshufhw".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize
                    );
                Self::AppendToBuffer(this, c",%d".as_ptr(), rt::va!(*current as i32));
                current = current.add(1);
            } else if opcode == 0x6F {
                current = current
                    .offset(Self::PrintOperands(this, c"movdqu".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
            } else if opcode == 0x7E {
                current = current
                    .offset(Self::PrintOperands(this, c"movq".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
            } else if opcode == 0x7F {
                current = current
                    .offset(Self::PrintOperands(this, c"movdqu".as_ptr(), XMMOPER_XMMREG_OP_ORDER, current) as isize);
            } else if (opcode & 0xF8) == 0x58 || opcode == 0x51 {
                // XMM arithmetic. Mnemonic was retrieved at the start of this function.
                current =
                    current.offset(Self::PrintOperands(this, mnemonic, XMMREG_XMMOPER_OP_ORDER, current) as isize);
            } else if opcode == 0xB8 {
                Self::AppendToBuffer(
                    this,
                    c"popcnt%c %s,".as_ptr(),
                    rt::va!(Self::operand_size_code(this) as i32, Self::NameOfCPURegister(this, regop)),
                );
                current = current.offset(Self::PrintRightOperand(this, current) as isize);
            } else if opcode == 0xBC {
                Self::AppendToBuffer(
                    this,
                    c"tzcnt%c %s,".as_ptr(),
                    rt::va!(Self::operand_size_code(this) as i32, Self::NameOfCPURegister(this, regop)),
                );
                current = current.offset(Self::PrintRightOperand(this, current) as isize);
            } else if opcode == 0xBD {
                Self::AppendToBuffer(
                    this,
                    c"lzcnt%c %s,".as_ptr(),
                    rt::va!(Self::operand_size_code(this) as i32, Self::NameOfCPURegister(this, regop)),
                );
                current = current.offset(Self::PrintRightOperand(this, current) as isize);
            } else if opcode == 0xC2 {
                Self::AppendToBuffer(
                    this,
                    c"cmp%sss %s,%s".as_ptr(),
                    rt::va!(
                        *(cmp_pseudo_op.p() as *const *const i8).offset(*current.add(1) as isize),
                        Self::NameOfXMMRegister(this, regop),
                        Self::NameOfXMMRegister(this, rm)
                    ),
                );
                current = current.add(2);
            } else if opcode == 0xE6 {
                current =
                    current.offset(
                        Self::PrintOperands(this, c"cvtdq2pd".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize
                    );
            } else if opcode == 0xAE {
                // incssp[d|q]
                Self::AppendToBuffer(this, c"incssp%c ".as_ptr(), rt::va!(Self::operand_size_code(this) as i32));
                current = current.offset(Self::PrintRightOperand(this, current) as isize);
            } else {
                Self::UnimplementedInstruction(this);
            }
        } else if opcode == 0x10 {
            // movups xmm, xmm/m128
            current = current
                .offset(Self::PrintOperands(this, c"movups".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
        } else if opcode == 0x11 {
            // movups xmm/m128, xmm
            current = current
                .offset(Self::PrintOperands(this, c"movups".as_ptr(), XMMOPER_XMMREG_OP_ORDER, current) as isize);
        } else if opcode == 0x12 {
            // movhlps xmm1, xmm2
            // movlps xmm1, m64
            if mod_ == 3 {
                current =
                    current.offset(
                        Self::PrintOperands(this, c"movhlps".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize
                    );
            } else {
                current = current
                    .offset(Self::PrintOperands(this, c"movlps".as_ptr(), XMMREG_OPER_OP_ORDER, current) as isize);
            }
        } else if opcode == 0x13 {
            // movlps m64, xmm1
            current = current
                .offset(Self::PrintOperands(this, c"movlps".as_ptr(), XMMOPER_XMMREG_OP_ORDER, current) as isize);
        } else if opcode == 0x16 {
            if mod_ == 3 {
                current =
                    current.offset(
                        Self::PrintOperands(this, c"movlhps".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize
                    );
            } else {
                current = current
                    .offset(Self::PrintOperands(this, c"movhps".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
            }
        } else if opcode == 0x17 {
            current = current
                .offset(Self::PrintOperands(this, c"movhps".as_ptr(), XMMOPER_XMMREG_OP_ORDER, current) as isize);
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
            Self::AppendToBuffer(this, c"nop".as_ptr(), rt::va!());
        } else if opcode == 0x28 {
            current = current
                .offset(Self::PrintOperands(this, c"movaps".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
        } else if opcode == 0x29 {
            current = current
                .offset(Self::PrintOperands(this, c"movaps".as_ptr(), XMMOPER_XMMREG_OP_ORDER, current) as isize);
        } else if opcode == 0x2E {
            current = current
                .offset(Self::PrintOperands(this, c"ucomiss".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
        } else if opcode == 0xA2 {
            // CPUID
            Self::AppendToBuffer(this, c"%s".as_ptr(), rt::va!(mnemonic));
        } else if (opcode & 0xF0) == 0x40 {
            // CMOVcc: conditional move.
            let condition = (opcode & 0x0F) as i32;
            let idesc = (cmov_instructions.p() as *const InstructionDesc).offset(condition as isize);
            (*this).byte_size_operand_ = (*idesc).byte_size_operation;
            current = current.offset(Self::PrintOperands(this, (*idesc).mnem, (*idesc).op_order_, current) as isize);
        } else if opcode == 0xC0 {
            (*this).byte_size_operand_ = true;
            current = current.offset(Self::PrintOperands(this, c"xadd".as_ptr(), OPER_REG_OP_ORDER, current) as isize);
        } else if opcode == 0xC1 {
            current = current.offset(Self::PrintOperands(this, c"xadd".as_ptr(), OPER_REG_OP_ORDER, current) as isize);
        } else if opcode == 0xC2 {
            // cmpps xmm, xmm/m128, imm8
            Self::AppendToBuffer(this, c"cmpps %s,".as_ptr(), rt::va!(Self::NameOfXMMRegister(this, regop)));
            current = current.offset(Self::PrintRightXMMOperand(this, current) as isize);
            Self::AppendToBuffer(
                this,
                c",%s".as_ptr(),
                rt::va!(*(cmp_pseudo_op.p() as *const *const i8).offset(*current as isize)),
            );
            current = current.add(1);
        } else if opcode == 0xC6 {
            // shufps xmm, xmm/m128, imm8
            Self::AppendToBuffer(this, c"shufps %s,".as_ptr(), rt::va!(Self::NameOfXMMRegister(this, regop)));
            current = current.offset(Self::PrintRightXMMOperand(this, current) as isize);
            Self::AppendToBuffer(this, c",%d".as_ptr(), rt::va!(*current as i32));
            current = current.add(1);
        } else if opcode >= 0xC8 && opcode <= 0xCF {
            // bswap
            let reg = (opcode as i32).wrapping_sub(0xC8) | if Self::rex_b(this) { 8 } else { 0 };
            Self::AppendToBuffer(
                this,
                c"bswap%c %s".as_ptr(),
                rt::va!(Self::operand_size_code(this) as i32, Self::NameOfCPURegister(this, reg)),
            );
        } else if opcode == 0x50 {
            // movmskps reg, xmm
            Self::AppendToBuffer(this, c"movmskps %s,".as_ptr(), rt::va!(Self::NameOfCPURegister(this, regop)));
            current = current.offset(Self::PrintRightXMMOperand(this, current) as isize);
        } else if (opcode & 0xF0) == 0x80 {
            // Jcc: Conditional jump (branch).
            current = data.offset(Self::JumpConditional(this, data) as isize);
        } else if opcode == 0xBE || opcode == 0xBF || opcode == 0xB6 || opcode == 0xB7 || opcode == 0xAF {
            // Size-extending moves, IMUL.
            current = current.offset(Self::PrintOperands(this, mnemonic, REG_OPER_OP_ORDER, current) as isize);
        } else if (opcode & 0xF0) == 0x90 {
            // SETcc: Set byte on condition. Needs pointer to beginning of instruction.
            current = data.offset(Self::SetCC(this, data) as isize);
        } else if opcode == 0xA3 || opcode == 0xA5 || opcode == 0xAB || opcode == 0xAD {
            // BT (bit test), SHLD, BTS (bit test and set),
            // SHRD (double-precision shift)
            Self::AppendToBuffer(this, c"%s ".as_ptr(), rt::va!(mnemonic));
            current = current.offset(Self::PrintRightOperand(this, current) as isize);
            if opcode == 0xAB || opcode == 0xA3 {
                // bt and bts don't use the cl register.
                Self::AppendToBuffer(this, c",%s".as_ptr(), rt::va!(Self::NameOfCPURegister(this, regop)));
            } else {
                Self::AppendToBuffer(this, c",%s,cl".as_ptr(), rt::va!(Self::NameOfCPURegister(this, regop)));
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
            Self::AppendToBuffer(this, c"%s ".as_ptr(), rt::va!(mnemonic));
            current = current.offset(Self::PrintRightOperand(this, current) as isize);
            Self::AppendToBuffer(this, c",%d".as_ptr(), rt::va!(*current as i32));
            current = current.add(1);
        } else if opcode == 0xB8 || opcode == 0xBC || opcode == 0xBD {
            // POPCNT, CTZ, CLZ.
            Self::AppendToBuffer(this, c"%s%c ".as_ptr(), rt::va!(mnemonic, Self::operand_size_code(this) as i32));
            Self::AppendToBuffer(this, c"%s,".as_ptr(), rt::va!(Self::NameOfCPURegister(this, regop)));
            current = current.offset(Self::PrintRightOperand(this, current) as isize);
        } else if opcode == 0x0B {
            Self::AppendToBuffer(this, c"ud2".as_ptr(), rt::va!());
        } else if opcode == 0xB0 || opcode == 0xB1 {
            // CMPXCHG.
            if opcode == 0xB0 {
                (*this).byte_size_operand_ = true;
            }
            current = current.offset(Self::PrintOperands(this, mnemonic, OPER_REG_OP_ORDER, current) as isize);
        } else if opcode == 0xAE && (*data.add(2) & 0xF8) == 0xF0 {
            Self::AppendToBuffer(this, c"mfence".as_ptr(), rt::va!());
            current = data.add(3);
        } else if opcode == 0xAE && (*data.add(2) & 0xF8) == 0xE8 {
            Self::AppendToBuffer(this, c"lfence".as_ptr(), rt::va!());
            current = data.add(3);
        } else if opcode == 0xAE && regop == 3 && mod_ != 3 {
            Self::AppendToBuffer(this, c"stmxcsr ".as_ptr(), rt::va!());
            current = current.offset(Self::PrintRightOperand(this, current) as isize);
        } else if opcode == 0x51 {
            current = current
                .offset(Self::PrintOperands(this, c"sqrtps".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
        } else if opcode == 0x52 {
            current = current
                .offset(Self::PrintOperands(this, c"rsqrtps".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
        } else if opcode == 0x53 {
            current =
                current.offset(Self::PrintOperands(this, c"rcpps".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
        } else if opcode == 0x5A {
            current = current
                .offset(Self::PrintOperands(this, c"cvtps2pd".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
        } else if opcode == 0x5B {
            current = current
                .offset(Self::PrintOperands(this, c"cvtdq2ps".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
        } else if opcode == 0x14 {
            current = current
                .offset(Self::PrintOperands(this, c"unpcklps".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
        } else if opcode == 0x54 {
            current =
                current.offset(Self::PrintOperands(this, c"andps".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
        } else if opcode == 0x55 {
            current = current
                .offset(Self::PrintOperands(this, c"andnps".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
        } else if opcode == 0x56 {
            current =
                current.offset(Self::PrintOperands(this, c"orps".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
        } else if opcode == 0x57 {
            current =
                current.offset(Self::PrintOperands(this, c"xorps".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
        } else if opcode == 0x58 {
            current =
                current.offset(Self::PrintOperands(this, c"addps".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
        } else if opcode == 0x59 {
            current =
                current.offset(Self::PrintOperands(this, c"mulps".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
        } else if opcode == 0x5C {
            current =
                current.offset(Self::PrintOperands(this, c"subps".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
        } else if opcode == 0x5D {
            current =
                current.offset(Self::PrintOperands(this, c"minps".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
        } else if opcode == 0x5E {
            current =
                current.offset(Self::PrintOperands(this, c"divps".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
        } else if opcode == 0x5F {
            current =
                current.offset(Self::PrintOperands(this, c"maxps".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
            // clang-format on
        } else {
            Self::UnimplementedInstruction(this);
        }
        rt::ptr_diff(current, data) as i32
    }

    /// Handle all three-byte opcodes, which start with 0x0F38 or 0x0F3A.
    /// These instructions may be affected by an 0x66, 0xF2, or 0xF3 prefix, but we
    /// only have instructions prefixed with 0x66 for now.
    pub unsafe fn ThreeByteOpcodeInstruction(this: *mut Self, data: *mut u8) -> i32 {
        // Only support 3-byte opcodes prefixed with 0x66 for now.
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
                    current =
                        current
                            .offset(Self::PrintOperands(this, c"pblendvb".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current)
                                as isize);
                    Self::AppendToBuffer(this, c",<xmm0>".as_ptr(), rt::va!());
                }
                20 => {
                    current =
                        current
                            .offset(Self::PrintOperands(this, c"blendvps".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current)
                                as isize);
                    Self::AppendToBuffer(this, c",<xmm0>".as_ptr(), rt::va!());
                }
                21 => {
                    current =
                        current
                            .offset(Self::PrintOperands(this, c"blendvpd".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current)
                                as isize);
                    Self::AppendToBuffer(this, c",<xmm0>".as_ptr(), rt::va!());
                }
                0 => {
                    current =
                        current
                            .offset(Self::PrintOperands(this, c"pshufb".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current)
                                as isize);
                }
                1 => {
                    current =
                        current
                            .offset(Self::PrintOperands(this, c"phaddw".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current)
                                as isize);
                }
                2 => {
                    current =
                        current
                            .offset(Self::PrintOperands(this, c"phaddd".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current)
                                as isize);
                }
                4 => {
                    current = current.offset(Self::PrintOperands(
                        this,
                        c"pmaddubsw".as_ptr(),
                        XMMREG_XMMOPER_OP_ORDER,
                        current,
                    ) as isize);
                }
                8 => {
                    current =
                        current
                            .offset(Self::PrintOperands(this, c"psignb".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current)
                                as isize);
                }
                9 => {
                    current =
                        current
                            .offset(Self::PrintOperands(this, c"psignw".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current)
                                as isize);
                }
                10 => {
                    current =
                        current
                            .offset(Self::PrintOperands(this, c"psignd".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current)
                                as isize);
                }
                11 => {
                    current =
                        current
                            .offset(Self::PrintOperands(this, c"pmulhrsw".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current)
                                as isize);
                }
                28 => {
                    current =
                        current.offset(
                            Self::PrintOperands(this, c"pabsb".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize
                        );
                }
                29 => {
                    current =
                        current.offset(
                            Self::PrintOperands(this, c"pabsw".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize
                        );
                }
                30 => {
                    current =
                        current.offset(
                            Self::PrintOperands(this, c"pabsd".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize
                        );
                }
                40 => {
                    current =
                        current
                            .offset(Self::PrintOperands(this, c"pmuldq".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current)
                                as isize);
                }
                41 => {
                    current =
                        current
                            .offset(Self::PrintOperands(this, c"pcmpeqq".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current)
                                as isize);
                }
                43 => {
                    current =
                        current
                            .offset(Self::PrintOperands(this, c"packusdw".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current)
                                as isize);
                }
                56 => {
                    current =
                        current
                            .offset(Self::PrintOperands(this, c"pminsb".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current)
                                as isize);
                }
                57 => {
                    current =
                        current
                            .offset(Self::PrintOperands(this, c"pminsd".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current)
                                as isize);
                }
                58 => {
                    current =
                        current
                            .offset(Self::PrintOperands(this, c"pminuw".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current)
                                as isize);
                }
                59 => {
                    current =
                        current
                            .offset(Self::PrintOperands(this, c"pminud".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current)
                                as isize);
                }
                60 => {
                    current =
                        current
                            .offset(Self::PrintOperands(this, c"pmaxsb".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current)
                                as isize);
                }
                61 => {
                    current =
                        current
                            .offset(Self::PrintOperands(this, c"pmaxsd".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current)
                                as isize);
                }
                62 => {
                    current =
                        current
                            .offset(Self::PrintOperands(this, c"pmaxuw".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current)
                                as isize);
                }
                63 => {
                    current =
                        current
                            .offset(Self::PrintOperands(this, c"pmaxud".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current)
                                as isize);
                }
                64 => {
                    current =
                        current
                            .offset(Self::PrintOperands(this, c"pmulld".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current)
                                as isize);
                }
                23 => {
                    current =
                        current.offset(
                            Self::PrintOperands(this, c"ptest".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize
                        );
                }
                32 => {
                    current =
                        current
                            .offset(Self::PrintOperands(this, c"pmovsxbw".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current)
                                as isize);
                }
                35 => {
                    current =
                        current
                            .offset(Self::PrintOperands(this, c"pmovsxwd".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current)
                                as isize);
                }
                37 => {
                    current =
                        current
                            .offset(Self::PrintOperands(this, c"pmovsxdq".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current)
                                as isize);
                }
                48 => {
                    current =
                        current
                            .offset(Self::PrintOperands(this, c"pmovzxbw".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current)
                                as isize);
                }
                49 => {
                    current =
                        current
                            .offset(Self::PrintOperands(this, c"pmovzxbd".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current)
                                as isize);
                }
                51 => {
                    current =
                        current
                            .offset(Self::PrintOperands(this, c"pmovzxwd".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current)
                                as isize);
                }
                53 => {
                    current =
                        current
                            .offset(Self::PrintOperands(this, c"pmovzxdq".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current)
                                as isize);
                }
                55 => {
                    current =
                        current
                            .offset(Self::PrintOperands(this, c"pcmpgtq".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current)
                                as isize);
                }
                _ => {
                    Self::UnimplementedInstruction(this);
                }
            }
        } else if third_byte == 0x17 {
            current = current
                .offset(Self::PrintOperands(this, c"extractps".as_ptr(), OPER_XMMREG_OP_ORDER, current) as isize);
            Self::AppendToBuffer(this, c",%d".as_ptr(), rt::va!((*current & 3) as i32));
            current = current.add(1);
        } else if third_byte == 8 {
            current = current
                .offset(Self::PrintOperands(this, c"roundps".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
            Self::AppendToBuffer(this, c",0x%x".as_ptr(), rt::va!((*current & 3) as i32));
            current = current.add(1);
        } else if third_byte == 9 {
            current = current
                .offset(Self::PrintOperands(this, c"roundpd".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
            Self::AppendToBuffer(this, c",0x%x".as_ptr(), rt::va!((*current & 3) as i32));
            current = current.add(1);
        } else if third_byte == 0x0A {
            current = current
                .offset(Self::PrintOperands(this, c"roundss".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
            Self::AppendToBuffer(this, c",0x%x".as_ptr(), rt::va!((*current & 3) as i32));
            current = current.add(1);
        } else if third_byte == 0x0B {
            current = current
                .offset(Self::PrintOperands(this, c"roundsd".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
            Self::AppendToBuffer(this, c",0x%x".as_ptr(), rt::va!((*current & 3) as i32));
            current = current.add(1);
        } else if third_byte == 0x0E {
            current = current
                .offset(Self::PrintOperands(this, c"pblendw".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
            Self::AppendToBuffer(this, c",0x%x".as_ptr(), rt::va!(*current as i32));
            current = current.add(1);
        } else if third_byte == 0x0F {
            current = current
                .offset(Self::PrintOperands(this, c"palignr".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
            Self::AppendToBuffer(this, c",0x%x".as_ptr(), rt::va!(*current as i32));
            current = current.add(1);
        } else if third_byte == 0x14 {
            current =
                current.offset(Self::PrintOperands(this, c"pextrb".as_ptr(), OPER_XMMREG_OP_ORDER, current) as isize);
            Self::AppendToBuffer(this, c",%d".as_ptr(), rt::va!((*current & 0xf) as i32));
            current = current.add(1);
        } else if third_byte == 0x15 {
            current =
                current.offset(Self::PrintOperands(this, c"pextrw".as_ptr(), OPER_XMMREG_OP_ORDER, current) as isize);
            Self::AppendToBuffer(this, c",%d".as_ptr(), rt::va!((*current & 7) as i32));
            current = current.add(1);
        } else if third_byte == 0x16 {
            let mnem = if Self::rex_w(this) {
                c"pextrq".as_ptr() as *const [i8; 7]
            } else {
                c"pextrd".as_ptr() as *const [i8; 7]
            } as *const i8;
            current = current.offset(Self::PrintOperands(this, mnem, OPER_XMMREG_OP_ORDER, current) as isize);
            Self::AppendToBuffer(this, c",%d".as_ptr(), rt::va!((*current & 3) as i32));
            current = current.add(1);
        } else if third_byte == 0x20 {
            current =
                current.offset(Self::PrintOperands(this, c"pinsrb".as_ptr(), XMMREG_OPER_OP_ORDER, current) as isize);
            Self::AppendToBuffer(this, c",%d".as_ptr(), rt::va!((*current & 0xf) as i32));
            current = current.add(1);
        } else if third_byte == 0x21 {
            current = current
                .offset(Self::PrintOperands(this, c"insertps".as_ptr(), XMMREG_XMMOPER_OP_ORDER, current) as isize);
            Self::AppendToBuffer(this, c",0x%x".as_ptr(), rt::va!(*current as i32));
            current = current.add(1);
        } else if third_byte == 0x22 {
            let mnem = if Self::rex_w(this) {
                c"pinsrq".as_ptr() as *const [i8; 7]
            } else {
                c"pinsrd".as_ptr() as *const [i8; 7]
            } as *const i8;
            current = current.offset(Self::PrintOperands(this, mnem, XMMREG_OPER_OP_ORDER, current) as isize);
            Self::AppendToBuffer(this, c",%d".as_ptr(), rt::va!((*current & 3) as i32));
            current = current.add(1);
        } else {
            Self::UnimplementedInstruction(this);
        }
        rt::ptr_diff(current, data) as i32
    }

    /// Mnemonics for two-byte opcode instructions starting with 0x0F.
    /// The argument is the second byte of the two-byte opcode.
    /// Returns nullptr if the instruction is not handled here.
    pub unsafe fn TwoByteMnemonic(this: *mut Self, opcode: u8) -> *const i8 {
        if opcode >= 0xC8 && opcode <= 0xCF {
            return c"bswap".as_ptr();
        }
        match opcode {
            31 => c"nop".as_ptr(),
            // F2/F3 prefix.
            42 => {
                (if (*this).group_1_prefix_ == 0xF2 {
                    c"cvtsi2sd".as_ptr() as *const [i8; 9]
                } else {
                    c"cvtsi2ss".as_ptr() as *const [i8; 9]
                }) as *const i8
            }
            // F2/F3 prefix.
            81 => {
                (if (*this).group_1_prefix_ == 0xF2 {
                    c"sqrtsd".as_ptr() as *const [i8; 7]
                } else {
                    c"sqrtss".as_ptr() as *const [i8; 7]
                }) as *const i8
            }
            // F2/F3 prefix.
            88 => {
                (if (*this).group_1_prefix_ == 0xF2 {
                    c"addsd".as_ptr() as *const [i8; 6]
                } else {
                    c"addss".as_ptr() as *const [i8; 6]
                }) as *const i8
            }
            // F2/F3 prefix.
            89 => {
                (if (*this).group_1_prefix_ == 0xF2 {
                    c"mulsd".as_ptr() as *const [i8; 6]
                } else {
                    c"mulss".as_ptr() as *const [i8; 6]
                }) as *const i8
            }
            // F2/F3 prefix.
            90 => {
                (if (*this).group_1_prefix_ == 0xF2 {
                    c"cvtsd2ss".as_ptr() as *const [i8; 9]
                } else {
                    c"cvtss2sd".as_ptr() as *const [i8; 9]
                }) as *const i8
            }
            // F2/F3 prefix.
            91 => c"cvttps2dq".as_ptr(),
            // F2/F3 prefix.
            93 => {
                (if (*this).group_1_prefix_ == 0xF2 {
                    c"minsd".as_ptr() as *const [i8; 6]
                } else {
                    c"minss".as_ptr() as *const [i8; 6]
                }) as *const i8
            }
            // F2/F3 prefix.
            92 => {
                (if (*this).group_1_prefix_ == 0xF2 {
                    c"subsd".as_ptr() as *const [i8; 6]
                } else {
                    c"subss".as_ptr() as *const [i8; 6]
                }) as *const i8
            }
            // F2/F3 prefix.
            94 => {
                (if (*this).group_1_prefix_ == 0xF2 {
                    c"divsd".as_ptr() as *const [i8; 6]
                } else {
                    c"divss".as_ptr() as *const [i8; 6]
                }) as *const i8
            }
            // F2/F3 prefix.
            95 => {
                (if (*this).group_1_prefix_ == 0xF2 {
                    c"maxsd".as_ptr() as *const [i8; 6]
                } else {
                    c"maxss".as_ptr() as *const [i8; 6]
                }) as *const i8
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
            _ => std::ptr::null::<i8>(),
        }
    }

    /// Returns number of bytes used, including *data.
    pub unsafe fn APXInstruction(this: *mut Self, mut data: *mut u8) -> i32 {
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
        // Synthesize rex_ for PrintRightOperand.
        let mut synth_rex: u8 = 0x40;
        if ((*this).evex_byte1_ & 0x80) == 0 {
            synth_rex |= 4;
        }
        if ((*this).evex_byte1_ & 0x40) == 0 {
            synth_rex |= 2;
        }
        if ((*this).evex_byte1_ & 0x20) == 0 {
            synth_rex |= 1;
        }
        if is_w {
            synth_rex |= 8;
        }
        Self::setRex(this, synth_rex);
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
            let cc_suffix = *(conditional_code_suffix.p() as *const *const i8).offset(scc as isize);
            match opcode {
                56 => {
                    Self::AppendToBuffer(this, c"ccmpb%s ".as_ptr(), rt::va!(cc_suffix));
                    data = data.offset(Self::PrintRightByteOperand(this, data) as isize);
                    Self::AppendToBuffer(
                        this,
                        c",%s".as_ptr(),
                        rt::va!(Self::NameOfByteCPURegister(this, full_regop & 0xF)),
                    );
                }
                57 => {
                    Self::AppendToBuffer(this, c"ccmp%s%c ".as_ptr(), rt::va!(cc_suffix, size_code as i32));
                    data = data.offset(Self::PrintRightOperand(this, data) as isize);
                    Self::AppendToBuffer(
                        this,
                        c",%s".as_ptr(),
                        rt::va!(Self::NameOfCPURegister(this, full_regop & 0xF)),
                    );
                }
                58 => {
                    Self::AppendToBuffer(
                        this,
                        c"ccmpb%s %s,".as_ptr(),
                        rt::va!(cc_suffix, Self::NameOfByteCPURegister(this, full_regop & 0xF)),
                    );
                    data = data.offset(Self::PrintRightByteOperand(this, data) as isize);
                }
                59 => {
                    Self::AppendToBuffer(
                        this,
                        c"ccmp%s%c %s,".as_ptr(),
                        rt::va!(cc_suffix, size_code as i32, Self::NameOfCPURegister(this, full_regop & 0xF)),
                    );
                    data = data.offset(Self::PrintRightOperand(this, data) as isize);
                }
                128 => {
                    Self::AppendToBuffer(this, c"ccmpb%s ".as_ptr(), rt::va!(cc_suffix));
                    data = data.offset(Self::PrintRightByteOperand(this, data) as isize);
                    Self::AppendToBuffer(this, c",0x%x".as_ptr(), rt::va!(*data as i32));
                    data = data.add(1);
                }
                129 => {
                    Self::AppendToBuffer(this, c"ccmp%s%c ".as_ptr(), rt::va!(cc_suffix, size_code as i32));
                    data = data.offset(Self::PrintRightOperand(this, data) as isize);
                    if Self::evex_pp_66(this) {
                        Self::AppendToBuffer(this, c",0x%x".as_ptr(), rt::va!(Imm16(data) as i32));
                        data = data.add(2);
                    } else {
                        Self::AppendToBuffer(this, c",0x%x".as_ptr(), rt::va!(Imm32(data)));
                        data = data.add(4);
                    }
                }
                131 => {
                    Self::AppendToBuffer(this, c"ccmp%s%c ".as_ptr(), rt::va!(cc_suffix, size_code as i32));
                    data = data.offset(Self::PrintRightOperand(this, data) as isize);
                    Self::AppendToBuffer(this, c",0x%x".as_ptr(), rt::va!(Imm8(data) as i32));
                    data = data.add(1);
                }
                132 => {
                    Self::AppendToBuffer(this, c"ctestb%s ".as_ptr(), rt::va!(cc_suffix));
                    data = data.offset(Self::PrintRightByteOperand(this, data) as isize);
                    Self::AppendToBuffer(
                        this,
                        c",%s".as_ptr(),
                        rt::va!(Self::NameOfByteCPURegister(this, full_regop & 0xF)),
                    );
                }
                133 => {
                    Self::AppendToBuffer(this, c"ctest%s%c ".as_ptr(), rt::va!(cc_suffix, size_code as i32));
                    data = data.offset(Self::PrintRightOperand(this, data) as isize);
                    Self::AppendToBuffer(
                        this,
                        c",%s".as_ptr(),
                        rt::va!(Self::NameOfCPURegister(this, full_regop & 0xF)),
                    );
                }
                246 => {
                    Self::AppendToBuffer(this, c"ctestb%s ".as_ptr(), rt::va!(cc_suffix));
                    data = data.offset(Self::PrintRightByteOperand(this, data) as isize);
                    Self::AppendToBuffer(this, c",0x%x".as_ptr(), rt::va!(*data as i32));
                    data = data.add(1);
                }
                247 => {
                    Self::AppendToBuffer(this, c"ctest%s%c ".as_ptr(), rt::va!(cc_suffix, size_code as i32));
                    data = data.offset(Self::PrintRightOperand(this, data) as isize);
                    if Self::evex_pp_66(this) {
                        Self::AppendToBuffer(this, c",0x%x".as_ptr(), rt::va!(Imm16(data) as i32));
                        data = data.add(2);
                    } else {
                        Self::AppendToBuffer(this, c",0x%x".as_ptr(), rt::va!(Imm32(data)));
                        data = data.add(4);
                    }
                }
                _ => {
                    Self::UnimplementedInstruction(this);
                    data = data.add(1);
                }
            }
            return rt::ptr_diff(data, start) as i32;
        }
        // SETZUCC.
        if Self::evex_pp_f2(this) && has_nd && opcode >= 0x40 && opcode <= 0x4F {
            let cc = (opcode as i32).wrapping_sub(0x40);
            let cc_suffix = *(conditional_code_suffix.p() as *const *const i8).offset(cc as isize);
            Self::AppendToBuffer(this, c"setzu%s ".as_ptr(), rt::va!(cc_suffix));
            data = data.offset(Self::PrintRightOperand(this, data) as isize);
            return rt::ptr_diff(data, start) as i32;
        }
        // CMOVcc and CFCMOVcc.
        if opcode >= 0x40 && opcode <= 0x4F {
            let cc = (opcode as i32).wrapping_sub(0x40);
            let cc_suffix = *(conditional_code_suffix.p() as *const *const i8).offset(cc as isize);
            let nf_set = ((*this).evex_byte3_ & 4) != 0;
            if !has_nd && nf_set {
                Self::AppendToBuffer(
                    this,
                    c"cmov%s%c %s,%s,".as_ptr(),
                    rt::va!(
                        cc_suffix,
                        size_code as i32,
                        Self::NameOfCPURegister(this, ndd_reg & 0xF),
                        Self::NameOfCPURegister(this, full_regop & 0xF)
                    ),
                );
                data = data.offset(Self::PrintRightOperand(this, data) as isize);
            } else if !has_nd && !nf_set {
                Self::AppendToBuffer(
                    this,
                    c"cfcmov%s%c %s,".as_ptr(),
                    rt::va!(cc_suffix, size_code as i32, Self::NameOfCPURegister(this, full_regop & 0xF)),
                );
                data = data.offset(Self::PrintRightOperand(this, data) as isize);
            } else if has_nd && !nf_set {
                Self::AppendToBuffer(this, c"cfcmov%s%c ".as_ptr(), rt::va!(cc_suffix, size_code as i32));
                data = data.offset(Self::PrintRightOperand(this, data) as isize);
                Self::AppendToBuffer(this, c",%s".as_ptr(), rt::va!(Self::NameOfCPURegister(this, full_regop & 0xF)));
            } else {
                Self::AppendToBuffer(
                    this,
                    c"cfcmov%s%c %s,%s,".as_ptr(),
                    rt::va!(
                        cc_suffix,
                        size_code as i32,
                        Self::NameOfCPURegister(this, ndd_reg & 0xF),
                        Self::NameOfCPURegister(this, full_regop & 0xF)
                    ),
                );
                data = data.offset(Self::PrintRightOperand(this, data) as isize);
            }
            return rt::ptr_diff(data, start) as i32;
        }
        // NDD arithmetic.
        if has_nd {
            let mut mnem: *const i8 = std::ptr::null::<i8>();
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
                        Self::AppendToBuffer(
                            this,
                            c"%sb %s,%s,".as_ptr(),
                            rt::va!(
                                mnem,
                                Self::NameOfByteCPURegister(this, ndd_reg & 0xF),
                                Self::NameOfByteCPURegister(this, full_regop & 0xF)
                            ),
                        );
                        data = data.offset(Self::PrintRightByteOperand(this, data) as isize);
                    } else {
                        Self::AppendToBuffer(
                            this,
                            c"%sb %s,".as_ptr(),
                            rt::va!(mnem, Self::NameOfByteCPURegister(this, ndd_reg & 0xF)),
                        );
                        data = data.offset(Self::PrintRightByteOperand(this, data) as isize);
                        Self::AppendToBuffer(
                            this,
                            c",%s".as_ptr(),
                            rt::va!(Self::NameOfByteCPURegister(this, full_regop & 0xF)),
                        );
                    }
                } else if reg_is_dst {
                    Self::AppendToBuffer(
                        this,
                        c"%s%c %s,%s,".as_ptr(),
                        rt::va!(
                            mnem,
                            size_code as i32,
                            Self::NameOfCPURegister(this, ndd_reg & 0xF),
                            Self::NameOfCPURegister(this, full_regop & 0xF)
                        ),
                    );
                    data = data.offset(Self::PrintRightOperand(this, data) as isize);
                } else {
                    Self::AppendToBuffer(
                        this,
                        c"%s%c %s,".as_ptr(),
                        rt::va!(mnem, size_code as i32, Self::NameOfCPURegister(this, ndd_reg & 0xF)),
                    );
                    data = data.offset(Self::PrintRightOperand(this, data) as isize);
                    Self::AppendToBuffer(
                        this,
                        c",%s".as_ptr(),
                        rt::va!(Self::NameOfCPURegister(this, full_regop & 0xF)),
                    );
                }
                return rt::ptr_diff(data, start) as i32;
            }
            // NDD immediate arithmetic.
            if opcode == 0x80 || opcode == 0x81 || opcode == 0x83 {
                let mut imm_mnem: *const i8 = std::ptr::null::<i8>();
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
                    Self::AppendToBuffer(
                        this,
                        c"%sb %s,".as_ptr(),
                        rt::va!(imm_mnem, Self::NameOfByteCPURegister(this, ndd_reg & 0xF)),
                    );
                    data = data.offset(Self::PrintRightByteOperand(this, data) as isize);
                    Self::AppendToBuffer(this, c",0x%x".as_ptr(), rt::va!(*data as i32));
                    data = data.add(1);
                } else if opcode == 0x83 {
                    Self::AppendToBuffer(
                        this,
                        c"%s%c %s,".as_ptr(),
                        rt::va!(imm_mnem, size_code as i32, Self::NameOfCPURegister(this, ndd_reg & 0xF)),
                    );
                    data = data.offset(Self::PrintRightOperand(this, data) as isize);
                    Self::AppendToBuffer(this, c",0x%x".as_ptr(), rt::va!(Imm8(data) as i32));
                    data = data.add(1);
                } else {
                    // 0x81
                    Self::AppendToBuffer(
                        this,
                        c"%s%c %s,".as_ptr(),
                        rt::va!(imm_mnem, size_code as i32, Self::NameOfCPURegister(this, ndd_reg & 0xF)),
                    );
                    data = data.offset(Self::PrintRightOperand(this, data) as isize);
                    if Self::evex_pp_66(this) {
                        Self::AppendToBuffer(this, c",0x%x".as_ptr(), rt::va!(Imm16(data) as i32));
                        data = data.add(2);
                    } else {
                        Self::AppendToBuffer(this, c",0x%x".as_ptr(), rt::va!(Imm32(data)));
                        data = data.add(4);
                    }
                }
                return rt::ptr_diff(data, start) as i32;
            }
            // NDD NOT/NEG.
            if opcode == 0xF7 || opcode == 0xF6 {
                let subcode = regop & 7;
                let mut f7_mnem: *const i8 = std::ptr::null::<i8>();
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
                        Self::AppendToBuffer(
                            this,
                            c"%sb %s,".as_ptr(),
                            rt::va!(f7_mnem, Self::NameOfByteCPURegister(this, ndd_reg & 0xF)),
                        );
                        data = data.offset(Self::PrintRightByteOperand(this, data) as isize);
                    } else {
                        Self::AppendToBuffer(
                            this,
                            c"%s%c %s,".as_ptr(),
                            rt::va!(f7_mnem, size_code as i32, Self::NameOfCPURegister(this, ndd_reg & 0xF)),
                        );
                        data = data.offset(Self::PrintRightOperand(this, data) as isize);
                    }
                    return rt::ptr_diff(data, start) as i32;
                }
            }
            // NDD shift.
            if opcode == 0xC1 || opcode == 0xD1 || opcode == 0xD3 {
                let mut shift_mnem: *const i8 = std::ptr::null::<i8>();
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
                    Self::AppendToBuffer(
                        this,
                        c"%s%c %s,".as_ptr(),
                        rt::va!(shift_mnem, size_code as i32, Self::NameOfCPURegister(this, ndd_reg & 0xF)),
                    );
                    data = data.offset(Self::PrintRightOperand(this, data) as isize);
                    if opcode == 0xC1 {
                        Self::AppendToBuffer(this, c",0x%x".as_ptr(), rt::va!(*data as i32));
                        data = data.add(1);
                    } else if opcode == 0xD1 {
                        Self::AppendToBuffer(this, c",1".as_ptr(), rt::va!());
                    } else {
                        Self::AppendToBuffer(this, c",cl".as_ptr(), rt::va!());
                    }
                    return rt::ptr_diff(data, start) as i32;
                }
            }
            // NDD imul.
            if opcode == 0xAF {
                Self::AppendToBuffer(
                    this,
                    c"imul%c %s,%s,".as_ptr(),
                    rt::va!(
                        size_code as i32,
                        Self::NameOfCPURegister(this, ndd_reg & 0xF),
                        Self::NameOfCPURegister(this, full_regop & 0xF)
                    ),
                );
                data = data.offset(Self::PrintRightOperand(this, data) as isize);
                return rt::ptr_diff(data, start) as i32;
            }
            // Push2/Pop2.
            if opcode == 0xFF {
                let subcode = regop & 7;
                if subcode == 6 {
                    let is_pq = is_w;
                    Self::AppendToBuffer(
                        this,
                        c"%s %s,%s".as_ptr(),
                        rt::va!(
                            if is_pq { c"push2pq".as_ptr() } else { c"push2q".as_ptr() },
                            Self::NameOfCPURegister(this, ndd_reg & 0xF),
                            Self::NameOfCPURegister(this, full_rm & 0xF)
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
                    Self::AppendToBuffer(
                        this,
                        c"%s %s,%s".as_ptr(),
                        rt::va!(
                            if is_pq { c"pop2pq".as_ptr() } else { c"pop2q".as_ptr() },
                            Self::NameOfCPURegister(this, ndd_reg & 0xF),
                            Self::NameOfCPURegister(this, full_rm & 0xF)
                        ),
                    );
                    data = data.add(1); // modrm
                    return rt::ptr_diff(data, start) as i32;
                }
            }
        }
        Self::UnimplementedInstruction(this);
        rt::ptr_diff(data, start) as i32
    }

    /// Returns number of bytes used, including *data.
    pub unsafe fn REX2Instruction(this: *mut Self, mut data: *mut u8) -> i32 {
        let start = data;
        let is_map1 = Self::rex2_m(this);
        let is_w = Self::rex2_w(this);
        // Synthesize rex_ for PrintRightOperand.
        let mut synth_rex: u8 = 0x40;
        if ((*this).rex2_byte1_ & 4) != 0 {
            synth_rex |= 4;
        }
        if ((*this).rex2_byte1_ & 2) != 0 {
            synth_rex |= 2;
        }
        if ((*this).rex2_byte1_ & 1) != 0 {
            synth_rex |= 1;
        }
        if is_w {
            synth_rex |= 8;
        }
        Self::setRex(this, synth_rex);
        let opcode = *data;
        data = data.add(1);
        if !is_map1 {
            if opcode >= 0x50 && opcode <= 0x57 {
                let reg = Self::rex2_base_reg(this, (opcode & 7) as i32);
                Self::AppendToBuffer(this, c"pushpq %s".as_ptr(), rt::va!(Self::NameOfCPURegister(this, reg & 0xF)));
                return rt::ptr_diff(data, start) as i32;
            }
            if opcode >= 0x58 && opcode <= 0x5F {
                let reg = Self::rex2_base_reg(this, (opcode & 7) as i32);
                Self::AppendToBuffer(this, c"poppq %s".as_ptr(), rt::va!(Self::NameOfCPURegister(this, reg & 0xF)));
                return rt::ptr_diff(data, start) as i32;
            }
            if opcode == 0xA1 {
                let target = Imm64(data);
                Self::AppendToBuffer(this, c"jmpabs 0x%lx".as_ptr(), rt::va!(target));
                data = data.add(8);
                return rt::ptr_diff(data, start) as i32;
            }
        }
        Self::UnimplementedInstruction(this);
        rt::ptr_diff(data, start) as i32
    }

    /// Writes one disassembled instruction into 'buffer' (0-terminated).
    /// Returns the length of the disassembled machine instruction in bytes.
    /// Disassembles the instruction at instr, and writes it into out_buffer.
    pub unsafe fn InstructionDecode(this: *mut Self, out_buffer: base_Vector_02473<i8>, instr: *mut u8) -> i32 {
        (*this).tmp_buffer_pos_ = 0; // starting to write as position 0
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
                (*this).operand_size_ = current;
            } else if (current & 0xF0) == 0x40 {
                // REX prefix.
                Self::setRex(this, current);
                if Self::rex_w(this) {
                    Self::AppendToBuffer(this, c"REX.W ".as_ptr(), rt::va!());
                }
            } else if (current & 0xFE) == 0xF2 {
                // Group 1 prefix (0xF2 or 0xF3).
                (*this).group_1_prefix_ = current;
            } else if current as i32 == LOCK_PREFIX as i32 {
                Self::AppendToBuffer(this, c"lock ".as_ptr(), rt::va!());
            } else if current as i32 == VEX3_PREFIX as i32 {
                (*this).vex_byte0_ = current;
                (*this).vex_byte1_ = *data.add(1);
                (*this).vex_byte2_ = *data.add(2);
                Self::setRex(
                    this,
                    (0x40 | (!((*this).vex_byte1_ as i32 >> 5) & 7) | (((*this).vex_byte2_ as i32 >> 4) & 8)) as u8,
                );
                data = data.add(3);
                // Vex is the last prefix.
                break;
            } else if current as i32 == VEX2_PREFIX as i32 {
                (*this).vex_byte0_ = current;
                (*this).vex_byte1_ = *data.add(1);
                Self::setRex(this, (0x40 | (!((*this).vex_byte1_ as i32 >> 5) & 4)) as u8);
                data = data.add(2);
                // Vex is the last prefix.
                break;
            } else if current as i32 == EVEX_PREFIX as i32 {
                (*this).evex_byte0_ = current;
                (*this).evex_byte1_ = *data.add(1);
                (*this).evex_byte2_ = *data.add(2);
                (*this).evex_byte3_ = *data.add(3);
                data = data.add(4);
                // EVEX is the last prefix.
                break;
            } else if current as i32 == REX2_PREFIX as i32 {
                (*this).rex2_byte0_ = current;
                (*this).rex2_byte1_ = *data.add(1);
                data = data.add(2);
                // REX2 is the last prefix.
                break;
            } else if current as i32 == SEGMENT_FS_OVERRIDE_PREFIX as i32 {
                (*this).segment_prefix_ = current;
            } else if current as i32 == ADDRESS_SIZE_OVERRIDE_PREFIX as i32 {
                (*this).address_size_prefix_ = current;
            } else {
                // Not a prefix - an opcode.
                break;
            }
            data = data.add(1);
        }
        // Decode AVX instructions.
        if (*this).vex_byte0_ != 0 {
            processed = true;
            data = data.offset(Self::AVXVectorInstruction(this, data) as isize);
        } else if Self::is_evex(this) {
            processed = true;
            // Route EVEX by opcode map. APX promotes legacy-integer instructions into
            // map 4, which APXInstruction decodes; every other map is an AVX10/AVX-512
            // vector instruction and shares AVXVectorInstruction with the VEX forms.
            if Self::evex_map4(this) {
                data = data.offset(Self::APXInstruction(this, data) as isize);
            } else {
                data = data.offset(Self::AVXVectorInstruction(this, data) as isize);
            }
        } else if Self::is_rex2(this) {
            processed = true;
            data = data.offset(Self::REX2Instruction(this, data) as isize);
        } else if (*this).segment_prefix_ != 0 && (*this).address_size_prefix_ != 0 {
            if *data == 0x90 && *data.add(1) == 0x90 && *data.add(2) == 0x90 {
                Self::AppendToBuffer(this, c"sscmark".as_ptr(), rt::va!());
                processed = true;
                data = data.add(3);
            }
        } else {
            let idesc = InstructionTable::Get((*this).instruction_table_, current);
            (*this).byte_size_operand_ = (*idesc).byte_size_operation;
            match (*idesc).type_ {
                ZERO_OPERANDS_INSTR => {
                    if (current >= 0xA4 && current <= 0xA7) || (current >= 0xAA && current <= 0xAD) {
                        // String move or compare operations.
                        if (*this).group_1_prefix_ as i32 == REP_PREFIX as i32 {
                            // REP.
                            Self::AppendToBuffer(this, c"rep ".as_ptr(), rt::va!());
                        }
                        Self::AppendToBuffer(
                            this,
                            c"%s%c".as_ptr(),
                            rt::va!((*idesc).mnem, Self::operand_size_code(this) as i32),
                        );
                    } else {
                        Self::AppendToBuffer(
                            this,
                            c"%s%c".as_ptr(),
                            rt::va!((*idesc).mnem, Self::operand_size_code(this) as i32),
                        );
                    }
                    data = data.add(1);
                }
                TWO_OPERANDS_INSTR => {
                    data = data.add(1);
                    data = data.offset(Self::PrintOperands(this, (*idesc).mnem, (*idesc).op_order_, data) as isize);
                }
                JUMP_CONDITIONAL_SHORT_INSTR => {
                    data = data.offset(Self::JumpConditionalShort(this, data) as isize);
                }
                REGISTER_INSTR => {
                    Self::AppendToBuffer(
                        this,
                        c"%s%c %s".as_ptr(),
                        rt::va!(
                            (*idesc).mnem,
                            Self::operand_size_code(this) as i32,
                            Self::NameOfCPURegister(this, Self::base_reg(this, (current & 7) as i32))
                        ),
                    );
                    data = data.add(1);
                }
                PUSHPOP_INSTR => {
                    Self::AppendToBuffer(
                        this,
                        c"%s %s".as_ptr(),
                        rt::va!(
                            (*idesc).mnem,
                            Self::NameOfCPURegister(this, Self::base_reg(this, (current & 7) as i32))
                        ),
                    );
                    data = data.add(1);
                }
                MOVE_REG_INSTR => {
                    let addr: *mut u8;
                    match Self::operand_size(this) {
                        Self::OPERAND_WORD_SIZE => {
                            addr = Imm16(data.add(1)) as usize as *mut u8;
                            data = data.add(3);
                        }
                        Self::OPERAND_DOUBLEWORD_SIZE => {
                            addr = Imm32_U(data.add(1)) as usize as *mut u8;
                            data = data.add(5);
                        }
                        Self::OPERAND_QUADWORD_SIZE => {
                            addr = Imm64(data.add(1)) as usize as *mut u8;
                            data = data.add(9);
                        }
                        _ => {
                            rt::fatal!(V8_Fatal, c"unreachable code");
                        }
                    }
                    Self::AppendToBuffer(
                        this,
                        c"mov%c %s,%s".as_ptr(),
                        rt::va!(
                            Self::operand_size_code(this) as i32,
                            Self::NameOfCPURegister(this, Self::base_reg(this, (current & 7) as i32)),
                            Self::NameOfAddress(this, addr)
                        ),
                    );
                }
                CALL_JUMP_INSTR => {
                    let mut addr = data.offset(Imm32(data.add(1)) as isize).add(5);
                    Self::AppendToBuffer(
                        this,
                        c"%s %s".as_ptr(),
                        rt::va!((*idesc).mnem, Self::NameOfAddress(this, addr)),
                    );
                    data = data.add(5);
                }
                SHORT_IMMEDIATE_INSTR => {
                    let imm: i32;
                    if Self::operand_size(this) == Self::OPERAND_WORD_SIZE {
                        imm = Imm16(data.add(1)) as i32;
                        data = data.add(3);
                    } else {
                        imm = Imm32(data.add(1));
                        data = data.add(5);
                    }
                    Self::AppendToBuffer(this, c"%s rax,0x%x".as_ptr(), rt::va!((*idesc).mnem, imm));
                }
                NO_INSTR => {
                    processed = false;
                }
                _ => {
                    // This type is not implemented.
                    FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!());
                }
            }
        }
        // The first byte didn't match any of the simple opcodes, so we
        // need to do special processing on it.
        if !processed {
            let on_1 = *data;
            match on_1 {
                194 => {
                    Self::AppendToBuffer(this, c"ret 0x%x".as_ptr(), rt::va!(Imm16_U(data.add(1)) as i32));
                    data = data.add(3);
                }
                // fall through
                105 | 107 => {
                    let mut count: i32 = 1;
                    count = count.wrapping_add(Self::PrintOperands(
                        this,
                        c"imul".as_ptr(),
                        REG_OPER_OP_ORDER,
                        data.offset(count as isize),
                    ));
                    Self::AppendToBuffer(this, c",0x".as_ptr(), rt::va!());
                    if *data == 0x69 {
                        count = count.wrapping_add(Self::PrintImmediate(
                            this,
                            data.offset(count as isize),
                            Self::operand_size(this),
                        ));
                    } else {
                        count = count.wrapping_add(Self::PrintImmediate(
                            this,
                            data.offset(count as isize),
                            Self::OPERAND_BYTE_SIZE,
                        ));
                    }
                    data = data.offset(count as isize);
                }
                // fall through
                // 0x81 with sign extension bit set
                128 | 129 | 131 => {
                    if on_1 == 128 {
                        (*this).byte_size_operand_ = true;
                    }
                    data = data.offset(Self::PrintImmediateOp(this, data) as isize);
                }
                15 => {
                    // Check for three-byte opcodes, 0x0F38 or 0x0F3A.
                    if *data.add(1) == 0x38 || *data.add(1) == 0x3A {
                        data = data.offset(Self::ThreeByteOpcodeInstruction(this, data) as isize);
                    } else {
                        data = data.offset(Self::TwoByteOpcodeInstruction(this, data) as isize);
                    }
                }
                143 => {
                    data = data.add(1);
                    let mut mod_: i32 = 0;
                    let mut regop: i32 = 0;
                    let mut rm: i32 = 0;
                    Self::get_modrm(this, *data, &raw mut mod_, &raw mut regop, &raw mut rm);
                    if regop == 0 {
                        Self::AppendToBuffer(this, c"pop ".as_ptr(), rt::va!());
                        data = data.offset(Self::PrintRightOperand(this, data) as isize);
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
                        Self::AppendToBuffer(
                            this,
                            c"%s%c ".as_ptr(),
                            rt::va!(mnem, Self::operand_size_code(this) as i32),
                        );
                    } else {
                        Self::AppendToBuffer(this, c"%s ".as_ptr(), rt::va!(mnem));
                    }
                    data = data.offset(Self::PrintRightOperand(this, data) as isize);
                }
                // imm32, fall through
                // imm8
                199 | 198 => {
                    let is_byte = *data == 0xC6;
                    data = data.add(1);
                    if is_byte {
                        Self::AppendToBuffer(this, c"movb ".as_ptr(), rt::va!());
                        data = data.offset(Self::PrintRightByteOperand(this, data) as isize);
                        let mut imm = *data as i32;
                        Self::AppendToBuffer(this, c",0x%x".as_ptr(), rt::va!(imm));
                        data = data.add(1);
                    } else {
                        Self::AppendToBuffer(this, c"mov%c ".as_ptr(), rt::va!(Self::operand_size_code(this) as i32));
                        data = data.offset(Self::PrintRightOperand(this, data) as isize);
                        if Self::operand_size(this) == Self::OPERAND_WORD_SIZE {
                            Self::AppendToBuffer(this, c",0x%x".as_ptr(), rt::va!(Imm16(data) as i32));
                            data = data.add(2);
                        } else {
                            Self::AppendToBuffer(this, c",0x%x".as_ptr(), rt::va!(Imm32(data)));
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
                        Self::AppendToBuffer(this, c"movb ".as_ptr(), rt::va!());
                        data = data.offset(Self::PrintRightByteOperand(this, data) as isize);
                        Self::AppendToBuffer(this, c",%s".as_ptr(), rt::va!(Self::NameOfByteCPURegister(this, regop)));
                    } else {
                        Self::AppendToBuffer(this, c"mov%c ".as_ptr(), rt::va!(Self::operand_size_code(this) as i32));
                        data = data.offset(Self::PrintRightOperand(this, data) as isize);
                        Self::AppendToBuffer(this, c",%s".as_ptr(), rt::va!(Self::NameOfCPURegister(this, regop)));
                    }
                }
                144 | 145 | 146 | 147 | 148 | 149 | 150 | 151 => {
                    let reg = (*data & 7) as i32 | if Self::rex_b(this) { 8 } else { 0 };
                    if (*this).group_1_prefix_ == 0xF3 && *data == 0x90 {
                        Self::AppendToBuffer(this, c"pause".as_ptr(), rt::va!());
                    } else if reg == 0 {
                        Self::AppendToBuffer(this, c"nop".as_ptr(), rt::va!()); // Common name for xchg rax,rax.
                    } else {
                        Self::AppendToBuffer(
                            this,
                            c"xchg%c rax,%s".as_ptr(),
                            rt::va!(Self::operand_size_code(this) as i32, Self::NameOfCPURegister(this, reg)),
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
                        Self::AppendToBuffer(
                            this,
                            c"mov%c %s,".as_ptr(),
                            rt::va!(Self::operand_size_code(this) as i32, Self::NameOfCPURegister(this, reg)),
                        );
                        data = data.offset(Self::PrintImmediate(this, data, Self::OPERAND_DOUBLEWORD_SIZE) as isize);
                    } else {
                        Self::AppendToBuffer(
                            this,
                            c"movb %s,".as_ptr(),
                            rt::va!(Self::NameOfByteCPURegister(this, reg)),
                        );
                        data = data.offset(Self::PrintImmediate(this, data, Self::OPERAND_BYTE_SIZE) as isize);
                    }
                }
                254 => {
                    data = data.add(1);
                    let mut mod_: i32 = 0;
                    let mut regop: i32 = 0;
                    let mut rm: i32 = 0;
                    Self::get_modrm(this, *data, &raw mut mod_, &raw mut regop, &raw mut rm);
                    if regop == 1 {
                        Self::AppendToBuffer(this, c"decb ".as_ptr(), rt::va!());
                        data = data.offset(Self::PrintRightByteOperand(this, data) as isize);
                    } else {
                        Self::UnimplementedInstruction(this);
                    }
                }
                104 => {
                    Self::AppendToBuffer(this, c"push 0x%x".as_ptr(), rt::va!(Imm32(data.add(1))));
                    data = data.add(5);
                }
                106 => {
                    Self::AppendToBuffer(this, c"push 0x%x".as_ptr(), rt::va!(Imm8(data.add(1)) as i32));
                    data = data.add(2);
                }
                // Fall through.
                161 | 163 => {
                    match Self::operand_size(this) {
                        Self::OPERAND_DOUBLEWORD_SIZE => {
                            let memory_location = Self::NameOfAddress(this, Imm32(data.add(1)) as usize as *mut u8);
                            if *data == 0xA1 {
                                // Opcode 0xA1
                                Self::AppendToBuffer(this, c"movzxlq rax,(%s)".as_ptr(), rt::va!(memory_location));
                            } else {
                                // Opcode 0xA3
                                Self::AppendToBuffer(this, c"movzxlq (%s),rax".as_ptr(), rt::va!(memory_location));
                            }
                            data = data.add(5);
                        }
                        Self::OPERAND_QUADWORD_SIZE => {
                            // New x64 instruction mov rax,(imm_64).
                            let memory_location = Self::NameOfAddress(this, Imm64(data.add(1)) as usize as *mut u8);
                            if *data == 0xA1 {
                                // Opcode 0xA1
                                Self::AppendToBuffer(this, c"movq rax,(%s)".as_ptr(), rt::va!(memory_location));
                            } else {
                                // Opcode 0xA3
                                Self::AppendToBuffer(this, c"movq (%s),rax".as_ptr(), rt::va!(memory_location));
                            }
                            data = data.add(9);
                        }
                        _ => {
                            Self::UnimplementedInstruction(this);
                            data = data.add(2);
                        }
                    }
                }
                168 => {
                    Self::AppendToBuffer(this, c"test al,0x%x".as_ptr(), rt::va!(Imm8_U(data.add(1)) as i32));
                    data = data.add(2);
                }
                169 => {
                    let value: isize;
                    match Self::operand_size(this) {
                        Self::OPERAND_WORD_SIZE => {
                            value = Imm16_U(data.add(1)) as isize;
                            data = data.add(3);
                        }
                        Self::OPERAND_DOUBLEWORD_SIZE => {
                            value = Imm32_U(data.add(1)) as isize;
                            data = data.add(5);
                        }
                        Self::OPERAND_QUADWORD_SIZE => {
                            value = Imm32(data.add(1)) as isize;
                            data = data.add(5);
                        }
                        _ => {
                            rt::fatal!(V8_Fatal, c"unreachable code");
                        }
                    }
                    Self::AppendToBuffer(
                        this,
                        c"test%c rax,0x%lx".as_ptr(),
                        rt::va!(Self::operand_size_code(this) as i32, value),
                    );
                }
                // fall through
                // fall through
                209 | 211 | 193 => {
                    data = data.offset(Self::ShiftInstruction(this, data) as isize);
                }
                // fall through
                // fall through
                208 | 210 | 192 => {
                    (*this).byte_size_operand_ = true;
                    data = data.offset(Self::ShiftInstruction(this, data) as isize);
                }
                // fall through
                // fall through
                // fall through
                // fall through
                // fall through
                // fall through
                217 | 218 | 219 | 220 | 221 | 222 | 223 => {
                    data = data.offset(Self::FPUInstruction(this, data) as isize);
                }
                235 => {
                    data = data.offset(Self::JumpShort(this, data) as isize);
                }
                246 | 247 => {
                    if on_1 == 246 {
                        (*this).byte_size_operand_ = true;
                    }
                    data = data.offset(Self::F6F7Instruction(this, data) as isize);
                }
                44 => {
                    Self::AppendToBuffer(this, c"subb al,0x%x".as_ptr(), rt::va!(Imm8_U(data.add(1)) as i32));
                    data = data.add(2);
                }
                60 => {
                    Self::AppendToBuffer(this, c"cmpb al,0x%x".as_ptr(), rt::va!(Imm8(data.add(1)) as i32));
                    data = data.add(2);
                }
                _ => {
                    Self::UnimplementedInstruction(this);
                    data = data.add(1);
                }
            }
        } // !processed
        if ((*this).tmp_buffer_pos_ as usize) < size_of::<__Cr_array_b7f31<i8, 128>>() {
            *__Cr_array_b7f31::<i8, 128>::op_index(&raw mut (*this).tmp_buffer_, (*this).tmp_buffer_pos_ as usize) = 0;
        }
        let instr_len = rt::ptr_diff(data, instr) as i32;
        let mut outp: i32 = 0;
        // Instruction bytes.
        let mut bp = instr;
        while bp < data {
            outp = outp.wrapping_add(SNPrintF(
                <__Cr_span_af3c9<i8>>::__Cr_new_T_465_20c53(out_buffer.op_add(outp as usize)),
                c"%02x".as_ptr(),
                rt::va!(*bp as i32),
            ));
            bp = bp.add(1);
        }
        // Indent instruction, leaving space for 10 bytes, i.e. 20 characters in hex.
        // 10-byte mov is (probably) the largest we emit.
        while outp < 20 {
            outp = outp.wrapping_add(SNPrintF(
                <__Cr_span_af3c9<i8>>::__Cr_new_T_465_20c53(out_buffer.op_add(outp as usize)),
                c"  ".as_ptr(),
                rt::va!(),
            ));
        }
        outp = outp.wrapping_add(SNPrintF(
            <__Cr_span_af3c9<i8>>::__Cr_new_T_465_20c53(out_buffer.op_add(outp as usize)),
            c" %s".as_ptr(),
            rt::va!(__Cr_array_b7f31::<i8, 128>::data(&raw mut (*this).tmp_buffer_)),
        ));
        instr_len
    }
}

// ------------------------------------------------------------------------------

pub static cpu_regs: rt::Const<[*const i8; 16]> = rt::Const::new([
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

pub static byte_cpu_regs: rt::Const<[*const i8; 16]> = rt::Const::new([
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

pub static xmm_regs: rt::Const<[*const i8; 32]> = rt::Const::new([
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

pub static ymm_regs: rt::Const<[*const i8; 32]> = rt::Const::new([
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

pub static zmm_regs: rt::Const<[*const i8; 32]> = rt::Const::new([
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

impl NameConverter {
    pub unsafe fn NameOfAddress(this: *const Self, addr: *mut u8) -> *const i8 {
        SNPrintF(
            <__Cr_span_af3c9<i8>>::__Cr_new_T_456_04e8d::<128>(&raw mut (*(this as *mut Self)).tmp_buffer_),
            c"%p".as_ptr(),
            rt::va!(addr as *mut rt::c_void),
        );
        __Cr_array_b7f31::<i8, 128>::data(&raw mut (*(this as *mut Self)).tmp_buffer_)
    }

    pub unsafe fn NameOfConstant(this: *const Self, addr: *mut u8) -> *const i8 { Self::NameOfAddress(this, addr) }

    pub unsafe fn NameOfCPURegister(this: *const Self, reg: i32) -> *const i8 {
        if 0 <= reg && reg < 16 {
            return *(cpu_regs.p() as *const *const i8).offset(reg as isize);
        }
        c"noreg".as_ptr()
    }

    pub unsafe fn NameOfByteCPURegister(this: *const Self, reg: i32) -> *const i8 {
        if 0 <= reg && reg < 16 {
            return *(byte_cpu_regs.p() as *const *const i8).offset(reg as isize);
        }
        c"noreg".as_ptr()
    }

    pub unsafe fn NameOfXMMRegister(this: *const Self, reg: i32) -> *const i8 {
        if 0 <= reg && reg < 32 {
            return *(xmm_regs.p() as *const *const i8).offset(reg as isize);
        }
        c"noxmmreg".as_ptr()
    }
}

// ------------------------------------------------------------------------------
// DisassemblerX64 implementation.

/// Forward-declare NameOfYMMRegister/NameOfZMMRegister to keep their
/// implementations with the NameConverter methods and register name arrays at
/// bottom.
pub unsafe fn NameOfYMMRegister(reg: i32) -> *const i8 {
    if 0 <= reg && reg < 32 {
        return *(ymm_regs.p() as *const *const i8).offset(reg as isize);
    }
    c"noymmreg".as_ptr()
}

pub unsafe fn NameOfZMMRegister(reg: i32) -> *const i8 {
    if 0 <= reg && reg < 32 {
        return *(zmm_regs.p() as *const *const i8).offset(reg as isize);
    }
    c"nozmmreg".as_ptr()
}

impl NameConverter {
    pub unsafe fn NameInCode(this: *const Self, addr: *mut u8) -> *const i8 {
        // X64 does not embed debug strings at the moment.
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl Disassembler {
    // ------------------------------------------------------------------------------

    pub unsafe fn InstructionDecode(this: *mut Self, buffer: base_Vector_02473<i8>, instruction: *mut u8) -> i32 {
        rt::local!(d, DisassemblerX64);
        DisassemblerX64::ctor(d, (*this).converter_, Self::unimplemented_opcode_action(this));
        let result = DisassemblerX64::InstructionDecode(d, buffer, instruction);
        if DisassemblerX64::hit_unimplemented_opcode(d) {
            (*this).hit_unimplemented_opcode_ = true;
        }
        result
    }

    /// Returns -1 if instruction does not mark the beginning of a constant pool,
    /// or the number of entries in the constant pool beginning here.
    /// The X64 assembler does not use constant pools.
    pub unsafe fn ConstantPoolSizeAt(this: *mut Self, instruction: *mut u8) -> i32 { -1 }

    pub unsafe fn Disassemble(
        f: *mut _IO_FILE,
        begin: *mut u8,
        end: *mut u8,
        unimplemented_action: Disassembler_UnimplementedOpcodeAction,
    ) {
        rt::local!(converter, NameConverter);
        NameConverter::ctor(converter);
        let mut d = Self::new(converter, unimplemented_action);
        let mut pc = begin;
        while pc < end {
            rt::local!(buffer, __Cr_array_b7f31<i8, 128>);
            *__Cr_array_b7f31::<i8, 128>::op_index(buffer, 0) = 0;
            let prev_pc = pc;
            pc = pc.offset(
                Self::InstructionDecode(&raw mut d, base_Vector_02473::<i8>::new_T_64::<128>(buffer), pc) as isize
            );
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
                i = i.wrapping_sub(1);
            }
            rt::fprintf(f, c"  %s\n".as_ptr(), rt::va!(__Cr_array_b7f31::<i8, 128>::data(buffer)));
        }
    }
}
