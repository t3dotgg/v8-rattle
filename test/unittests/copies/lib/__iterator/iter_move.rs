// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/iter_move.h

use crate::experimental::fuzztests::modules_fuzztest::{
    DriverActionSpec, EdgeSpec, SourceModuleSpec, StmtSpec, SyntheticModuleKind,
};
use crate::lib::__iterator::iter_move::__fn;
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

impl __fn {
    #[inline]
    pub unsafe fn call_Value_ptr_ref(self, __i: *mut Value) -> *mut Value { __i }

    #[inline]
    pub unsafe fn call_FuzzTest_ptr_ptr_ref(self, __i: *mut *mut FuzzTest) -> *mut *mut FuzzTest { __i }

    #[inline]
    pub unsafe fn call_Input_ptr_ptr_ref(
        self,
        __i: *mut *mut FuzzTestFuzzerImpl_Input,
    ) -> *mut *mut FuzzTestFuzzerImpl_Input {
        __i
    }

    #[inline]
    pub unsafe fn call_State_ptr_ptr_ptr_ref(self, __i: *mut *mut *mut DFA_State) -> *mut *mut *mut DFA_State { __i }

    #[inline]
    pub unsafe fn call_Thread_ptr_ptr_ref(self, __i: *mut *mut NFA_Thread) -> *mut *mut NFA_Thread { __i }

    #[inline]
    pub unsafe fn call_WalkState_bool_ptr_ptr_ref(self, __i: *mut *mut WalkState_bool) -> *mut *mut WalkState_bool {
        __i
    }

    #[inline]
    pub unsafe fn call_WalkState_i32_ptr_ptr_ref(self, __i: *mut *mut WalkState_i32) -> *mut *mut WalkState_i32 { __i }

    #[inline]
    pub unsafe fn call_WalkState_Frag_ptr_ptr_ref(self, __i: *mut *mut WalkState_Frag) -> *mut *mut WalkState_Frag {
        __i
    }

    #[inline]
    pub unsafe fn call_WalkState_Info_ptr_ptr_ptr_ref(
        self,
        __i: *mut *mut WalkState_Info_ptr,
    ) -> *mut *mut WalkState_Info_ptr {
        __i
    }

    #[inline]
    pub unsafe fn call_WalkState_Regexp_ptr_ptr_ptr_ref(
        self,
        __i: *mut *mut WalkState_Regexp_ptr,
    ) -> *mut *mut WalkState_Regexp_ptr {
        __i
    }

    #[inline]
    pub unsafe fn call_u8_ptr_ref(self, __i: *mut u8) -> *mut u8 { __i }

    #[inline]
    pub unsafe fn call_u16_ptr_ref(self, __i: *mut u16) -> *mut u16 { __i }

    #[inline]
    pub unsafe fn call_DriverActionSpec_ptr_ref(self, __i: *mut DriverActionSpec) -> *mut DriverActionSpec { __i }

    #[inline]
    pub unsafe fn call_EdgeSpec_ptr_ref(self, __i: *mut EdgeSpec) -> *mut EdgeSpec { __i }

    #[inline]
    pub unsafe fn call_SourceModuleSpec_ptr_ref(self, __i: *mut SourceModuleSpec) -> *mut SourceModuleSpec { __i }

    #[inline]
    pub unsafe fn call_StmtSpec_ptr_ref(self, __i: *mut StmtSpec) -> *mut StmtSpec { __i }

    #[inline]
    pub unsafe fn call_SyntheticModuleKind_ptr_ref(self, __i: *mut SyntheticModuleKind) -> *mut SyntheticModuleKind {
        __i
    }

    #[inline]
    pub unsafe fn call_6b6d(self, __i: *mut *mut *mut FrameStateDescriptor) -> *mut *mut *mut FrameStateDescriptor {
        __i
    }

    #[inline]
    pub unsafe fn call_Instruction_ptr_ptr_ptr_ref(
        self,
        __i: *mut *mut *mut Instruction,
    ) -> *mut *mut *mut Instruction {
        __i
    }

    #[inline]
    pub unsafe fn __iter_move_call_SnapshotData_ptr_ptr_ref_SnapshotData_ptr_ptr_ref_const_73_c5e2f(
        self,
        __i: *mut *mut SnapshotTable_bool_KeyData_SnapshotData,
    ) -> *mut *mut SnapshotTable_bool_KeyData_SnapshotData {
        __i
    }

    #[inline]
    pub unsafe fn __iter_move_call_SnapshotData_ptr_ptr_ref_SnapshotData_ptr_ptr_ref_const_73_15fff(
        self,
        __i: *mut *mut SnapshotTable_i32_Data_SnapshotData,
    ) -> *mut *mut SnapshotTable_i32_Data_SnapshotData {
        __i
    }

    #[inline]
    pub unsafe fn __iter_move_call_SnapshotData_ptr_ptr_ref_SnapshotData_ptr_ptr_ref_const_73_31dde(
        self,
        __i: *mut *mut SnapshotTable_i32_SnapshotData,
    ) -> *mut *mut SnapshotTable_i32_SnapshotData {
        __i
    }

    #[inline]
    pub unsafe fn call_2408(
        self,
        __i: *mut *mut SnapshotTableEntry_bool_KeyData,
    ) -> *mut *mut SnapshotTableEntry_bool_KeyData {
        __i
    }

    #[inline]
    pub unsafe fn call_b7b8(self, __i: *mut *mut SnapshotTableEntry_i32_Data) -> *mut *mut SnapshotTableEntry_i32_Data {
        __i
    }

    #[inline]
    pub unsafe fn call_153a(
        self,
        __i: *mut *mut SnapshotTableEntry_i32_NoKeyData,
    ) -> *mut *mut SnapshotTableEntry_i32_NoKeyData {
        __i
    }

    #[inline]
    pub unsafe fn call_FuzzBinopOp_ptr_ref(self, __i: *mut FuzzBinopOp) -> *mut FuzzBinopOp { __i }

    #[inline]
    pub unsafe fn call_FieldType_ptr_ref(self, __i: *mut FieldType) -> *mut FieldType { __i }

    #[inline]
    pub unsafe fn call_Module_ptr_ref(self, __i: *mut Module) -> *mut Module { __i }

    #[inline]
    pub unsafe fn call_RecursionGroup_ptr_ref(self, __i: *mut RecursionGroup) -> *mut RecursionGroup { __i }

    #[inline]
    pub unsafe fn call_SubType_ptr_ref(self, __i: *mut SubType) -> *mut SubType { __i }

    #[inline]
    pub unsafe fn call_ValType_ptr_ref(self, __i: *mut ValType) -> *mut ValType { __i }
}
