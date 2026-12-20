// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/x64/register-x64.h

use crate::src::codegen::register_base::{RegisterBase, kNumRegisters};
use crate::src::common::globals::{AliasingKind, aliasing_kind};

pub type RegisterCode = u32;
pub const kRegCode_rax: RegisterCode = 0;
pub const kRegCode_rcx: RegisterCode = 1;
pub const kRegCode_rdx: RegisterCode = 2;
pub const kRegCode_rbx: RegisterCode = 3;
pub const kRegCode_rsp: RegisterCode = 4;
pub const kRegCode_rbp: RegisterCode = 5;
pub const kRegCode_rsi: RegisterCode = 6;
pub const kRegCode_rdi: RegisterCode = 7;
pub const kRegCode_r8: RegisterCode = 8;
pub const kRegCode_r9: RegisterCode = 9;
pub const kRegCode_r10: RegisterCode = 10;
pub const kRegCode_r11: RegisterCode = 11;
pub const kRegCode_r12: RegisterCode = 12;
pub const kRegCode_r13: RegisterCode = 13;
pub const kRegCode_r14: RegisterCode = 14;
pub const kRegCode_r15: RegisterCode = 15;
pub const kRegAfterLast: RegisterCode = 16;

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

/// Register that store tagged value. Tagged value is in compressed form when
/// pointer compression is enabled.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedRegister {
    pub reg_: Register,
}

impl TaggedRegister {
    #[inline]
    pub unsafe fn new(reg: Register) -> Self { Self { reg_: reg } }

    #[inline]
    pub unsafe fn reg(this: *mut Self) -> Register { (*this).reg_ }
}

const _: () = assert!(size_of::<Register>() <= size_of::<i32>(), "Register can efficiently be passed by value");

/// Assign |source| value to |no_reg| and return the |source|'s previous value.
#[inline]
pub unsafe fn ReassignRegister_XMMRegister(source: *mut XMMRegister) -> XMMRegister {
    let result = *source;
    *source = RegisterBase::<XMMRegister>::internal_no_reg_b50a2();
    result
}

pub const r10: Register = Register { base: RegisterBase::<Register> { reg_code_: 10, _of: std::marker::PhantomData } };

pub const r11: Register = Register { base: RegisterBase::<Register> { reg_code_: 11, _of: std::marker::PhantomData } };

pub const r12: Register = Register { base: RegisterBase::<Register> { reg_code_: 12, _of: std::marker::PhantomData } };

pub const r13: Register = Register { base: RegisterBase::<Register> { reg_code_: 13, _of: std::marker::PhantomData } };

pub const r14: Register = Register { base: RegisterBase::<Register> { reg_code_: 14, _of: std::marker::PhantomData } };

pub const r15: Register = Register { base: RegisterBase::<Register> { reg_code_: 15, _of: std::marker::PhantomData } };

pub const r8: Register = Register { base: RegisterBase::<Register> { reg_code_: 8, _of: std::marker::PhantomData } };

pub const r9: Register = Register { base: RegisterBase::<Register> { reg_code_: 9, _of: std::marker::PhantomData } };

pub const rax: Register = Register { base: RegisterBase::<Register> { reg_code_: 0, _of: std::marker::PhantomData } };

pub const rbp: Register = Register { base: RegisterBase::<Register> { reg_code_: 5, _of: std::marker::PhantomData } };

pub const rbx: Register = Register { base: RegisterBase::<Register> { reg_code_: 3, _of: std::marker::PhantomData } };

pub const rcx: Register = Register { base: RegisterBase::<Register> { reg_code_: 1, _of: std::marker::PhantomData } };

pub const rdi: Register = Register { base: RegisterBase::<Register> { reg_code_: 7, _of: std::marker::PhantomData } };

pub const rdx: Register = Register { base: RegisterBase::<Register> { reg_code_: 2, _of: std::marker::PhantomData } };

pub const rsi: Register = Register { base: RegisterBase::<Register> { reg_code_: 6, _of: std::marker::PhantomData } };

pub const rsp: Register = Register { base: RegisterBase::<Register> { reg_code_: 4, _of: std::marker::PhantomData } };

pub const no_reg: Register =
    Register { base: RegisterBase::<Register> { reg_code_: -1, _of: std::marker::PhantomData } };

/// AMD64 calling convention
pub static kCArgRegs: rt::Const<[Register; 6]> = rt::Const::new([rdi, rsi, rdx, rcx, r8, r9]);

pub const kRegisterPassedArguments: i32 = rt::len(kCArgRegs.p()) as i32;

/// Returns the number of padding slots needed for stack pointer alignment.
#[inline]
pub unsafe fn ArgumentPaddingSlots(argument_count: i32) -> i32 { 0 }

pub const kFPAliasing: AliasingKind = aliasing_kind::kOverlap;

