// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/deque

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::lib::__utility::swap::swap_usize;
use crate::lib::third_party::abseil_cpp::absl::functional::any_invocable::absl_AnyInvocable_fn_ec2af;
use crate::src::compiler::backend::instruction::{FrameStateDescriptor, Instruction};
use crate::src::copies::lib::__memory::allocator::allocator_i32;
use crate::src::copies::lib::__memory::allocator_traits::allocator_traits_allocator_i32;
use crate::src::copies::lib::__split_buffer::{
    __split_buffer_6380, __split_buffer_i32_ptr_8d4e, __split_buffer_pointer_layout_24ef,
    __split_buffer_pointer_layout_b97a,
};
use crate::src::copies::lib::deque::{
    __deque_iterator_i32_i32_ptr_4e4a, deque_HeapGraphEdge, deque_i32, deque_unique_ptr_Task,
    op_eq___deque_iterator_i32_i32_ptr_4e4a_ref,
};
use crate::src::profiler::heap_snapshot_generator::HeapGraphEdge;
use crate::test_::unittests::copies::lib::__memory::allocator::{
    allocator_FrameStateDescriptor_ptr, allocator_FuzzTest, allocator_Input, allocator_Instruction_ptr,
    allocator_State_ptr, allocator_Thread, allocator_WalkState_Frag, allocator_WalkState_Info_ptr,
    allocator_WalkState_Regexp_ptr, allocator_WalkState_bool, allocator_WalkState_i32,
};
use crate::test_::unittests::copies::lib::__memory::allocator_destructor::{
    __allocator_destructor_0651, __allocator_destructor_56ff, __allocator_destructor_5ca7, __allocator_destructor_621d,
    __allocator_destructor_a478, __allocator_destructor_aeb4, __allocator_destructor_allocator_FuzzTest,
    __allocator_destructor_allocator_Input, __allocator_destructor_allocator_Instruction_ptr,
    __allocator_destructor_allocator_State_ptr, __allocator_destructor_allocator_Thread,
    __allocator_destructor_allocator_WalkState_Frag, __allocator_destructor_allocator_WalkState_Info_ptr,
    __allocator_destructor_allocator_WalkState_Regexp_ptr, __allocator_destructor_allocator_WalkState_bool,
    __allocator_destructor_allocator_WalkState_i32, __allocator_destructor_cf25,
};
use crate::test_::unittests::copies::lib::__memory::allocator_traits::{
    allocator_traits_4450, allocator_traits_5345, allocator_traits_aade, allocator_traits_allocator_FuzzTest,
    allocator_traits_allocator_Input, allocator_traits_allocator_Instruction_ptr, allocator_traits_allocator_State_ptr,
    allocator_traits_allocator_Thread, allocator_traits_allocator_WalkState_Frag,
    allocator_traits_allocator_WalkState_Info_ptr, allocator_traits_allocator_WalkState_Regexp_ptr,
    allocator_traits_allocator_WalkState_bool, allocator_traits_allocator_WalkState_i32, allocator_traits_bf4c,
    allocator_traits_c2ff, allocator_traits_cd1c, allocator_traits_e613,
};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_1a6d_81a6d, unique_ptr_1184, unique_ptr_1d6b, unique_ptr_207a, unique_ptr_5693, unique_ptr_6e43,
    unique_ptr_73e7, unique_ptr_FuzzTest_ptr_3d07, unique_ptr_Input_ptr_50e6, unique_ptr_SnapshotData_ptr_53c1,
    unique_ptr_SnapshotData_ptr_8e8b, unique_ptr_SnapshotData_ptr_cb3c, unique_ptr_State_ptr_ptr_4ba7,
    unique_ptr_Thread_ptr_7434, unique_ptr_b8e6, unique_ptr_cfb0, unique_ptr_d776,
};
use crate::test_::unittests::copies::lib::__split_buffer::{
    __split_buffer_0eb8, __split_buffer_30b5, __split_buffer_365d, __split_buffer_5282, __split_buffer_9531,
    __split_buffer_9bdb, __split_buffer_9ecf, __split_buffer_FuzzTest_ptr_7525, __split_buffer_Input_ptr_0606,
    __split_buffer_SnapshotData_ptr_2d31, __split_buffer_SnapshotData_ptr_a65f, __split_buffer_SnapshotData_ptr_c39b,
    __split_buffer_State_ptr_ptr_ad53, __split_buffer_Thread_ptr_c500, __split_buffer_a5e9, __split_buffer_e804,
    __split_buffer_f77b, __split_buffer_pointer_layout_0d72, __split_buffer_pointer_layout_2344,
    __split_buffer_pointer_layout_3187, __split_buffer_pointer_layout_4cc0, __split_buffer_pointer_layout_7878,
    __split_buffer_pointer_layout_84e0, __split_buffer_pointer_layout_9c7c, __split_buffer_pointer_layout_a6c0,
    __split_buffer_pointer_layout_ae44, __split_buffer_pointer_layout_b24e, __split_buffer_pointer_layout_c7ef,
    __split_buffer_pointer_layout_cef7, __split_buffer_pointer_layout_daee, __split_buffer_pointer_layout_e188,
    __split_buffer_pointer_layout_f858, __split_buffer_pointer_layout_fbea, __split_buffer_pointer_layout_fc01,
};
use crate::test_::unittests::copies::src::compiler::turboshaft::snapshot_table::{
    SnapshotTableEntry_bool_KeyData, SnapshotTableEntry_i32_Data, SnapshotTableEntry_i32_NoKeyData,
    SnapshotTable_bool_KeyData_SnapshotData, SnapshotTable_i32_Data_SnapshotData, SnapshotTable_i32_SnapshotData,
};
use crate::test_::unittests::copies::src::zone::zone_allocator::{
    RecyclingZoneAllocator_SnapshotTableEntry_bool_KeyData, RecyclingZoneAllocator_SnapshotTableEntry_i32_Data,
    RecyclingZoneAllocator_SnapshotTableEntry_i32_Data_ptr, RecyclingZoneAllocator_SnapshotTableEntry_i32_NoKeyData,
    RecyclingZoneAllocator_d769, RecyclingZoneAllocator_ef76, internal_RecyclingZoneAllocator_SnapshotData_afc60,
    internal_RecyclingZoneAllocator_SnapshotData_c3ea9, internal_RecyclingZoneAllocator_SnapshotData_c6dd6,
    internal_RecyclingZoneAllocator_SnapshotData_ptr_2454d, internal_RecyclingZoneAllocator_SnapshotData_ptr_2a861,
    internal_RecyclingZoneAllocator_SnapshotData_ptr_bb3a5,
};
use crate::third_party::fuzztest::src::fuzztest::internal::registration::BasicTestInfo;
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::{FuzzTest, FuzzTestFuzzerImpl_Input};
use crate::third_party::re2::src::re2::dfa::DFA_State;
use crate::third_party::re2::src::re2::nfa::NFA_Thread;
use crate::third_party::re2::src::re2::walker::{
    WalkState_Frag, WalkState_Info_ptr, WalkState_Regexp_ptr, WalkState_bool, WalkState_i32,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_FuzzTest_8b07 {
    pub __m_iter_: *const *mut FuzzTest,
    pub __ptr_: *mut FuzzTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_Input_Input_ptr_e4fd {
    pub __m_iter_: *const *mut FuzzTestFuzzerImpl_Input,
    pub __ptr_: *mut FuzzTestFuzzerImpl_Input,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_State_ptr_231e {
    pub __m_iter_: *const *mut *mut DFA_State,
    pub __ptr_: *mut *mut DFA_State,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_Thread_b3fa {
    pub __m_iter_: *const *mut NFA_Thread,
    pub __ptr_: *mut NFA_Thread,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_WalkState_bool_74e8 {
    pub __m_iter_: *const *mut WalkState_bool,
    pub __ptr_: *mut WalkState_bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_WalkState_i32_20d0 {
    pub __m_iter_: *const *mut WalkState_i32,
    pub __ptr_: *mut WalkState_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_WalkState_Frag_bb85 {
    pub __m_iter_: *const *mut WalkState_Frag,
    pub __ptr_: *mut WalkState_Frag,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_07c5 {
    pub __m_iter_: *const *mut WalkState_Info_ptr,
    pub __ptr_: *mut WalkState_Info_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_12c9 {
    pub __m_iter_: *const *mut WalkState_Regexp_ptr,
    pub __ptr_: *mut WalkState_Regexp_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_HeapGraphEdge_df9b {
    pub __m_iter_: *const *mut HeapGraphEdge,
    pub __ptr_: *const HeapGraphEdge,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_f9e0 {
    pub __m_iter_: *const *mut *mut FrameStateDescriptor,
    pub __ptr_: *mut *mut FrameStateDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_Instruction_ptr_b783 {
    pub __m_iter_: *const *mut *mut Instruction,
    pub __ptr_: *mut *mut Instruction,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_SnapshotData_4107 {
    pub __m_iter_: *const *mut SnapshotTable_bool_KeyData_SnapshotData,
    pub __ptr_: *mut SnapshotTable_bool_KeyData_SnapshotData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_SnapshotData_0c08 {
    pub __m_iter_: *const *mut SnapshotTable_i32_Data_SnapshotData,
    pub __ptr_: *mut SnapshotTable_i32_Data_SnapshotData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_SnapshotData_2065 {
    pub __m_iter_: *const *mut SnapshotTable_i32_SnapshotData,
    pub __ptr_: *mut SnapshotTable_i32_SnapshotData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_24c3 {
    pub __m_iter_: *const *mut SnapshotTableEntry_bool_KeyData,
    pub __ptr_: *mut SnapshotTableEntry_bool_KeyData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_d856 {
    pub __m_iter_: *const *mut SnapshotTableEntry_i32_Data,
    pub __ptr_: *mut SnapshotTableEntry_i32_Data,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator_b4d5 {
    pub __m_iter_: *const *mut SnapshotTableEntry_i32_NoKeyData,
    pub __ptr_: *mut SnapshotTableEntry_i32_NoKeyData,
}

impl __deque_iterator_FuzzTest_8b07 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut FuzzTest { self.__ptr_ }
}

impl __deque_iterator_Input_Input_ptr_e4fd {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut FuzzTestFuzzerImpl_Input { self.__ptr_ }
}

impl __deque_iterator_State_ptr_231e {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut *mut DFA_State { self.__ptr_ }
}

impl __deque_iterator_Thread_b3fa {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut NFA_Thread { self.__ptr_ }
}

impl __deque_iterator_WalkState_bool_74e8 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut WalkState_bool { self.__ptr_ }
}

impl __deque_iterator_WalkState_i32_20d0 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut WalkState_i32 { self.__ptr_ }
}

impl __deque_iterator_WalkState_Frag_bb85 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut WalkState_Frag { self.__ptr_ }
}

impl __deque_iterator_07c5 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut WalkState_Info_ptr { self.__ptr_ }
}

impl __deque_iterator_12c9 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut WalkState_Regexp_ptr { self.__ptr_ }
}

impl __deque_iterator_HeapGraphEdge_df9b {
    #[inline]
    pub unsafe fn op_deref(self) -> *const HeapGraphEdge { self.__ptr_ }
}

impl __deque_iterator_f9e0 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut *mut FrameStateDescriptor { self.__ptr_ }
}

impl __deque_iterator_Instruction_ptr_b783 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut *mut Instruction { self.__ptr_ }
}

impl __deque_iterator_SnapshotData_4107 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut SnapshotTable_bool_KeyData_SnapshotData { self.__ptr_ }
}

impl __deque_iterator_SnapshotData_0c08 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut SnapshotTable_i32_Data_SnapshotData { self.__ptr_ }
}

impl __deque_iterator_SnapshotData_2065 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut SnapshotTable_i32_SnapshotData { self.__ptr_ }
}

impl __deque_iterator_24c3 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut SnapshotTableEntry_bool_KeyData { self.__ptr_ }
}

impl __deque_iterator_d856 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut SnapshotTableEntry_i32_Data { self.__ptr_ }
}

impl __deque_iterator_b4d5 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut SnapshotTableEntry_i32_NoKeyData { self.__ptr_ }
}

impl __deque_iterator_FuzzTest_8b07 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*this).__ptr_.add(1);
        if rt::ptr_diff((*this).__ptr_, *(*this).__m_iter_) == 4 {
            (*this).__m_iter_ = (*this).__m_iter_.add(1);
            (*this).__ptr_ = *(*this).__m_iter_;
        }
        this
    }
}

impl __deque_iterator_Input_Input_ptr_e4fd {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*this).__ptr_.add(1);
        if rt::ptr_diff((*this).__ptr_, *(*this).__m_iter_) == 12 {
            (*this).__m_iter_ = (*this).__m_iter_.add(1);
            (*this).__ptr_ = *(*this).__m_iter_;
        }
        this
    }
}

impl __deque_iterator_Thread_b3fa {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*this).__ptr_.add(1);
        if rt::ptr_diff((*this).__ptr_, *(*this).__m_iter_) == 32 {
            (*this).__m_iter_ = (*this).__m_iter_.add(1);
            (*this).__ptr_ = *(*this).__m_iter_;
        }
        this
    }
}

impl __deque_iterator_HeapGraphEdge_df9b {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = (*this).__ptr_.add(1);
        if rt::ptr_diff((*this).__ptr_, *(*this).__m_iter_) == 21 {
            (*this).__m_iter_ = (*this).__m_iter_.add(1);
            (*this).__ptr_ = *(*this).__m_iter_;
        }
        this
    }
}

impl __deque_iterator_FuzzTest_8b07 {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        if (*this).__ptr_ == *(*this).__m_iter_ {
            (*this).__m_iter_ = (*this).__m_iter_.sub(1);
            (*this).__ptr_ = (*(*this).__m_iter_).add(4);
        }
        (*this).__ptr_ = (*this).__ptr_.sub(1);
        this
    }
}

impl __deque_iterator_Thread_b3fa {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        if (*this).__ptr_ == *(*this).__m_iter_ {
            (*this).__m_iter_ = (*this).__m_iter_.sub(1);
            (*this).__ptr_ = (*(*this).__m_iter_).add(32);
        }
        (*this).__ptr_ = (*this).__ptr_.sub(1);
        this
    }
}

impl __deque_iterator_SnapshotData_4107 {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        if (*this).__ptr_ == *(*this).__m_iter_ {
            (*this).__m_iter_ = (*this).__m_iter_.sub(1);
            (*this).__ptr_ = (*(*this).__m_iter_).add(16);
        }
        (*this).__ptr_ = (*this).__ptr_.sub(1);
        this
    }
}

