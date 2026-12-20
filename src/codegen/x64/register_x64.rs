// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/x64/register-x64.h

use crate::src::codegen::register_base::{NUM_REGISTERS, RegisterBase};
use crate::src::common::globals::AliasingKind;

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RegisterCode {
    RegCode_rax,
    RegCode_rcx,
    RegCode_rdx,
    RegCode_rbx,
    RegCode_rsp,
    RegCode_rbp,
    RegCode_rsi,
    RegCode_rdi,
    RegCode_r8,
    RegCode_r9,
    RegCode_r10,
    RegCode_r11,
    RegCode_r12,
    RegCode_r13,
    RegCode_r14,
    RegCode_r15,
    RegAfterLast,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Register {
    pub base: RegisterBase<Register>,
}

impl Register {
    #[inline]
    pub unsafe fn is_byte_register(self) -> bool { self.base.code() <= 3 }

    #[inline]
    pub unsafe fn high_bit(self) -> i32 { self.base.code() as i32 >> 3 }

    /// Return the 3 low bits of the register code.  Used when encoding registers
    /// in modR/M, SIB, and opcode bytes.
    #[inline]
    pub unsafe fn low_bits(self) -> i32 { (self.base.code() & 7) as i32 }

    #[inline]
    pub unsafe fn new(code: i32) -> Self { Self { base: RegisterBase::<Self>::new(code) } }
}

pub trait New: Sized {
    unsafe fn new(code: i32) -> Self;
}

impl New for Register {
    #[inline(always)]
    unsafe fn new(code: i32) -> Self { Register::new(code) }
}

/// Register that store tagged value. Tagged value is in compressed form when
/// pointer compression is enabled.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedRegister {
    pub reg: Register,
}

impl TaggedRegister {
    #[inline]
    pub unsafe fn new(reg: Register) -> Self { Self { reg } }

    #[inline]
    pub unsafe fn reg(this: *mut Self) -> Register { (*this).reg }
}

const _: () = assert!(size_of::<Register>() <= size_of::<i32>(), "Register can efficiently be passed by value");

/// Assign |source| value to |no_reg| and return the |source|'s previous value.
#[inline]
pub unsafe fn reassign_register<RegT: Copy>(source: *mut RegT) -> RegT
where
    RegT: New,
{
    let result = *source;
    *source = RegisterBase::<RegT>::no_reg();
    result
}

pub const R10: Register = Register { base: RegisterBase::<Register> { reg_code: 10, _of: std::marker::PhantomData } };

pub const R11: Register = Register { base: RegisterBase::<Register> { reg_code: 11, _of: std::marker::PhantomData } };

pub const R12: Register = Register { base: RegisterBase::<Register> { reg_code: 12, _of: std::marker::PhantomData } };

pub const R13: Register = Register { base: RegisterBase::<Register> { reg_code: 13, _of: std::marker::PhantomData } };

pub const R14: Register = Register { base: RegisterBase::<Register> { reg_code: 14, _of: std::marker::PhantomData } };

pub const R15: Register = Register { base: RegisterBase::<Register> { reg_code: 15, _of: std::marker::PhantomData } };

pub const R8: Register = Register { base: RegisterBase::<Register> { reg_code: 8, _of: std::marker::PhantomData } };

pub const R9: Register = Register { base: RegisterBase::<Register> { reg_code: 9, _of: std::marker::PhantomData } };

pub const RAX: Register = Register { base: RegisterBase::<Register> { reg_code: 0, _of: std::marker::PhantomData } };

pub const RBP: Register = Register { base: RegisterBase::<Register> { reg_code: 5, _of: std::marker::PhantomData } };

pub const RBX: Register = Register { base: RegisterBase::<Register> { reg_code: 3, _of: std::marker::PhantomData } };

pub const RCX: Register = Register { base: RegisterBase::<Register> { reg_code: 1, _of: std::marker::PhantomData } };

pub const RDI: Register = Register { base: RegisterBase::<Register> { reg_code: 7, _of: std::marker::PhantomData } };