pub type DoubleRegisterCode = u32;
pub const kDoubleCode_xmm0: DoubleRegisterCode = 0;
pub const kDoubleCode_xmm1: DoubleRegisterCode = 1;
pub const kDoubleCode_xmm2: DoubleRegisterCode = 2;
pub const kDoubleCode_xmm3: DoubleRegisterCode = 3;
pub const kDoubleCode_xmm4: DoubleRegisterCode = 4;
pub const kDoubleCode_xmm5: DoubleRegisterCode = 5;
pub const kDoubleCode_xmm6: DoubleRegisterCode = 6;
pub const kDoubleCode_xmm7: DoubleRegisterCode = 7;
pub const kDoubleCode_xmm8: DoubleRegisterCode = 8;
pub const kDoubleCode_xmm9: DoubleRegisterCode = 9;
pub const kDoubleCode_xmm10: DoubleRegisterCode = 10;
pub const kDoubleCode_xmm11: DoubleRegisterCode = 11;
pub const kDoubleCode_xmm12: DoubleRegisterCode = 12;
pub const kDoubleCode_xmm13: DoubleRegisterCode = 13;
pub const kDoubleCode_xmm14: DoubleRegisterCode = 14;
pub const kDoubleCode_xmm15: DoubleRegisterCode = 15;
pub const kDoubleAfterLast: DoubleRegisterCode = 16;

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

const _: () = assert!(size_of::<XMMRegister>() <= size_of::<i32>(), "XMMRegister can efficiently be passed by value");

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YMMRegister {
    pub base: XMMRegister,
}

impl YMMRegister {
    #[inline]
    pub unsafe fn no_reg() -> Self { Self::new_XMMRegister(RegisterBase::<XMMRegister>::internal_no_reg_b50a2()) }

    #[inline]
    pub unsafe fn from_code(code: i32) -> Self { Self::new(code) }

    #[inline]
    pub unsafe fn from_xmm(xmm: XMMRegister) -> Self { Self::new(xmm.base.code() as i32) }

    #[inline]
    pub unsafe fn new_XMMRegister(reg: XMMRegister) -> Self { Self { base: reg } }

    #[inline]
    pub unsafe fn new(code: i32) -> Self { Self { base: XMMRegister::new(code) } }
}

const _: () = assert!(size_of::<YMMRegister>() <= size_of::<i32>(), "YMMRegister can efficiently be passed by value");

pub const xmm0: XMMRegister =
    XMMRegister { base: RegisterBase::<XMMRegister> { reg_code_: 0, _of: std::marker::PhantomData } };

pub const xmm1: XMMRegister =
    XMMRegister { base: RegisterBase::<XMMRegister> { reg_code_: 1, _of: std::marker::PhantomData } };

pub const xmm10: XMMRegister =
    XMMRegister { base: RegisterBase::<XMMRegister> { reg_code_: 10, _of: std::marker::PhantomData } };

pub const xmm11: XMMRegister =
    XMMRegister { base: RegisterBase::<XMMRegister> { reg_code_: 11, _of: std::marker::PhantomData } };

pub const xmm12: XMMRegister =
    XMMRegister { base: RegisterBase::<XMMRegister> { reg_code_: 12, _of: std::marker::PhantomData } };

pub const xmm13: XMMRegister =
    XMMRegister { base: RegisterBase::<XMMRegister> { reg_code_: 13, _of: std::marker::PhantomData } };

pub const xmm14: XMMRegister =
    XMMRegister { base: RegisterBase::<XMMRegister> { reg_code_: 14, _of: std::marker::PhantomData } };

pub const xmm15: XMMRegister =
    XMMRegister { base: RegisterBase::<XMMRegister> { reg_code_: 15, _of: std::marker::PhantomData } };

pub const xmm2: XMMRegister =
    XMMRegister { base: RegisterBase::<XMMRegister> { reg_code_: 2, _of: std::marker::PhantomData } };

pub const xmm3: XMMRegister =
    XMMRegister { base: RegisterBase::<XMMRegister> { reg_code_: 3, _of: std::marker::PhantomData } };

pub const xmm4: XMMRegister =
    XMMRegister { base: RegisterBase::<XMMRegister> { reg_code_: 4, _of: std::marker::PhantomData } };

pub const xmm5: XMMRegister =
    XMMRegister { base: RegisterBase::<XMMRegister> { reg_code_: 5, _of: std::marker::PhantomData } };

pub const xmm6: XMMRegister =
    XMMRegister { base: RegisterBase::<XMMRegister> { reg_code_: 6, _of: std::marker::PhantomData } };

pub const xmm7: XMMRegister =
    XMMRegister { base: RegisterBase::<XMMRegister> { reg_code_: 7, _of: std::marker::PhantomData } };