impl __deque_iterator_SnapshotData_0c08 {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        if (*this).__ptr_ == *(*this).__m_iter_ {
            (*this).__m_iter_ = (*this).__m_iter_.sub(1);
            (*this).__ptr_ = (*(*this).__m_iter_).add(16);
        }
        (*this).__ptr_ = (*this).__ptr_.sub(1);
        this
    }
}

impl __deque_iterator_SnapshotData_2065 {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        if (*this).__ptr_ == *(*this).__m_iter_ {
            (*this).__m_iter_ = (*this).__m_iter_.sub(1);
            (*this).__ptr_ = (*(*this).__m_iter_).add(16);
        }
        (*this).__ptr_ = (*this).__ptr_.sub(1);
        this
    }
}

impl __deque_iterator_24c3 {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        if (*this).__ptr_ == *(*this).__m_iter_ {
            (*this).__m_iter_ = (*this).__m_iter_.sub(1);
            (*this).__ptr_ = (*(*this).__m_iter_).add(32);
        }
        (*this).__ptr_ = (*this).__ptr_.sub(1);
        this
    }
}

impl __deque_iterator_d856 {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        if (*this).__ptr_ == *(*this).__m_iter_ {
            (*this).__m_iter_ = (*this).__m_iter_.sub(1);
            (*this).__ptr_ = (*(*this).__m_iter_).add(32);
        }
        (*this).__ptr_ = (*this).__ptr_.sub(1);
        this
    }
}

impl __deque_iterator_b4d5 {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        if (*this).__ptr_ == *(*this).__m_iter_ {
            (*this).__m_iter_ = (*this).__m_iter_.sub(1);
            (*this).__ptr_ = (*(*this).__m_iter_).add(42);
        }
        (*this).__ptr_ = (*this).__ptr_.sub(1);
        this
    }
}

#[inline]
pub unsafe fn op_sub(__x: __deque_iterator_i32_i32_ptr_4e4a, __y: __deque_iterator_i32_i32_ptr_4e4a) -> isize {
    if !op_eq___deque_iterator_i32_i32_ptr_4e4a_ref(__x, __y) {
        return rt::ptr_diff(__x.__m_iter_, __y.__m_iter_)
            .wrapping_mul(128)
            .wrapping_add(rt::ptr_diff(__x.__ptr_, *__x.__m_iter_))
            .wrapping_sub(rt::ptr_diff(__y.__ptr_, *__y.__m_iter_));
    }
    0
}

#[inline]
pub unsafe fn op_eq___deque_iterator_HeapGraphEdge_df9b_ref(
    __x: __deque_iterator_HeapGraphEdge_df9b,
    __y: __deque_iterator_HeapGraphEdge_df9b,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___deque_iterator_FuzzTest_8b07_ref(
    __x: __deque_iterator_FuzzTest_8b07,
    __y: __deque_iterator_FuzzTest_8b07,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___deque_iterator_Input_Input_ptr_e4fd_ref(
    __x: __deque_iterator_Input_Input_ptr_e4fd,
    __y: __deque_iterator_Input_Input_ptr_e4fd,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq(__x: __deque_iterator_Thread_b3fa, __y: __deque_iterator_Thread_b3fa) -> bool {
    __x.__ptr_ == __y.__ptr_
}

impl __deque_iterator_FuzzTest_8b07 {
    #[inline]
    pub unsafe fn new(__m: *const *mut FuzzTest, __p: *mut FuzzTest) -> Self { Self { __m_iter_: __m, __ptr_: __p } }
}

impl __deque_iterator_Input_Input_ptr_e4fd {
    #[inline]
    pub unsafe fn new(__m: *const *mut FuzzTestFuzzerImpl_Input, __p: *mut FuzzTestFuzzerImpl_Input) -> Self {
        Self { __m_iter_: __m, __ptr_: __p }
    }
}

impl __deque_iterator_State_ptr_231e {
    #[inline]
    pub unsafe fn new(__m: *const *mut *mut DFA_State, __p: *mut *mut DFA_State) -> Self {
        Self { __m_iter_: __m, __ptr_: __p }
    }
}

impl __deque_iterator_Thread_b3fa {
    #[inline]
    pub unsafe fn new(__m: *const *mut NFA_Thread, __p: *mut NFA_Thread) -> Self {
        Self { __m_iter_: __m, __ptr_: __p }
    }
}

impl __deque_iterator_WalkState_bool_74e8 {
    #[inline]
    pub unsafe fn new(__m: *const *mut WalkState_bool, __p: *mut WalkState_bool) -> Self {
        Self { __m_iter_: __m, __ptr_: __p }
    }
}

impl __deque_iterator_WalkState_i32_20d0 {
    #[inline]
    pub unsafe fn new(__m: *const *mut WalkState_i32, __p: *mut WalkState_i32) -> Self {
        Self { __m_iter_: __m, __ptr_: __p }
    }
}

impl __deque_iterator_WalkState_Frag_bb85 {
    #[inline]
    pub unsafe fn new(__m: *const *mut WalkState_Frag, __p: *mut WalkState_Frag) -> Self {
        Self { __m_iter_: __m, __ptr_: __p }
    }
}

impl __deque_iterator_07c5 {
    #[inline]
    pub unsafe fn new(__m: *const *mut WalkState_Info_ptr, __p: *mut WalkState_Info_ptr) -> Self {
        Self { __m_iter_: __m, __ptr_: __p }
    }
}

impl __deque_iterator_12c9 {
    #[inline]
    pub unsafe fn new(__m: *const *mut WalkState_Regexp_ptr, __p: *mut WalkState_Regexp_ptr) -> Self {
        Self { __m_iter_: __m, __ptr_: __p }
    }
}

impl __deque_iterator_HeapGraphEdge_df9b {
    #[inline]
    pub unsafe fn new(__m: *const *mut HeapGraphEdge, __p: *const HeapGraphEdge) -> Self {
        Self { __m_iter_: __m, __ptr_: __p }
    }
}

impl __deque_iterator_f9e0 {
    #[inline]
    pub unsafe fn new(__m: *const *mut *mut FrameStateDescriptor, __p: *mut *mut FrameStateDescriptor) -> Self {
        Self { __m_iter_: __m, __ptr_: __p }
    }
}

impl __deque_iterator_Instruction_ptr_b783 {
    #[inline]
    pub unsafe fn new(__m: *const *mut *mut Instruction, __p: *mut *mut Instruction) -> Self {
        Self { __m_iter_: __m, __ptr_: __p }
    }
}

impl __deque_iterator_SnapshotData_4107 {
    #[inline]
    pub unsafe fn new(
        __m: *const *mut SnapshotTable_bool_KeyData_SnapshotData,
        __p: *mut SnapshotTable_bool_KeyData_SnapshotData,
    ) -> Self {
        Self { __m_iter_: __m, __ptr_: __p }
    }
}

impl __deque_iterator_SnapshotData_0c08 {
    #[inline]
    pub unsafe fn new(
        __m: *const *mut SnapshotTable_i32_Data_SnapshotData,
        __p: *mut SnapshotTable_i32_Data_SnapshotData,
    ) -> Self {
        Self { __m_iter_: __m, __ptr_: __p }
    }
}

impl __deque_iterator_SnapshotData_2065 {
    #[inline]
    pub unsafe fn new(
        __m: *const *mut SnapshotTable_i32_SnapshotData,
        __p: *mut SnapshotTable_i32_SnapshotData,
    ) -> Self {
        Self { __m_iter_: __m, __ptr_: __p }
    }
}

impl __deque_iterator_24c3 {
    #[inline]
    pub unsafe fn new(
        __m: *const *mut SnapshotTableEntry_bool_KeyData,
        __p: *mut SnapshotTableEntry_bool_KeyData,
    ) -> Self {
        Self { __m_iter_: __m, __ptr_: __p }
    }
}

impl __deque_iterator_d856 {
    #[inline]
    pub unsafe fn new(__m: *const *mut SnapshotTableEntry_i32_Data, __p: *mut SnapshotTableEntry_i32_Data) -> Self {
        Self { __m_iter_: __m, __ptr_: __p }
    }
}

impl __deque_iterator_b4d5 {
    #[inline]
    pub unsafe fn new(
        __m: *const *mut SnapshotTableEntry_i32_NoKeyData,
        __p: *mut SnapshotTableEntry_i32_NoKeyData,
    ) -> Self {
        Self { __m_iter_: __m, __ptr_: __p }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_FuzzTest {
    pub __map_: __split_buffer_FuzzTest_ptr_7525,
    pub __start_: usize,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_Input {
    pub __map_: __split_buffer_Input_ptr_0606,
    pub __start_: usize,
    pub __size_: usize,
}

impl rt::Destroy for deque_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut deque_i32) { deque_i32::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_State_ptr {
    pub __map_: __split_buffer_State_ptr_ptr_ad53,
    pub __start_: usize,
    pub __size_: usize,
}

impl rt::Destroy for deque_State_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut deque_State_ptr) { deque_State_ptr::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_Thread {
    pub __map_: __split_buffer_Thread_ptr_c500,
    pub __start_: usize,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_WalkState_bool {
    pub __map_: __split_buffer_a5e9,
    pub __start_: usize,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_WalkState_i32 {
    pub __map_: __split_buffer_f77b,
    pub __start_: usize,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_WalkState_Frag {
    pub __map_: __split_buffer_5282,
    pub __start_: usize,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_WalkState_Info_ptr {
    pub __map_: __split_buffer_9531,
    pub __start_: usize,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_WalkState_Regexp_ptr {
    pub __map_: __split_buffer_9ecf,
    pub __start_: usize,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_FrameStateDescriptor_ptr {
    pub __map_: __split_buffer_e804,
    pub __start_: usize,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_Instruction_ptr {
    pub __map_: __split_buffer_30b5,
    pub __start_: usize,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_SnapshotData_8e98 {
    pub __map_: __split_buffer_SnapshotData_ptr_2d31,
    pub __start_: usize,
    pub __size_: usize,
    pub __alloc_: internal_RecyclingZoneAllocator_SnapshotData_afc60,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_SnapshotData_5e71 {
    pub __map_: __split_buffer_SnapshotData_ptr_a65f,
    pub __start_: usize,
    pub __size_: usize,
    pub __alloc_: internal_RecyclingZoneAllocator_SnapshotData_c6dd6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_SnapshotData_c5c1 {
    pub __map_: __split_buffer_SnapshotData_ptr_c39b,
    pub __start_: usize,
    pub __size_: usize,
    pub __alloc_: internal_RecyclingZoneAllocator_SnapshotData_c3ea9,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_64c9 {
    pub __map_: __split_buffer_0eb8,
    pub __start_: usize,
    pub __size_: usize,
    pub __alloc_: RecyclingZoneAllocator_SnapshotTableEntry_bool_KeyData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_fa0c {
    pub __map_: __split_buffer_365d,
    pub __start_: usize,
    pub __size_: usize,
    pub __alloc_: RecyclingZoneAllocator_SnapshotTableEntry_i32_Data,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque_54c6 {
    pub __map_: __split_buffer_9bdb,
    pub __start_: usize,
    pub __size_: usize,
    pub __alloc_: RecyclingZoneAllocator_SnapshotTableEntry_i32_NoKeyData,
}

impl deque_FuzzTest {
    #[inline]
    pub unsafe fn new() -> Self { Self { __map_: __split_buffer_FuzzTest_ptr_7525::new(), __start_: 0, __size_: 0 } }
}

impl deque_Input {
    #[inline]
    pub unsafe fn new() -> Self { Self { __map_: __split_buffer_Input_ptr_0606::new(), __start_: 0, __size_: 0 } }
}

impl deque_State_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __map_: __split_buffer_State_ptr_ptr_ad53::new(), __start_: 0, __size_: 0 } }
}

impl deque_Thread {
    #[inline]
    pub unsafe fn new() -> Self { Self { __map_: __split_buffer_Thread_ptr_c500::new(), __start_: 0, __size_: 0 } }
}

impl deque_WalkState_bool {
    #[inline]
    pub unsafe fn new() -> Self { Self { __map_: __split_buffer_a5e9::new(), __start_: 0, __size_: 0 } }
}

impl deque_WalkState_i32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __map_: __split_buffer_f77b::new(), __start_: 0, __size_: 0 } }
}

impl deque_WalkState_Frag {
    #[inline]
    pub unsafe fn new() -> Self { Self { __map_: __split_buffer_5282::new(), __start_: 0, __size_: 0 } }
}

impl deque_WalkState_Info_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __map_: __split_buffer_9531::new(), __start_: 0, __size_: 0 } }
}

impl deque_WalkState_Regexp_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __map_: __split_buffer_9ecf::new(), __start_: 0, __size_: 0 } }
}

impl deque_FrameStateDescriptor_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __map_: __split_buffer_e804::new(), __start_: 0, __size_: 0 } }
}

impl deque_Instruction_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __map_: __split_buffer_30b5::new(), __start_: 0, __size_: 0 } }
}

impl deque_Input {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_cef7::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_cef7::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_allocator_Input::deallocate(Self::__alloc(this), *i, 12);
            i = i.add(1);
        }
        __split_buffer_Input_ptr_0606::dtor(&raw mut (*this).__map_);
    }
}

impl deque_State_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_2344::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_2344::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_allocator_State_ptr::deallocate(Self::__alloc(this), *i, 64);
            i = i.add(1);
        }
        __split_buffer_State_ptr_ptr_ad53::dtor(&raw mut (*this).__map_);
    }
}

impl deque_Thread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_f858::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_f858::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_allocator_Thread::deallocate(Self::__alloc(this), *i, 32);
            i = i.add(1);
        }
        __split_buffer_Thread_ptr_c500::dtor(&raw mut (*this).__map_);
    }
}

impl deque_WalkState_bool {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_e188::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_e188::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_allocator_WalkState_bool::deallocate(Self::__alloc(this), *i, 21);
            i = i.add(1);
        }
        __split_buffer_a5e9::dtor(&raw mut (*this).__map_);
    }
}

impl deque_WalkState_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_3187::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_3187::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_allocator_WalkState_i32::deallocate(Self::__alloc(this), *i, 16);
            i = i.add(1);
        }
        __split_buffer_f77b::dtor(&raw mut (*this).__map_);
    }
}

impl deque_WalkState_Frag {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_7878::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_7878::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_allocator_WalkState_Frag::deallocate(Self::__alloc(this), *i, 7);
            i = i.add(1);
        }
        __split_buffer_5282::dtor(&raw mut (*this).__map_);
    }
}

impl deque_WalkState_Info_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_84e0::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_84e0::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_allocator_WalkState_Info_ptr::deallocate(Self::__alloc(this), *i, 10);
            i = i.add(1);
        }
        __split_buffer_9531::dtor(&raw mut (*this).__map_);
    }
}

