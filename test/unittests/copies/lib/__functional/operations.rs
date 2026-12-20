// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__functional/operations.h

use crate::include::v8_array_buffer::SharedArrayBuffer;
use crate::include::v8_local_handle::Local;
use crate::lib::__functional::operations::{
    __Cr_equal_to_7c429, __Cr_equal_to_ba65a, __Cr_less_755af, __Cr_less_8c751, equal_to_DictionaryEntry_string,
    greater, plus,
};
use crate::lib::__utility::pair::{__Cr_op_eq_T_T_441_cbc8b, pair};
use crate::lib::__vector::vector::vector_JsType;
use crate::lib::string::{basic_string, op_eq_i8_char_traits_i8_allocator_i8};
use crate::lib::third_party::abseil_cpp::absl::base::fast_type_id::{FastTypeIdType, op_eq};
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::machine_type::MachineType;
use crate::src::compiler::machine_operator::{StoreRepresentation, op_eq_StoreRepresentation};
use crate::src::compiler::node::Node;
use crate::src::compiler::simplified_operator::FieldAccess;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::objects::heap_object::HeapObject;
use crate::src::wasm::value_type::CanonicalTypeIndex;
use crate::test_::unittests::compiler::gap_resolver_unittest::InterpreterState_Key;
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::SnapshotScopeId;
use crate::test_::unittests::wasm::run_wasm_simd_unittest::ShuffleKey;
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{
    DictionaryEntry, op_eq_string, op_eq_vector_u8,
};

impl plus<f64> {
    #[inline]
    pub unsafe fn call(self, __x: f64, __y: f64) -> f64 { __x + __y }
}

impl plus<u32> {
    #[inline]
    pub unsafe fn call_u32_ref(self, __x: u32, __y: u32) -> u32 { __x.wrapping_add(__y) }
}

