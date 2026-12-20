//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/allocate_at_least.h

use crate::src::builtins::copies::lib::__memory::allocator::{
    allocator_CodeAssemblerLabel_ptr, allocator_unique_ptr_Block, allocator_unique_ptr_CodeAssemblerLabel,
    allocator_unique_ptr_Handler,
};
use crate::src::builtins::copies::lib::__memory::unique_ptr::{
    unique_ptr_Block, unique_ptr_CodeAssemblerLabel, unique_ptr_Handler,
};
use crate::src::compiler::code_assembler::CodeAssemblerLabel;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_2b0f {
    pub ptr: *mut unique_ptr_CodeAssemblerLabel,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_unique_ptr_Block_ptr {
    pub ptr: *mut unique_ptr_Block,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_unique_ptr_Handler_ptr {
    pub ptr: *mut unique_ptr_Handler,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_CodeAssemblerLabel_ptr_ptr {
    pub ptr: *mut *mut CodeAssemblerLabel,
    pub count: usize,
}

impl __allocation_result_2b0f {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_CodeAssemblerLabel, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_unique_ptr_Block_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_Block, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_unique_ptr_Handler_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_Handler, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_CodeAssemblerLabel_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut CodeAssemblerLabel, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

#[inline]
pub unsafe fn __allocate_at_least_2051(
    __alloc: *mut allocator_unique_ptr_CodeAssemblerLabel,
    __n: usize,
) -> __allocation_result_2b0f {
    __allocation_result_2b0f::new(allocator_unique_ptr_CodeAssemblerLabel::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_42b6(
    __alloc: *mut allocator_unique_ptr_Block,
    __n: usize,
) -> __allocation_result_unique_ptr_Block_ptr {
    __allocation_result_unique_ptr_Block_ptr::new(allocator_unique_ptr_Block::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_86cd(
    __alloc: *mut allocator_unique_ptr_Handler,
    __n: usize,
) -> __allocation_result_unique_ptr_Handler_ptr {
    __allocation_result_unique_ptr_Handler_ptr::new(allocator_unique_ptr_Handler::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_25a1(
    __alloc: *mut allocator_CodeAssemblerLabel_ptr,
    __n: usize,
) -> __allocation_result_CodeAssemblerLabel_ptr_ptr {
    __allocation_result_CodeAssemblerLabel_ptr_ptr::new(allocator_CodeAssemblerLabel_ptr::allocate(__alloc, __n), __n)
}
