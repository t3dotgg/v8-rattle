// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/wrap_iter.h

use crate::src::builtins::copies::lib::__memory::unique_ptr::{
    unique_ptr_Block, unique_ptr_CodeAssemblerLabel, unique_ptr_Handler,
};
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::compiler::code_assembler::CodeAssemblerLabel;
use crate::src::copies::lib::__utility::pair::pair_const_i8_ptr_i32;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_pair_const_i8_ptr_i32_ptr {
    pub __i_: *const pair_const_i8_ptr_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_35e7 {
    pub __i_: *mut unique_ptr_CodeAssemblerLabel,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_unique_ptr_Block_ptr {
    pub __i_: *mut unique_ptr_Block,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_unique_ptr_Handler_ptr {
    pub __i_: *mut unique_ptr_Handler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_MachineRepresentation_ptr {
    pub __i_: *mut MachineRepresentation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_CodeAssemblerLabel_ptr_ptr {
    pub __i_: *mut *mut CodeAssemblerLabel,
}

impl __wrap_iter_const_pair_const_i8_ptr_i32_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const pair_const_i8_ptr_i32 { self.__i_ }

    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.sub(1);
        this
    }
}

impl __wrap_iter_35e7 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_CodeAssemblerLabel { self.__i_.offset(__n) }
}

impl __wrap_iter_unique_ptr_Block_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_Block { self.__i_.offset(__n) }
}

impl __wrap_iter_unique_ptr_Handler_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_Handler { self.__i_.offset(__n) }
}

impl __wrap_iter_MachineRepresentation_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut MachineRepresentation { self.__i_.offset(__n) }
}

impl __wrap_iter_CodeAssemblerLabel_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut CodeAssemblerLabel { self.__i_.offset(__n) }
}

impl __wrap_iter_const_pair_const_i8_ptr_i32_ptr {
    #[inline]
    pub unsafe fn new(__x: *const pair_const_i8_ptr_i32) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_35e7 {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_CodeAssemblerLabel) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_unique_ptr_Block_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_Block) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_unique_ptr_Handler_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_Handler) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_MachineRepresentation_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut MachineRepresentation) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_CodeAssemblerLabel_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut CodeAssemblerLabel) -> Self { Self { __i_: __x } }
}

#[inline]
pub unsafe fn op_eq(
    p1: __wrap_iter_const_pair_const_i8_ptr_i32_ptr,
    p2: __wrap_iter_const_pair_const_i8_ptr_i32_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}
