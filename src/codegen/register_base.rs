// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/register-base.h

use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::src::codegen::x64::register_x64::{
    Register, RegisterName, RegisterName_XMMRegister, RegisterName_YMMRegister, XMMRegister, YMMRegister,
};

// Base type for CPU Registers.
//
// 1) We would prefer to use an enum for registers, but enum values are
// assignment-compatible with int, which has caused code-generation bugs.
//
// 2) By not using an enum, we are possibly preventing the compiler from
// doing certain constant folds, which may significantly reduce the
// code generated for some assembly instructions (because they boil down
// to a few constants). If this is a problem, we could change the code
// such that we use an enum in optimized mode, and the class in debug
// mode. This way we get the compile-time error checking in debug mode
// and best performance in optimized code.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterBase_Register_16 {
    pub reg_code_: i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterBase_XMMRegister_16 {
    pub reg_code_: i8,
}

impl RegisterBase_Register_16 {
    pub const kCode_no_reg: i8 = -1;
}

impl RegisterBase_XMMRegister_16 {
    pub const kCode_no_reg: i8 = -1;
}

impl RegisterBase_Register_16 {
    pub const kNumRegisters: i8 = 16;
}

impl RegisterBase_XMMRegister_16 {
    pub const kNumRegisters: i8 = 16;
}

impl RegisterBase_Register_16 {
    #[inline]
    pub unsafe fn no_reg() -> Register { Register::new(Self::kCode_no_reg as i32) }
}

impl RegisterBase_XMMRegister_16 {
    #[inline]
    pub unsafe fn no_reg() -> XMMRegister { XMMRegister::new(Self::kCode_no_reg as i32) }
}

impl RegisterBase_Register_16 {
    #[inline]
    pub unsafe fn from_code(code: i8) -> Register { Register::new(code as i32) }
}

impl RegisterBase_XMMRegister_16 {
    #[inline]
    pub unsafe fn from_code(code: i8) -> XMMRegister { XMMRegister::new(code as i32) }
}

impl RegisterBase_Register_16 {
    #[inline]
    pub unsafe fn is_valid(self) -> bool { self.reg_code_ != Self::kCode_no_reg }
}

impl RegisterBase_XMMRegister_16 {
    #[inline]
    pub unsafe fn is_valid(self) -> bool { self.reg_code_ != Self::kCode_no_reg }
}

impl RegisterBase_Register_16 {
    #[inline]
    pub unsafe fn code(self) -> i8 { self.reg_code_ }
}

impl RegisterBase_XMMRegister_16 {
    #[inline]
    pub unsafe fn code(self) -> i8 { self.reg_code_ }
}

impl RegisterBase_Register_16 {
    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.reg_code_ == other.reg_code_ }
}

impl RegisterBase_XMMRegister_16 {
    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.reg_code_ == other.reg_code_ }
}

impl RegisterBase_Register_16 {
    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { self.reg_code_ != other.reg_code_ }
}

impl RegisterBase_XMMRegister_16 {
    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { self.reg_code_ != other.reg_code_ }
}

impl RegisterBase_Register_16 {
    // Used to print the name of some special registers.
    #[inline]
    pub unsafe fn GetSpecialRegisterName(code: i32) -> *const i8 { c"UNKNOWN".as_ptr() }

    #[inline]
    pub unsafe fn new(code: i32) -> Self { Self { reg_code_: code as i8 } }
}

impl RegisterBase_XMMRegister_16 {
    #[inline]
    pub unsafe fn new(code: i32) -> Self { Self { reg_code_: code as i8 } }
}

#[inline]
pub unsafe fn op_shl_Register_const_i8_ptr(os: *mut ostream, reg: Register) -> *mut ostream {
    op_shl_char_traits_i8_i8_ptr(os, RegisterName(reg))
}

#[inline]
pub unsafe fn op_shl_XMMRegister_const_i8_ptr(os: *mut ostream, reg: XMMRegister) -> *mut ostream {
    op_shl_char_traits_i8_i8_ptr(os, RegisterName_XMMRegister(reg))
}

#[inline]
pub unsafe fn op_shl_YMMRegister_const_i8_ptr(os: *mut ostream, reg: YMMRegister) -> *mut ostream {
    op_shl_char_traits_i8_i8_ptr(os, RegisterName_YMMRegister(reg))
}