impl deque_WalkState_Regexp_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_ae44::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_ae44::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_allocator_WalkState_Regexp_ptr::deallocate(Self::__alloc(this), *i, 10);
            i = i.add(1);
        }
        __split_buffer_9ecf::dtor(&raw mut (*this).__map_);
    }
}

impl deque_FrameStateDescriptor_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_fbea::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_fbea::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_aade::deallocate(Self::__alloc(this), *i, 64);
            i = i.add(1);
        }
        __split_buffer_e804::dtor(&raw mut (*this).__map_);
    }
}

impl deque_Instruction_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_c7ef::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_c7ef::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_allocator_Instruction_ptr::deallocate(Self::__alloc(this), *i, 64);
            i = i.add(1);
        }
        __split_buffer_30b5::dtor(&raw mut (*this).__map_);
    }
}

impl deque_SnapshotData_8e98 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_b24e::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_b24e::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_cd1c::deallocate(Self::__alloc(this), *i, 16);
            i = i.add(1);
        }
        __split_buffer_SnapshotData_ptr_2d31::dtor(&raw mut (*this).__map_);
    }
}

impl deque_SnapshotData_5e71 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_daee::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_daee::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_c2ff::deallocate(Self::__alloc(this), *i, 16);
            i = i.add(1);
        }
        __split_buffer_SnapshotData_ptr_a65f::dtor(&raw mut (*this).__map_);
    }
}

impl deque_SnapshotData_c5c1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_a6c0::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_a6c0::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_4450::deallocate(Self::__alloc(this), *i, 16);
            i = i.add(1);
        }
        __split_buffer_SnapshotData_ptr_c39b::dtor(&raw mut (*this).__map_);
    }
}

impl deque_64c9 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_0d72::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_0d72::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_e613::deallocate(Self::__alloc(this), *i, 32);
            i = i.add(1);
        }
        __split_buffer_0eb8::dtor(&raw mut (*this).__map_);
    }
}

impl deque_fa0c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_9c7c::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_9c7c::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_bf4c::deallocate(Self::__alloc(this), *i, 32);
            i = i.add(1);
        }
        __split_buffer_365d::dtor(&raw mut (*this).__map_);
    }
}

impl deque_54c6 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        let mut i = __split_buffer_pointer_layout_4cc0::begin(&raw mut (*this).__map_.base);
        let e = __split_buffer_pointer_layout_4cc0::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_5345::deallocate(Self::__alloc(this), *i, 42);
            i = i.add(1);
        }
        __split_buffer_9bdb::dtor(&raw mut (*this).__map_);
    }
}

impl deque_SnapshotData_8e98 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: internal_RecyclingZoneAllocator_SnapshotData_afc60) {
        (*this).__map_ = __split_buffer_SnapshotData_ptr_2d31::new(
            internal_RecyclingZoneAllocator_SnapshotData_ptr_2a861::new_SnapshotData(__a),
        );
        (*this).__start_ = 0;
        (*this).__size_ = 0;
        (*this).__alloc_ = __a;
    }
}

impl deque_SnapshotData_5e71 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: internal_RecyclingZoneAllocator_SnapshotData_c6dd6) {
        (*this).__map_ = __split_buffer_SnapshotData_ptr_a65f::new(
            internal_RecyclingZoneAllocator_SnapshotData_ptr_bb3a5::new_SnapshotData(__a),
        );
        (*this).__start_ = 0;
        (*this).__size_ = 0;
        (*this).__alloc_ = __a;
    }
}

impl deque_SnapshotData_c5c1 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: internal_RecyclingZoneAllocator_SnapshotData_c3ea9) {
        (*this).__map_ = __split_buffer_SnapshotData_ptr_c39b::new(
            internal_RecyclingZoneAllocator_SnapshotData_ptr_2454d::new_SnapshotData(__a),
        );
        (*this).__start_ = 0;
        (*this).__size_ = 0;
        (*this).__alloc_ = __a;
    }
}

impl deque_64c9 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: RecyclingZoneAllocator_SnapshotTableEntry_bool_KeyData) {
        (*this).__map_ =
            __split_buffer_0eb8::new(RecyclingZoneAllocator_d769::new_SnapshotTableEntry_bool_KeyData(__a));
        (*this).__start_ = 0;
        (*this).__size_ = 0;
        (*this).__alloc_ = __a;
    }
}

impl deque_fa0c {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: RecyclingZoneAllocator_SnapshotTableEntry_i32_Data) {
        (*this).__map_ = __split_buffer_365d::new(
            RecyclingZoneAllocator_SnapshotTableEntry_i32_Data_ptr::new_SnapshotTableEntry_i32_Data(__a),
        );
        (*this).__start_ = 0;
        (*this).__size_ = 0;
        (*this).__alloc_ = __a;
    }
}

impl deque_54c6 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: RecyclingZoneAllocator_SnapshotTableEntry_i32_NoKeyData) {
        (*this).__map_ =
            __split_buffer_9bdb::new(RecyclingZoneAllocator_ef76::new_SnapshotTableEntry_i32_NoKeyData(__a));
        (*this).__start_ = 0;
        (*this).__size_ = 0;
        (*this).__alloc_ = __a;
    }
}

impl deque_FuzzTest {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_FuzzTest { this as *mut allocator_FuzzTest }
}

impl deque_Input {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_Input { this as *mut allocator_Input }
}

impl deque_State_ptr {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_State_ptr { this as *mut allocator_State_ptr }
}

impl deque_Thread {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_Thread { this as *mut allocator_Thread }
}

impl deque_WalkState_bool {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_WalkState_bool { this as *mut allocator_WalkState_bool }
}

impl deque_WalkState_i32 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_WalkState_i32 { this as *mut allocator_WalkState_i32 }
}

impl deque_WalkState_Frag {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_WalkState_Frag { this as *mut allocator_WalkState_Frag }
}

impl deque_WalkState_Info_ptr {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_WalkState_Info_ptr {
        this as *mut allocator_WalkState_Info_ptr
    }
}

impl deque_WalkState_Regexp_ptr {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_WalkState_Regexp_ptr {
        this as *mut allocator_WalkState_Regexp_ptr
    }
}

impl deque_FrameStateDescriptor_ptr {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_FrameStateDescriptor_ptr {
        this as *mut allocator_FrameStateDescriptor_ptr
    }
}

impl deque_Instruction_ptr {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_Instruction_ptr { this as *mut allocator_Instruction_ptr }
}

impl deque_SnapshotData_8e98 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut internal_RecyclingZoneAllocator_SnapshotData_afc60 {
        &raw mut (*this).__alloc_
    }
}

impl deque_SnapshotData_5e71 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut internal_RecyclingZoneAllocator_SnapshotData_c6dd6 {
        &raw mut (*this).__alloc_
    }
}

impl deque_SnapshotData_c5c1 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut internal_RecyclingZoneAllocator_SnapshotData_c3ea9 {
        &raw mut (*this).__alloc_
    }
}

impl deque_64c9 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut RecyclingZoneAllocator_SnapshotTableEntry_bool_KeyData {
        &raw mut (*this).__alloc_
    }
}

impl deque_fa0c {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut RecyclingZoneAllocator_SnapshotTableEntry_i32_Data {
        &raw mut (*this).__alloc_
    }
}

impl deque_54c6 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut RecyclingZoneAllocator_SnapshotTableEntry_i32_NoKeyData {
        &raw mut (*this).__alloc_
    }
}

impl deque_FuzzTest {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __deque_iterator_FuzzTest_8b07 {
        let mp: *mut *mut FuzzTest =
            __split_buffer_pointer_layout_fc01::begin(&raw mut (*this).__map_.base).add((*this).__start_ / 4);
        __deque_iterator_FuzzTest_8b07::new(
            mp,
            if __split_buffer_pointer_layout_fc01::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<FuzzTest>()
            } else {
                (*mp).add((*this).__start_ % 4)
            },
        )
    }
}

impl deque_Input {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __deque_iterator_Input_Input_ptr_e4fd {
        let mp: *mut *mut FuzzTestFuzzerImpl_Input =
            __split_buffer_pointer_layout_cef7::begin(&raw mut (*this).__map_.base).add((*this).__start_ / 12);
        __deque_iterator_Input_Input_ptr_e4fd::new(
            mp,
            if __split_buffer_pointer_layout_cef7::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<FuzzTestFuzzerImpl_Input>()
            } else {
                (*mp).add((*this).__start_ % 12)
            },
        )
    }
}

impl deque_Thread {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __deque_iterator_Thread_b3fa {
        let mp: *mut *mut NFA_Thread =
            __split_buffer_pointer_layout_f858::begin(&raw mut (*this).__map_.base).add((*this).__start_ / 32);
        __deque_iterator_Thread_b3fa::new(
            mp,
            if __split_buffer_pointer_layout_f858::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<NFA_Thread>()
            } else {
                (*mp).add((*this).__start_ % 32)
            },
        )
    }
}

impl deque_HeapGraphEdge {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __deque_iterator_HeapGraphEdge_df9b {
        let mp: *const *mut HeapGraphEdge =
            __split_buffer_pointer_layout_24ef::begin_const(&raw const (*this).__map_.base).add((*this).__start_ / 21);
        __deque_iterator_HeapGraphEdge_df9b::new(
            mp,
            if __split_buffer_pointer_layout_24ef::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<HeapGraphEdge>()
            } else {
                (*mp).add((*this).__start_ % 21)
            },
        )
    }
}

impl deque_FuzzTest {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_FuzzTest_8b07 {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut FuzzTest = __split_buffer_pointer_layout_fc01::begin(&raw mut (*this).__map_.base).add(p / 4);
        __deque_iterator_FuzzTest_8b07::new(
            mp,
            if __split_buffer_pointer_layout_fc01::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<FuzzTest>()
            } else {
                (*mp).add(p % 4)
            },
        )
    }
}

impl deque_Input {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_Input_Input_ptr_e4fd {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut FuzzTestFuzzerImpl_Input =
            __split_buffer_pointer_layout_cef7::begin(&raw mut (*this).__map_.base).add(p / 12);
        __deque_iterator_Input_Input_ptr_e4fd::new(
            mp,
            if __split_buffer_pointer_layout_cef7::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<FuzzTestFuzzerImpl_Input>()
            } else {
                (*mp).add(p % 12)
            },
        )
    }
}

impl deque_State_ptr {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_State_ptr_231e {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut *mut DFA_State =
            __split_buffer_pointer_layout_2344::begin(&raw mut (*this).__map_.base).add(p / 64);
        __deque_iterator_State_ptr_231e::new(
            mp,
            if __split_buffer_pointer_layout_2344::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<*mut DFA_State>()
            } else {
                (*mp).add(p % 64)
            },
        )
    }
}

impl deque_Thread {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_Thread_b3fa {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut NFA_Thread =
            __split_buffer_pointer_layout_f858::begin(&raw mut (*this).__map_.base).add(p / 32);
        __deque_iterator_Thread_b3fa::new(
            mp,
            if __split_buffer_pointer_layout_f858::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<NFA_Thread>()
            } else {
                (*mp).add(p % 32)
            },
        )
    }
}

impl deque_WalkState_bool {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_WalkState_bool_74e8 {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut WalkState_bool =
            __split_buffer_pointer_layout_e188::begin(&raw mut (*this).__map_.base).add(p / 21);
        __deque_iterator_WalkState_bool_74e8::new(
            mp,
            if __split_buffer_pointer_layout_e188::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<WalkState_bool>()
            } else {
                (*mp).add(p % 21)
            },
        )
    }
}

impl deque_WalkState_i32 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_WalkState_i32_20d0 {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut WalkState_i32 =
            __split_buffer_pointer_layout_3187::begin(&raw mut (*this).__map_.base).add(p / 16);
        __deque_iterator_WalkState_i32_20d0::new(
            mp,
            if __split_buffer_pointer_layout_3187::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<WalkState_i32>()
            } else {
                (*mp).add(p % 16)
            },
        )
    }
}

impl deque_WalkState_Frag {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_WalkState_Frag_bb85 {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut WalkState_Frag =
            __split_buffer_pointer_layout_7878::begin(&raw mut (*this).__map_.base).add(p / 7);
        __deque_iterator_WalkState_Frag_bb85::new(
            mp,
            if __split_buffer_pointer_layout_7878::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<WalkState_Frag>()
            } else {
                (*mp).add(p % 7)
            },
        )
    }
}

impl deque_WalkState_Info_ptr {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_07c5 {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut WalkState_Info_ptr =
            __split_buffer_pointer_layout_84e0::begin(&raw mut (*this).__map_.base).add(p / 10);
        __deque_iterator_07c5::new(
            mp,
            if __split_buffer_pointer_layout_84e0::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<WalkState_Info_ptr>()
            } else {
                (*mp).add(p % 10)
            },
        )
    }
}

impl deque_WalkState_Regexp_ptr {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_12c9 {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut WalkState_Regexp_ptr =
            __split_buffer_pointer_layout_ae44::begin(&raw mut (*this).__map_.base).add(p / 10);
        __deque_iterator_12c9::new(
            mp,
            if __split_buffer_pointer_layout_ae44::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<WalkState_Regexp_ptr>()
            } else {
                (*mp).add(p % 10)
            },
        )
    }
}

impl deque_FrameStateDescriptor_ptr {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_f9e0 {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut *mut FrameStateDescriptor =
            __split_buffer_pointer_layout_fbea::begin(&raw mut (*this).__map_.base).add(p / 64);
        __deque_iterator_f9e0::new(
            mp,
            if __split_buffer_pointer_layout_fbea::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<*mut FrameStateDescriptor>()
            } else {
                (*mp).add(p % 64)
            },
        )
    }
}

impl deque_Instruction_ptr {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_Instruction_ptr_b783 {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut *mut Instruction =
            __split_buffer_pointer_layout_c7ef::begin(&raw mut (*this).__map_.base).add(p / 64);
        __deque_iterator_Instruction_ptr_b783::new(
            mp,
            if __split_buffer_pointer_layout_c7ef::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<*mut Instruction>()
            } else {
                (*mp).add(p % 64)
            },
        )
    }
}

impl deque_SnapshotData_8e98 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_SnapshotData_4107 {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut SnapshotTable_bool_KeyData_SnapshotData =
            __split_buffer_pointer_layout_b24e::begin(&raw mut (*this).__map_.base).add(p / 16);
        __deque_iterator_SnapshotData_4107::new(
            mp,
            if __split_buffer_pointer_layout_b24e::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<SnapshotTable_bool_KeyData_SnapshotData>()
            } else {
                (*mp).add(p % 16)
            },
        )
    }
}

