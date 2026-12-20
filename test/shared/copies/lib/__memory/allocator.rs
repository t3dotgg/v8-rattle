// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/allocator.h

use crate::lib::__new::exceptions::__throw_bad_array_new_length;
use crate::src::copies::lib::__vector::vector::vector_i32;
use crate::src::handles::handles::Handle_Name;
use crate::test_::common::collector::Collector_i8_Chunk;
use crate::test_::common::copies::lib::__memory::unique_ptr::unique_ptr_WasmFunctionCompiler;
use crate::test_::common::copies::src::handles::handles::DirectHandleUnchecked_JSFunction;
use crate::test_::shared::copies::lib::__memory::allocator_traits::{
    allocator_traits_585c, allocator_traits_6395, allocator_traits_allocator_Chunk,
    allocator_traits_allocator_Handle_Name, allocator_traits_allocator_vector_i32, allocator_traits_beb2,
};
use crate::test_::shared::copies::lib::__memory::shared_ptr::__shared_ptr_emplace_TestPlatform_38ed;
use crate::test_::shared::copies::lib::__new::allocate::{
    __libcpp_allocate_Chunk, __libcpp_allocate_DirectHandleUnchecked_JSFunction, __libcpp_allocate_Handle_Name,
    __libcpp_allocate_f9f8, __libcpp_allocate_unique_ptr_WasmFunctionCompiler, __libcpp_allocate_vector_i32,
    __libcpp_deallocate_Chunk, __libcpp_deallocate_DirectHandleUnchecked_JSFunction, __libcpp_deallocate_Handle_Name,
    __libcpp_deallocate_e58c, __libcpp_deallocate_unique_ptr_WasmFunctionCompiler, __libcpp_deallocate_vector_i32,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_TestPlatform {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_9b4c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_unique_ptr_WasmFunctionCompiler {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_vector_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Chunk {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_DirectHandleUnchecked_JSFunction {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Handle_Name {
    pub _empty: u8,
}

impl allocator_9b4c {
    #[inline]
    pub unsafe fn new_TestPlatform(p1: allocator_TestPlatform) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_TestPlatform_38ed {
        if __n > allocator_traits_6395::max_size_4d26(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_f9f8(__n, align_of::<__shared_ptr_emplace_TestPlatform_38ed>())
    }
}

impl allocator_unique_ptr_WasmFunctionCompiler {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_WasmFunctionCompiler {
        if __n > allocator_traits_beb2::max_size_dd22(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_unique_ptr_WasmFunctionCompiler(__n, align_of::<unique_ptr_WasmFunctionCompiler>())
    }
}

impl allocator_vector_i32 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut vector_i32 {
        if __n > allocator_traits_allocator_vector_i32::max_size_allocator_vector_i32_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_vector_i32(__n, align_of::<vector_i32>())
    }
}

impl allocator_Chunk {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Collector_i8_Chunk {
        if __n > allocator_traits_allocator_Chunk::max_size_allocator_Chunk_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Chunk(__n, align_of::<Collector_i8_Chunk>())
    }
}

impl allocator_DirectHandleUnchecked_JSFunction {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut DirectHandleUnchecked_JSFunction {
        if __n > allocator_traits_585c::max_size_5939(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_DirectHandleUnchecked_JSFunction(__n, align_of::<DirectHandleUnchecked_JSFunction>())
    }
}

impl allocator_Handle_Name {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Handle_Name {
        if __n > allocator_traits_allocator_Handle_Name::max_size_allocator_Handle_Name_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Handle_Name(__n, align_of::<Handle_Name>())
    }
}

impl allocator_9b4c {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_TestPlatform_38ed, __n: usize) {
        __libcpp_deallocate_e58c(__p, __n, align_of::<__shared_ptr_emplace_TestPlatform_38ed>());
    }
}

impl allocator_unique_ptr_WasmFunctionCompiler {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_WasmFunctionCompiler, __n: usize) {
        __libcpp_deallocate_unique_ptr_WasmFunctionCompiler(__p, __n, align_of::<unique_ptr_WasmFunctionCompiler>());
    }
}

impl allocator_vector_i32 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut vector_i32, __n: usize) {
        __libcpp_deallocate_vector_i32(__p, __n, align_of::<vector_i32>());
    }
}

impl allocator_Chunk {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Collector_i8_Chunk, __n: usize) {
        __libcpp_deallocate_Chunk(__p, __n, align_of::<Collector_i8_Chunk>());
    }
}

impl allocator_DirectHandleUnchecked_JSFunction {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut DirectHandleUnchecked_JSFunction, __n: usize) {
        __libcpp_deallocate_DirectHandleUnchecked_JSFunction(__p, __n, align_of::<DirectHandleUnchecked_JSFunction>());
    }
}

impl allocator_Handle_Name {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Handle_Name, __n: usize) {
        __libcpp_deallocate_Handle_Name(__p, __n, align_of::<Handle_Name>());
    }
}