impl plus<u16> {
    #[inline]
    pub unsafe fn call_u16_ref(self, __x: u16, __y: u16) -> u16 { __x.wrapping_add(__y) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct minus_f64 {
    pub _empty: u8,
}

impl minus_f64 {
    #[inline]
    pub unsafe fn call(self, __x: f64, __y: f64) -> f64 { __x - __y }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct multiplies_f64 {
    pub _empty: u8,
}

impl multiplies_f64 {
    #[inline]
    pub unsafe fn call(self, __x: f64, __y: f64) -> f64 { __x * __y }
}

impl __Cr_equal_to_7c429<FastTypeIdType> {
    #[inline]
    pub unsafe fn call_FastTypeIdType_ref(self, __x: FastTypeIdType, __y: FastTypeIdType) -> bool { op_eq(__x, __y) }
}

impl __Cr_equal_to_7c429<f64> {
    #[inline]
    pub unsafe fn call_f64_ref(self, __x: f64, __y: f64) -> bool { __x == __y }
}

impl __Cr_equal_to_7c429<f32> {
    #[inline]
    pub unsafe fn call_f32_ref(self, __x: f32, __y: f32) -> bool { __x == __y }
}

impl equal_to_DictionaryEntry_string {
    #[inline]
    pub unsafe fn call_DictionaryEntry_string_ref(
        self,
        __x: *const DictionaryEntry<basic_string<i8>>,
        __y: *const DictionaryEntry<basic_string<i8>>,
    ) -> bool {
        op_eq_string(__x, __y)
    }
}

impl __Cr_equal_to_7c429<DictionaryEntry<vector_JsType>> {
    #[inline]
    pub unsafe fn call_DictionaryEntry_vector_u8_ref(
        self,
        __x: *const DictionaryEntry<vector_JsType>,
        __y: *const DictionaryEntry<vector_JsType>,
    ) -> bool {
        op_eq_vector_u8(__x, __y)
    }
}

impl __Cr_equal_to_7c429<i64> {
    #[inline]
    pub unsafe fn call_i64_ref(self, __x: i64, __y: i64) -> bool { __x == __y }
}

impl __Cr_equal_to_7c429<i16> {
    #[inline]
    pub unsafe fn call_i16_ref(self, __x: i16, __y: i16) -> bool { __x == __y }
}

impl __Cr_equal_to_7c429<i8> {
    #[inline]
    pub unsafe fn call_i8_ref(self, __x: i8, __y: i8) -> bool { __x == __y }
}

impl __Cr_equal_to_7c429<u64> {
    #[inline]
    pub unsafe fn call_u64_ref(self, __x: u64, __y: u64) -> bool { __x == __y }
}

impl __Cr_equal_to_7c429<SnapshotScopeId> {
    #[inline]
    pub unsafe fn call_SnapshotScopeId_ref(self, __x: SnapshotScopeId, __y: SnapshotScopeId) -> bool { __x.op_eq(__y) }
}

impl __Cr_equal_to_7c429<CanonicalTypeIndex> {
    #[inline]
    pub unsafe fn call_CanonicalTypeIndex_ref(self, __x: CanonicalTypeIndex, __y: CanonicalTypeIndex) -> bool {
        __x.op_eq(__y)
    }
}

impl __Cr_equal_to_ba65a {
    #[inline]
    pub unsafe fn call_f64_ref_f64_ref(self, __t: f64, __u: f64) -> bool { __t == __u }

    #[inline]
    pub unsafe fn call_f32_ref_f32_ref(self, __t: f32, __u: f32) -> bool { __t == __u }

    #[inline]
    pub unsafe fn call_isize_ref_isize_ref(self, __t: isize, __u: isize) -> bool { __t == __u }

    #[inline]
    pub unsafe fn call_5bf1(self, __t: pair<u32, i32>, __u: pair<u32, i32>) -> bool {
        __Cr_op_eq_T_T_441_cbc8b(__t, __u)
    }

    #[inline]
    pub unsafe fn call_string_ref_i8_ptr_ref(self, __t: *const basic_string<i8>, __u: *const i8) -> bool {
        op_eq_i8_char_traits_i8_allocator_i8(__t, __u)
    }

    #[inline]
    pub unsafe fn call_u32_ref_u32_ref(self, __t: u32, __u: u32) -> bool { __t == __u }

    #[inline]
    pub unsafe fn call_usize_ref_u32_ref(self, __t: usize, __u: u32) -> bool { __t == __u as usize }

    #[inline]
    pub unsafe fn call_usize_ref_usize_ref(self, __t: usize, __u: usize) -> bool { __t == __u }

    #[inline]
    pub unsafe fn call_u16_ref_u16_ref(self, __t: u16, __u: u16) -> bool { __t == __u }

    #[inline]
    pub unsafe fn call_09a2(self, __t: *const Local<SharedArrayBuffer>, __u: *const Local<SharedArrayBuffer>) -> bool {
        Local::<SharedArrayBuffer>::op_eq::<SharedArrayBuffer>(__t, __u)
    }

    #[inline]
    pub unsafe fn call_b08e(self, __t: ExternalReference, __u: ExternalReference) -> bool {
        crate::src::codegen::external_reference::op_eq(__t, __u)
    }

    #[inline]
    pub unsafe fn call_73fe(self, __t: Handle<HeapObject>, __u: Handle<HeapObject>) -> bool {
        crate::test_::unittests::compiler::node_test_utils::op_eq(
            &DirectHandle::<HeapObject>::internal_new_T_674_f08ef(__t),
            &DirectHandle::<HeapObject>::internal_new_T_674_f08ef(__u),
        )
    }

    #[inline]
    pub unsafe fn call_MachineType_ref_MachineType_ref(self, __t: MachineType, __u: MachineType) -> bool {
        __t.op_eq(__u)
    }

    #[inline]
    pub unsafe fn call_FieldAccess_ref_FieldAccess_ref(self, __t: *const FieldAccess, __u: *const FieldAccess) -> bool {
        crate::src::compiler::simplified_operator::op_eq(__t, __u)
    }

    #[inline]
    pub unsafe fn call_8a87(self, __t: StoreRepresentation, __u: StoreRepresentation) -> bool {
        op_eq_StoreRepresentation(__t, __u)
    }

    #[inline]
    pub unsafe fn call_Node_ptr_ref_mutrtcvoid_ref(self, __t: *mut Node, __u: *const *mut rt::c_void) -> bool {
        __t.is_null()
    }
}

impl __Cr_less_755af<u32> {
    #[inline]
    pub unsafe fn call_ShuffleKey_ref(self, __x: ShuffleKey, __y: ShuffleKey) -> bool { (__x as i32) < __y as i32 }
}

impl __Cr_less_8c751 {
    #[inline]
    pub unsafe fn __Cr_call_Key_ref_Key_ref_Key_ref_Key_ref_const_374_4fb3e(
        self,
        __t: InterpreterState_Key,
        __u: InterpreterState_Key,
    ) -> bool {
        __t.op_lt(__u)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less_equal_f64 {
    pub _empty: u8,
}

impl less_equal_f64 {
    #[inline]
    pub unsafe fn call(self, __x: f64, __y: f64) -> bool { __x <= __y }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct greater_equal_f64 {
    pub _empty: u8,
}

impl greater_equal_f64 {
    #[inline]
    pub unsafe fn call(self, __x: f64, __y: f64) -> bool { __x >= __y }
}

impl greater<f64> {
    #[inline]
    pub unsafe fn call(self, __x: f64, __y: f64) -> bool { __x > __y }
}
