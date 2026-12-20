// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/allocator_traits.h

use crate::src::copies::lib::__memory::allocator::{allocator_Handle_Object, allocator_HeapEntry_ptr};
use crate::src::copies::lib::__memory::allocator_traits::{
    allocator_traits_allocator_Handle_Object, allocator_traits_allocator_HeapEntry_ptr,
};
use crate::src::copies::lib::__vector::vector::vector_i32;
use crate::src::handles::handles::{Handle_Name, Handle_Object};
use crate::src::profiler::heap_snapshot_generator::HeapEntry;
use crate::test_::common::collector::Collector_i8_Chunk;
use crate::test_::common::copies::lib::__memory::unique_ptr::unique_ptr_WasmFunctionCompiler;
use crate::test_::common::copies::src::handles::handles::DirectHandleUnchecked_JSFunction;
use crate::test_::common::wasm::wasm_run_utils::WasmFunctionCompiler;
use crate::test_::shared::copies::lib::__memory::allocator::{
    allocator_9b4c, allocator_Chunk, allocator_DirectHandleUnchecked_JSFunction, allocator_Handle_Name,
    allocator_TestPlatform, allocator_unique_ptr_WasmFunctionCompiler, allocator_vector_i32,
};
use crate::test_::shared::copies::lib::__memory::construct_at::{
    __construct_at_Chunk_Chunk_Chunk_ptr, __construct_at_Handle_Object_7203, __construct_at_HeapEntry_ptr_aebc,
    __construct_at_TestPlatform_TestPlatform_ptr, __construct_at_a3ba, __construct_at_da6e,
    __construct_at_vector_i32_96c3, __destroy_at_Chunk, __destroy_at_TestPlatform,
    __destroy_at_unique_ptr_WasmFunctionCompiler, __destroy_at_vector_i32,
};
use crate::test_::shared::copies::lib::__memory::shared_ptr::__shared_ptr_emplace_TestPlatform_38ed;
use crate::test_::unittests::heap::cppgc::test_platform::TestPlatform;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_TestPlatform {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_6395 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_beb2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_vector_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Chunk {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_585c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Handle_Name {
    pub _empty: u8,
}

impl allocator_traits_6395 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_9b4c, __n: usize) -> *mut __shared_ptr_emplace_TestPlatform_38ed {
        allocator_9b4c::allocate(__a, __n)
    }

    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_9b4c, __p: *mut __shared_ptr_emplace_TestPlatform_38ed, __n: usize) {
        allocator_9b4c::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_beb2 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_unique_ptr_WasmFunctionCompiler,
        __p: *mut unique_ptr_WasmFunctionCompiler,
        __n: usize,
    ) {
        allocator_unique_ptr_WasmFunctionCompiler::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_vector_i32 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_vector_i32, __p: *mut vector_i32, __n: usize) {
        allocator_vector_i32::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Chunk {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Chunk, __p: *mut Collector_i8_Chunk, __n: usize) {
        allocator_Chunk::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_585c {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_DirectHandleUnchecked_JSFunction,
        __p: *mut DirectHandleUnchecked_JSFunction,
        __n: usize,
    ) {
        allocator_DirectHandleUnchecked_JSFunction::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Handle_Name {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Handle_Name, __p: *mut Handle_Name, __n: usize) {
        allocator_Handle_Name::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_TestPlatform {
    #[inline]
    pub unsafe fn construct_TestPlatform_0(p1: allocator_TestPlatform, __p: *mut TestPlatform) {
        __construct_at_TestPlatform_TestPlatform_ptr(__p);
    }
}

impl allocator_traits_beb2 {
    #[inline]
    pub unsafe fn construct_dc34(
        p1: allocator_unique_ptr_WasmFunctionCompiler,
        __p: *mut unique_ptr_WasmFunctionCompiler,
        __args: *mut WasmFunctionCompiler,
    ) {
        __construct_at_da6e(__p, __args);
    }
}

impl allocator_traits_allocator_vector_i32 {
    #[inline]
    pub unsafe fn construct_vector_i32_vector_i32_0(
        p1: allocator_vector_i32,
        __p: *mut vector_i32,
        __args: *mut vector_i32,
    ) {
        __construct_at_vector_i32_96c3(__p, __args);
    }
}

impl allocator_traits_allocator_Chunk {
    #[inline]
    pub unsafe fn construct_Chunk_Chunk_0(
        p1: allocator_Chunk,
        __p: *mut Collector_i8_Chunk,
        __args: *mut Collector_i8_Chunk,
    ) {
        __construct_at_Chunk_Chunk_Chunk_ptr(__p, __args);
    }
}

impl allocator_traits_585c {
    #[inline]
    pub unsafe fn construct_bf31(
        p1: allocator_DirectHandleUnchecked_JSFunction,
        __p: *mut DirectHandleUnchecked_JSFunction,
    ) {
        __construct_at_a3ba(__p);
    }
}

impl allocator_traits_allocator_Handle_Object {
    #[inline]
    pub unsafe fn construct_Handle_Object_Handle_Object_0(
        p1: allocator_Handle_Object,
        __p: *mut Handle_Object,
        __args: Handle_Object,
    ) {
        __construct_at_Handle_Object_7203(__p, __args);
    }
}

impl allocator_traits_allocator_HeapEntry_ptr {
    #[inline]
    pub unsafe fn construct_HeapEntry_ptr_b057(
        p1: allocator_HeapEntry_ptr,
        __p: *mut *mut HeapEntry,
        __args: *mut HeapEntry,
    ) {
        __construct_at_HeapEntry_ptr_aebc(__p, __args);
    }
}

impl allocator_traits_allocator_TestPlatform {
    #[inline]
    pub unsafe fn destroy_TestPlatform_0(p1: allocator_TestPlatform, __p: *mut TestPlatform) {
        __destroy_at_TestPlatform(__p);
    }
}

impl allocator_traits_beb2 {
    #[inline]
    pub unsafe fn destroy_1f8d(
        p1: allocator_unique_ptr_WasmFunctionCompiler,
        __p: *mut unique_ptr_WasmFunctionCompiler,
    ) {
        __destroy_at_unique_ptr_WasmFunctionCompiler(__p);
    }
}

impl allocator_traits_allocator_vector_i32 {
    #[inline]
    pub unsafe fn destroy_vector_i32_0(p1: allocator_vector_i32, __p: *mut vector_i32) { __destroy_at_vector_i32(__p); }
}

impl allocator_traits_allocator_Chunk {
    #[inline]
    pub unsafe fn destroy_Chunk_0(p1: allocator_Chunk, __p: *mut Collector_i8_Chunk) { __destroy_at_Chunk(__p); }
}

impl allocator_traits_6395 {
    #[inline]
    pub unsafe fn max_size_4d26(p1: allocator_9b4c) -> usize {
        usize::MAX / size_of::<__shared_ptr_emplace_TestPlatform_38ed>()
    }
}

impl allocator_traits_beb2 {
    #[inline]
    pub unsafe fn max_size_dd22(p1: allocator_unique_ptr_WasmFunctionCompiler) -> usize {
        usize::MAX / size_of::<unique_ptr_WasmFunctionCompiler>()
    }
}

impl allocator_traits_allocator_vector_i32 {
    #[inline]
    pub unsafe fn max_size_allocator_vector_i32_0(p1: allocator_vector_i32) -> usize {
        usize::MAX / size_of::<vector_i32>()
    }
}

impl allocator_traits_allocator_Chunk {
    #[inline]
    pub unsafe fn max_size_allocator_Chunk_0(p1: allocator_Chunk) -> usize {
        usize::MAX / size_of::<Collector_i8_Chunk>()
    }
}

impl allocator_traits_585c {
    #[inline]
    pub unsafe fn max_size_5939(p1: allocator_DirectHandleUnchecked_JSFunction) -> usize {
        usize::MAX / size_of::<DirectHandleUnchecked_JSFunction>()
    }
}

impl allocator_traits_allocator_Handle_Name {
    #[inline]
    pub unsafe fn max_size_allocator_Handle_Name_0(p1: allocator_Handle_Name) -> usize {
        usize::MAX / size_of::<Handle_Name>()
    }
}
