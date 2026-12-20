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
use crate::src::common::globals::InlineCacheState;
use crate::src::copies::lib::__functional::hash::{__hash_impl_i32, __hash_impl_u32, hash_i32, hash_u32};
use crate::src::maglev::maglev_node_type::NodeType;
use crate::src::objects::script::Script_Type;
use crate::src::profiler::heap_snapshot_generator::HeapEntry;
use crate::test_::unittests::heap::cppgc::visitor_unittest::{
    GCedWithComposite, GCedWithMultipleMember_Member_GCedWithComposite, GCedWithMultipleMember_d124,
};
use crate::test_::unittests::wasm::streaming_compilation_unittest::MockPlatform_MockJobHandle;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_const_i8_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_const_HeapEntry_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_GCedWithComposite_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_9014 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_d7d4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_hash_MockJobHandle_ptr_649cb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_hash_MockJobHandle_ptr_73035 {
    pub _empty: u8,
}

impl hash_const_i8_ptr {
    #[inline]
    pub unsafe fn call(self, __v: *const i8) -> usize {
        let mut u = rt::room!(hash_const_i8_ptr_call_Union);
        u.__t = __v;
        __hash_memory(&raw mut u as *const rt::c_void, size_of::<hash_const_i8_ptr_call_Union>())
    }
}

impl hash_const_HeapEntry_ptr {
    #[inline]
    pub unsafe fn call(self, __v: *const HeapEntry) -> usize {
        let mut u = rt::room!(hash_const_HeapEntry_ptr_call_Union);
        u.__t = __v;
        __hash_memory(&raw mut u as *const rt::c_void, size_of::<hash_const_HeapEntry_ptr_call_Union>())
    }
}

impl hash_GCedWithComposite_ptr {
    #[inline]
    pub unsafe fn call(self, __v: *mut GCedWithComposite) -> usize {
        let mut u = rt::room!(hash_GCedWithComposite_ptr_call_Union);
        u.__t = __v;
        __hash_memory(&raw mut u as *const rt::c_void, size_of::<hash_GCedWithComposite_ptr_call_Union>())
    }
}

impl hash_9014 {
    #[inline]
    pub unsafe fn call(self, __v: *mut GCedWithMultipleMember_Member_GCedWithComposite) -> usize {
        let mut u = rt::room!(hash_9014_call_Union);
        u.__t = __v;
        __hash_memory(&raw mut u as *const rt::c_void, size_of::<hash_9014_call_Union>())
    }
}

impl hash_d7d4 {
    #[inline]
    pub unsafe fn call(self, __v: *mut GCedWithMultipleMember_d124) -> usize {
        let mut u = rt::room!(hash_d7d4_call_Union);
        u.__t = __v;
        __hash_memory(&raw mut u as *const rt::c_void, size_of::<hash_d7d4_call_Union>())
    }
}

impl __Cr_hash_MockJobHandle_ptr_73035 {
    #[inline]
    pub unsafe fn call(self, __v: *mut MockPlatform_MockJobHandle) -> usize {
        let mut u = rt::room!(__Cr_hash_MockJobHandle_ptr_call_Union_346_382eb);
        u.__t = __v;
        __hash_memory(&raw mut u as *const rt::c_void, size_of::<__Cr_hash_MockJobHandle_ptr_call_Union_346_382eb>())
    }
}

impl __Cr_hash_MockJobHandle_ptr_649cb {
    #[inline]
    pub unsafe fn call(
        self,
        __v: *mut crate::test_::unittests::wasm::wasm_metrics_unittest::MockPlatform_MockJobHandle,
    ) -> usize {
        let mut u = rt::room!(__Cr_hash_MockJobHandle_ptr_call_Union_346_73e28);
        u.__t = __v;
        __hash_memory(&raw mut u as *const rt::c_void, size_of::<__Cr_hash_MockJobHandle_ptr_call_Union_346_73e28>())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_const_HeapEntry_ptr_call_Union {
    pub __t: *const HeapEntry,
}

impl hash_const_HeapEntry_ptr_call_Union {
    #[inline(always)]
    pub unsafe fn __a(&self) -> *mut usize { &raw const *self as *mut usize }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_const_i8_ptr_call_Union {
    pub __t: *const i8,
}

impl hash_const_i8_ptr_call_Union {
    #[inline(always)]
    pub unsafe fn __a(&self) -> *mut usize { &raw const *self as *mut usize }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_d7d4_call_Union {
    pub __t: *mut GCedWithMultipleMember_d124,
}

impl hash_d7d4_call_Union {
    #[inline(always)]
    pub unsafe fn __a(&self) -> *mut usize { &raw const *self as *mut usize }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_hash_MockJobHandle_ptr_call_Union_346_382eb {
    pub __t: *mut MockPlatform_MockJobHandle,
}

impl __Cr_hash_MockJobHandle_ptr_call_Union_346_382eb {
    #[inline(always)]
    pub unsafe fn __a(&self) -> *mut usize { &raw const *self as *mut usize }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_hash_MockJobHandle_ptr_call_Union_346_73e28 {
    pub __t: *mut crate::test_::unittests::wasm::wasm_metrics_unittest::MockPlatform_MockJobHandle,
}

impl __Cr_hash_MockJobHandle_ptr_call_Union_346_73e28 {
    #[inline(always)]
    pub unsafe fn __a(&self) -> *mut usize { &raw const *self as *mut usize }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_GCedWithComposite_ptr_call_Union {
    pub __t: *mut GCedWithComposite,
}

impl hash_GCedWithComposite_ptr_call_Union {
    #[inline(always)]
    pub unsafe fn __a(&self) -> *mut usize { &raw const *self as *mut usize }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_9014_call_Union {
    pub __t: *mut GCedWithMultipleMember_Member_GCedWithComposite,
}

impl hash_9014_call_Union {
    #[inline(always)]
    pub unsafe fn __a(&self) -> *mut usize { &raw const *self as *mut usize }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_impl_InlineCacheState {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_impl_Type {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_impl_NodeType {
    pub _empty: u8,
}

impl __hash_impl_InlineCacheState {
    #[inline]
    pub unsafe fn call(self, __v: InlineCacheState) -> usize {
        (*(&mut rt::zeroed!(hash_i32) as *mut hash_i32 as *const __hash_impl_i32)).call(__v)
    }
}

impl __hash_impl_Type {
    #[inline]
    pub unsafe fn call(self, __v: Script_Type) -> usize {
        (*(&mut rt::zeroed!(hash_i32) as *mut hash_i32 as *const __hash_impl_i32)).call(__v)
    }
}

impl __hash_impl_NodeType {
    #[inline]
    pub unsafe fn call(self, __v: NodeType) -> usize {
        (*(&mut rt::zeroed!(hash_u32) as *mut hash_u32 as *const __hash_impl_u32)).call(__v)
    }
}

impl __hash_impl_i32 {
    #[inline]
    pub unsafe fn __Cr_op_assign___hash_impl_i32_ref_0a2f3(this: *mut Self, p1: Self) -> *mut Self { this }
}

impl hash_i32 {
    #[inline]
    pub unsafe fn __Cr_op_assign_hash_i32_ref_ec1d8(this: *mut Self, p1: Self) -> *mut Self {
        __hash_impl_i32::__Cr_op_assign___hash_impl_i32_ref_0a2f3(
            this as *mut __hash_impl_i32,
            *(&raw const p1 as *const __hash_impl_i32),
        );
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_InlineCacheState {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_NodeType {
    pub _empty: u8,
}
