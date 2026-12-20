// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/move_iterator.h

use crate::experimental::fuzztests::modules_fuzztest::{
    DriverActionSpec, EdgeSpec, SourceModuleSpec, StmtSpec, SyntheticModuleKind,
};
use crate::lib::__iterator::iter_move::iter_move;
use crate::lib::json::value::Value;
use crate::src::compiler::backend::instruction::{FrameStateDescriptor, Instruction};
use crate::test_::unittests::copies::src::compiler::turboshaft::snapshot_table::{
    SnapshotTableEntry_bool_KeyData, SnapshotTableEntry_i32_Data, SnapshotTableEntry_i32_NoKeyData,
    SnapshotTable_bool_KeyData_SnapshotData, SnapshotTable_i32_Data_SnapshotData, SnapshotTable_i32_SnapshotData,
};
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::FuzzBinopOp;
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{FieldType, Module, RecursionGroup, SubType, ValType};
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::{FuzzTest, FuzzTestFuzzerImpl_Input};
use crate::third_party::re2::src::re2::dfa::DFA_State;
use crate::third_party::re2::src::re2::nfa::NFA_Thread;
use crate::third_party::re2::src::re2::walker::{
    WalkState_Frag, WalkState_Info_ptr, WalkState_Regexp_ptr, WalkState_bool, WalkState_i32,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_Value_ptr {
    pub __current_: *mut Value,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_FuzzTest_ptr_ptr {
    pub __current_: *mut *mut FuzzTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_Input_ptr_ptr {
    pub __current_: *mut *mut FuzzTestFuzzerImpl_Input,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_State_ptr_ptr_ptr {
    pub __current_: *mut *mut *mut DFA_State,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_Thread_ptr_ptr {
    pub __current_: *mut *mut NFA_Thread,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_WalkState_bool_ptr_ptr {
    pub __current_: *mut *mut WalkState_bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_WalkState_i32_ptr_ptr {
    pub __current_: *mut *mut WalkState_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_WalkState_Frag_ptr_ptr {
    pub __current_: *mut *mut WalkState_Frag,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_WalkState_Info_ptr_ptr_ptr {
    pub __current_: *mut *mut WalkState_Info_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_WalkState_Regexp_ptr_ptr_ptr {
    pub __current_: *mut *mut WalkState_Regexp_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_u8_ptr {
    pub __current_: *mut u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_u16_ptr {
    pub __current_: *mut u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_DriverActionSpec_ptr {
    pub __current_: *mut DriverActionSpec,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_EdgeSpec_ptr {
    pub __current_: *mut EdgeSpec,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_SourceModuleSpec_ptr {
    pub __current_: *mut SourceModuleSpec,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_StmtSpec_ptr {
    pub __current_: *mut StmtSpec,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_SyntheticModuleKind_ptr {
    pub __current_: *mut SyntheticModuleKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_FrameStateDescriptor_ptr_ptr_ptr {
    pub __current_: *mut *mut *mut FrameStateDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_Instruction_ptr_ptr_ptr {
    pub __current_: *mut *mut *mut Instruction,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_move_iterator_SnapshotData_ptr_ptr_736d4 {
    pub __current_: *mut *mut SnapshotTable_bool_KeyData_SnapshotData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_move_iterator_SnapshotData_ptr_ptr_360d7 {
    pub __current_: *mut *mut SnapshotTable_i32_Data_SnapshotData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_move_iterator_SnapshotData_ptr_ptr_80491 {
    pub __current_: *mut *mut SnapshotTable_i32_SnapshotData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_2a0b {
    pub __current_: *mut *mut SnapshotTableEntry_bool_KeyData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_bfe2 {
    pub __current_: *mut *mut SnapshotTableEntry_i32_Data,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_ba83 {
    pub __current_: *mut *mut SnapshotTableEntry_i32_NoKeyData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_FuzzBinopOp_ptr {
    pub __current_: *mut FuzzBinopOp,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_FieldType_ptr {
    pub __current_: *mut FieldType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_Module_ptr {
    pub __current_: *mut Module,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_RecursionGroup_ptr {
    pub __current_: *mut RecursionGroup,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_SubType_ptr {
    pub __current_: *mut SubType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_ValType_ptr {
    pub __current_: *mut ValType,
}

impl move_iterator_Value_ptr {
    #[inline]
    pub unsafe fn new(__i: *mut Value) -> Self { Self { __current_: __i } }
}

impl move_iterator_FuzzTest_ptr_ptr {
    #[inline]
    pub unsafe fn new(__i: *mut *mut FuzzTest) -> Self { Self { __current_: __i } }
}

impl move_iterator_Input_ptr_ptr {
    #[inline]
    pub unsafe fn new(__i: *mut *mut FuzzTestFuzzerImpl_Input) -> Self { Self { __current_: __i } }
}

impl move_iterator_State_ptr_ptr_ptr {
    #[inline]
    pub unsafe fn new(__i: *mut *mut *mut DFA_State) -> Self { Self { __current_: __i } }
}

impl move_iterator_Thread_ptr_ptr {
    #[inline]
    pub unsafe fn new(__i: *mut *mut NFA_Thread) -> Self { Self { __current_: __i } }
}

impl move_iterator_WalkState_bool_ptr_ptr {
    #[inline]
    pub unsafe fn new(__i: *mut *mut WalkState_bool) -> Self { Self { __current_: __i } }
}

impl move_iterator_WalkState_i32_ptr_ptr {
    #[inline]
    pub unsafe fn new(__i: *mut *mut WalkState_i32) -> Self { Self { __current_: __i } }
}

impl move_iterator_WalkState_Frag_ptr_ptr {
    #[inline]
    pub unsafe fn new(__i: *mut *mut WalkState_Frag) -> Self { Self { __current_: __i } }
}

impl move_iterator_WalkState_Info_ptr_ptr_ptr {
    #[inline]
    pub unsafe fn new(__i: *mut *mut WalkState_Info_ptr) -> Self { Self { __current_: __i } }
}

impl move_iterator_WalkState_Regexp_ptr_ptr_ptr {
    #[inline]
    pub unsafe fn new(__i: *mut *mut WalkState_Regexp_ptr) -> Self { Self { __current_: __i } }
}

impl move_iterator_u8_ptr {
    #[inline]
    pub unsafe fn new(__i: *mut u8) -> Self { Self { __current_: __i } }
}

impl move_iterator_u16_ptr {
    #[inline]
    pub unsafe fn new(__i: *mut u16) -> Self { Self { __current_: __i } }
}

impl move_iterator_DriverActionSpec_ptr {
    #[inline]
    pub unsafe fn new(__i: *mut DriverActionSpec) -> Self { Self { __current_: __i } }
}

impl move_iterator_EdgeSpec_ptr {
    #[inline]
    pub unsafe fn new(__i: *mut EdgeSpec) -> Self { Self { __current_: __i } }
}

impl move_iterator_SourceModuleSpec_ptr {
    #[inline]
    pub unsafe fn new(__i: *mut SourceModuleSpec) -> Self { Self { __current_: __i } }
}

impl move_iterator_StmtSpec_ptr {
    #[inline]
    pub unsafe fn new(__i: *mut StmtSpec) -> Self { Self { __current_: __i } }
}

impl move_iterator_SyntheticModuleKind_ptr {
    #[inline]
    pub unsafe fn new(__i: *mut SyntheticModuleKind) -> Self { Self { __current_: __i } }
}

impl move_iterator_FrameStateDescriptor_ptr_ptr_ptr {
    #[inline]
    pub unsafe fn new(__i: *mut *mut *mut FrameStateDescriptor) -> Self { Self { __current_: __i } }
}

impl move_iterator_Instruction_ptr_ptr_ptr {
    #[inline]
    pub unsafe fn new(__i: *mut *mut *mut Instruction) -> Self { Self { __current_: __i } }
}

impl __Cr_move_iterator_SnapshotData_ptr_ptr_736d4 {
    #[inline]
    pub unsafe fn new(__i: *mut *mut SnapshotTable_bool_KeyData_SnapshotData) -> Self { Self { __current_: __i } }
}

impl __Cr_move_iterator_SnapshotData_ptr_ptr_360d7 {
    #[inline]
    pub unsafe fn new(__i: *mut *mut SnapshotTable_i32_Data_SnapshotData) -> Self { Self { __current_: __i } }
}

impl __Cr_move_iterator_SnapshotData_ptr_ptr_80491 {
    #[inline]
    pub unsafe fn new(__i: *mut *mut SnapshotTable_i32_SnapshotData) -> Self { Self { __current_: __i } }
}

impl move_iterator_2a0b {
    #[inline]
    pub unsafe fn new(__i: *mut *mut SnapshotTableEntry_bool_KeyData) -> Self { Self { __current_: __i } }
}

impl move_iterator_bfe2 {
    #[inline]
    pub unsafe fn new(__i: *mut *mut SnapshotTableEntry_i32_Data) -> Self { Self { __current_: __i } }
}

impl move_iterator_ba83 {
    #[inline]
    pub unsafe fn new(__i: *mut *mut SnapshotTableEntry_i32_NoKeyData) -> Self { Self { __current_: __i } }
}

impl move_iterator_FuzzBinopOp_ptr {
    #[inline]
    pub unsafe fn new(__i: *mut FuzzBinopOp) -> Self { Self { __current_: __i } }
}

impl move_iterator_FieldType_ptr {
    #[inline]
    pub unsafe fn new(__i: *mut FieldType) -> Self { Self { __current_: __i } }
}

impl move_iterator_Module_ptr {
    #[inline]
    pub unsafe fn new(__i: *mut Module) -> Self { Self { __current_: __i } }
}

impl move_iterator_RecursionGroup_ptr {
    #[inline]
    pub unsafe fn new(__i: *mut RecursionGroup) -> Self { Self { __current_: __i } }
}

impl move_iterator_SubType_ptr {
    #[inline]
    pub unsafe fn new(__i: *mut SubType) -> Self { Self { __current_: __i } }
}

impl move_iterator_ValType_ptr {
    #[inline]
    pub unsafe fn new(__i: *mut ValType) -> Self { Self { __current_: __i } }
}

impl move_iterator_Value_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_FuzzTest_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_Input_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_State_ptr_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_Thread_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_WalkState_bool_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_WalkState_i32_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_WalkState_Frag_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_WalkState_Info_ptr_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_WalkState_Regexp_ptr_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_u8_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_u16_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_DriverActionSpec_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_EdgeSpec_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_SourceModuleSpec_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_StmtSpec_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_SyntheticModuleKind_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_FrameStateDescriptor_ptr_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_Instruction_ptr_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl __Cr_move_iterator_SnapshotData_ptr_ptr_736d4 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl __Cr_move_iterator_SnapshotData_ptr_ptr_360d7 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl __Cr_move_iterator_SnapshotData_ptr_ptr_80491 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_2a0b {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_bfe2 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_ba83 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_FuzzBinopOp_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_FieldType_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_Module_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_RecursionGroup_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_SubType_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_ValType_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_Value_ptr {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut Value { &raw const (*this).__current_ }
}

impl move_iterator_FuzzTest_ptr_ptr {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut FuzzTest { &raw const (*this).__current_ }
}

impl move_iterator_Input_ptr_ptr {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut FuzzTestFuzzerImpl_Input { &raw const (*this).__current_ }
}

impl move_iterator_State_ptr_ptr_ptr {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut *mut DFA_State { &raw const (*this).__current_ }
}

impl move_iterator_Thread_ptr_ptr {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut NFA_Thread { &raw const (*this).__current_ }
}

impl move_iterator_WalkState_bool_ptr_ptr {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut WalkState_bool { &raw const (*this).__current_ }
}

impl move_iterator_WalkState_i32_ptr_ptr {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut WalkState_i32 { &raw const (*this).__current_ }
}

impl move_iterator_WalkState_Frag_ptr_ptr {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut WalkState_Frag { &raw const (*this).__current_ }
}

impl move_iterator_WalkState_Info_ptr_ptr_ptr {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut WalkState_Info_ptr { &raw const (*this).__current_ }
}

impl move_iterator_WalkState_Regexp_ptr_ptr_ptr {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut WalkState_Regexp_ptr { &raw const (*this).__current_ }
}

impl move_iterator_u8_ptr {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut u8 { &raw const (*this).__current_ }
}

impl move_iterator_u16_ptr {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut u16 { &raw const (*this).__current_ }
}

impl move_iterator_DriverActionSpec_ptr {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut DriverActionSpec { &raw const (*this).__current_ }
}

impl move_iterator_EdgeSpec_ptr {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut EdgeSpec { &raw const (*this).__current_ }
}

impl move_iterator_SourceModuleSpec_ptr {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut SourceModuleSpec { &raw const (*this).__current_ }
}

impl move_iterator_StmtSpec_ptr {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut StmtSpec { &raw const (*this).__current_ }
}

impl move_iterator_SyntheticModuleKind_ptr {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut SyntheticModuleKind { &raw const (*this).__current_ }
}

impl move_iterator_FrameStateDescriptor_ptr_ptr_ptr {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut *mut FrameStateDescriptor {
        &raw const (*this).__current_
    }
}

impl move_iterator_Instruction_ptr_ptr_ptr {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut *mut Instruction { &raw const (*this).__current_ }
}

impl __Cr_move_iterator_SnapshotData_ptr_ptr_736d4 {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut SnapshotTable_bool_KeyData_SnapshotData {
        &raw const (*this).__current_
    }
}

impl __Cr_move_iterator_SnapshotData_ptr_ptr_360d7 {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut SnapshotTable_i32_Data_SnapshotData {
        &raw const (*this).__current_
    }
}

impl __Cr_move_iterator_SnapshotData_ptr_ptr_80491 {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut SnapshotTable_i32_SnapshotData {
        &raw const (*this).__current_
    }
}

impl move_iterator_2a0b {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut SnapshotTableEntry_bool_KeyData {
        &raw const (*this).__current_
    }
}

impl move_iterator_bfe2 {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut SnapshotTableEntry_i32_Data {
        &raw const (*this).__current_
    }
}

impl move_iterator_ba83 {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut SnapshotTableEntry_i32_NoKeyData {
        &raw const (*this).__current_
    }
}

impl move_iterator_FuzzBinopOp_ptr {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut FuzzBinopOp { &raw const (*this).__current_ }
}

impl move_iterator_FieldType_ptr {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut FieldType { &raw const (*this).__current_ }
}

impl move_iterator_Module_ptr {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut Module { &raw const (*this).__current_ }
}

impl move_iterator_RecursionGroup_ptr {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut RecursionGroup { &raw const (*this).__current_ }
}

impl move_iterator_SubType_ptr {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut SubType { &raw const (*this).__current_ }
}

impl move_iterator_ValType_ptr {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut ValType { &raw const (*this).__current_ }
}

impl move_iterator_Value_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut Value { iter_move.call_Value_ptr_ref((*this).__current_) }
}

impl move_iterator_FuzzTest_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut FuzzTest {
        iter_move.call_FuzzTest_ptr_ptr_ref((*this).__current_)
    }
}

impl move_iterator_Input_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut FuzzTestFuzzerImpl_Input {
        iter_move.call_Input_ptr_ptr_ref((*this).__current_)
    }
}

impl move_iterator_State_ptr_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut *mut DFA_State {
        iter_move.call_State_ptr_ptr_ptr_ref((*this).__current_)
    }
}

impl move_iterator_Thread_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut NFA_Thread {
        iter_move.call_Thread_ptr_ptr_ref((*this).__current_)
    }
}

impl move_iterator_WalkState_bool_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut WalkState_bool {
        iter_move.call_WalkState_bool_ptr_ptr_ref((*this).__current_)
    }
}

impl move_iterator_WalkState_i32_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut WalkState_i32 {
        iter_move.call_WalkState_i32_ptr_ptr_ref((*this).__current_)
    }
}

impl move_iterator_WalkState_Frag_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut WalkState_Frag {
        iter_move.call_WalkState_Frag_ptr_ptr_ref((*this).__current_)
    }
}

impl move_iterator_WalkState_Info_ptr_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut WalkState_Info_ptr {
        iter_move.call_WalkState_Info_ptr_ptr_ptr_ref((*this).__current_)
    }
}

impl move_iterator_WalkState_Regexp_ptr_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut WalkState_Regexp_ptr {
        iter_move.call_WalkState_Regexp_ptr_ptr_ptr_ref((*this).__current_)
    }
}

impl move_iterator_u8_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut u8 { iter_move.call_u8_ptr_ref((*this).__current_) }
}

impl move_iterator_u16_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut u16 { iter_move.call_u16_ptr_ref((*this).__current_) }
}

impl move_iterator_DriverActionSpec_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut DriverActionSpec {
        iter_move.call_DriverActionSpec_ptr_ref((*this).__current_)
    }
}

impl move_iterator_EdgeSpec_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut EdgeSpec { iter_move.call_EdgeSpec_ptr_ref((*this).__current_) }
}

impl move_iterator_SourceModuleSpec_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut SourceModuleSpec {
        iter_move.call_SourceModuleSpec_ptr_ref((*this).__current_)
    }
}

impl move_iterator_StmtSpec_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut StmtSpec { iter_move.call_StmtSpec_ptr_ref((*this).__current_) }
}

impl move_iterator_SyntheticModuleKind_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut SyntheticModuleKind {
        iter_move.call_SyntheticModuleKind_ptr_ref((*this).__current_)
    }
}

impl move_iterator_FrameStateDescriptor_ptr_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut *mut FrameStateDescriptor {
        iter_move.call_6b6d((*this).__current_)
    }
}

impl move_iterator_Instruction_ptr_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut *mut Instruction {
        iter_move.call_Instruction_ptr_ptr_ptr_ref((*this).__current_)
    }
}

impl __Cr_move_iterator_SnapshotData_ptr_ptr_736d4 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut SnapshotTable_bool_KeyData_SnapshotData {
        iter_move.__iter_move_call_SnapshotData_ptr_ptr_ref_SnapshotData_ptr_ptr_ref_const_73_c5e2f((*this).__current_)
    }
}

impl __Cr_move_iterator_SnapshotData_ptr_ptr_360d7 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut SnapshotTable_i32_Data_SnapshotData {
        iter_move.__iter_move_call_SnapshotData_ptr_ptr_ref_SnapshotData_ptr_ptr_ref_const_73_15fff((*this).__current_)
    }
}

impl __Cr_move_iterator_SnapshotData_ptr_ptr_80491 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut SnapshotTable_i32_SnapshotData {
        iter_move.__iter_move_call_SnapshotData_ptr_ptr_ref_SnapshotData_ptr_ptr_ref_const_73_31dde((*this).__current_)
    }
}

impl move_iterator_2a0b {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut SnapshotTableEntry_bool_KeyData {
        iter_move.call_2408((*this).__current_)
    }
}

impl move_iterator_bfe2 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut SnapshotTableEntry_i32_Data {
        iter_move.call_b7b8((*this).__current_)
    }
}

impl move_iterator_ba83 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut SnapshotTableEntry_i32_NoKeyData {
        iter_move.call_153a((*this).__current_)
    }
}

impl move_iterator_FuzzBinopOp_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut FuzzBinopOp {
        iter_move.call_FuzzBinopOp_ptr_ref((*this).__current_)
    }
}

impl move_iterator_FieldType_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut FieldType { iter_move.call_FieldType_ptr_ref((*this).__current_) }
}

impl move_iterator_Module_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut Module { iter_move.call_Module_ptr_ref((*this).__current_) }
}

impl move_iterator_RecursionGroup_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut RecursionGroup {
        iter_move.call_RecursionGroup_ptr_ref((*this).__current_)
    }
}

impl move_iterator_SubType_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut SubType { iter_move.call_SubType_ptr_ref((*this).__current_) }
}

impl move_iterator_ValType_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut ValType { iter_move.call_ValType_ptr_ref((*this).__current_) }
}

#[inline]
pub unsafe fn op_sub_Value_ptr_Value_ptr(
    __x: *const move_iterator_Value_ptr,
    __y: *const move_iterator_Value_ptr,
) -> isize {
    rt::ptr_diff(*move_iterator_Value_ptr::base(__x), *move_iterator_Value_ptr::base(__y))
}

#[inline]
pub unsafe fn op_sub_FuzzTest_ptr_ptr_c13c(
    __x: *const move_iterator_FuzzTest_ptr_ptr,
    __y: *const move_iterator_FuzzTest_ptr_ptr,
) -> isize {
    rt::ptr_diff(*move_iterator_FuzzTest_ptr_ptr::base(__x), *move_iterator_FuzzTest_ptr_ptr::base(__y))
}

#[inline]
pub unsafe fn op_sub_Input_ptr_ptr_Input_ptr_ptr(
    __x: *const move_iterator_Input_ptr_ptr,
    __y: *const move_iterator_Input_ptr_ptr,
) -> isize {
    rt::ptr_diff(*move_iterator_Input_ptr_ptr::base(__x), *move_iterator_Input_ptr_ptr::base(__y))
}

#[inline]
pub unsafe fn op_sub_e8ce(
    __x: *const move_iterator_State_ptr_ptr_ptr,
    __y: *const move_iterator_State_ptr_ptr_ptr,
) -> isize {
    rt::ptr_diff(*move_iterator_State_ptr_ptr_ptr::base(__x), *move_iterator_State_ptr_ptr_ptr::base(__y))
}

#[inline]
pub unsafe fn op_sub_Thread_ptr_ptr_Thread_ptr_ptr(
    __x: *const move_iterator_Thread_ptr_ptr,
    __y: *const move_iterator_Thread_ptr_ptr,
) -> isize {
    rt::ptr_diff(*move_iterator_Thread_ptr_ptr::base(__x), *move_iterator_Thread_ptr_ptr::base(__y))
}

#[inline]
pub unsafe fn op_sub_5c67(
    __x: *const move_iterator_WalkState_bool_ptr_ptr,
    __y: *const move_iterator_WalkState_bool_ptr_ptr,
) -> isize {
    rt::ptr_diff(*move_iterator_WalkState_bool_ptr_ptr::base(__x), *move_iterator_WalkState_bool_ptr_ptr::base(__y))
}

#[inline]
pub unsafe fn op_sub_0ca9(
    __x: *const move_iterator_WalkState_i32_ptr_ptr,
    __y: *const move_iterator_WalkState_i32_ptr_ptr,
) -> isize {
    rt::ptr_diff(*move_iterator_WalkState_i32_ptr_ptr::base(__x), *move_iterator_WalkState_i32_ptr_ptr::base(__y))
}

#[inline]
pub unsafe fn op_sub_e8b3(
    __x: *const move_iterator_WalkState_Frag_ptr_ptr,
    __y: *const move_iterator_WalkState_Frag_ptr_ptr,
) -> isize {
    rt::ptr_diff(*move_iterator_WalkState_Frag_ptr_ptr::base(__x), *move_iterator_WalkState_Frag_ptr_ptr::base(__y))
}

#[inline]
pub unsafe fn op_sub_71fd(
    __x: *const move_iterator_WalkState_Info_ptr_ptr_ptr,
    __y: *const move_iterator_WalkState_Info_ptr_ptr_ptr,
) -> isize {
    rt::ptr_diff(
        *move_iterator_WalkState_Info_ptr_ptr_ptr::base(__x),
        *move_iterator_WalkState_Info_ptr_ptr_ptr::base(__y),
    )
}

#[inline]
pub unsafe fn op_sub_1ba6(
    __x: *const move_iterator_WalkState_Regexp_ptr_ptr_ptr,
    __y: *const move_iterator_WalkState_Regexp_ptr_ptr_ptr,
) -> isize {
    rt::ptr_diff(
        *move_iterator_WalkState_Regexp_ptr_ptr_ptr::base(__x),
        *move_iterator_WalkState_Regexp_ptr_ptr_ptr::base(__y),
    )
}

#[inline]
pub unsafe fn op_sub_u8_ptr_u8_ptr(__x: *const move_iterator_u8_ptr, __y: *const move_iterator_u8_ptr) -> isize {
    rt::ptr_diff(*move_iterator_u8_ptr::base(__x), *move_iterator_u8_ptr::base(__y))
}

#[inline]
pub unsafe fn op_sub_u16_ptr_u16_ptr(__x: *const move_iterator_u16_ptr, __y: *const move_iterator_u16_ptr) -> isize {
    rt::ptr_diff(*move_iterator_u16_ptr::base(__x), *move_iterator_u16_ptr::base(__y))
}

#[inline]
pub unsafe fn op_sub_8c3e(
    __x: *const move_iterator_DriverActionSpec_ptr,
    __y: *const move_iterator_DriverActionSpec_ptr,
) -> isize {
    rt::ptr_diff(*move_iterator_DriverActionSpec_ptr::base(__x), *move_iterator_DriverActionSpec_ptr::base(__y))
}

#[inline]
pub unsafe fn op_sub_EdgeSpec_ptr_EdgeSpec_ptr(
    __x: *const move_iterator_EdgeSpec_ptr,
    __y: *const move_iterator_EdgeSpec_ptr,
) -> isize {
    rt::ptr_diff(*move_iterator_EdgeSpec_ptr::base(__x), *move_iterator_EdgeSpec_ptr::base(__y))
}

#[inline]
pub unsafe fn op_sub_9fb9(
    __x: *const move_iterator_SourceModuleSpec_ptr,
    __y: *const move_iterator_SourceModuleSpec_ptr,
) -> isize {
    rt::ptr_diff(*move_iterator_SourceModuleSpec_ptr::base(__x), *move_iterator_SourceModuleSpec_ptr::base(__y))
}

#[inline]
pub unsafe fn op_sub_StmtSpec_ptr_StmtSpec_ptr(
    __x: *const move_iterator_StmtSpec_ptr,
    __y: *const move_iterator_StmtSpec_ptr,
) -> isize {
    rt::ptr_diff(*move_iterator_StmtSpec_ptr::base(__x), *move_iterator_StmtSpec_ptr::base(__y))
}

#[inline]
pub unsafe fn op_sub_af07(
    __x: *const move_iterator_SyntheticModuleKind_ptr,
    __y: *const move_iterator_SyntheticModuleKind_ptr,
) -> isize {
    rt::ptr_diff(*move_iterator_SyntheticModuleKind_ptr::base(__x), *move_iterator_SyntheticModuleKind_ptr::base(__y))
}

#[inline]
pub unsafe fn op_sub_b3a2(
    __x: *const move_iterator_FrameStateDescriptor_ptr_ptr_ptr,
    __y: *const move_iterator_FrameStateDescriptor_ptr_ptr_ptr,
) -> isize {
    rt::ptr_diff(
        *move_iterator_FrameStateDescriptor_ptr_ptr_ptr::base(__x),
        *move_iterator_FrameStateDescriptor_ptr_ptr_ptr::base(__y),
    )
}

#[inline]
pub unsafe fn op_sub_9c04(
    __x: *const move_iterator_Instruction_ptr_ptr_ptr,
    __y: *const move_iterator_Instruction_ptr_ptr_ptr,
) -> isize {
    rt::ptr_diff(*move_iterator_Instruction_ptr_ptr_ptr::base(__x), *move_iterator_Instruction_ptr_ptr_ptr::base(__y))
}

#[inline]
pub unsafe fn op_sub_8ae8(
    __x: *const __Cr_move_iterator_SnapshotData_ptr_ptr_736d4,
    __y: *const __Cr_move_iterator_SnapshotData_ptr_ptr_736d4,
) -> isize {
    rt::ptr_diff(
        *__Cr_move_iterator_SnapshotData_ptr_ptr_736d4::base(__x),
        *__Cr_move_iterator_SnapshotData_ptr_ptr_736d4::base(__y),
    )
}

#[inline]
pub unsafe fn op_sub_6384(
    __x: *const __Cr_move_iterator_SnapshotData_ptr_ptr_360d7,
    __y: *const __Cr_move_iterator_SnapshotData_ptr_ptr_360d7,
) -> isize {
    rt::ptr_diff(
        *__Cr_move_iterator_SnapshotData_ptr_ptr_360d7::base(__x),
        *__Cr_move_iterator_SnapshotData_ptr_ptr_360d7::base(__y),
    )
}

#[inline]
pub unsafe fn op_sub_8194(
    __x: *const __Cr_move_iterator_SnapshotData_ptr_ptr_80491,
    __y: *const __Cr_move_iterator_SnapshotData_ptr_ptr_80491,
) -> isize {
    rt::ptr_diff(
        *__Cr_move_iterator_SnapshotData_ptr_ptr_80491::base(__x),
        *__Cr_move_iterator_SnapshotData_ptr_ptr_80491::base(__y),
    )
}

#[inline]
pub unsafe fn op_sub_ee6b(__x: *const move_iterator_2a0b, __y: *const move_iterator_2a0b) -> isize {
    rt::ptr_diff(*move_iterator_2a0b::base(__x), *move_iterator_2a0b::base(__y))
}

#[inline]
pub unsafe fn op_sub_b61f(__x: *const move_iterator_bfe2, __y: *const move_iterator_bfe2) -> isize {
    rt::ptr_diff(*move_iterator_bfe2::base(__x), *move_iterator_bfe2::base(__y))
}

#[inline]
pub unsafe fn op_sub_16d0(__x: *const move_iterator_ba83, __y: *const move_iterator_ba83) -> isize {
    rt::ptr_diff(*move_iterator_ba83::base(__x), *move_iterator_ba83::base(__y))
}

#[inline]
pub unsafe fn op_sub_FuzzBinopOp_ptr_FuzzBinopOp_ptr(
    __x: *const move_iterator_FuzzBinopOp_ptr,
    __y: *const move_iterator_FuzzBinopOp_ptr,
) -> isize {
    rt::ptr_diff(*move_iterator_FuzzBinopOp_ptr::base(__x), *move_iterator_FuzzBinopOp_ptr::base(__y))
}

#[inline]
pub unsafe fn op_sub_FieldType_ptr_FieldType_ptr(
    __x: *const move_iterator_FieldType_ptr,
    __y: *const move_iterator_FieldType_ptr,
) -> isize {
    rt::ptr_diff(*move_iterator_FieldType_ptr::base(__x), *move_iterator_FieldType_ptr::base(__y))
}

#[inline]
pub unsafe fn op_sub_Module_ptr_Module_ptr(
    __x: *const move_iterator_Module_ptr,
    __y: *const move_iterator_Module_ptr,
) -> isize {
    rt::ptr_diff(*move_iterator_Module_ptr::base(__x), *move_iterator_Module_ptr::base(__y))
}

#[inline]
pub unsafe fn op_sub_6a4d(
    __x: *const move_iterator_RecursionGroup_ptr,
    __y: *const move_iterator_RecursionGroup_ptr,
) -> isize {
    rt::ptr_diff(*move_iterator_RecursionGroup_ptr::base(__x), *move_iterator_RecursionGroup_ptr::base(__y))
}

#[inline]
pub unsafe fn op_sub_SubType_ptr_SubType_ptr(
    __x: *const move_iterator_SubType_ptr,
    __y: *const move_iterator_SubType_ptr,
) -> isize {
    rt::ptr_diff(*move_iterator_SubType_ptr::base(__x), *move_iterator_SubType_ptr::base(__y))
}

#[inline]
pub unsafe fn op_sub_ValType_ptr_ValType_ptr(
    __x: *const move_iterator_ValType_ptr,
    __y: *const move_iterator_ValType_ptr,
) -> isize {
    rt::ptr_diff(*move_iterator_ValType_ptr::base(__x), *move_iterator_ValType_ptr::base(__y))
}
