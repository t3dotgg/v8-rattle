//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/allocate_at_least.h

use crate::lib::__memory::allocator::{
    allocator_MemoryRegion, allocator_SharedLibraryAddress, allocator_i32, allocator_i8, allocator_usize,
};
use crate::lib::__memory::allocator_traits::{allocator_traits_allocator_i32, allocator_traits_allocator_i8};
use crate::lib::__utility::pair::pair_string_string;
use crate::lib::string::string;
use crate::src::base::platform::platform::OS_SharedLibraryAddress;
use crate::src::base::platform::platform_linux::MemoryRegion;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_i8_ptr {
    pub ptr: *mut i8,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_pair_string_string_ptr {
    pub ptr: *mut pair_string_string,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_string_ptr_ptr {
    pub ptr: *mut *mut string,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_string_ptr {
    pub ptr: *mut string,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_usize_ptr {
    pub ptr: *mut usize,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_MemoryRegion_ptr {
    pub ptr: *mut MemoryRegion,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_SharedLibraryAddress_ptr {
    pub ptr: *mut OS_SharedLibraryAddress,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_i32_ptr {
    pub ptr: *mut i32,
    pub count: usize,
}

impl __allocation_result_i8_ptr {
    #[inline]
    pub unsafe fn __Cr_new_i8_ptr_usize_144fb(__ptr: *mut i8, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_usize_ptr {
    #[inline]
    pub unsafe fn __Cr_new_usize_ptr_usize_ae65a(__ptr: *mut usize, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_MemoryRegion_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut MemoryRegion, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_SharedLibraryAddress_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut OS_SharedLibraryAddress, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_i32_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut i32, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

#[inline]
pub unsafe fn __allocate_at_least_allocator_i8(__alloc: *mut allocator_i8, __n: usize) -> __allocation_result_i8_ptr {
    let res = rt::ok!(allocator_traits_allocator_i8::allocate_at_least_allocator_i8(__alloc, __n));
    __allocation_result_i8_ptr::__Cr_new_i8_ptr_usize_144fb(res.ptr, res.count)
}

#[inline]
pub unsafe fn __allocate_at_least_allocator_i32(
    __alloc: *mut allocator_i32,
    __n: usize,
) -> __allocation_result_i32_ptr {
    let res = allocator_traits_allocator_i32::allocate_at_least_allocator_i32(__alloc, __n);
    __allocation_result_i32_ptr::new(res.ptr, res.count)
}

#[inline]
pub unsafe fn __allocate_at_least_allocator_usize_0813(
    __alloc: *mut allocator_usize,
    __n: usize,
) -> __allocation_result_usize_ptr {
    __allocation_result_usize_ptr::__Cr_new_usize_ptr_usize_ae65a(
        allocator_usize::__Cr_allocate_usize_2e870(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_ab09(
    __alloc: *mut allocator_MemoryRegion,
    __n: usize,
) -> __allocation_result_MemoryRegion_ptr {
    __allocation_result_MemoryRegion_ptr::new(allocator_MemoryRegion::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_1194(
    __alloc: *mut allocator_SharedLibraryAddress,
    __n: usize,
) -> __allocation_result_SharedLibraryAddress_ptr {
    __allocation_result_SharedLibraryAddress_ptr::new(allocator_SharedLibraryAddress::allocate(__alloc, __n), __n)
}
