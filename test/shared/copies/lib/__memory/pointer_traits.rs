// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/pointer_traits.h

use crate::lib::__iterator::wrap_iter::{__wrap_iter_const_i8_ptr, __wrap_iter_i8_ptr};
use crate::lib::__memory::pointer_traits::__to_address___wrap_iter_const_i8_ptr_0;
use crate::src::copies::lib::__memory::pointer_traits::__to_address___wrap_iter_i8_ptr_0;
use crate::src::copies::lib::__vector::vector::{__Cr_vector_u16_afb8d, vector_i32};
use crate::src::handles::handles::Handle_Name;
use crate::test_::common::collector::Collector_i8_Chunk;
use crate::test_::common::copies::lib::__memory::unique_ptr::unique_ptr_WasmFunctionCompiler;
use crate::test_::common::copies::src::handles::handles::DirectHandleUnchecked_JSFunction;
use crate::test_::shared::copies::lib::__memory::shared_ptr::__shared_ptr_emplace_TestPlatform_38ed;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_ae17 {
    pub _empty: u8,
}

impl pointer_traits_ae17 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_emplace_TestPlatform_38ed,
    ) -> *mut __shared_ptr_emplace_TestPlatform_38ed {
        __r
    }
}

#[inline]
pub unsafe fn __to_address_const_vector_u16(__p: *const __Cr_vector_u16_afb8d) -> *const __Cr_vector_u16_afb8d { __p }

#[inline]
pub unsafe fn __to_address_fee9(
    __p: *mut __shared_ptr_emplace_TestPlatform_38ed,
) -> *mut __shared_ptr_emplace_TestPlatform_38ed {
    __p
}

#[inline]
pub unsafe fn __to_address_unique_ptr_WasmFunctionCompiler(
    __p: *mut unique_ptr_WasmFunctionCompiler,
) -> *mut unique_ptr_WasmFunctionCompiler {
    __p
}

#[inline]
pub unsafe fn __to_address_vector_i32(__p: *mut vector_i32) -> *mut vector_i32 { __p }

#[inline]
pub unsafe fn __to_address_Chunk(__p: *mut Collector_i8_Chunk) -> *mut Collector_i8_Chunk { __p }

#[inline]
pub unsafe fn __to_address_DirectHandleUnchecked_JSFunction(
    __p: *mut DirectHandleUnchecked_JSFunction,
) -> *mut DirectHandleUnchecked_JSFunction {
    __p
}

#[inline]
pub unsafe fn __to_address_Handle_Name(__p: *mut Handle_Name) -> *mut Handle_Name { __p }

#[inline]
pub unsafe fn to_address___wrap_iter_i8_ptr(__p: __wrap_iter_i8_ptr) -> *mut i8 {
    __to_address___wrap_iter_i8_ptr_0(__p)
}

#[inline]
pub unsafe fn to_address___wrap_iter_const_i8_ptr(__p: __wrap_iter_const_i8_ptr) -> *const i8 {
    __to_address___wrap_iter_const_i8_ptr_0(__p)
}
