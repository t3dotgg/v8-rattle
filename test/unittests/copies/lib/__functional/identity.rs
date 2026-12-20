// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__functional/identity.h

use crate::include::v8_unwinder::MemoryRange;
use crate::lib::__functional::identity::__identity;
use crate::lib::__utility::pair::pair_i32_i32;
use crate::src::common::simd128::Simd128;
use crate::src::compiler::backend::instruction::{AllocatedOperand, InstructionOperand};
use crate::src::compiler::node::Node;
use crate::src::compiler::turboshaft::operations::Operation;
use crate::src::copies::lib::__utility::pair::{pair_const_i32_i32, pair_usize_i32};
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::objects::intl_objects::NumberFormatSpan;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::utils::boxed_float::Float32;
use crate::src::wasm::wasm_code_manager::WasmCode;
use crate::test_::unittests::base::logging_unittest::TestClass1;
use crate::test_::unittests::copies::include::cppgc::member::BasicMember_GCed_50b4;
use crate::test_::unittests::copies::lib::__utility::pair::{
    pair_LocationOperand_LocationOperand, pair_const_Key_Key, pair_const_MachineRepresentation_i32,
    pair_span_const_u8_9d38,
};
use crate::test_::unittests::wasm::liftoff_inspection_unittest::DebugSideTableEntry;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::regexp_dfa::RegexpDFA_State_StateTransition;
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::OldSignalHandler;
use crate::third_party::re2::src::re2::regexp::Regexp;

impl __identity {
    #[inline]
    pub unsafe fn call_e163(self, __t: *const BasicMember_GCed_50b4) -> *const BasicMember_GCed_50b4 { __t }

    #[inline]
    pub unsafe fn call_StateTransition_ref(
        self,
        __t: *const RegexpDFA_State_StateTransition,
    ) -> *const RegexpDFA_State_StateTransition {
        __t
    }

    #[inline]
    pub unsafe fn call_pair_const_i32_i32_ref(self, __t: *const pair_const_i32_i32) -> *const pair_const_i32_i32 { __t }

    #[inline]
    pub unsafe fn call_890d(
        self,
        __t: *const pair_const_MachineRepresentation_i32,
    ) -> *const pair_const_MachineRepresentation_i32 {
        __t
    }

    #[inline]
    pub unsafe fn call_pair_const_Key_Key_ref(self, __t: *const pair_const_Key_Key) -> *const pair_const_Key_Key { __t }

    #[inline]
    pub unsafe fn call_6df6(self, __t: *const pair_span_const_u8_9d38) -> *const pair_span_const_u8_9d38 { __t }

    #[inline]
    pub unsafe fn call_TestClass1_ref(self, __t: *const TestClass1) -> *const TestClass1 { __t }

    #[inline]
    pub unsafe fn call_Float32_ref(self, __t: *const Float32) -> *const Float32 { __t }

    #[inline]
    pub unsafe fn call_NumberFormatSpan_ref(self, __t: *const NumberFormatSpan) -> *const NumberFormatSpan { __t }

    #[inline]
    pub unsafe fn call_Simd128_ref(self, __t: *const Simd128) -> *const Simd128 { __t }

    #[inline]
    pub unsafe fn call_Tagged_Object_ref(self, __t: *const Tagged_Object) -> *const Tagged_Object { __t }

    #[inline]
    pub unsafe fn call_AllocatedOperand_ref(self, __t: *const AllocatedOperand) -> *const AllocatedOperand { __t }

    #[inline]
    pub unsafe fn __Cr_call_InstructionOperand_ref_InstructionOperand_ref_const_29_344a2(
        self,
        __t: *const InstructionOperand,
    ) -> *const InstructionOperand {
        __t
    }

    #[inline]
    pub unsafe fn call_DebugSideTableEntry_ref(self, __t: *const DebugSideTableEntry) -> *const DebugSideTableEntry {
        __t
    }

    #[inline]
    pub unsafe fn __Cr_call_HeapBase_ptr_ref_HeapBase_ptr_ref_const_29_e4e4c(
        self,
        __t: *const *mut HeapBase,
    ) -> *const *mut HeapBase {
        __t
    }

    #[inline]
    pub unsafe fn call_OldSignalHandler_ref(self, __t: *mut OldSignalHandler) -> *mut OldSignalHandler { __t }

    #[inline]
    pub unsafe fn call_i32_ptr_ref(self, __t: *mut *mut i32) -> *mut *mut i32 { __t }

    #[inline]
    pub unsafe fn call_Regexp_ptr_ref(self, __t: *mut *mut Regexp) -> *mut *mut Regexp { __t }

    #[inline]
    pub unsafe fn __Cr_call_pair_i32_i32_ref_pair_i32_i32_ref_const_29_debbf(
        self,
        __t: *mut pair_i32_i32,
    ) -> *mut pair_i32_i32 {
        __t
    }

    #[inline]
    pub unsafe fn call_pair_usize_i32_ref(self, __t: *mut pair_usize_i32) -> *mut pair_usize_i32 { __t }

    #[inline]
    pub unsafe fn call_f435(
        self,
        __t: *mut pair_LocationOperand_LocationOperand,
    ) -> *mut pair_LocationOperand_LocationOperand {
        __t
    }

    #[inline]
    pub unsafe fn __Cr_call_MemoryRange_ref_MemoryRange_ref_const_29_3a19f(
        self,
        __t: *mut MemoryRange,
    ) -> *mut MemoryRange {
        __t
    }

    #[inline]
    pub unsafe fn __Cr_call_Node_ptr_ref_Node_ptr_ref_const_29_28b4e(self, __t: *mut *mut Node) -> *mut *mut Node {
        __t
    }

    #[inline]
    pub unsafe fn __Cr_call_Node_ptr_ref_Node_ptr_ref_const_29_14517(self, __t: *const *mut Node) -> *const *mut Node {
        __t
    }

    #[inline]
    pub unsafe fn call_Operation_ref(self, __t: *mut Operation) -> *mut Operation { __t }

    #[inline]
    pub unsafe fn call_WasmCode_ptr_ref(self, __t: *mut *mut WasmCode) -> *mut *mut WasmCode { __t }

    #[inline]
    pub unsafe fn __Cr_call_void_ptr_ref_void_ptr_ref_const_29_6bf94(
        self,
        __t: *mut *mut rt::c_void,
    ) -> *mut *mut rt::c_void {
        __t
    }

    #[inline]
    pub unsafe fn __Cr_call_void_ptr_ref_void_ptr_ref_const_29_a3ec9(
        self,
        __t: *const *mut rt::c_void,
    ) -> *const *mut rt::c_void {
        __t
    }
}
