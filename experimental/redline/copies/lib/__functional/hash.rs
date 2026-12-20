//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__functional/hash.h

use crate::experimental::redline::copies::lib::__vector::vector::vector_Statement_ptr;
use crate::experimental::redline::fast::ast::{Identifier, Statement};
use crate::imports::__hash_memory;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_const_Identifier_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_Statement_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_vector_Statement_ptr_ptr {
    pub _empty: u8,
}

impl hash_const_Identifier_ptr {
    #[inline]
    pub unsafe fn call(self, __v: *const Identifier) -> usize {
        let mut u = rt::room!(hash_const_Identifier_ptr_call_Union);
        u.__t = __v;
        __hash_memory(&raw mut u as *const rt::c_void, size_of::<hash_const_Identifier_ptr_call_Union>())
    }
}

impl hash_Statement_ptr {
    #[inline]
    pub unsafe fn call(self, __v: *mut Statement) -> usize {
        let mut u = rt::room!(hash_Statement_ptr_call_Union);
        u.__t = __v;
        __hash_memory(&raw mut u as *const rt::c_void, size_of::<hash_Statement_ptr_call_Union>())
    }
}

impl hash_vector_Statement_ptr_ptr {
    #[inline]
    pub unsafe fn call(self, __v: *mut vector_Statement_ptr) -> usize {
        let mut u = rt::room!(hash_vector_Statement_ptr_ptr_call_Union);
        u.__t = __v;
        __hash_memory(&raw mut u as *const rt::c_void, size_of::<hash_vector_Statement_ptr_ptr_call_Union>())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_const_Identifier_ptr_call_Union {
    pub __t: *const Identifier,
}

impl hash_const_Identifier_ptr_call_Union {
    #[inline(always)]
    pub unsafe fn __a(&self) -> *mut usize { &raw const *self as *mut usize }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_vector_Statement_ptr_ptr_call_Union {
    pub __t: *mut vector_Statement_ptr,
}

impl hash_vector_Statement_ptr_ptr_call_Union {
    #[inline(always)]
    pub unsafe fn __a(&self) -> *mut usize { &raw const *self as *mut usize }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_Statement_ptr_call_Union {
    pub __t: *mut Statement,
}

impl hash_Statement_ptr_call_Union {
    #[inline(always)]
    pub unsafe fn __a(&self) -> *mut usize { &raw const *self as *mut usize }
}