impl deque_SnapshotData_5e71 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_SnapshotData_0c08 {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut SnapshotTable_i32_Data_SnapshotData =
            __split_buffer_pointer_layout_daee::begin(&raw mut (*this).__map_.base).add(p / 16);
        __deque_iterator_SnapshotData_0c08::new(
            mp,
            if __split_buffer_pointer_layout_daee::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<SnapshotTable_i32_Data_SnapshotData>()
            } else {
                (*mp).add(p % 16)
            },
        )
    }
}

impl deque_SnapshotData_c5c1 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_SnapshotData_2065 {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut SnapshotTable_i32_SnapshotData =
            __split_buffer_pointer_layout_a6c0::begin(&raw mut (*this).__map_.base).add(p / 16);
        __deque_iterator_SnapshotData_2065::new(
            mp,
            if __split_buffer_pointer_layout_a6c0::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<SnapshotTable_i32_SnapshotData>()
            } else {
                (*mp).add(p % 16)
            },
        )
    }
}

impl deque_64c9 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_24c3 {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut SnapshotTableEntry_bool_KeyData =
            __split_buffer_pointer_layout_0d72::begin(&raw mut (*this).__map_.base).add(p / 32);
        __deque_iterator_24c3::new(
            mp,
            if __split_buffer_pointer_layout_0d72::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<SnapshotTableEntry_bool_KeyData>()
            } else {
                (*mp).add(p % 32)
            },
        )
    }
}

impl deque_fa0c {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_d856 {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut SnapshotTableEntry_i32_Data =
            __split_buffer_pointer_layout_9c7c::begin(&raw mut (*this).__map_.base).add(p / 32);
        __deque_iterator_d856::new(
            mp,
            if __split_buffer_pointer_layout_9c7c::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<SnapshotTableEntry_i32_Data>()
            } else {
                (*mp).add(p % 32)
            },
        )
    }
}

impl deque_54c6 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __deque_iterator_b4d5 {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *mut *mut SnapshotTableEntry_i32_NoKeyData =
            __split_buffer_pointer_layout_4cc0::begin(&raw mut (*this).__map_.base).add(p / 42);
        __deque_iterator_b4d5::new(
            mp,
            if __split_buffer_pointer_layout_4cc0::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<SnapshotTableEntry_i32_NoKeyData>()
            } else {
                (*mp).add(p % 42)
            },
        )
    }
}

impl deque_HeapGraphEdge {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __deque_iterator_HeapGraphEdge_df9b {
        let p: usize = Self::size(this).wrapping_add((*this).__start_);
        let mp: *const *mut HeapGraphEdge =
            __split_buffer_pointer_layout_24ef::begin_const(&raw const (*this).__map_.base).add(p / 21);
        __deque_iterator_HeapGraphEdge_df9b::new(
            mp,
            if __split_buffer_pointer_layout_24ef::empty(&raw const (*this).__map_.base) {
                std::ptr::null_mut::<HeapGraphEdge>()
            } else {
                (*mp).add(p % 21)
            },
        )
    }
}

impl deque_FuzzTest {
    // capacity:
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque_Input {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque_State_ptr {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque_Thread {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque_WalkState_bool {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque_WalkState_i32 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque_WalkState_Frag {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque_WalkState_Info_ptr {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque_WalkState_Regexp_ptr {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque_FrameStateDescriptor_ptr {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque_Instruction_ptr {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque_SnapshotData_8e98 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque_SnapshotData_5e71 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque_SnapshotData_c5c1 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque_64c9 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque_fa0c {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque_54c6 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size_const(this) }
}

impl deque_FuzzTest {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_Input {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_State_ptr {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_Thread {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_WalkState_bool {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_WalkState_i32 {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_WalkState_Frag {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_WalkState_Info_ptr {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_WalkState_Regexp_ptr {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_FrameStateDescriptor_ptr {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_Instruction_ptr {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_SnapshotData_8e98 {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_SnapshotData_5e71 {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_SnapshotData_c5c1 {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_64c9 {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_fa0c {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_54c6 {
    #[inline]
    pub unsafe fn __size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl deque_FuzzTest {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_Input {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_State_ptr {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_Thread {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_WalkState_bool {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_WalkState_i32 {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_WalkState_Frag {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_WalkState_Info_ptr {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_WalkState_Regexp_ptr {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_FrameStateDescriptor_ptr {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_Instruction_ptr {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_SnapshotData_8e98 {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_SnapshotData_5e71 {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_SnapshotData_c5c1 {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_64c9 {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_fa0c {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_54c6 {
    #[inline]
    pub unsafe fn __size_const(this: *const Self) -> *const usize { &raw const (*this).__size_ }
}

impl deque_Input {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }
}

impl deque_State_ptr {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }
}

impl deque_Thread {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }
}

impl deque_WalkState_bool {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }
}

impl deque_WalkState_i32 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }
}

impl deque_WalkState_Frag {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }
}

impl deque_WalkState_Info_ptr {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }
}

impl deque_WalkState_Regexp_ptr {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }
}

impl deque_SnapshotData_8e98 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }
}

impl deque_SnapshotData_c5c1 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }
}

impl deque_FuzzTest {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_fc01::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_fc01::size(&raw const (*this).__map_.base).wrapping_mul(4).wrapping_sub(1)
        }
    }
}

impl deque_Input {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_cef7::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_cef7::size(&raw const (*this).__map_.base).wrapping_mul(12).wrapping_sub(1)
        }
    }
}

impl deque_State_ptr {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_2344::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_2344::size(&raw const (*this).__map_.base).wrapping_mul(64).wrapping_sub(1)
        }
    }
}

impl deque_Thread {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_f858::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_f858::size(&raw const (*this).__map_.base).wrapping_mul(32).wrapping_sub(1)
        }
    }
}

impl deque_WalkState_bool {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_e188::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_e188::size(&raw const (*this).__map_.base).wrapping_mul(21).wrapping_sub(1)
        }
    }
}

impl deque_WalkState_i32 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_3187::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_3187::size(&raw const (*this).__map_.base).wrapping_mul(16).wrapping_sub(1)
        }
    }
}

impl deque_WalkState_Frag {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_7878::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_7878::size(&raw const (*this).__map_.base).wrapping_mul(7).wrapping_sub(1)
        }
    }
}

impl deque_WalkState_Info_ptr {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_84e0::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_84e0::size(&raw const (*this).__map_.base).wrapping_mul(10).wrapping_sub(1)
        }
    }
}

impl deque_WalkState_Regexp_ptr {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_ae44::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_ae44::size(&raw const (*this).__map_.base).wrapping_mul(10).wrapping_sub(1)
        }
    }
}

impl deque_FrameStateDescriptor_ptr {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_fbea::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_fbea::size(&raw const (*this).__map_.base).wrapping_mul(64).wrapping_sub(1)
        }
    }
}

impl deque_Instruction_ptr {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_c7ef::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_c7ef::size(&raw const (*this).__map_.base).wrapping_mul(64).wrapping_sub(1)
        }
    }
}

impl deque_SnapshotData_8e98 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_b24e::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_b24e::size(&raw const (*this).__map_.base).wrapping_mul(16).wrapping_sub(1)
        }
    }
}

impl deque_SnapshotData_5e71 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_daee::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_daee::size(&raw const (*this).__map_.base).wrapping_mul(16).wrapping_sub(1)
        }
    }
}

impl deque_SnapshotData_c5c1 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_a6c0::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_a6c0::size(&raw const (*this).__map_.base).wrapping_mul(16).wrapping_sub(1)
        }
    }
}

impl deque_64c9 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_0d72::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_0d72::size(&raw const (*this).__map_.base).wrapping_mul(32).wrapping_sub(1)
        }
    }
}

impl deque_fa0c {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_9c7c::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_9c7c::size(&raw const (*this).__map_.base).wrapping_mul(32).wrapping_sub(1)
        }
    }
}

impl deque_54c6 {
    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize {
        if __split_buffer_pointer_layout_4cc0::size(&raw const (*this).__map_.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout_4cc0::size(&raw const (*this).__map_.base).wrapping_mul(42).wrapping_sub(1)
        }
    }
}