pub const xmm8: XMMRegister =
    XMMRegister { base: RegisterBase::<XMMRegister> { reg_code_: 8, _of: std::marker::PhantomData } };

pub const xmm9: XMMRegister =
    XMMRegister { base: RegisterBase::<XMMRegister> { reg_code_: 9, _of: std::marker::PhantomData } };

pub const ymm0: YMMRegister = YMMRegister { base: xmm0 };

pub const ymm1: YMMRegister = YMMRegister { base: xmm1 };

pub const ymm10: YMMRegister = YMMRegister { base: xmm10 };

pub const ymm11: YMMRegister = YMMRegister { base: xmm11 };

pub const ymm12: YMMRegister = YMMRegister { base: xmm12 };

pub const ymm13: YMMRegister = YMMRegister { base: xmm13 };

pub const ymm14: YMMRegister = YMMRegister { base: xmm14 };

pub const ymm15: YMMRegister = YMMRegister { base: xmm15 };

pub const ymm2: YMMRegister = YMMRegister { base: xmm2 };

pub const ymm3: YMMRegister = YMMRegister { base: xmm3 };

pub const ymm4: YMMRegister = YMMRegister { base: xmm4 };

pub const ymm5: YMMRegister = YMMRegister { base: xmm5 };

pub const ymm6: YMMRegister = YMMRegister { base: xmm6 };

pub const ymm7: YMMRegister = YMMRegister { base: xmm7 };

pub const ymm8: YMMRegister = YMMRegister { base: xmm8 };

pub const ymm9: YMMRegister = YMMRegister { base: xmm9 };

/// Define {RegisterName} methods for the register types.
pub static RegisterName_Names_354: rt::Const<[*const i8; 16]> = rt::Const::new([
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
pub unsafe fn RegisterName(reg: Register) -> *const i8 {
    // Define {RegisterName} methods for the register types.
    const { assert!(rt::len(RegisterName_Names_354.p()) == kNumRegisters as usize) };
    if reg.base.is_valid() {
        *(RegisterName_Names_354.p() as *const *const i8).offset(reg.base.code() as isize)
    } else {
        c"invalid".as_ptr()
    }
}

pub static RegisterName_Names_355: rt::Const<[*const i8; 16]> = rt::Const::new([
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
pub unsafe fn RegisterName_XMMRegister(reg: XMMRegister) -> *const i8 {
    if reg.base.is_valid() {
        *(RegisterName_Names_355.p() as *const *const i8).offset(reg.base.code() as isize)
    } else {
        c"invalid".as_ptr()
    }
}

pub static RegisterName_Names_356: rt::Const<[*const i8; 16]> = rt::Const::new([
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

#[inline]
pub unsafe fn RegisterName_YMMRegister(reg: YMMRegister) -> *const i8 {
    if reg.base.base.is_valid() {
        *(RegisterName_Names_356.p() as *const *const i8).offset(reg.base.base.code() as isize)
    } else {
        c"invalid".as_ptr()
    }
}

pub const kReturnRegister0: Register = rax;

pub const kReturnRegister1: Register = rdx;

pub const kReturnRegister2: Register = r8;

pub const kJSFunctionRegister: Register = rdi;

pub const kContextRegister: Register = rsi;

pub const kAllocateSizeRegister: Register = rdx;

pub const kInterpreterAccumulatorRegister: Register = rax;

pub const kInterpreterBytecodeOffsetRegister: Register = r9;

pub const kInterpreterBytecodeArrayRegister: Register = r12;

pub const kInterpreterDispatchTableRegister: Register = r15;

pub const kJavaScriptCallArgCountRegister: Register = rax;

pub const kJavaScriptCallCodeStartRegister: Register = rcx;

pub const kJavaScriptCallTargetRegister: Register = kJSFunctionRegister;

pub const kJavaScriptCallNewTargetRegister: Register = rdx;

pub const kJavaScriptCallExtraArg1Register: Register = rbx;

pub const kJavaScriptCallDispatchHandleRegister: Register = r15;

pub const kRuntimeCallFunctionRegister: Register = rbx;

pub const kRuntimeCallArgCountRegister: Register = rax;

pub const kRuntimeCallArgvRegister: Register = r15;

pub const kWasmImplicitArgRegister: Register = rsi;

pub const kWasmTrapHandlerFaultAddressRegister: Register = r10;

/// Default scratch register used by MacroAssembler (and other code that needs
/// a spare register). The register isn't callee save, and not used by the
/// function calling convention.
pub const kScratchRegister: Register = r10;

pub const kScratchDoubleReg: XMMRegister = xmm15;

pub const kScratchSimd256Reg: YMMRegister = ymm15;

/// callee save
pub const kRootRegister: Register = r13;

/// callee save
pub const kPtrComprCageBaseRegister: Register = r14;

pub const kFPReturnRegister0: XMMRegister = xmm0;
