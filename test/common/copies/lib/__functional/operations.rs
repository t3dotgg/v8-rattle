// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__functional/operations.h

use crate::lib::__functional::operations::{equal_to, equal_to_string, less, not_equal_to};
use crate::lib::string::{op_eq_i8_char_traits_i8_allocator_i8_string_ref, string};
use crate::lib::string_view::{op_eq_i8_char_traits_i8_1, string_view};
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::UntypedFunctionMockerBase;

impl equal_to_string {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: Self) -> *mut Self { this }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_WasmOpcode {
    pub _empty: u8,
}

impl equal_to_WasmOpcode {
    #[inline]
    pub unsafe fn call(self, __x: WasmOpcode, __y: WasmOpcode) -> bool { __x == __y }
}

impl equal_to {
    #[inline]
    pub unsafe fn call_i32_ref_i32_ref(self, __t: i32, __u: i32) -> bool { __t == __u }

    #[inline]
    pub unsafe fn call_string_ref_string_ref(self, __t: *const string, __u: *const string) -> bool {
        op_eq_i8_char_traits_i8_allocator_i8_string_ref(__t, __u)
    }

    #[inline]
    pub unsafe fn call_string_view_ref_string_ref(self, __t: string_view, __u: *const string) -> bool {
        op_eq_i8_char_traits_i8_1(__t, string::to_string_view(__u))
    }
}

impl not_equal_to {
    #[inline]
    pub unsafe fn call_i32_ref_i32_ref(self, __t: i32, __u: i32) -> bool { __t != __u }

    #[inline]
    pub unsafe fn call_string_ref_string_ref(self, __t: *const string, __u: *const string) -> bool {
        !op_eq_i8_char_traits_i8_allocator_i8_string_ref(__t, __u)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less_const_void_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less_vector_u16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less_UntypedFunctionMockerBase_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less_WasmOpcode {
    pub _empty: u8,
}

impl less_const_void_ptr {
    #[inline]
    pub unsafe fn call(self, __x: *const rt::c_void, __y: *const rt::c_void) -> bool { __x < __y }
}

impl less {
    #[inline]
    pub unsafe fn call_WasmOpcode_ref_WasmOpcode_ref(self, __t: WasmOpcode, __u: WasmOpcode) -> bool {
        (__t as i32) < __u as i32
    }

    #[inline]
    pub unsafe fn __Cr_call_void_ptr_ref_void_ptr_ref_void_ptr_ref_void_ptr_ref_const_374_1998c(
        self,
        __t: *const rt::c_void,
        __u: *const rt::c_void,
    ) -> bool {
        __t < __u
    }

    #[inline]
    pub unsafe fn call_e06a(self, __t: *mut UntypedFunctionMockerBase, __u: *mut UntypedFunctionMockerBase) -> bool {
        __t < __u
    }
}