impl deque_FuzzTest {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_Input {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_State_ptr {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_Thread {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_WalkState_bool {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_WalkState_i32 {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_WalkState_Frag {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_WalkState_Info_ptr {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_WalkState_Regexp_ptr {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_FrameStateDescriptor_ptr {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_Instruction_ptr {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_SnapshotData_8e98 {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_SnapshotData_5e71 {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_SnapshotData_c5c1 {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_64c9 {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_fa0c {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_54c6 {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start_ }
}

impl deque_i32 {
    #[inline]
    pub unsafe fn __front_spare_blocks(this: *const Self) -> usize { Self::__front_spare(this) / 128 }
}

impl deque_State_ptr {
    #[inline]
    pub unsafe fn __front_spare_blocks(this: *const Self) -> usize { Self::__front_spare(this) / 64 }
}

impl deque_FuzzTest {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque_Input {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque_State_ptr {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque_Thread {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque_WalkState_bool {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque_WalkState_i32 {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque_WalkState_Frag {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque_WalkState_Info_ptr {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque_WalkState_Regexp_ptr {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque_FrameStateDescriptor_ptr {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque_Instruction_ptr {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque_SnapshotData_8e98 {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque_SnapshotData_5e71 {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque_SnapshotData_c5c1 {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque_64c9 {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque_fa0c {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque_54c6 {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        Self::__capacity(this).wrapping_sub((*this).__start_.wrapping_add(Self::size(this)))
    }
}

impl deque_WalkState_bool {
    #[inline]
    pub unsafe fn __back_spare_blocks(this: *const Self) -> usize { Self::__back_spare(this) / 21 }
}

impl deque_WalkState_i32 {
    #[inline]
    pub unsafe fn __back_spare_blocks(this: *const Self) -> usize { Self::__back_spare(this) / 16 }
}

impl deque_WalkState_Frag {
    #[inline]
    pub unsafe fn __back_spare_blocks(this: *const Self) -> usize { Self::__back_spare(this) / 7 }
}

impl deque_WalkState_Info_ptr {
    #[inline]
    pub unsafe fn __back_spare_blocks(this: *const Self) -> usize { Self::__back_spare(this) / 10 }
}

impl deque_WalkState_Regexp_ptr {
    #[inline]
    pub unsafe fn __back_spare_blocks(this: *const Self) -> usize { Self::__back_spare(this) / 10 }
}

impl deque_SnapshotData_8e98 {
    #[inline]
    pub unsafe fn __back_spare_blocks(this: *const Self) -> usize { Self::__back_spare(this) / 16 }
}

impl deque_SnapshotData_c5c1 {
    #[inline]
    pub unsafe fn __back_spare_blocks(this: *const Self) -> usize { Self::__back_spare(this) / 16 }
}

impl deque_i32 {
    #[inline]
    pub unsafe fn __maybe_remove_front_spare(this: *mut Self, __keep_one: bool) -> bool {
        if Self::__front_spare_blocks(this) >= 2 || (!__keep_one && Self::__front_spare_blocks(this) != 0) {
            allocator_traits_allocator_i32::deallocate(
                Self::__alloc(this),
                *__split_buffer_i32_ptr_8d4e::front(&raw mut (*this).__map_),
                128,
            );
            __split_buffer_i32_ptr_8d4e::pop_front(&raw mut (*this).__map_);
            (*this).__start_ = (*this).__start_.wrapping_sub(128);
            return true;
        }
        false
    }
}

impl deque_State_ptr {
    #[inline]
    pub unsafe fn __maybe_remove_front_spare(this: *mut Self, __keep_one: bool) -> bool {
        if Self::__front_spare_blocks(this) >= 2 || (!__keep_one && Self::__front_spare_blocks(this) != 0) {
            allocator_traits_allocator_State_ptr::deallocate(
                Self::__alloc(this),
                *__split_buffer_State_ptr_ptr_ad53::front(&raw mut (*this).__map_),
                64,
            );
            __split_buffer_State_ptr_ptr_ad53::pop_front(&raw mut (*this).__map_);
            (*this).__start_ = (*this).__start_.wrapping_sub(64);
            return true;
        }
        false
    }
}

impl deque_WalkState_bool {
    #[inline]
    pub unsafe fn __maybe_remove_back_spare(this: *mut Self, __keep_one: bool) -> bool {
        if Self::__back_spare_blocks(this) >= 2 || (!__keep_one && Self::__back_spare_blocks(this) != 0) {
            allocator_traits_allocator_WalkState_bool::deallocate(
                Self::__alloc(this),
                *__split_buffer_pointer_layout_e188::back(&raw mut (*this).__map_.base),
                21,
            );
            __split_buffer_a5e9::pop_back(&raw mut (*this).__map_);
            return true;
        }
        false
    }
}

impl deque_WalkState_i32 {
    #[inline]
    pub unsafe fn __maybe_remove_back_spare(this: *mut Self, __keep_one: bool) -> bool {
        if Self::__back_spare_blocks(this) >= 2 || (!__keep_one && Self::__back_spare_blocks(this) != 0) {
            allocator_traits_allocator_WalkState_i32::deallocate(
                Self::__alloc(this),
                *__split_buffer_pointer_layout_3187::back(&raw mut (*this).__map_.base),
                16,
            );
            __split_buffer_f77b::pop_back(&raw mut (*this).__map_);
            return true;
        }
        false
    }
}

impl deque_WalkState_Frag {
    #[inline]
    pub unsafe fn __maybe_remove_back_spare(this: *mut Self, __keep_one: bool) -> bool {
        if Self::__back_spare_blocks(this) >= 2 || (!__keep_one && Self::__back_spare_blocks(this) != 0) {
            allocator_traits_allocator_WalkState_Frag::deallocate(
                Self::__alloc(this),
                *__split_buffer_pointer_layout_7878::back(&raw mut (*this).__map_.base),
                7,
            );
            __split_buffer_5282::pop_back(&raw mut (*this).__map_);
            return true;
        }
        false
    }
}

impl deque_WalkState_Info_ptr {
    #[inline]
    pub unsafe fn __maybe_remove_back_spare(this: *mut Self, __keep_one: bool) -> bool {
        if Self::__back_spare_blocks(this) >= 2 || (!__keep_one && Self::__back_spare_blocks(this) != 0) {
            allocator_traits_allocator_WalkState_Info_ptr::deallocate(
                Self::__alloc(this),
                *__split_buffer_pointer_layout_84e0::back(&raw mut (*this).__map_.base),
                10,
            );
            __split_buffer_9531::pop_back(&raw mut (*this).__map_);
            return true;
        }
        false
    }
}

impl deque_WalkState_Regexp_ptr {
    #[inline]
    pub unsafe fn __maybe_remove_back_spare(this: *mut Self, __keep_one: bool) -> bool {
        if Self::__back_spare_blocks(this) >= 2 || (!__keep_one && Self::__back_spare_blocks(this) != 0) {
            allocator_traits_allocator_WalkState_Regexp_ptr::deallocate(
                Self::__alloc(this),
                *__split_buffer_pointer_layout_ae44::back(&raw mut (*this).__map_.base),
                10,
            );
            __split_buffer_9ecf::pop_back(&raw mut (*this).__map_);
            return true;
        }
        false
    }
}

impl deque_SnapshotData_8e98 {
    #[inline]
    pub unsafe fn __maybe_remove_back_spare(this: *mut Self, __keep_one: bool) -> bool {
        if Self::__back_spare_blocks(this) >= 2 || (!__keep_one && Self::__back_spare_blocks(this) != 0) {
            allocator_traits_cd1c::deallocate(
                Self::__alloc(this),
                *__split_buffer_pointer_layout_b24e::back(&raw mut (*this).__map_.base),
                16,
            );
            __split_buffer_SnapshotData_ptr_2d31::pop_back(&raw mut (*this).__map_);
            return true;
        }
        false
    }
}

impl deque_SnapshotData_c5c1 {
    #[inline]
    pub unsafe fn __maybe_remove_back_spare(this: *mut Self, __keep_one: bool) -> bool {
        if Self::__back_spare_blocks(this) >= 2 || (!__keep_one && Self::__back_spare_blocks(this) != 0) {
            allocator_traits_4450::deallocate(
                Self::__alloc(this),
                *__split_buffer_pointer_layout_a6c0::back(&raw mut (*this).__map_.base),
                16,
            );
            __split_buffer_SnapshotData_ptr_c39b::pop_back(&raw mut (*this).__map_);
            return true;
        }
        false
    }
}

impl deque_Input {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __i: usize) -> *mut FuzzTestFuzzerImpl_Input {
        rt::check!(
            __i < Self::size(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:1539: libc++ Hardening assertion __i < size() failed: deque::operator[] index out of bounds\n"
                    .as_ptr()
            )
        );
        let p: usize = (*this).__start_.wrapping_add(__i);
        (*__split_buffer_pointer_layout_cef7::begin(&raw mut (*this).__map_.base).add(p / 12)).add(p % 12)
    }
}

impl deque_Instruction_ptr {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __i: usize) -> *const *mut Instruction {
        rt::check!(
            __i < Self::size(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:1547: libc++ Hardening assertion __i < size() failed: deque::operator[] index out of bounds\n"
                    .as_ptr()
            )
        );
        let p: usize = (*this).__start_.wrapping_add(__i);
        (*__split_buffer_pointer_layout_c7ef::begin_const(&raw const (*this).__map_.base).add(p / 64)).add(p % 64)
    }
}

impl deque_i32 {
    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut i32 {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:1570: libc++ Hardening assertion !empty() failed: deque::front called on an empty deque\n"
                    .as_ptr()
            )
        );
        (*__split_buffer_pointer_layout_b97a::begin(&raw mut (*this).__map_.base).add((*this).__start_ / 128))
            .add((*this).__start_ % 128)
    }
}

impl deque_State_ptr {
    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut *mut DFA_State {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:1570: libc++ Hardening assertion !empty() failed: deque::front called on an empty deque\n"
                    .as_ptr()
            )
        );
        (*__split_buffer_pointer_layout_2344::begin(&raw mut (*this).__map_.base).add((*this).__start_ / 64))
            .add((*this).__start_ % 64)
    }
}

impl deque_Thread {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut NFA_Thread {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:1582: libc++ Hardening assertion !empty() failed: deque::back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let p: usize = Self::size(this).wrapping_add((*this).__start_).wrapping_sub(1);
        (*__split_buffer_pointer_layout_f858::begin(&raw mut (*this).__map_.base).add(p / 32)).add(p % 32)
    }
}

impl deque_WalkState_bool {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut WalkState_bool {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:1582: libc++ Hardening assertion !empty() failed: deque::back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let p: usize = Self::size(this).wrapping_add((*this).__start_).wrapping_sub(1);
        (*__split_buffer_pointer_layout_e188::begin(&raw mut (*this).__map_.base).add(p / 21)).add(p % 21)
    }
}

impl deque_WalkState_i32 {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut WalkState_i32 {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:1582: libc++ Hardening assertion !empty() failed: deque::back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let p: usize = Self::size(this).wrapping_add((*this).__start_).wrapping_sub(1);
        (*__split_buffer_pointer_layout_3187::begin(&raw mut (*this).__map_.base).add(p / 16)).add(p % 16)
    }
}

impl deque_WalkState_Frag {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut WalkState_Frag {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:1582: libc++ Hardening assertion !empty() failed: deque::back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let p: usize = Self::size(this).wrapping_add((*this).__start_).wrapping_sub(1);
        (*__split_buffer_pointer_layout_7878::begin(&raw mut (*this).__map_.base).add(p / 7)).add(p % 7)
    }
}

impl deque_WalkState_Info_ptr {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut WalkState_Info_ptr {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:1582: libc++ Hardening assertion !empty() failed: deque::back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let p: usize = Self::size(this).wrapping_add((*this).__start_).wrapping_sub(1);
        (*__split_buffer_pointer_layout_84e0::begin(&raw mut (*this).__map_.base).add(p / 10)).add(p % 10)
    }
}

impl deque_WalkState_Regexp_ptr {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut WalkState_Regexp_ptr {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:1582: libc++ Hardening assertion !empty() failed: deque::back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let p: usize = Self::size(this).wrapping_add((*this).__start_).wrapping_sub(1);
        (*__split_buffer_pointer_layout_ae44::begin(&raw mut (*this).__map_.base).add(p / 10)).add(p % 10)
    }
}

impl deque_State_ptr {
    pub unsafe fn push_back(this: *mut Self, __v: *const *mut DFA_State) {
        let a: *mut allocator_State_ptr = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_allocator_State_ptr::construct_State_ptr_State_ptr_ref_0(*a, Self::end(this).op_deref(), *__v);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
    }
}

impl deque_Instruction_ptr {
    pub unsafe fn push_back(this: *mut Self, __v: *const *mut Instruction) {
        let a: *mut allocator_Instruction_ptr = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_allocator_Instruction_ptr::construct_Instruction_ptr_a40c(
            *a,
            Self::end(this).op_deref(),
            *__v,
        );
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
    }
}

impl deque_Input {
    pub unsafe fn push_back(this: *mut Self, __v: *mut FuzzTestFuzzerImpl_Input) {
        let a: *mut allocator_Input = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_allocator_Input::construct_Input_Input_0(*a, Self::end(this).op_deref(), __v);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
    }
}

impl deque_WalkState_bool {
    pub unsafe fn push_back(this: *mut Self, __v: *mut WalkState_bool) {
        let a: *mut allocator_WalkState_bool = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_allocator_WalkState_bool::construct_WalkState_bool_WalkState_bool_0(
            *a,
            Self::end(this).op_deref(),
            __v,
        );
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
    }
}

impl deque_WalkState_i32 {
    pub unsafe fn push_back(this: *mut Self, __v: *mut WalkState_i32) {
        let a: *mut allocator_WalkState_i32 = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_allocator_WalkState_i32::construct_WalkState_i32_WalkState_i32_0(
            *a,
            Self::end(this).op_deref(),
            __v,
        );
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
    }
}

impl deque_WalkState_Frag {
    pub unsafe fn push_back(this: *mut Self, __v: *mut WalkState_Frag) {
        let a: *mut allocator_WalkState_Frag = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_allocator_WalkState_Frag::construct_WalkState_Frag_WalkState_Frag_0(
            *a,
            Self::end(this).op_deref(),
            __v,
        );
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
    }
}

impl deque_WalkState_Info_ptr {
    pub unsafe fn push_back(this: *mut Self, __v: *mut WalkState_Info_ptr) {
        let a: *mut allocator_WalkState_Info_ptr = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_allocator_WalkState_Info_ptr::construct_a6de(*a, Self::end(this).op_deref(), __v);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
    }
}

impl deque_WalkState_Regexp_ptr {
    pub unsafe fn push_back(this: *mut Self, __v: *mut WalkState_Regexp_ptr) {
        let a: *mut allocator_WalkState_Regexp_ptr = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_allocator_WalkState_Regexp_ptr::construct_f843(*a, Self::end(this).op_deref(), __v);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
    }
}

impl deque_FrameStateDescriptor_ptr {
    pub unsafe fn push_back(this: *mut Self, __v: *mut *mut FrameStateDescriptor) {
        let a: *mut allocator_FrameStateDescriptor_ptr = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_aade::construct_e092(*a, Self::end(this).op_deref(), *__v);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
    }
}

impl deque_FuzzTest {
    pub unsafe fn emplace_back_BasicTestInfo_AnyInvocable_fn(
        this: *mut Self,
        __args: *mut BasicTestInfo,
        __args_2: *mut absl_AnyInvocable_fn_ec2af,
    ) -> *mut FuzzTest {
        let a: *mut allocator_FuzzTest = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_allocator_FuzzTest::construct_FuzzTest_de01(*a, Self::end(this).op_deref(), __args, __args_2);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
        (*__deque_iterator_FuzzTest_8b07::op_dec(&mut Self::end(this))).op_deref()
    }
}

impl deque_Thread {
    pub unsafe fn emplace_back(this: *mut Self) -> *mut NFA_Thread {
        let a: *mut allocator_Thread = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_allocator_Thread::construct_Thread_0(*a, Self::end(this).op_deref());
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
        (*__deque_iterator_Thread_b3fa::op_dec(&mut Self::end(this))).op_deref()
    }
}

impl deque_SnapshotData_8e98 {
    pub unsafe fn emplace_back_SnapshotData_ptr_ref_usize(
        this: *mut Self,
        __args: *mut *mut SnapshotTable_bool_KeyData_SnapshotData,
        __args_2: *mut usize,
    ) -> *mut SnapshotTable_bool_KeyData_SnapshotData {
        let a: *mut internal_RecyclingZoneAllocator_SnapshotData_afc60 = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_cd1c::construct_SnapshotData_b588(a, Self::end(this).op_deref(), *__args, *__args_2);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
        (*__deque_iterator_SnapshotData_4107::op_dec(&mut Self::end(this))).op_deref()
    }
}

impl deque_SnapshotData_5e71 {
    pub unsafe fn emplace_back_SnapshotData_ptr_ref_usize(
        this: *mut Self,
        __args: *mut *mut SnapshotTable_i32_Data_SnapshotData,
        __args_2: *mut usize,
    ) -> *mut SnapshotTable_i32_Data_SnapshotData {
        let a: *mut internal_RecyclingZoneAllocator_SnapshotData_c6dd6 = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_c2ff::construct_SnapshotData_37ee(a, Self::end(this).op_deref(), *__args, *__args_2);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
        (*__deque_iterator_SnapshotData_0c08::op_dec(&mut Self::end(this))).op_deref()
    }
}

impl deque_SnapshotData_c5c1 {
    pub unsafe fn emplace_back_SnapshotData_ptr_ref_usize(
        this: *mut Self,
        __args: *mut *mut SnapshotTable_i32_SnapshotData,
        __args_2: *mut usize,
    ) -> *mut SnapshotTable_i32_SnapshotData {
        let a: *mut internal_RecyclingZoneAllocator_SnapshotData_c3ea9 = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_4450::construct_SnapshotData_eb70(a, Self::end(this).op_deref(), *__args, *__args_2);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
        (*__deque_iterator_SnapshotData_2065::op_dec(&mut Self::end(this))).op_deref()
    }
}

impl deque_64c9 {
    pub unsafe fn emplace_back_SnapshotTableEntry_bool_KeyData(
        this: *mut Self,
        __args: *mut SnapshotTableEntry_bool_KeyData,
    ) -> *mut SnapshotTableEntry_bool_KeyData {
        let a: *mut RecyclingZoneAllocator_SnapshotTableEntry_bool_KeyData = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_e613::construct_f7f2(a, Self::end(this).op_deref(), *__args);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
        (*__deque_iterator_24c3::op_dec(&mut Self::end(this))).op_deref()
    }
}

impl deque_fa0c {
    pub unsafe fn emplace_back_SnapshotTableEntry_i32_Data(
        this: *mut Self,
        __args: *mut SnapshotTableEntry_i32_Data,
    ) -> *mut SnapshotTableEntry_i32_Data {
        let a: *mut RecyclingZoneAllocator_SnapshotTableEntry_i32_Data = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_bf4c::construct_0c3c(a, Self::end(this).op_deref(), *__args);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
        (*__deque_iterator_d856::op_dec(&mut Self::end(this))).op_deref()
    }
}

impl deque_54c6 {
    pub unsafe fn emplace_back_SnapshotTableEntry_i32_NoKeyData(
        this: *mut Self,
        __args: *mut SnapshotTableEntry_i32_NoKeyData,
    ) -> *mut SnapshotTableEntry_i32_NoKeyData {
        let a: *mut RecyclingZoneAllocator_SnapshotTableEntry_i32_NoKeyData = Self::__alloc(this);
        if Self::__back_spare(this) == 0 {
            Self::__add_back_capacity(this);
        }
        // __back_spare() >= 1
        allocator_traits_5345::construct_a8b8(a, Self::end(this).op_deref(), *__args);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
        (*__deque_iterator_b4d5::op_dec(&mut Self::end(this))).op_deref()
    }
}

impl deque_FuzzTest {
    // Create back capacity for one block of elements.
    // Strong guarantee.  Either do it or don't touch anything.
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut allocator_FuzzTest = Self::__alloc(this);
        if Self::__front_spare(this) >= 4 {
            (*this).__start_ = (*this).__start_.wrapping_sub(4);
            let mut pt = *__split_buffer_FuzzTest_ptr_7525::front(&raw mut (*this).__map_);
            __split_buffer_FuzzTest_ptr_7525::pop_front(&raw mut (*this).__map_);
            __split_buffer_FuzzTest_ptr_7525::emplace_back_FuzzTest_ptr_ref(&raw mut (*this).__map_, &raw mut pt);
        } else if __split_buffer_pointer_layout_fc01::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_fc01::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_fc01::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_FuzzTest_ptr_7525::emplace_back_FuzzTest_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_allocator_FuzzTest::allocate(a, 4),
                );
            } else {
                __split_buffer_FuzzTest_ptr_7525::emplace_front_FuzzTest_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_allocator_FuzzTest::allocate(a, 4),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_FuzzTest_ptr_7525::front(&raw mut (*this).__map_);
                __split_buffer_FuzzTest_ptr_7525::pop_front(&raw mut (*this).__map_);
                __split_buffer_FuzzTest_ptr_7525::emplace_back_FuzzTest_ptr_ref(&raw mut (*this).__map_, &raw mut pt_2);
            }
        } else {
            let mut buf = rt::room!(__split_buffer_FuzzTest_ptr_7525);
            __split_buffer_FuzzTest_ptr_7525::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_fc01::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_fc01::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_fc01::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_FuzzTest_ptr_3d07::new_2ffa(
                allocator_traits_allocator_FuzzTest::allocate(a, 4),
                __allocator_destructor_allocator_FuzzTest::new(a, 4),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_FuzzTest_ptr_7525::emplace_back_FuzzTest_ptr(
                &raw mut buf,
                &mut unique_ptr_FuzzTest_ptr_3d07::get(&raw const hold),
            );
            unique_ptr_FuzzTest_ptr_3d07::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_fc01::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_fc01::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_FuzzTest_ptr_7525::emplace_front_FuzzTest_ptr_ref(&raw mut buf, i);
            }
            __split_buffer_FuzzTest_ptr_7525::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque_Input {
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut allocator_Input = Self::__alloc(this);
        if Self::__front_spare(this) >= 12 {
            (*this).__start_ = (*this).__start_.wrapping_sub(12);
            let mut pt = *__split_buffer_Input_ptr_0606::front(&raw mut (*this).__map_);
            __split_buffer_Input_ptr_0606::pop_front(&raw mut (*this).__map_);
            __split_buffer_Input_ptr_0606::emplace_back_Input_ptr_ref(&raw mut (*this).__map_, &raw mut pt);
        } else if __split_buffer_pointer_layout_cef7::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_cef7::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_cef7::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_Input_ptr_0606::emplace_back_Input_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_allocator_Input::allocate(a, 12),
                );
            } else {
                __split_buffer_Input_ptr_0606::emplace_front_Input_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_allocator_Input::allocate(a, 12),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_Input_ptr_0606::front(&raw mut (*this).__map_);
                __split_buffer_Input_ptr_0606::pop_front(&raw mut (*this).__map_);
                __split_buffer_Input_ptr_0606::emplace_back_Input_ptr_ref(&raw mut (*this).__map_, &raw mut pt_2);
            }
        } else {
            let mut buf = rt::room!(__split_buffer_Input_ptr_0606);
            __split_buffer_Input_ptr_0606::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_cef7::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_cef7::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_cef7::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_Input_ptr_50e6::new_f522(
                allocator_traits_allocator_Input::allocate(a, 12),
                __allocator_destructor_allocator_Input::new(a, 12),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_Input_ptr_0606::emplace_back_Input_ptr(
                &raw mut buf,
                &mut unique_ptr_Input_ptr_50e6::get(&raw const hold),
            );
            unique_ptr_Input_ptr_50e6::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_cef7::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_cef7::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_Input_ptr_0606::emplace_front_Input_ptr_ref(&raw mut buf, i);
            }
            __split_buffer_Input_ptr_0606::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque_State_ptr {
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut allocator_State_ptr = Self::__alloc(this);
        if Self::__front_spare(this) >= 64 {
            (*this).__start_ = (*this).__start_.wrapping_sub(64);
            let mut pt = *__split_buffer_State_ptr_ptr_ad53::front(&raw mut (*this).__map_);
            __split_buffer_State_ptr_ptr_ad53::pop_front(&raw mut (*this).__map_);
            __split_buffer_State_ptr_ptr_ad53::emplace_back_State_ptr_ptr_ref(&raw mut (*this).__map_, &raw mut pt);
        } else if __split_buffer_pointer_layout_2344::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_2344::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_2344::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_State_ptr_ptr_ad53::emplace_back_State_ptr_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_allocator_State_ptr::allocate(a, 64),
                );
            } else {
                __split_buffer_State_ptr_ptr_ad53::emplace_front_State_ptr_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_allocator_State_ptr::allocate(a, 64),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_State_ptr_ptr_ad53::front(&raw mut (*this).__map_);
                __split_buffer_State_ptr_ptr_ad53::pop_front(&raw mut (*this).__map_);
                __split_buffer_State_ptr_ptr_ad53::emplace_back_State_ptr_ptr_ref(
                    &raw mut (*this).__map_,
                    &raw mut pt_2,
                );
            }
        } else {
            let mut buf = rt::room!(__split_buffer_State_ptr_ptr_ad53);
            __split_buffer_State_ptr_ptr_ad53::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_2344::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_2344::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_2344::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_State_ptr_ptr_4ba7::new_b5ea(
                allocator_traits_allocator_State_ptr::allocate(a, 64),
                __allocator_destructor_allocator_State_ptr::new(a, 64),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_State_ptr_ptr_ad53::emplace_back_State_ptr_ptr(
                &raw mut buf,
                &mut unique_ptr_State_ptr_ptr_4ba7::get(&raw const hold),
            );
            unique_ptr_State_ptr_ptr_4ba7::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_2344::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_2344::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_State_ptr_ptr_ad53::emplace_front_State_ptr_ptr_ref(&raw mut buf, i);
            }
            __split_buffer_State_ptr_ptr_ad53::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque_Thread {
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut allocator_Thread = Self::__alloc(this);
        if Self::__front_spare(this) >= 32 {
            (*this).__start_ = (*this).__start_.wrapping_sub(32);
            let mut pt = *__split_buffer_Thread_ptr_c500::front(&raw mut (*this).__map_);
            __split_buffer_Thread_ptr_c500::pop_front(&raw mut (*this).__map_);
            __split_buffer_Thread_ptr_c500::emplace_back_Thread_ptr_ref(&raw mut (*this).__map_, &raw mut pt);
        } else if __split_buffer_pointer_layout_f858::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_f858::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_f858::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_Thread_ptr_c500::emplace_back_Thread_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_allocator_Thread::allocate(a, 32),
                );
            } else {
                __split_buffer_Thread_ptr_c500::emplace_front_Thread_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_allocator_Thread::allocate(a, 32),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_Thread_ptr_c500::front(&raw mut (*this).__map_);
                __split_buffer_Thread_ptr_c500::pop_front(&raw mut (*this).__map_);
                __split_buffer_Thread_ptr_c500::emplace_back_Thread_ptr_ref(&raw mut (*this).__map_, &raw mut pt_2);
            }
        } else {
            let mut buf = rt::room!(__split_buffer_Thread_ptr_c500);
            __split_buffer_Thread_ptr_c500::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_f858::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_f858::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_f858::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_Thread_ptr_7434::new_e3cc(
                allocator_traits_allocator_Thread::allocate(a, 32),
                __allocator_destructor_allocator_Thread::new(a, 32),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_Thread_ptr_c500::emplace_back_Thread_ptr(
                &raw mut buf,
                &mut unique_ptr_Thread_ptr_7434::get(&raw const hold),
            );
            unique_ptr_Thread_ptr_7434::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_f858::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_f858::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_Thread_ptr_c500::emplace_front_Thread_ptr_ref(&raw mut buf, i);
            }
            __split_buffer_Thread_ptr_c500::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque_WalkState_bool {
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut allocator_WalkState_bool = Self::__alloc(this);
        if Self::__front_spare(this) >= 21 {
            (*this).__start_ = (*this).__start_.wrapping_sub(21);
            let mut pt = *__split_buffer_a5e9::front(&raw mut (*this).__map_);
            __split_buffer_a5e9::pop_front(&raw mut (*this).__map_);
            __split_buffer_a5e9::emplace_back_WalkState_bool_ptr_ref(&raw mut (*this).__map_, &raw mut pt);
        } else if __split_buffer_pointer_layout_e188::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_e188::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_e188::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_a5e9::emplace_back_WalkState_bool_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_allocator_WalkState_bool::allocate(a, 21),
                );
            } else {
                __split_buffer_a5e9::emplace_front_WalkState_bool_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_allocator_WalkState_bool::allocate(a, 21),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_a5e9::front(&raw mut (*this).__map_);
                __split_buffer_a5e9::pop_front(&raw mut (*this).__map_);
                __split_buffer_a5e9::emplace_back_WalkState_bool_ptr_ref(&raw mut (*this).__map_, &raw mut pt_2);
            }
        } else {
            let mut buf = rt::room!(__split_buffer_a5e9);
            __split_buffer_a5e9::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_e188::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_e188::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_e188::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_6e43::new_8cb8(
                allocator_traits_allocator_WalkState_bool::allocate(a, 21),
                __allocator_destructor_allocator_WalkState_bool::new(a, 21),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_a5e9::emplace_back_WalkState_bool_ptr(
                &raw mut buf,
                &mut unique_ptr_6e43::get(&raw const hold),
            );
            unique_ptr_6e43::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_e188::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_e188::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_a5e9::emplace_front_WalkState_bool_ptr_ref(&raw mut buf, i);
            }
            __split_buffer_a5e9::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque_WalkState_i32 {
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut allocator_WalkState_i32 = Self::__alloc(this);
        if Self::__front_spare(this) >= 16 {
            (*this).__start_ = (*this).__start_.wrapping_sub(16);
            let mut pt = *__split_buffer_f77b::front(&raw mut (*this).__map_);
            __split_buffer_f77b::pop_front(&raw mut (*this).__map_);
            __split_buffer_f77b::emplace_back_WalkState_i32_ptr_ref(&raw mut (*this).__map_, &raw mut pt);
        } else if __split_buffer_pointer_layout_3187::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_3187::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_3187::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_f77b::emplace_back_WalkState_i32_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_allocator_WalkState_i32::allocate(a, 16),
                );
            } else {
                __split_buffer_f77b::emplace_front_WalkState_i32_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_allocator_WalkState_i32::allocate(a, 16),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_f77b::front(&raw mut (*this).__map_);
                __split_buffer_f77b::pop_front(&raw mut (*this).__map_);
                __split_buffer_f77b::emplace_back_WalkState_i32_ptr_ref(&raw mut (*this).__map_, &raw mut pt_2);
            }
        } else {
            let mut buf = rt::room!(__split_buffer_f77b);
            __split_buffer_f77b::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_3187::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_3187::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_3187::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_73e7::new_4bcb(
                allocator_traits_allocator_WalkState_i32::allocate(a, 16),
                __allocator_destructor_allocator_WalkState_i32::new(a, 16),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_f77b::emplace_back_WalkState_i32_ptr(
                &raw mut buf,
                &mut unique_ptr_73e7::get(&raw const hold),
            );
            unique_ptr_73e7::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_3187::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_3187::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_f77b::emplace_front_WalkState_i32_ptr_ref(&raw mut buf, i);
            }
            __split_buffer_f77b::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque_WalkState_Frag {
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut allocator_WalkState_Frag = Self::__alloc(this);
        if Self::__front_spare(this) >= 7 {
            (*this).__start_ = (*this).__start_.wrapping_sub(7);
            let mut pt = *__split_buffer_5282::front(&raw mut (*this).__map_);
            __split_buffer_5282::pop_front(&raw mut (*this).__map_);
            __split_buffer_5282::emplace_back_WalkState_Frag_ptr_ref(&raw mut (*this).__map_, &raw mut pt);
        } else if __split_buffer_pointer_layout_7878::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_7878::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_7878::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_5282::emplace_back_WalkState_Frag_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_allocator_WalkState_Frag::allocate(a, 7),
                );
            } else {
                __split_buffer_5282::emplace_front_WalkState_Frag_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_allocator_WalkState_Frag::allocate(a, 7),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_5282::front(&raw mut (*this).__map_);
                __split_buffer_5282::pop_front(&raw mut (*this).__map_);
                __split_buffer_5282::emplace_back_WalkState_Frag_ptr_ref(&raw mut (*this).__map_, &raw mut pt_2);
            }
        } else {
            let mut buf = rt::room!(__split_buffer_5282);
            __split_buffer_5282::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_7878::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_7878::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_7878::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_cfb0::new_77f3(
                allocator_traits_allocator_WalkState_Frag::allocate(a, 7),
                __allocator_destructor_allocator_WalkState_Frag::new(a, 7),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_5282::emplace_back_WalkState_Frag_ptr(
                &raw mut buf,
                &mut unique_ptr_cfb0::get(&raw const hold),
            );
            unique_ptr_cfb0::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_7878::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_7878::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_5282::emplace_front_WalkState_Frag_ptr_ref(&raw mut buf, i);
            }
            __split_buffer_5282::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque_WalkState_Info_ptr {
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut allocator_WalkState_Info_ptr = Self::__alloc(this);
        if Self::__front_spare(this) >= 10 {
            (*this).__start_ = (*this).__start_.wrapping_sub(10);
            let mut pt = *__split_buffer_9531::front(&raw mut (*this).__map_);
            __split_buffer_9531::pop_front(&raw mut (*this).__map_);
            __split_buffer_9531::emplace_back_WalkState_Info_ptr_ptr_ref(&raw mut (*this).__map_, &raw mut pt);
        } else if __split_buffer_pointer_layout_84e0::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_84e0::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_84e0::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_9531::emplace_back_WalkState_Info_ptr_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_allocator_WalkState_Info_ptr::allocate(a, 10),
                );
            } else {
                __split_buffer_9531::emplace_front_WalkState_Info_ptr_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_allocator_WalkState_Info_ptr::allocate(a, 10),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_9531::front(&raw mut (*this).__map_);
                __split_buffer_9531::pop_front(&raw mut (*this).__map_);
                __split_buffer_9531::emplace_back_WalkState_Info_ptr_ptr_ref(&raw mut (*this).__map_, &raw mut pt_2);
            }
        } else {
            let mut buf = rt::room!(__split_buffer_9531);
            __split_buffer_9531::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_84e0::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_84e0::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_84e0::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_1d6b::new_f4f2(
                allocator_traits_allocator_WalkState_Info_ptr::allocate(a, 10),
                __allocator_destructor_allocator_WalkState_Info_ptr::new(a, 10),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_9531::emplace_back_WalkState_Info_ptr_ptr(
                &raw mut buf,
                &mut unique_ptr_1d6b::get(&raw const hold),
            );
            unique_ptr_1d6b::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_84e0::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_84e0::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_9531::emplace_front_WalkState_Info_ptr_ptr_ref(&raw mut buf, i);
            }
            __split_buffer_9531::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque_WalkState_Regexp_ptr {
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut allocator_WalkState_Regexp_ptr = Self::__alloc(this);
        if Self::__front_spare(this) >= 10 {
            (*this).__start_ = (*this).__start_.wrapping_sub(10);
            let mut pt = *__split_buffer_9ecf::front(&raw mut (*this).__map_);
            __split_buffer_9ecf::pop_front(&raw mut (*this).__map_);
            __split_buffer_9ecf::emplace_back_WalkState_Regexp_ptr_ptr_ref(&raw mut (*this).__map_, &raw mut pt);
        } else if __split_buffer_pointer_layout_ae44::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_ae44::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_ae44::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_9ecf::emplace_back_WalkState_Regexp_ptr_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_allocator_WalkState_Regexp_ptr::allocate(a, 10),
                );
            } else {
                __split_buffer_9ecf::emplace_front_WalkState_Regexp_ptr_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_allocator_WalkState_Regexp_ptr::allocate(a, 10),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_9ecf::front(&raw mut (*this).__map_);
                __split_buffer_9ecf::pop_front(&raw mut (*this).__map_);
                __split_buffer_9ecf::emplace_back_WalkState_Regexp_ptr_ptr_ref(&raw mut (*this).__map_, &raw mut pt_2);
            }
        } else {
            let mut buf = rt::room!(__split_buffer_9ecf);
            __split_buffer_9ecf::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_ae44::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_ae44::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_ae44::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_5693::new_66dc(
                allocator_traits_allocator_WalkState_Regexp_ptr::allocate(a, 10),
                __allocator_destructor_allocator_WalkState_Regexp_ptr::new(a, 10),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_9ecf::emplace_back_WalkState_Regexp_ptr_ptr(
                &raw mut buf,
                &mut unique_ptr_5693::get(&raw const hold),
            );
            unique_ptr_5693::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_ae44::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_ae44::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_9ecf::emplace_front_WalkState_Regexp_ptr_ptr_ref(&raw mut buf, i);
            }
            __split_buffer_9ecf::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque_FrameStateDescriptor_ptr {
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut allocator_FrameStateDescriptor_ptr = Self::__alloc(this);
        if Self::__front_spare(this) >= 64 {
            (*this).__start_ = (*this).__start_.wrapping_sub(64);
            let mut pt = *__split_buffer_e804::front(&raw mut (*this).__map_);
            __split_buffer_e804::pop_front(&raw mut (*this).__map_);
            __split_buffer_e804::emplace_back_FrameStateDescriptor_ptr_ptr_ref(&raw mut (*this).__map_, &raw mut pt);
        } else if __split_buffer_pointer_layout_fbea::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_fbea::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_fbea::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_e804::emplace_back_FrameStateDescriptor_ptr_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_aade::allocate(a, 64),
                );
            } else {
                __split_buffer_e804::emplace_front_FrameStateDescriptor_ptr_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_aade::allocate(a, 64),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_e804::front(&raw mut (*this).__map_);
                __split_buffer_e804::pop_front(&raw mut (*this).__map_);
                __split_buffer_e804::emplace_back_FrameStateDescriptor_ptr_ptr_ref(
                    &raw mut (*this).__map_,
                    &raw mut pt_2,
                );
            }
        } else {
            let mut buf = rt::room!(__split_buffer_e804);
            __split_buffer_e804::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_fbea::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_fbea::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_fbea::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_d776::new_72fc(
                allocator_traits_aade::allocate(a, 64),
                __allocator_destructor_56ff::new(a, 64),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_e804::emplace_back_FrameStateDescriptor_ptr_ptr(
                &raw mut buf,
                &mut unique_ptr_d776::get(&raw const hold),
            );
            unique_ptr_d776::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_fbea::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_fbea::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_e804::emplace_front_FrameStateDescriptor_ptr_ptr_ref(&raw mut buf, i);
            }
            __split_buffer_e804::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque_Instruction_ptr {
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut allocator_Instruction_ptr = Self::__alloc(this);
        if Self::__front_spare(this) >= 64 {
            (*this).__start_ = (*this).__start_.wrapping_sub(64);
            let mut pt = *__split_buffer_30b5::front(&raw mut (*this).__map_);
            __split_buffer_30b5::pop_front(&raw mut (*this).__map_);
            __split_buffer_30b5::emplace_back_Instruction_ptr_ptr_ref(&raw mut (*this).__map_, &raw mut pt);
        } else if __split_buffer_pointer_layout_c7ef::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_c7ef::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_c7ef::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_30b5::emplace_back_Instruction_ptr_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_allocator_Instruction_ptr::allocate(a, 64),
                );
            } else {
                __split_buffer_30b5::emplace_front_Instruction_ptr_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_allocator_Instruction_ptr::allocate(a, 64),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_30b5::front(&raw mut (*this).__map_);
                __split_buffer_30b5::pop_front(&raw mut (*this).__map_);
                __split_buffer_30b5::emplace_back_Instruction_ptr_ptr_ref(&raw mut (*this).__map_, &raw mut pt_2);
            }
        } else {
            let mut buf = rt::room!(__split_buffer_30b5);
            __split_buffer_30b5::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_c7ef::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_c7ef::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_c7ef::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_207a::new_ccf2(
                allocator_traits_allocator_Instruction_ptr::allocate(a, 64),
                __allocator_destructor_allocator_Instruction_ptr::new(a, 64),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_30b5::emplace_back_Instruction_ptr_ptr(
                &raw mut buf,
                &mut unique_ptr_207a::get(&raw const hold),
            );
            unique_ptr_207a::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_c7ef::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_c7ef::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_30b5::emplace_front_Instruction_ptr_ptr_ref(&raw mut buf, i);
            }
            __split_buffer_30b5::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque_SnapshotData_8e98 {
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut internal_RecyclingZoneAllocator_SnapshotData_afc60 = Self::__alloc(this);
        if Self::__front_spare(this) >= 16 {
            (*this).__start_ = (*this).__start_.wrapping_sub(16);
            let mut pt = *__split_buffer_SnapshotData_ptr_2d31::front(&raw mut (*this).__map_);
            __split_buffer_SnapshotData_ptr_2d31::pop_front(&raw mut (*this).__map_);
            __split_buffer_SnapshotData_ptr_2d31::emplace_back_SnapshotData_ptr_ref(
                &raw mut (*this).__map_,
                &raw mut pt,
            );
        } else if __split_buffer_pointer_layout_b24e::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_b24e::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_b24e::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_SnapshotData_ptr_2d31::emplace_back_SnapshotData_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_cd1c::allocate(a, 16),
                );
            } else {
                __split_buffer_SnapshotData_ptr_2d31::emplace_front_SnapshotData_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_cd1c::allocate(a, 16),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_SnapshotData_ptr_2d31::front(&raw mut (*this).__map_);
                __split_buffer_SnapshotData_ptr_2d31::pop_front(&raw mut (*this).__map_);
                __split_buffer_SnapshotData_ptr_2d31::emplace_back_SnapshotData_ptr_ref(
                    &raw mut (*this).__map_,
                    &raw mut pt_2,
                );
            }
        } else {
            let mut buf = rt::room!(__split_buffer_SnapshotData_ptr_2d31);
            __split_buffer_SnapshotData_ptr_2d31::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_b24e::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_b24e::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_b24e::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_SnapshotData_ptr_53c1::new_e97f(
                allocator_traits_cd1c::allocate(a, 16),
                __allocator_destructor_cf25::new(a, 16),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_SnapshotData_ptr_2d31::emplace_back_SnapshotData_ptr(
                &raw mut buf,
                &mut unique_ptr_SnapshotData_ptr_53c1::get(&raw const hold),
            );
            unique_ptr_SnapshotData_ptr_53c1::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_b24e::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_b24e::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_SnapshotData_ptr_2d31::emplace_front_SnapshotData_ptr_ref(&raw mut buf, i);
            }
            __split_buffer_SnapshotData_ptr_2d31::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque_SnapshotData_5e71 {
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut internal_RecyclingZoneAllocator_SnapshotData_c6dd6 = Self::__alloc(this);
        if Self::__front_spare(this) >= 16 {
            (*this).__start_ = (*this).__start_.wrapping_sub(16);
            let mut pt = *__split_buffer_SnapshotData_ptr_a65f::front(&raw mut (*this).__map_);
            __split_buffer_SnapshotData_ptr_a65f::pop_front(&raw mut (*this).__map_);
            __split_buffer_SnapshotData_ptr_a65f::emplace_back_SnapshotData_ptr_ref(
                &raw mut (*this).__map_,
                &raw mut pt,
            );
        } else if __split_buffer_pointer_layout_daee::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_daee::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_daee::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_SnapshotData_ptr_a65f::emplace_back_SnapshotData_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_c2ff::allocate(a, 16),
                );
            } else {
                __split_buffer_SnapshotData_ptr_a65f::emplace_front_SnapshotData_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_c2ff::allocate(a, 16),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_SnapshotData_ptr_a65f::front(&raw mut (*this).__map_);
                __split_buffer_SnapshotData_ptr_a65f::pop_front(&raw mut (*this).__map_);
                __split_buffer_SnapshotData_ptr_a65f::emplace_back_SnapshotData_ptr_ref(
                    &raw mut (*this).__map_,
                    &raw mut pt_2,
                );
            }
        } else {
            let mut buf = rt::room!(__split_buffer_SnapshotData_ptr_a65f);
            __split_buffer_SnapshotData_ptr_a65f::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_daee::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_daee::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_daee::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_SnapshotData_ptr_8e8b::new_861c(
                allocator_traits_c2ff::allocate(a, 16),
                __allocator_destructor_a478::new(a, 16),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_SnapshotData_ptr_a65f::emplace_back_SnapshotData_ptr(
                &raw mut buf,
                &mut unique_ptr_SnapshotData_ptr_8e8b::get(&raw const hold),
            );
            unique_ptr_SnapshotData_ptr_8e8b::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_daee::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_daee::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_SnapshotData_ptr_a65f::emplace_front_SnapshotData_ptr_ref(&raw mut buf, i);
            }
            __split_buffer_SnapshotData_ptr_a65f::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque_SnapshotData_c5c1 {
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut internal_RecyclingZoneAllocator_SnapshotData_c3ea9 = Self::__alloc(this);
        if Self::__front_spare(this) >= 16 {
            (*this).__start_ = (*this).__start_.wrapping_sub(16);
            let mut pt = *__split_buffer_SnapshotData_ptr_c39b::front(&raw mut (*this).__map_);
            __split_buffer_SnapshotData_ptr_c39b::pop_front(&raw mut (*this).__map_);
            __split_buffer_SnapshotData_ptr_c39b::emplace_back_SnapshotData_ptr_ref(
                &raw mut (*this).__map_,
                &raw mut pt,
            );
        } else if __split_buffer_pointer_layout_a6c0::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_a6c0::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_a6c0::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_SnapshotData_ptr_c39b::emplace_back_SnapshotData_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_4450::allocate(a, 16),
                );
            } else {
                __split_buffer_SnapshotData_ptr_c39b::emplace_front_SnapshotData_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_4450::allocate(a, 16),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_SnapshotData_ptr_c39b::front(&raw mut (*this).__map_);
                __split_buffer_SnapshotData_ptr_c39b::pop_front(&raw mut (*this).__map_);
                __split_buffer_SnapshotData_ptr_c39b::emplace_back_SnapshotData_ptr_ref(
                    &raw mut (*this).__map_,
                    &raw mut pt_2,
                );
            }
        } else {
            let mut buf = rt::room!(__split_buffer_SnapshotData_ptr_c39b);
            __split_buffer_SnapshotData_ptr_c39b::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_a6c0::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_a6c0::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_a6c0::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_SnapshotData_ptr_cb3c::new_7d7a(
                allocator_traits_4450::allocate(a, 16),
                __allocator_destructor_5ca7::new(a, 16),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_SnapshotData_ptr_c39b::emplace_back_SnapshotData_ptr(
                &raw mut buf,
                &mut unique_ptr_SnapshotData_ptr_cb3c::get(&raw const hold),
            );
            unique_ptr_SnapshotData_ptr_cb3c::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_a6c0::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_a6c0::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_SnapshotData_ptr_c39b::emplace_front_SnapshotData_ptr_ref(&raw mut buf, i);
            }
            __split_buffer_SnapshotData_ptr_c39b::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque_64c9 {
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut RecyclingZoneAllocator_SnapshotTableEntry_bool_KeyData = Self::__alloc(this);
        if Self::__front_spare(this) >= 32 {
            (*this).__start_ = (*this).__start_.wrapping_sub(32);
            let mut pt = *__split_buffer_0eb8::front(&raw mut (*this).__map_);
            __split_buffer_0eb8::pop_front(&raw mut (*this).__map_);
            __split_buffer_0eb8::emplace_back_e606(&raw mut (*this).__map_, &raw mut pt);
        } else if __split_buffer_pointer_layout_0d72::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_0d72::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_0d72::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_0eb8::emplace_back_156b(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_e613::allocate(a, 32),
                );
            } else {
                __split_buffer_0eb8::emplace_front_069c(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_e613::allocate(a, 32),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_0eb8::front(&raw mut (*this).__map_);
                __split_buffer_0eb8::pop_front(&raw mut (*this).__map_);
                __split_buffer_0eb8::emplace_back_e606(&raw mut (*this).__map_, &raw mut pt_2);
            }
        } else {
            let mut buf = rt::room!(__split_buffer_0eb8);
            __split_buffer_0eb8::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_0d72::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_0d72::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_0d72::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_1184::new_193f(
                allocator_traits_e613::allocate(a, 32),
                __allocator_destructor_621d::new(a, 32),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_0eb8::emplace_back_156b(&raw mut buf, &mut unique_ptr_1184::get(&raw const hold));
            unique_ptr_1184::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_0d72::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_0d72::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_0eb8::emplace_front_e8bf(&raw mut buf, i);
            }
            __split_buffer_0eb8::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque_fa0c {
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut RecyclingZoneAllocator_SnapshotTableEntry_i32_Data = Self::__alloc(this);
        if Self::__front_spare(this) >= 32 {
            (*this).__start_ = (*this).__start_.wrapping_sub(32);
            let mut pt = *__split_buffer_365d::front(&raw mut (*this).__map_);
            __split_buffer_365d::pop_front(&raw mut (*this).__map_);
            __split_buffer_365d::emplace_back_5bb6(&raw mut (*this).__map_, &raw mut pt);
        } else if __split_buffer_pointer_layout_9c7c::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_9c7c::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_9c7c::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_365d::emplace_back_SnapshotTableEntry_i32_Data_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_bf4c::allocate(a, 32),
                );
            } else {
                __split_buffer_365d::emplace_front_SnapshotTableEntry_i32_Data_ptr(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_bf4c::allocate(a, 32),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_365d::front(&raw mut (*this).__map_);
                __split_buffer_365d::pop_front(&raw mut (*this).__map_);
                __split_buffer_365d::emplace_back_5bb6(&raw mut (*this).__map_, &raw mut pt_2);
            }
        } else {
            let mut buf = rt::room!(__split_buffer_365d);
            __split_buffer_365d::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_9c7c::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_9c7c::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_9c7c::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = unique_ptr_b8e6::new_339b(
                allocator_traits_bf4c::allocate(a, 32),
                __allocator_destructor_aeb4::new(a, 32),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_365d::emplace_back_SnapshotTableEntry_i32_Data_ptr(
                &raw mut buf,
                &mut unique_ptr_b8e6::get(&raw const hold),
            );
            unique_ptr_b8e6::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_9c7c::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_9c7c::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_365d::emplace_front_1787(&raw mut buf, i);
            }
            __split_buffer_365d::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque_54c6 {
    pub unsafe fn __add_back_capacity(this: *mut Self) {
        let a: *mut RecyclingZoneAllocator_SnapshotTableEntry_i32_NoKeyData = Self::__alloc(this);
        if Self::__front_spare(this) >= 42 {
            (*this).__start_ = (*this).__start_.wrapping_sub(42);
            let mut pt = *__split_buffer_9bdb::front(&raw mut (*this).__map_);
            __split_buffer_9bdb::pop_front(&raw mut (*this).__map_);
            __split_buffer_9bdb::emplace_back_eba4(&raw mut (*this).__map_, &raw mut pt);
        } else if __split_buffer_pointer_layout_4cc0::size(&raw const (*this).__map_.base)
            < __split_buffer_pointer_layout_4cc0::capacity(&raw const (*this).__map_.base)
        {
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout_4cc0::__back_spare(&raw const (*this).__map_.base) != 0 {
                __split_buffer_9bdb::emplace_back_fe2e(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_5345::allocate(a, 42),
                );
            } else {
                __split_buffer_9bdb::emplace_front_720b(
                    &raw mut (*this).__map_,
                    &mut allocator_traits_5345::allocate(a, 42),
                );
                // Done allocating, reorder capacity
                let mut pt_2 = *__split_buffer_9bdb::front(&raw mut (*this).__map_);
                __split_buffer_9bdb::pop_front(&raw mut (*this).__map_);
                __split_buffer_9bdb::emplace_back_eba4(&raw mut (*this).__map_, &raw mut pt_2);
            }
        } else {
            let mut buf = rt::room!(__split_buffer_9bdb);
            __split_buffer_9bdb::ctor(
                &raw mut buf,
                2usize
                    .wrapping_mul(__split_buffer_pointer_layout_4cc0::capacity(&raw const (*this).__map_.base))
                    .max(1),
                __split_buffer_pointer_layout_4cc0::size(&raw const (*this).__map_.base),
                *__split_buffer_pointer_layout_4cc0::__get_allocator(&raw mut (*this).__map_.base),
            );
            let ___buf = rt::guard(&raw mut buf);
            let mut hold = __Cr_unique_ptr_1a6d_81a6d::new_4e5d(
                allocator_traits_5345::allocate(a, 42),
                __allocator_destructor_0651::new(a, 42),
            );
            let ___hold = rt::guard(&raw mut hold);
            __split_buffer_9bdb::emplace_back_fe2e(&raw mut buf, &mut __Cr_unique_ptr_1a6d_81a6d::get(&raw const hold));
            __Cr_unique_ptr_1a6d_81a6d::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout_4cc0::end(&raw mut (*this).__map_.base);
            while i != __split_buffer_pointer_layout_4cc0::begin(&raw mut (*this).__map_.base) {
                i = i.sub(1);
                __split_buffer_9bdb::emplace_front_254c(&raw mut buf, i);
            }
            __split_buffer_9bdb::__swap_without_allocator(&raw mut (*this).__map_, &raw mut buf);
        }
    }
}

impl deque_i32 {
    pub unsafe fn pop_front(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:2192: libc++ Hardening assertion !empty() failed: deque::pop_front called on an empty deque\n"
                    .as_ptr()
            )
        );
        let old_sz = Self::size(this);
        let a: *mut allocator_i32 = Self::__alloc(this);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        (*this).__start_ = (*this).__start_.wrapping_add(1);
        Self::__maybe_remove_front_spare(this, true);
    }
}

impl deque_State_ptr {
    pub unsafe fn pop_front(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:2192: libc++ Hardening assertion !empty() failed: deque::pop_front called on an empty deque\n"
                    .as_ptr()
            )
        );
        let old_sz = Self::size(this);
        let a: *mut allocator_State_ptr = Self::__alloc(this);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        (*this).__start_ = (*this).__start_.wrapping_add(1);
        Self::__maybe_remove_front_spare(this, true);
    }
}

impl deque_WalkState_bool {
    pub unsafe fn pop_back(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:2206: libc++ Hardening assertion !empty() failed: deque::pop_back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let old_sz = Self::size(this);
        let a: *mut allocator_WalkState_bool = Self::__alloc(this);
        let p: usize = Self::size(this).wrapping_add((*this).__start_).wrapping_sub(1);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        Self::__maybe_remove_back_spare(this, true);
    }
}

impl deque_WalkState_i32 {
    pub unsafe fn pop_back(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:2206: libc++ Hardening assertion !empty() failed: deque::pop_back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let old_sz = Self::size(this);
        let a: *mut allocator_WalkState_i32 = Self::__alloc(this);
        let p: usize = Self::size(this).wrapping_add((*this).__start_).wrapping_sub(1);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        Self::__maybe_remove_back_spare(this, true);
    }
}

impl deque_WalkState_Frag {
    pub unsafe fn pop_back(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:2206: libc++ Hardening assertion !empty() failed: deque::pop_back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let old_sz = Self::size(this);
        let a: *mut allocator_WalkState_Frag = Self::__alloc(this);
        let p: usize = Self::size(this).wrapping_add((*this).__start_).wrapping_sub(1);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        Self::__maybe_remove_back_spare(this, true);
    }
}

impl deque_WalkState_Info_ptr {
    pub unsafe fn pop_back(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:2206: libc++ Hardening assertion !empty() failed: deque::pop_back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let old_sz = Self::size(this);
        let a: *mut allocator_WalkState_Info_ptr = Self::__alloc(this);
        let p: usize = Self::size(this).wrapping_add((*this).__start_).wrapping_sub(1);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        Self::__maybe_remove_back_spare(this, true);
    }
}

impl deque_WalkState_Regexp_ptr {
    pub unsafe fn pop_back(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:2206: libc++ Hardening assertion !empty() failed: deque::pop_back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let old_sz = Self::size(this);
        let a: *mut allocator_WalkState_Regexp_ptr = Self::__alloc(this);
        let p: usize = Self::size(this).wrapping_add((*this).__start_).wrapping_sub(1);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        Self::__maybe_remove_back_spare(this, true);
    }
}

impl deque_SnapshotData_8e98 {
    pub unsafe fn pop_back(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:2206: libc++ Hardening assertion !empty() failed: deque::pop_back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let old_sz = Self::size(this);
        let a: *mut internal_RecyclingZoneAllocator_SnapshotData_afc60 = Self::__alloc(this);
        let p: usize = Self::size(this).wrapping_add((*this).__start_).wrapping_sub(1);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        Self::__maybe_remove_back_spare(this, true);
    }
}

impl deque_SnapshotData_c5c1 {
    pub unsafe fn pop_back(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:2206: libc++ Hardening assertion !empty() failed: deque::pop_back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let old_sz = Self::size(this);
        let a: *mut internal_RecyclingZoneAllocator_SnapshotData_c3ea9 = Self::__alloc(this);
        let p: usize = Self::size(this).wrapping_add((*this).__start_).wrapping_sub(1);
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        Self::__maybe_remove_back_spare(this, true);
    }
}

impl deque_unique_ptr_Task {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __c: *mut Self) {
        __split_buffer_6380::swap(&raw mut (*this).__map_, &raw mut (*__c).__map_);
        swap_usize(&raw mut (*this).__start_, &raw mut (*__c).__start_);
        swap_usize(Self::__size(this), Self::__size(__c));
    }
}

impl deque_Input {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut allocator_Input = Self::__alloc(this);
        let mut i = Self::begin(this);
        let e = Self::end(this);
        while !op_eq___deque_iterator_Input_Input_ptr_e4fd_ref(i, e) {
            allocator_traits_allocator_Input::destroy_Input_0(*a, i.op_deref());
            __deque_iterator_Input_Input_ptr_e4fd::op_inc(&raw mut i);
        }
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_cef7::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits_allocator_Input::deallocate(
                a,
                *__split_buffer_Input_ptr_0606::front(&raw mut (*this).__map_),
                12,
            );
            __split_buffer_Input_ptr_0606::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_cef7::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (12isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 12;
            }
            _ => {}
        }
    }
}

impl deque_State_ptr {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut allocator_State_ptr = Self::__alloc(this);
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_2344::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits_allocator_State_ptr::deallocate(
                a,
                *__split_buffer_State_ptr_ptr_ad53::front(&raw mut (*this).__map_),
                64,
            );
            __split_buffer_State_ptr_ptr_ad53::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_2344::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (64isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 64;
            }
            _ => {}
        }
    }
}

impl deque_Thread {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut allocator_Thread = Self::__alloc(this);
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_f858::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits_allocator_Thread::deallocate(
                a,
                *__split_buffer_Thread_ptr_c500::front(&raw mut (*this).__map_),
                32,
            );
            __split_buffer_Thread_ptr_c500::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_f858::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (32isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 32;
            }
            _ => {}
        }
    }
}

