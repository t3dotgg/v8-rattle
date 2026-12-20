//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/allocate_at_least.h

use crate::src::copies::lib::__vector::vector::vector_i32;
use crate::src::handles::handles::Handle_Name;
use crate::test_::common::collector::Collector_i8_Chunk;
use crate::test_::common::copies::lib::__memory::unique_ptr::unique_ptr_WasmFunctionCompiler;
use crate::test_::common::copies::src::handles::handles::DirectHandleUnchecked_JSFunction;
use crate::test_::shared::copies::lib::__memory::allocator::{
    allocator_Chunk, allocator_DirectHandleUnchecked_JSFunction, allocator_Handle_Name,
    allocator_unique_ptr_WasmFunctionCompiler, allocator_vector_i32,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_fda3 {
    pub ptr: *mut unique_ptr_WasmFunctionCompiler,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_vector_i32_ptr {
    pub ptr: *mut vector_i32,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Chunk_ptr {
    pub ptr: *mut Collector_i8_Chunk,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_e0f4 {
    pub ptr: *mut DirectHandleUnchecked_JSFunction,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Handle_Name_ptr {
    pub ptr: *mut Handle_Name,
    pub count: usize,
}

impl __allocation_result_fda3 {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_WasmFunctionCompiler, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_vector_i32_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut vector_i32, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Chunk_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Collector_i8_Chunk, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_e0f4 {
    #[inline]
    pub unsafe fn new(__ptr: *mut DirectHandleUnchecked_JSFunction, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_Handle_Name_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Handle_Name, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

#[inline]
pub unsafe fn __allocate_at_least_89b3(
    __alloc: *mut allocator_unique_ptr_WasmFunctionCompiler,
    __n: usize,
) -> __allocation_result_fda3 {
    __allocation_result_fda3::new(allocator_unique_ptr_WasmFunctionCompiler::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_eae4(
    __alloc: *mut allocator_vector_i32,
    __n: usize,
) -> __allocation_result_vector_i32_ptr {
    __allocation_result_vector_i32_ptr::new(allocator_vector_i32::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_allocator_Chunk_c8ec(
    __alloc: *mut allocator_Chunk,
    __n: usize,
) -> __allocation_result_Chunk_ptr {
    __allocation_result_Chunk_ptr::new(allocator_Chunk::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_cadd(
    __alloc: *mut allocator_DirectHandleUnchecked_JSFunction,
    __n: usize,
) -> __allocation_result_e0f4 {
    __allocation_result_e0f4::new(allocator_DirectHandleUnchecked_JSFunction::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_b215(
    __alloc: *mut allocator_Handle_Name,
    __n: usize,
) -> __allocation_result_Handle_Name_ptr {
    __allocation_result_Handle_Name_ptr::new(allocator_Handle_Name::allocate(__alloc, __n), __n)
}
