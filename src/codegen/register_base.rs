// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/register-base.h

use std::marker::PhantomData;
use crate::lib::ostream::{ostream, print_str};
use crate::src::codegen::x64::register_x64::{
    Register, XMMRegister, YMMRegister, register_name, register_name_xmm_register, register_name_ymm_register,
};
use crate::src::maglev::maglev_graph_printer::OpShl;
use rt::{Place as _, Ptr, Text as _};

/// Base type for CPU Registers.
///
/// 1) We would prefer to use an enum for registers, but enum values are
/// assignment-compatible with int, which has caused code-generation bugs.
///
/// 2) By not using an enum, we are possibly preventing the compiler from
/// doing certain constant folds, which may significantly reduce the
/// code generated for some assembly instructions (because they boil down
/// to a few constants). If this is a problem, we could change the code
/// such that we use an enum in optimized mode, and the class in debug
/// mode. This way we get the compile-time error checking in debug mode
/// and best performance in optimized code.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterBase<SubType> {
    pub reg_code: i8,
    pub _of: PhantomData<SubType>,
}

pub const CODE_NO_REG: i8 = -1;

pub const NUM_REGISTERS: i8 = 16;

impl<SubType: Copy> RegisterBase<SubType> {
    #[inline]
    pub unsafe fn no_reg() -> SubType
    where
        SubType: New,
    {
        <SubType as New>::new(CODE_NO_REG as i32)
    }

    #[inline]
    pub unsafe fn from_code(code: i8) -> SubType
    where
        SubType: New,
    {
        <SubType as New>::new(code as i32)
    }

    #[inline]
    pub unsafe fn is_valid(self) -> bool { self.reg_code != CODE_NO_REG }

    #[inline]
    pub unsafe fn code(self) -> i8 { self.reg_code }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { self.reg_code == other.reg_code }

    #[inline]
    pub unsafe fn ne(self, other: Self) -> bool { self.reg_code != other.reg_code }

    #[inline]
    pub unsafe fn new(code: i32) -> Self { Self { reg_code: code as i8, _of: PhantomData } }
}

impl RegisterBase<Register> {
    /// Used to print the name of some special registers.
    #[inline]
    pub unsafe fn get_special_register_name(code: i32) -> Ptr<i8> { c"UNKNOWN".p() }
}

pub trait New: Sized {
    unsafe fn new(code: i32) -> Self;
}

#[inline]
pub unsafe fn print_register(os: Ptr<ostream>, reg: Register) -> Ptr<ostream> { print_str(os, register_name(reg)) }

#[inline]
pub unsafe fn print_xmm_register(os: Ptr<ostream>, reg: XMMRegister) -> Ptr<ostream> {
    print_str(os, register_name_xmm_register(reg))
}

#[inline]
pub unsafe fn print_ymm_register(os: Ptr<ostream>, reg: YMMRegister) -> Ptr<ostream> {
    print_str(os, register_name_ymm_register(reg))
}

rt::forward!(Ptr<ostream> as OpShl<Register>: op_shl(os: Self, reg: Register) -> Self = print_register);
rt::forward!(Ptr<ostream> as OpShl<XMMRegister>: op_shl(os: Self, reg: XMMRegister) -> Self = print_xmm_register);