impl deque_WalkState_bool {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut allocator_WalkState_bool = Self::__alloc(this);
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_e188::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits_allocator_WalkState_bool::deallocate(
                a,
                *__split_buffer_a5e9::front(&raw mut (*this).__map_),
                21,
            );
            __split_buffer_a5e9::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_e188::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (21isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 21;
            }
            _ => {}
        }
    }
}

impl deque_WalkState_i32 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut allocator_WalkState_i32 = Self::__alloc(this);
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_3187::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits_allocator_WalkState_i32::deallocate(
                a,
                *__split_buffer_f77b::front(&raw mut (*this).__map_),
                16,
            );
            __split_buffer_f77b::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_3187::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (16isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 16;
            }
            _ => {}
        }
    }
}

impl deque_WalkState_Frag {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut allocator_WalkState_Frag = Self::__alloc(this);
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_7878::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits_allocator_WalkState_Frag::deallocate(
                a,
                *__split_buffer_5282::front(&raw mut (*this).__map_),
                7,
            );
            __split_buffer_5282::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_7878::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (7isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 7;
            }
            _ => {}
        }
    }
}

impl deque_WalkState_Info_ptr {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut allocator_WalkState_Info_ptr = Self::__alloc(this);
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_84e0::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits_allocator_WalkState_Info_ptr::deallocate(
                a,
                *__split_buffer_9531::front(&raw mut (*this).__map_),
                10,
            );
            __split_buffer_9531::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_84e0::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (10isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 10;
            }
            _ => {}
        }
    }
}