pub const RDX: Register = Register { base: RegisterBase::<Register> { reg_code: 2, _of: std::marker::PhantomData } };

pub const RSI: Register = Register { base: RegisterBase::<Register> { reg_code: 6, _of: std::marker::PhantomData } };

pub const RSP: Register = Register { base: RegisterBase::<Register> { reg_code: 4, _of: std::marker::PhantomData } };

pub const NO_REG: Register =
    Register { base: RegisterBase::<Register> { reg_code: -1, _of: std::marker::PhantomData } };

/// AMD64 calling convention
pub static C_ARG_REGS: rt::Const<[Register; 6]> = rt::Const::new([RDI, RSI, RDX, RCX, R8, R9]);

pub const REGISTER_PASSED_ARGUMENTS: i32 = rt::len(C_ARG_REGS.p()) as i32;

/// Returns the number of padding slots needed for stack pointer alignment.
#[inline]
pub unsafe fn argument_padding_slots(argument_count: i32) -> i32 { 0 }

pub const FP_ALIASING: AliasingKind = AliasingKind::Overlap;

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DoubleRegisterCode {
    DoubleCode_xmm0,
    DoubleCode_xmm1,
    DoubleCode_xmm2,
    DoubleCode_xmm3,
    DoubleCode_xmm4,
    DoubleCode_xmm5,
    DoubleCode_xmm6,
    DoubleCode_xmm7,
    DoubleCode_xmm8,
    DoubleCode_xmm9,
    DoubleCode_xmm10,
    DoubleCode_xmm11,
    DoubleCode_xmm12,
    DoubleCode_xmm13,
    DoubleCode_xmm14,
    DoubleCode_xmm15,
    DoubleAfterLast,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct XMMRegister {
    pub base: RegisterBase<XMMRegister>,
}

impl XMMRegister {
    /// Return the fifth bit of the register code as a 0 or 1. Used together with
    /// high_bit() to encode xmm16-31 in the EVEX prefix.
    #[inline]
    pub unsafe fn bit4(self) -> i32 { (self.base.code() as i32 >> 4) & 1 }

    /// Return the high bit of the register code as a 0 or 1.  Used often
    /// when constructing the REX prefix byte.
    #[inline]
    pub unsafe fn high_bit(self) -> i32 { self.base.code() as i32 >> 3 }

    /// Return the 3 low bits of the register code.  Used when encoding registers
    /// in modR/M, SIB, and opcode bytes.
    #[inline]
    pub unsafe fn low_bits(self) -> i32 { (self.base.code() & 7) as i32 }

    #[inline]
    pub unsafe fn new(code: i32) -> Self { Self { base: RegisterBase::<Self>::new(code) } }
}

impl New for XMMRegister {
    #[inline(always)]
    unsafe fn new(code: i32) -> Self { XMMRegister::new(code) }
}

const _: () = assert!(size_of::<XMMRegister>() <= size_of::<i32>(), "XMMRegister can efficiently be passed by value");

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YMMRegister {
    pub base: XMMRegister,
}

impl YMMRegister {
    #[inline]
    pub unsafe fn no_reg() -> Self { Self::new(RegisterBase::<XMMRegister>::no_reg()) }

    #[inline]
    pub unsafe fn from_code(code: i32) -> Self { Self::from_i32(code) }

    #[inline]
    pub unsafe fn from_xmm(xmm: XMMRegister) -> Self { Self::from_i32(xmm.base.code() as i32) }

    #[inline]
    pub unsafe fn new(reg: XMMRegister) -> Self { Self { base: reg } }

    #[inline]
    pub unsafe fn from_i32(code: i32) -> Self { Self { base: XMMRegister::new(code) } }
}

const _: () = assert!(size_of::<YMMRegister>() <= size_of::<i32>(), "YMMRegister can efficiently be passed by value");

pub const XMM0: XMMRegister =
    XMMRegister { base: RegisterBase::<XMMRegister> { reg_code: 0, _of: std::marker::PhantomData } };

pub const XMM1: XMMRegister =
    XMMRegister { base: RegisterBase::<XMMRegister> { reg_code: 1, _of: std::marker::PhantomData } };

pub const XMM10: XMMRegister =
    XMMRegister { base: RegisterBase::<XMMRegister> { reg_code: 10, _of: std::marker::PhantomData } };

pub const XMM11: XMMRegister =
    XMMRegister { base: RegisterBase::<XMMRegister> { reg_code: 11, _of: std::marker::PhantomData } };

pub const XMM12: XMMRegister =
    XMMRegister { base: RegisterBase::<XMMRegister> { reg_code: 12, _of: std::marker::PhantomData } };

pub const XMM13: XMMRegister =
    XMMRegister { base: RegisterBase::<XMMRegister> { reg_code: 13, _of: std::marker::PhantomData } };

pub const XMM14: XMMRegister =
    XMMRegister { base: RegisterBase::<XMMRegister> { reg_code: 14, _of: std::marker::PhantomData } };

pub const XMM15: XMMRegister =
    XMMRegister { base: RegisterBase::<XMMRegister> { reg_code: 15, _of: std::marker::PhantomData } };

pub const XMM2: XMMRegister =
    XMMRegister { base: RegisterBase::<XMMRegister> { reg_code: 2, _of: std::marker::PhantomData } };

pub const XMM3: XMMRegister =
    XMMRegister { base: RegisterBase::<XMMRegister> { reg_code: 3, _of: std::marker::PhantomData } };

pub const XMM4: XMMRegister =
    XMMRegister { base: RegisterBase::<XMMRegister> { reg_code: 4, _of: std::marker::PhantomData } };

pub const XMM5: XMMRegister =
    XMMRegister { base: RegisterBase::<XMMRegister> { reg_code: 5, _of: std::marker::PhantomData } };

pub const XMM6: XMMRegister =
    XMMRegister { base: RegisterBase::<XMMRegister> { reg_code: 6, _of: std::marker::PhantomData } };

pub const XMM7: XMMRegister =
    XMMRegister { base: RegisterBase::<XMMRegister> { reg_code: 7, _of: std::marker::PhantomData } };

pub const XMM8: XMMRegister =
    XMMRegister { base: RegisterBase::<XMMRegister> { reg_code: 8, _of: std::marker::PhantomData } };

pub const XMM9: XMMRegister =
    XMMRegister { base: RegisterBase::<XMMRegister> { reg_code: 9, _of: std::marker::PhantomData } };

pub const YMM0: YMMRegister = YMMRegister { base: XMM0 };

pub const YMM1: YMMRegister = YMMRegister { base: XMM1 };

pub const YMM10: YMMRegister = YMMRegister { base: XMM10 };

pub const YMM11: YMMRegister = YMMRegister { base: XMM11 };

pub const YMM12: YMMRegister = YMMRegister { base: XMM12 };

pub const YMM13: YMMRegister = YMMRegister { base: XMM13 };

pub const YMM14: YMMRegister = YMMRegister { base: XMM14 };

pub const YMM15: YMMRegister = YMMRegister { base: XMM15 };

pub const YMM2: YMMRegister = YMMRegister { base: XMM2 };

pub const YMM3: YMMRegister = YMMRegister { base: XMM3 };

pub const YMM4: YMMRegister = YMMRegister { base: XMM4 };

pub const YMM5: YMMRegister = YMMRegister { base: XMM5 };

pub const YMM6: YMMRegister = YMMRegister { base: XMM6 };

pub const YMM7: YMMRegister = YMMRegister { base: XMM7 };

pub const YMM8: YMMRegister = YMMRegister { base: XMM8 };

pub const YMM9: YMMRegister = YMMRegister { base: XMM9 };

pub trait RegisterName: Sized {
    unsafe fn register_name(reg: Self) -> *const i8;
}

/// Define {RegisterName} methods for the register types.
#[inline]
pub unsafe fn register_name(reg: Register) -> *const i8 {
    // Define {RegisterName} methods for the register types.
    const { assert!(rt::len(REGISTER_NAME_NAMES.p()) == NUM_REGISTERS as usize) };
    if reg.base.is_valid() {
        *(REGISTER_NAME_NAMES.p() as *const *const i8).offset(reg.base.code() as isize)
    } else {
        c"invalid".as_ptr()
    }
}

impl RegisterName for Register {
    #[inline(always)]
    unsafe fn register_name(reg: Self) -> *const i8 { register_name(reg) }
}

pub static REGISTER_NAME_NAMES: rt::Const<[*const i8; 16]> = rt::Const::new([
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

#[inline]
pub unsafe fn register_name_xmm_register(reg: XMMRegister) -> *const i8 {
    if reg.base.is_valid() {
        *(REGISTER_NAME_NAMES_2.p() as *const *const i8).offset(reg.base.code() as isize)
    } else {
        c"invalid".as_ptr()
    }
}

impl RegisterName for XMMRegister {
    #[inline(always)]
    unsafe fn register_name(reg: Self) -> *const i8 { register_name_xmm_register(reg) }
}

pub static REGISTER_NAME_NAMES_2: rt::Const<[*const i8; 16]> = rt::Const::new([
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
]);

#[inline]
pub unsafe fn register_name_ymm_register(reg: YMMRegister) -> *const i8 {
    if reg.base.base.is_valid() {
        *(REGISTER_NAME_NAMES_3.p() as *const *const i8).offset(reg.base.base.code() as isize)
    } else {
        c"invalid".as_ptr()
    }
}

impl RegisterName for YMMRegister {
    #[inline(always)]
    unsafe fn register_name(reg: Self) -> *const i8 { register_name_ymm_register(reg) }
}

pub static REGISTER_NAME_NAMES_3: rt::Const<[*const i8; 16]> = rt::Const::new([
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
]);

pub const RETURN_REGISTER0: Register = RAX;

pub const RETURN_REGISTER1: Register = RDX;

pub const RETURN_REGISTER2: Register = R8;

pub const JS_FUNCTION_REGISTER: Register = RDI;

pub const CONTEXT_REGISTER: Register = RSI;

pub const ALLOCATE_SIZE_REGISTER: Register = RDX;

pub const INTERPRETER_ACCUMULATOR_REGISTER: Register = RAX;

pub const INTERPRETER_BYTECODE_OFFSET_REGISTER: Register = R9;

pub const INTERPRETER_BYTECODE_ARRAY_REGISTER: Register = R12;

pub const INTERPRETER_DISPATCH_TABLE_REGISTER: Register = R15;

pub const JAVA_SCRIPT_CALL_ARG_COUNT_REGISTER: Register = RAX;

pub const JAVA_SCRIPT_CALL_CODE_START_REGISTER: Register = RCX;

pub const JAVA_SCRIPT_CALL_TARGET_REGISTER: Register = JS_FUNCTION_REGISTER;

pub const JAVA_SCRIPT_CALL_NEW_TARGET_REGISTER: Register = RDX;

pub const JAVA_SCRIPT_CALL_EXTRA_ARG1_REGISTER: Register = RBX;

pub const JAVA_SCRIPT_CALL_DISPATCH_HANDLE_REGISTER: Register = R15;

pub const RUNTIME_CALL_FUNCTION_REGISTER: Register = RBX;

pub const RUNTIME_CALL_ARG_COUNT_REGISTER: Register = RAX;

pub const RUNTIME_CALL_ARGV_REGISTER: Register = R15;

pub const WASM_IMPLICIT_ARG_REGISTER: Register = RSI;

pub const WASM_TRAP_HANDLER_FAULT_ADDRESS_REGISTER: Register = R10;

/// Default scratch register used by MacroAssembler (and other code that needs
/// a spare register). The register isn't callee save, and not used by the
/// function calling convention.
pub const SCRATCH_REGISTER: Register = R10;

pub const SCRATCH_DOUBLE_REG: XMMRegister = XMM15;

pub const SCRATCH_SIMD256_REG: YMMRegister = YMM15;

/// callee save
pub const ROOT_REGISTER: Register = R13;

/// callee save
pub const PTR_COMPR_CAGE_BASE_REGISTER: Register = R14;

pub const FP_RETURN_REGISTER0: XMMRegister = XMM0;
