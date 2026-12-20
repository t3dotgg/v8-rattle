//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__functional/hash.h

use crate::imports::__hash_memory;
use crate::include::v8_platform::TaskRunner;
use crate::src::d8::d8::{DynamicImportData, Worker};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_DynamicImportData_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_TaskRunner_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_Worker_ptr {
    pub _empty: u8,
}

impl hash_DynamicImportData_ptr {
    #[inline]
    pub unsafe fn call(self, __v: *mut DynamicImportData) -> usize {
        let mut u = rt::room!(hash_DynamicImportData_ptr_call_Union);
        u.__t = __v;
        __hash_memory(&raw mut u as *const rt::c_void, size_of::<hash_DynamicImportData_ptr_call_Union>())
    }
}

impl hash_TaskRunner_ptr {
    #[inline]
    pub unsafe fn call(self, __v: *mut TaskRunner) -> usize {
        let mut u = rt::room!(hash_TaskRunner_ptr_call_Union);
        u.__t = __v;
        __hash_memory(&raw mut u as *const rt::c_void, size_of::<hash_TaskRunner_ptr_call_Union>())
    }
}

impl hash_Worker_ptr {
    #[inline]
    pub unsafe fn call(self, __v: *mut Worker) -> usize {
        let mut u = rt::room!(hash_Worker_ptr_call_Union);
        u.__t = __v;
        __hash_memory(&raw mut u as *const rt::c_void, size_of::<hash_Worker_ptr_call_Union>())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_DynamicImportData_ptr_call_Union {
    pub __t: *mut DynamicImportData,
}

impl hash_DynamicImportData_ptr_call_Union {
    #[inline(always)]
    pub unsafe fn __a(&self) -> *mut usize { &raw const *self as *mut usize }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_Worker_ptr_call_Union {
    pub __t: *mut Worker,
}

impl hash_Worker_ptr_call_Union {
    #[inline(always)]
    pub unsafe fn __a(&self) -> *mut usize { &raw const *self as *mut usize }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_TaskRunner_ptr_call_Union {
    pub __t: *mut TaskRunner,
}

impl hash_TaskRunner_ptr_call_Union {
    #[inline(always)]
    pub unsafe fn __a(&self) -> *mut usize { &raw const *self as *mut usize }
}