impl deque_WalkState_Regexp_ptr {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut allocator_WalkState_Regexp_ptr = Self::__alloc(this);
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_ae44::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits_allocator_WalkState_Regexp_ptr::deallocate(
                a,
                *__split_buffer_9ecf::front(&raw mut (*this).__map_),
                10,
            );
            __split_buffer_9ecf::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_ae44::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (10isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 10;
            }
            _ => {}
        }
    }
}

impl deque_FrameStateDescriptor_ptr {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut allocator_FrameStateDescriptor_ptr = Self::__alloc(this);
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_fbea::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits_aade::deallocate(a, *__split_buffer_e804::front(&raw mut (*this).__map_), 64);
            __split_buffer_e804::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_fbea::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (64isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 64;
            }
            _ => {}
        }
    }
}

impl deque_Instruction_ptr {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut allocator_Instruction_ptr = Self::__alloc(this);
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_c7ef::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits_allocator_Instruction_ptr::deallocate(
                a,
                *__split_buffer_30b5::front(&raw mut (*this).__map_),
                64,
            );
            __split_buffer_30b5::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_c7ef::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (64isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 64;
            }
            _ => {}
        }
    }
}

impl deque_SnapshotData_8e98 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut internal_RecyclingZoneAllocator_SnapshotData_afc60 = Self::__alloc(this);
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_b24e::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits_cd1c::deallocate(
                a,
                *__split_buffer_SnapshotData_ptr_2d31::front(&raw mut (*this).__map_),
                16,
            );
            __split_buffer_SnapshotData_ptr_2d31::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_b24e::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (16isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 16;
            }
            _ => {}
        }
    }
}

