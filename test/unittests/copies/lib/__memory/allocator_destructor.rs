//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/allocator_destructor.h

use crate::src::compiler::backend::instruction::{FrameStateDescriptor, Instruction};
use crate::test_::unittests::copies::lib::__memory::allocator::{
    allocator_FrameStateDescriptor_ptr, allocator_FuzzTest, allocator_Input, allocator_Instruction_ptr,
    allocator_State_ptr, allocator_Thread, allocator_WalkState_Frag, allocator_WalkState_Info_ptr,
    allocator_WalkState_Regexp_ptr, allocator_WalkState_bool, allocator_WalkState_i32,
};
use crate::test_::unittests::copies::lib::__memory::allocator_traits::{
    allocator_traits_4450, allocator_traits_5345, allocator_traits_aade, allocator_traits_allocator_FuzzTest,
    allocator_traits_allocator_Input, allocator_traits_allocator_Instruction_ptr, allocator_traits_allocator_State_ptr,
    allocator_traits_allocator_Thread, allocator_traits_allocator_WalkState_Frag,
    allocator_traits_allocator_WalkState_Info_ptr, allocator_traits_allocator_WalkState_Regexp_ptr,
    allocator_traits_allocator_WalkState_bool, allocator_traits_allocator_WalkState_i32, allocator_traits_bf4c,
    allocator_traits_c2ff, allocator_traits_cd1c, allocator_traits_e613,
};
use crate::test_::unittests::copies::src::compiler::turboshaft::snapshot_table::{
    SnapshotTableEntry_bool_KeyData, SnapshotTableEntry_i32_Data, SnapshotTableEntry_i32_NoKeyData,
    SnapshotTable_bool_KeyData_SnapshotData, SnapshotTable_i32_Data_SnapshotData, SnapshotTable_i32_SnapshotData,
};
use crate::test_::unittests::copies::src::zone::zone_allocator::{
    RecyclingZoneAllocator_SnapshotTableEntry_bool_KeyData, RecyclingZoneAllocator_SnapshotTableEntry_i32_Data,
    RecyclingZoneAllocator_SnapshotTableEntry_i32_NoKeyData, internal_RecyclingZoneAllocator_SnapshotData_afc60,
    internal_RecyclingZoneAllocator_SnapshotData_c3ea9, internal_RecyclingZoneAllocator_SnapshotData_c6dd6,
};
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::{FuzzTest, FuzzTestFuzzerImpl_Input};
use crate::third_party::re2::src::re2::dfa::DFA_State;
use crate::third_party::re2::src::re2::nfa::NFA_Thread;
use crate::third_party::re2::src::re2::walker::{
    WalkState_Frag, WalkState_Info_ptr, WalkState_Regexp_ptr, WalkState_bool, WalkState_i32,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor_allocator_FuzzTest {
    pub __alloc_: *mut allocator_FuzzTest,
    pub __s_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor_allocator_Input {
    pub __alloc_: *mut allocator_Input,
    pub __s_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor_allocator_State_ptr {
    pub __alloc_: *mut allocator_State_ptr,
    pub __s_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor_allocator_Thread {
    pub __alloc_: *mut allocator_Thread,
    pub __s_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor_allocator_WalkState_bool {
    pub __alloc_: *mut allocator_WalkState_bool,
    pub __s_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor_allocator_WalkState_i32 {
    pub __alloc_: *mut allocator_WalkState_i32,
    pub __s_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor_allocator_WalkState_Frag {
    pub __alloc_: *mut allocator_WalkState_Frag,
    pub __s_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor_allocator_WalkState_Info_ptr {
    pub __alloc_: *mut allocator_WalkState_Info_ptr,
    pub __s_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor_allocator_WalkState_Regexp_ptr {
    pub __alloc_: *mut allocator_WalkState_Regexp_ptr,
    pub __s_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor_56ff {
    pub __alloc_: *mut allocator_FrameStateDescriptor_ptr,
    pub __s_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor_allocator_Instruction_ptr {
    pub __alloc_: *mut allocator_Instruction_ptr,
    pub __s_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor_cf25 {
    pub __alloc_: *mut internal_RecyclingZoneAllocator_SnapshotData_afc60,
    pub __s_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor_a478 {
    pub __alloc_: *mut internal_RecyclingZoneAllocator_SnapshotData_c6dd6,
    pub __s_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor_5ca7 {
    pub __alloc_: *mut internal_RecyclingZoneAllocator_SnapshotData_c3ea9,
    pub __s_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor_621d {
    pub __alloc_: *mut RecyclingZoneAllocator_SnapshotTableEntry_bool_KeyData,
    pub __s_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor_aeb4 {
    pub __alloc_: *mut RecyclingZoneAllocator_SnapshotTableEntry_i32_Data,
    pub __s_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocator_destructor_0651 {
    pub __alloc_: *mut RecyclingZoneAllocator_SnapshotTableEntry_i32_NoKeyData,
    pub __s_: usize,
}

impl __allocator_destructor_allocator_FuzzTest {
    #[inline]
    pub unsafe fn new(__a: *mut allocator_FuzzTest, __s: usize) -> Self { Self { __alloc_: __a, __s_: __s } }
}

impl __allocator_destructor_allocator_Input {
    #[inline]
    pub unsafe fn new(__a: *mut allocator_Input, __s: usize) -> Self { Self { __alloc_: __a, __s_: __s } }
}

impl __allocator_destructor_allocator_State_ptr {
    #[inline]
    pub unsafe fn new(__a: *mut allocator_State_ptr, __s: usize) -> Self { Self { __alloc_: __a, __s_: __s } }
}

impl __allocator_destructor_allocator_Thread {
    #[inline]
    pub unsafe fn new(__a: *mut allocator_Thread, __s: usize) -> Self { Self { __alloc_: __a, __s_: __s } }
}

impl __allocator_destructor_allocator_WalkState_bool {
    #[inline]
    pub unsafe fn new(__a: *mut allocator_WalkState_bool, __s: usize) -> Self { Self { __alloc_: __a, __s_: __s } }
}

impl __allocator_destructor_allocator_WalkState_i32 {
    #[inline]
    pub unsafe fn new(__a: *mut allocator_WalkState_i32, __s: usize) -> Self { Self { __alloc_: __a, __s_: __s } }
}

impl __allocator_destructor_allocator_WalkState_Frag {
    #[inline]
    pub unsafe fn new(__a: *mut allocator_WalkState_Frag, __s: usize) -> Self { Self { __alloc_: __a, __s_: __s } }
}

impl __allocator_destructor_allocator_WalkState_Info_ptr {
    #[inline]
    pub unsafe fn new(__a: *mut allocator_WalkState_Info_ptr, __s: usize) -> Self { Self { __alloc_: __a, __s_: __s } }
}

impl __allocator_destructor_allocator_WalkState_Regexp_ptr {
    #[inline]
    pub unsafe fn new(__a: *mut allocator_WalkState_Regexp_ptr, __s: usize) -> Self {
        Self { __alloc_: __a, __s_: __s }
    }
}

impl __allocator_destructor_56ff {
    #[inline]
    pub unsafe fn new(__a: *mut allocator_FrameStateDescriptor_ptr, __s: usize) -> Self {
        Self { __alloc_: __a, __s_: __s }
    }
}

impl __allocator_destructor_allocator_Instruction_ptr {
    #[inline]
    pub unsafe fn new(__a: *mut allocator_Instruction_ptr, __s: usize) -> Self { Self { __alloc_: __a, __s_: __s } }
}

impl __allocator_destructor_cf25 {
    #[inline]
    pub unsafe fn new(__a: *mut internal_RecyclingZoneAllocator_SnapshotData_afc60, __s: usize) -> Self {
        Self { __alloc_: __a, __s_: __s }
    }
}

impl __allocator_destructor_a478 {
    #[inline]
    pub unsafe fn new(__a: *mut internal_RecyclingZoneAllocator_SnapshotData_c6dd6, __s: usize) -> Self {
        Self { __alloc_: __a, __s_: __s }
    }
}

impl __allocator_destructor_5ca7 {
    #[inline]
    pub unsafe fn new(__a: *mut internal_RecyclingZoneAllocator_SnapshotData_c3ea9, __s: usize) -> Self {
        Self { __alloc_: __a, __s_: __s }
    }
}

impl __allocator_destructor_621d {
    #[inline]
    pub unsafe fn new(__a: *mut RecyclingZoneAllocator_SnapshotTableEntry_bool_KeyData, __s: usize) -> Self {
        Self { __alloc_: __a, __s_: __s }
    }
}

impl __allocator_destructor_aeb4 {
    #[inline]
    pub unsafe fn new(__a: *mut RecyclingZoneAllocator_SnapshotTableEntry_i32_Data, __s: usize) -> Self {
        Self { __alloc_: __a, __s_: __s }
    }
}

impl __allocator_destructor_0651 {
    #[inline]
    pub unsafe fn new(__a: *mut RecyclingZoneAllocator_SnapshotTableEntry_i32_NoKeyData, __s: usize) -> Self {
        Self { __alloc_: __a, __s_: __s }
    }
}

impl __allocator_destructor_allocator_FuzzTest {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut FuzzTest) {
        allocator_traits_allocator_FuzzTest::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}

impl __allocator_destructor_allocator_Input {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut FuzzTestFuzzerImpl_Input) {
        allocator_traits_allocator_Input::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}

impl __allocator_destructor_allocator_State_ptr {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut *mut DFA_State) {
        allocator_traits_allocator_State_ptr::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}

impl __allocator_destructor_allocator_Thread {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut NFA_Thread) {
        allocator_traits_allocator_Thread::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}

impl __allocator_destructor_allocator_WalkState_bool {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut WalkState_bool) {
        allocator_traits_allocator_WalkState_bool::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}

impl __allocator_destructor_allocator_WalkState_i32 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut WalkState_i32) {
        allocator_traits_allocator_WalkState_i32::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}

impl __allocator_destructor_allocator_WalkState_Frag {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut WalkState_Frag) {
        allocator_traits_allocator_WalkState_Frag::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}

impl __allocator_destructor_allocator_WalkState_Info_ptr {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut WalkState_Info_ptr) {
        allocator_traits_allocator_WalkState_Info_ptr::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}

impl __allocator_destructor_allocator_WalkState_Regexp_ptr {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut WalkState_Regexp_ptr) {
        allocator_traits_allocator_WalkState_Regexp_ptr::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}

impl __allocator_destructor_56ff {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut *mut FrameStateDescriptor) {
        allocator_traits_aade::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}

impl __allocator_destructor_allocator_Instruction_ptr {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut *mut Instruction) {
        allocator_traits_allocator_Instruction_ptr::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}

impl __allocator_destructor_cf25 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut SnapshotTable_bool_KeyData_SnapshotData) {
        allocator_traits_cd1c::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}

impl __allocator_destructor_a478 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut SnapshotTable_i32_Data_SnapshotData) {
        allocator_traits_c2ff::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}

impl __allocator_destructor_5ca7 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut SnapshotTable_i32_SnapshotData) {
        allocator_traits_4450::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}

impl __allocator_destructor_621d {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut SnapshotTableEntry_bool_KeyData) {
        allocator_traits_e613::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}

impl __allocator_destructor_aeb4 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut SnapshotTableEntry_i32_Data) {
        allocator_traits_bf4c::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}

impl __allocator_destructor_0651 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut SnapshotTableEntry_i32_NoKeyData) {
        allocator_traits_5345::deallocate((*this).__alloc_, __p, (*this).__s_);
    }
}
