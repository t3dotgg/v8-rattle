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
use crate::lib::__functional::hash::__hash_impl_usize;
use crate::src::torque::ast::Expression;
use crate::src::torque::cfg::Block;
use crate::src::torque::declarable::{Callable, Declarable, Macro, Value};
use crate::src::torque::types::{ClassType, Field};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_const_ClassType_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_const_Declarable_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_const_Expression_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_const_Field_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_const_Macro_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_const_Value_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_Block_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_Callable_ptr {
    pub _empty: u8,
}

impl hash_const_ClassType_ptr {
    #[inline]
    pub unsafe fn call(self, __v: *const ClassType) -> usize {
        let mut u = rt::room!(hash_const_ClassType_ptr_call_Union);
        u.__t = __v;
        __hash_memory(&raw mut u as *const rt::c_void, size_of::<hash_const_ClassType_ptr_call_Union>())
    }
}

impl hash_const_Declarable_ptr {
    #[inline]
    pub unsafe fn call(self, __v: *const Declarable) -> usize {
        let mut u = rt::room!(hash_const_Declarable_ptr_call_Union);
        u.__t = __v;
        __hash_memory(&raw mut u as *const rt::c_void, size_of::<hash_const_Declarable_ptr_call_Union>())
    }
}

impl hash_const_Expression_ptr {
    #[inline]
    pub unsafe fn call(self, __v: *const Expression) -> usize {
        let mut u = rt::room!(hash_const_Expression_ptr_call_Union);
        u.__t = __v;
        __hash_memory(&raw mut u as *const rt::c_void, size_of::<hash_const_Expression_ptr_call_Union>())
    }
}

impl hash_const_Field_ptr {
    #[inline]
    pub unsafe fn call(self, __v: *const Field) -> usize {
        let mut u = rt::room!(hash_const_Field_ptr_call_Union);
        u.__t = __v;
        __hash_memory(&raw mut u as *const rt::c_void, size_of::<hash_const_Field_ptr_call_Union>())
    }
}

impl hash_const_Macro_ptr {
    #[inline]
    pub unsafe fn call(self, __v: *const Macro) -> usize {
        let mut u = rt::room!(hash_const_Macro_ptr_call_Union);
        u.__t = __v;
        __hash_memory(&raw mut u as *const rt::c_void, size_of::<hash_const_Macro_ptr_call_Union>())
    }
}

impl hash_const_Value_ptr {
    #[inline]
    pub unsafe fn call(self, __v: *const Value) -> usize {
        let mut u = rt::room!(hash_const_Value_ptr_call_Union);
        u.__t = __v;
        __hash_memory(&raw mut u as *const rt::c_void, size_of::<hash_const_Value_ptr_call_Union>())
    }
}

impl hash_Block_ptr {
    #[inline]
    pub unsafe fn call(self, __v: *mut Block) -> usize {
        let mut u = rt::room!(hash_Block_ptr_call_Union);
        u.__t = __v;
        __hash_memory(&raw mut u as *const rt::c_void, size_of::<hash_Block_ptr_call_Union>())
    }
}

impl hash_Callable_ptr {
    #[inline]
    pub unsafe fn call(self, __v: *mut Callable) -> usize {
        let mut u = rt::room!(hash_Callable_ptr_call_Union);
        u.__t = __v;
        __hash_memory(&raw mut u as *const rt::c_void, size_of::<hash_Callable_ptr_call_Union>())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_const_Value_ptr_call_Union {
    pub __t: *const Value,
}

impl hash_const_Value_ptr_call_Union {
    #[inline(always)]
    pub unsafe fn __a(&self) -> *mut usize { &raw const *self as *mut usize }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_const_Field_ptr_call_Union {
    pub __t: *const Field,
}

impl hash_const_Field_ptr_call_Union {
    #[inline(always)]
    pub unsafe fn __a(&self) -> *mut usize { &raw const *self as *mut usize }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_const_ClassType_ptr_call_Union {
    pub __t: *const ClassType,
}

impl hash_const_ClassType_ptr_call_Union {
    #[inline(always)]
    pub unsafe fn __a(&self) -> *mut usize { &raw const *self as *mut usize }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_const_Expression_ptr_call_Union {
    pub __t: *const Expression,
}

impl hash_const_Expression_ptr_call_Union {
    #[inline(always)]
    pub unsafe fn __a(&self) -> *mut usize { &raw const *self as *mut usize }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_const_Macro_ptr_call_Union {
    pub __t: *const Macro,
}

impl hash_const_Macro_ptr_call_Union {
    #[inline(always)]
    pub unsafe fn __a(&self) -> *mut usize { &raw const *self as *mut usize }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_const_Declarable_ptr_call_Union {
    pub __t: *const Declarable,
}

impl hash_const_Declarable_ptr_call_Union {
    #[inline(always)]
    pub unsafe fn __a(&self) -> *mut usize { &raw const *self as *mut usize }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_Callable_ptr_call_Union {
    pub __t: *mut Callable,
}

impl hash_Callable_ptr_call_Union {
    #[inline(always)]
    pub unsafe fn __a(&self) -> *mut usize { &raw const *self as *mut usize }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_Block_ptr_call_Union {
    pub __t: *mut Block,
}

impl hash_Block_ptr_call_Union {
    #[inline(always)]
    pub unsafe fn __a(&self) -> *mut usize { &raw const *self as *mut usize }
}

impl __hash_impl_usize {
    #[inline]
    pub unsafe fn __Cr_call_usize_const_17b44(self, __v: usize) -> usize { __v }
}