impl deque_SnapshotData_5e71 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut internal_RecyclingZoneAllocator_SnapshotData_c6dd6 = Self::__alloc(this);
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_daee::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits_c2ff::deallocate(
                a,
                *__split_buffer_SnapshotData_ptr_a65f::front(&raw mut (*this).__map_),
                16,
            );
            __split_buffer_SnapshotData_ptr_a65f::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_daee::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (16isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 16;
            }
            _ => {}
        }
    }
}

impl deque_SnapshotData_c5c1 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut internal_RecyclingZoneAllocator_SnapshotData_c3ea9 = Self::__alloc(this);
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_a6c0::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits_4450::deallocate(
                a,
                *__split_buffer_SnapshotData_ptr_c39b::front(&raw mut (*this).__map_),
                16,
            );
            __split_buffer_SnapshotData_ptr_c39b::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_a6c0::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (16isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 16;
            }
            _ => {}
        }
    }
}

impl deque_64c9 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut RecyclingZoneAllocator_SnapshotTableEntry_bool_KeyData = Self::__alloc(this);
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_0d72::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits_e613::deallocate(a, *__split_buffer_0eb8::front(&raw mut (*this).__map_), 32);
            __split_buffer_0eb8::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_0d72::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (32isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 32;
            }
            _ => {}
        }
    }
}

impl deque_fa0c {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut RecyclingZoneAllocator_SnapshotTableEntry_i32_Data = Self::__alloc(this);
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_9c7c::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits_bf4c::deallocate(a, *__split_buffer_365d::front(&raw mut (*this).__map_), 32);
            __split_buffer_365d::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_9c7c::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (32isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 32;
            }
            _ => {}
        }
    }
}

impl deque_54c6 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let a: *mut RecyclingZoneAllocator_SnapshotTableEntry_i32_NoKeyData = Self::__alloc(this);
        *Self::__size(this) = 0;
        while __split_buffer_pointer_layout_4cc0::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits_5345::deallocate(a, *__split_buffer_9bdb::front(&raw mut (*this).__map_), 42);
            __split_buffer_9bdb::pop_front(&raw mut (*this).__map_);
        }
        match __split_buffer_pointer_layout_4cc0::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (42isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 42;
            }
            _ => {}
        }
    }
}

#[inline]
pub unsafe fn swap_unique_ptr_Task_d3fe(__x: *mut deque_unique_ptr_Task, __y: *mut deque_unique_ptr_Task) {
    deque_unique_ptr_Task::swap(__x, __y);
}
