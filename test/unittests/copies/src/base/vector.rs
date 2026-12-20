// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/vector.h

use crate::lib::__fwd::span::dynamic_extent;
use crate::lib::array::array_i32_3;
use crate::lib::span::span_i8;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::vector::{
    OneByteVector_usize, VectorOf_Case, VectorOf_DirectHandle_Object_DirectHandle_Object_ptr,
    VectorOf_const_RegisterRepresentation, VectorOf_const_u8, Vector_Case, Vector_CharacterRange,
    Vector_DirectHandle_Object, Vector_RegisterRepresentation, Vector_const_DirectHandle_String_, Vector_const_OpIndex,
    Vector_const_RegisterRepresentation, Vector_const_f32, Vector_const_f64, Vector_const_i32, Vector_const_u16,
    Vector_const_u32, Vector_const_u8, Vector_const_usize, Vector_i32, Vector_i8, Vector_u16, Vector_u8,
};
use crate::src::common::simd128::Simd128;
use crate::src::compiler::turboshaft::index::{OpIndex, V_Word32};
use crate::src::copies::base::logging::CmpGEImpl_i32_usize;
use crate::src::copies::lib::__vector::vector::vector_Value;
use crate::src::copies::lib::initializer_list::{
    initializer_list_RegisterRepresentation, initializer_list_i32, initializer_list_u8,
};
use crate::src::copies::lib::span::{span_CharacterRange, span_const_i32, span_i32};
use crate::src::handles::handles::{DirectHandle_Object, DirectHandle_String_};
use crate::src::regexp::regexp_ast::CharacterRange;
use crate::src::utils::boxed_float::Float32;
use crate::src::wasm::wasm_debug::DebugSideTable_Entry_Value;
use crate::test_::unittests::base::small_vector_unittest::NonTrivial_i32;
use crate::test_::unittests::copies::lib::__algorithm::equal::{
    equal_const_Value_ptr_const_Value_ptr, equal_const_i32_ptr_const_i32_ptr, equal_const_i8_ptr_const_i8_ptr,
    equal_i32_ptr_const_i32_ptr, equal_i32_ptr_i32_ptr, equal_i8_ptr_const_i8_ptr, equal_i8_ptr_i8_ptr,
    equal_u8_ptr_u8_ptr,
};
use crate::test_::unittests::copies::lib::__iterator::data::{
    data_04e2, data_DirectHandle_Object_6, data_Simd128_3, data_Simd128_5, data_Simd128_6, data_SmallVector_Float32_5,
    data_SmallVector_Float32_9, data_SmallVector_u8_10, data_SmallVector_u8_16, data_SmallVector_u8_220,
    data_SmallVector_u8_232, data_SmallVector_u8_255, data_SmallVector_u8_402, data_SmallVector_u8_652,
    data_ZoneVector_Case, data_array_DirectHandle_Object_3, data_array_DirectHandle_Object_4,
    data_array_NonTrivial_i32_0, data_array_NonTrivial_i32_10, data_array_NonTrivial_i32_15,
    data_array_NonTrivial_i32_17, data_array_NonTrivial_i32_19, data_array_NonTrivial_i32_2,
    data_array_NonTrivial_i32_5, data_array_NonTrivial_i32_7, data_array_NonTrivial_i32_9,
    data_array_RegisterRepresentation_4, data_const_u8_22, data_const_u8_23, data_const_u8_24, data_const_u8_25,
    data_const_u8_33, data_const_u8_45, data_const_u8_61, data_d0a3, data_f586, data_i32_3, data_u8_115, data_u8_12,
    data_u8_26, data_u8_37, data_vector_Value,
};
use crate::test_::unittests::copies::lib::__iterator::reverse_iterator::{
    __Cr_make_reverse_iterator_LogEntry_ptr_LogEntry_ptr_306_70b4a,
    __Cr_make_reverse_iterator_LogEntry_ptr_LogEntry_ptr_306_bcfb0, __Cr_reverse_iterator_LogEntry_ptr_72bbd,
    __Cr_reverse_iterator_LogEntry_ptr_c1a6e,
};
use crate::test_::unittests::copies::lib::__iterator::size::{
    size_49b0, size_DirectHandle_Object_6, size_Simd128_3, size_Simd128_5, size_Simd128_6, size_SmallVector_Float32_5,
    size_SmallVector_Float32_9, size_SmallVector_u8_10, size_SmallVector_u8_16, size_SmallVector_u8_220,
    size_SmallVector_u8_232, size_SmallVector_u8_255, size_SmallVector_u8_402, size_SmallVector_u8_652,
    size_ZoneVector_Case, size_array_DirectHandle_Object_3, size_array_DirectHandle_Object_4,
    size_array_NonTrivial_i32_0, size_array_NonTrivial_i32_10, size_array_NonTrivial_i32_15,
    size_array_NonTrivial_i32_17, size_array_NonTrivial_i32_19, size_array_NonTrivial_i32_2,
    size_array_NonTrivial_i32_5, size_array_NonTrivial_i32_7, size_array_NonTrivial_i32_9,
    size_array_RegisterRepresentation_4, size_f008, size_fd18, size_i32_3, size_u8_115, size_u8_12, size_u8_22,
    size_u8_23, size_u8_24, size_u8_25, size_u8_26, size_u8_33, size_u8_37, size_u8_45, size_u8_61, size_vector_Value,
};
use crate::test_::unittests::copies::lib::array::{
    array_CharacterRange_1, array_DirectHandle_Object_3, array_DirectHandle_Object_4, array_NonTrivial_i32_0,
    array_NonTrivial_i32_10, array_NonTrivial_i32_15, array_NonTrivial_i32_17, array_NonTrivial_i32_19,
    array_NonTrivial_i32_2, array_NonTrivial_i32_5, array_NonTrivial_i32_7, array_NonTrivial_i32_9,
    array_RegisterRepresentation_4,
};
use crate::test_::unittests::copies::lib::initializer_list::{
    initializer_list_DirectHandle_String_, initializer_list_V_Word32, std__initializer_list_Snapshot_6f237,
    std__initializer_list_Snapshot_fd8be,
};
use crate::test_::unittests::copies::lib::span::{
    __Cr_span_Entry_11a94, __Cr_span_Entry_58b61, __Cr_span_Entry_ee6c6, __Cr_span_LogEntry_ea8e8,
    __Cr_span_LogEntry_eb12c, __Cr_span_const_Snapshot_3c66b, __Cr_span_const_Snapshot_a62bf, span_FMOperation,
    span_Float32, span_NonTrivial_i32, span_Simd128, span_const_FMOperation, span_const_FMOperation_f32,
    span_const_FMOperation_f64, span_const_Float32, span_const_PrecomputedFixed, span_const_PrecomputedPrecision,
    span_const_PrecomputedShortest, span_const_Simd128, span_const_SwizzleTestArgs, span_const_V_Word32,
    span_const_Value, span_const_i16, span_const_i8, span_const_isize, span_i32_3, span_i32_ptr,
};
use crate::test_::unittests::copies::src::base::small_vector::{
    SmallVector_Float32_5, SmallVector_Float32_9, SmallVector_RegisterRepresentation_1,
    SmallVector_RegisterRepresentation_3, SmallVector_RegisterRepresentation_9, SmallVector_u8_10, SmallVector_u8_16,
    SmallVector_u8_220, SmallVector_u8_232, SmallVector_u8_255, SmallVector_u8_402, SmallVector_u8_652,
};
use crate::test_::unittests::copies::src::compiler::turboshaft::layered_hash_map::{
    turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_73d97,
    turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_eedc8,
};
use crate::test_::unittests::copies::src::compiler::turboshaft::snapshot_table::{
    SnapshotTable_bool_KeyData_LogEntry, SnapshotTable_bool_KeyData_Snapshot, SnapshotTable_i32_LogEntry,
    SnapshotTable_i32_Snapshot,
};
use crate::test_::unittests::copies::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer_c194_Entry;
use crate::test_::unittests::copies::src::zone::zone_containers::ZoneVector_Case;
use crate::test_::unittests::gay_fixed::PrecomputedFixed;
use crate::test_::unittests::gay_precision::PrecomputedPrecision;
use crate::test_::unittests::gay_shortest::PrecomputedShortest;
use crate::test_::unittests::wasm::run_wasm_f16_unittest::FMOperation;
use crate::test_::unittests::wasm::run_wasm_relaxed_simd_unittest::{FMOperation_f32, FMOperation_f64};
use crate::test_::unittests::wasm::run_wasm_simd_unittest::SwizzleTestArgs;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_const_isize {
    pub span_: span_const_isize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_const_i16 {
    pub span_: span_const_i16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_const_i8 {
    pub span_: span_const_i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_const_PrecomputedFixed {
    pub span_: span_const_PrecomputedFixed,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_const_PrecomputedPrecision {
    pub span_: span_const_PrecomputedPrecision,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_const_PrecomputedShortest {
    pub span_: span_const_PrecomputedShortest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_const_Float32 {
    pub span_: span_const_Float32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_const_Simd128 {
    pub span_: span_const_Simd128,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Vector_const_Snapshot_1e005 {
    pub span_: __Cr_span_const_Snapshot_3c66b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Vector_const_Snapshot_da176 {
    pub span_: __Cr_span_const_Snapshot_a62bf,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_const_V_Word32 {
    pub span_: span_const_V_Word32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_const_Value {
    pub span_: span_const_Value,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_const_FMOperation_f64 {
    pub span_: span_const_FMOperation_f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_const_FMOperation_f32 {
    pub span_: span_const_FMOperation_f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_const_FMOperation {
    pub span_: span_const_FMOperation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_const_SwizzleTestArgs {
    pub span_: span_const_SwizzleTestArgs,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_i32_ptr {
    pub span_: span_i32_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_NonTrivial_i32 {
    pub span_: span_NonTrivial_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_Float32 {
    pub span_: span_Float32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_Simd128 {
    pub span_: span_Simd128,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Vector_Entry_0c17b {
    pub span_: __Cr_span_Entry_58b61,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Vector_Entry_8ef97 {
    pub span_: __Cr_span_Entry_ee6c6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Vector_LogEntry_e719f {
    pub span_: __Cr_span_LogEntry_eb12c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Vector_LogEntry_0f1cb {
    pub span_: __Cr_span_LogEntry_ea8e8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_Vector_Entry_95733 {
    pub span_: __Cr_span_Entry_11a94,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_FMOperation {
    pub span_: span_FMOperation,
}

impl Vector_i8 {
    #[inline]
    pub unsafe fn new() -> Self { Self { span_: span_i8::new() } }
}

impl base_Vector_Entry_0c17b {
    #[inline]
    pub unsafe fn new() -> Self { Self { span_: __Cr_span_Entry_58b61::new() } }
}

impl base_Vector_Entry_8ef97 {
    #[inline]
    pub unsafe fn new() -> Self { Self { span_: __Cr_span_Entry_ee6c6::new() } }
}

impl Vector_const_isize {
    #[inline]
    pub unsafe fn new(data: *const isize, length: usize) -> Self {
        Self { span_: span_const_isize::new_const_isize_ptr(data, length) }
    }
}

impl Vector_const_i16 {
    #[inline]
    pub unsafe fn new(data: *const i16, length: usize) -> Self {
        Self { span_: span_const_i16::new_const_i16_ptr(data, length) }
    }
}

impl Vector_const_i8 {
    #[inline]
    pub unsafe fn new(data: *const i8, length: usize) -> Self {
        Self { span_: span_const_i8::new_const_i8_ptr(data, length) }
    }
}

impl Vector_const_PrecomputedFixed {
    #[inline]
    pub unsafe fn new(data: *const PrecomputedFixed, length: usize) -> Self {
        Self { span_: span_const_PrecomputedFixed::new_const_PrecomputedFixed_ptr(data, length) }
    }
}

impl Vector_const_PrecomputedPrecision {
    #[inline]
    pub unsafe fn new(data: *const PrecomputedPrecision, length: usize) -> Self {
        Self { span_: span_const_PrecomputedPrecision::new_const_PrecomputedPrecision_ptr(data, length) }
    }
}

impl Vector_const_PrecomputedShortest {
    #[inline]
    pub unsafe fn new(data: *const PrecomputedShortest, length: usize) -> Self {
        Self { span_: span_const_PrecomputedShortest::new_const_PrecomputedShortest_ptr(data, length) }
    }
}

impl Vector_const_Float32 {
    #[inline]
    pub unsafe fn new(data: *const Float32, length: usize) -> Self {
        Self { span_: span_const_Float32::new_const_Float32_ptr(data, length) }
    }
}

impl Vector_const_Simd128 {
    #[inline]
    pub unsafe fn new(data: *const Simd128, length: usize) -> Self {
        Self { span_: span_const_Simd128::new_const_Simd128_ptr(data, length) }
    }
}

impl base_Vector_const_Snapshot_1e005 {
    #[inline]
    pub unsafe fn new(data: *const SnapshotTable_bool_KeyData_Snapshot, length: usize) -> Self {
        Self { span_: __Cr_span_const_Snapshot_3c66b::new_const_Snapshot_ptr(data, length) }
    }
}

impl base_Vector_const_Snapshot_da176 {
    #[inline]
    pub unsafe fn new(data: *const SnapshotTable_i32_Snapshot, length: usize) -> Self {
        Self { span_: __Cr_span_const_Snapshot_a62bf::new_const_Snapshot_ptr(data, length) }
    }
}

impl Vector_const_V_Word32 {
    #[inline]
    pub unsafe fn new(data: *const V_Word32, length: usize) -> Self {
        Self { span_: span_const_V_Word32::new_const_V_Word32_ptr(data, length) }
    }
}

impl Vector_const_Value {
    #[inline]
    pub unsafe fn new(data: *const DebugSideTable_Entry_Value, length: usize) -> Self {
        Self { span_: span_const_Value::new_const_Value_ptr(data, length) }
    }
}

impl Vector_const_FMOperation_f64 {
    #[inline]
    pub unsafe fn new(data: *const FMOperation_f64, length: usize) -> Self {
        Self { span_: span_const_FMOperation_f64::new_const_FMOperation_f64_ptr(data, length) }
    }
}

impl Vector_const_FMOperation_f32 {
    #[inline]
    pub unsafe fn new(data: *const FMOperation_f32, length: usize) -> Self {
        Self { span_: span_const_FMOperation_f32::new_const_FMOperation_f32_ptr(data, length) }
    }
}

impl Vector_const_FMOperation {
    #[inline]
    pub unsafe fn new(data: *const FMOperation, length: usize) -> Self {
        Self { span_: span_const_FMOperation::new_const_FMOperation_ptr(data, length) }
    }
}

impl Vector_i32_ptr {
    #[inline]
    pub unsafe fn new(data: *mut *mut i32, length: usize) -> Self {
        Self { span_: span_i32_ptr::new_i32_ptr_ptr(data, length) }
    }
}

impl Vector_NonTrivial_i32 {
    #[inline]
    pub unsafe fn new(data: *mut NonTrivial_i32, length: usize) -> Self {
        Self { span_: span_NonTrivial_i32::new_NonTrivial_i32_ptr(data, length) }
    }
}

impl Vector_Float32 {
    #[inline]
    pub unsafe fn new(data: *mut Float32, length: usize) -> Self {
        Self { span_: span_Float32::new_Float32_ptr(data, length) }
    }
}

impl Vector_Simd128 {
    #[inline]
    pub unsafe fn new(data: *mut Simd128, length: usize) -> Self {
        Self { span_: span_Simd128::new_Simd128_ptr(data, length) }
    }
}

impl base_Vector_Entry_0c17b {
    #[inline]
    pub unsafe fn new_Entry_ptr(
        data: *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_73d97,
        length: usize,
    ) -> Self {
        Self { span_: __Cr_span_Entry_58b61::new_Entry_ptr(data, length) }
    }
}

impl base_Vector_Entry_8ef97 {
    #[inline]
    pub unsafe fn new_Entry_ptr(
        data: *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_eedc8,
        length: usize,
    ) -> Self {
        Self { span_: __Cr_span_Entry_ee6c6::new_Entry_ptr(data, length) }
    }
}

impl base_Vector_LogEntry_e719f {
    #[inline]
    pub unsafe fn new(data: *mut SnapshotTable_bool_KeyData_LogEntry, length: usize) -> Self {
        Self { span_: __Cr_span_LogEntry_eb12c::new_LogEntry_ptr(data, length) }
    }
}

impl base_Vector_LogEntry_0f1cb {
    #[inline]
    pub unsafe fn new(data: *mut SnapshotTable_i32_LogEntry, length: usize) -> Self {
        Self { span_: __Cr_span_LogEntry_ea8e8::new_LogEntry_ptr(data, length) }
    }
}

impl base_Vector_Entry_95733 {
    #[inline]
    pub unsafe fn new(data: *mut ValueNumberingReducer_c194_Entry, length: usize) -> Self {
        Self { span_: __Cr_span_Entry_11a94::new_Entry_ptr(data, length) }
    }
}

impl Vector_FMOperation {
    #[inline]
    pub unsafe fn new(data: *mut FMOperation, length: usize) -> Self {
        Self { span_: span_FMOperation::new_FMOperation_ptr(data, length) }
    }
}

impl Vector_const_i32 {
    #[inline]
    pub unsafe fn new_const_i32_18446744073709551615(span: span_const_i32) -> Self { Self { span_: span } }

    #[inline]
    pub unsafe fn new_i32_18446744073709551615(span: span_i32) -> Self {
        Self { span_: span_const_i32::new_i32_18446744073709551615(span) }
    }
}

impl base_Vector_const_Snapshot_1e005 {
    #[inline]
    pub unsafe fn new_const_Snapshot_6d06(span: __Cr_span_const_Snapshot_3c66b) -> Self { Self { span_: span } }
}

impl base_Vector_const_Snapshot_da176 {
    #[inline]
    pub unsafe fn new_const_Snapshot_cec1(span: __Cr_span_const_Snapshot_a62bf) -> Self { Self { span_: span } }
}

impl Vector_i32 {
    #[inline]
    pub unsafe fn new_i32_18446744073709551615(span: span_i32) -> Self { Self { span_: span } }

    #[inline]
    pub unsafe fn new_i32_3(span: span_i32_3) -> Self { Self { span_: span_i32::new_i32_3(span) } }
}

impl Vector_const_i32 {
    #[inline]
    pub unsafe fn new_i32_3(arr: *mut array_i32_3) -> Self { Self { span_: span_const_i32::new_i32_3(arr) } }
}

impl Vector_i32 {
    #[inline]
    pub unsafe fn new_i32_3_array_i32_3_ref(arr: *mut array_i32_3) -> Self {
        Self { span_: span_i32::new_i32_3_array_i32_3_ref(arr) }
    }
}

impl Vector_CharacterRange {
    #[inline]
    pub unsafe fn new_CharacterRange_1(arr: *mut array_CharacterRange_1) -> Self {
        Self { span_: span_CharacterRange::new_CharacterRange_1(arr) }
    }
}

impl Vector_const_i32 {
    #[inline]
    pub unsafe fn new_i32_3_69(arr: *const array_i32_3) -> Self { Self { span_: span_const_i32::new_i32_3_461(arr) } }
}

impl crate::src::base::vector::Vector_const_i8 {
    #[inline]
    pub unsafe fn SubVectorFrom(self, from: usize) -> Self { self.subspan(from, dynamic_extent) }
}

impl base_Vector_const_Snapshot_1e005 {
    #[inline]
    pub unsafe fn SubVectorFrom(self, from: usize) -> Self { self.subspan(from, dynamic_extent) }
}

impl base_Vector_const_Snapshot_da176 {
    #[inline]
    pub unsafe fn SubVectorFrom(self, from: usize) -> Self { self.subspan(from, dynamic_extent) }
}

impl Vector_const_PrecomputedFixed {
    // Returns the length of the vector. Only use this if you really need an
    // integer return value. Use {size()} otherwise.
    #[inline]
    pub unsafe fn length(self) -> i32 {
        let _cmp = CmpGEImpl_i32_usize(i32::MAX, self.size());
        rt::check!(_cmp, V8_Fatal, c"std::numeric_limits<int>::max() >= size()");
        self.size() as i32
    }
}

impl Vector_const_PrecomputedPrecision {
    #[inline]
    pub unsafe fn length(self) -> i32 {
        let _cmp = CmpGEImpl_i32_usize(i32::MAX, self.size());
        rt::check!(_cmp, V8_Fatal, c"std::numeric_limits<int>::max() >= size()");
        self.size() as i32
    }
}

impl Vector_const_PrecomputedShortest {
    #[inline]
    pub unsafe fn length(self) -> i32 {
        let _cmp = CmpGEImpl_i32_usize(i32::MAX, self.size());
        rt::check!(_cmp, V8_Fatal, c"std::numeric_limits<int>::max() >= size()");
        self.size() as i32
    }
}

impl Vector_CharacterRange {
    #[inline]
    pub unsafe fn length(self) -> i32 {
        let _cmp = CmpGEImpl_i32_usize(i32::MAX, self.size());
        rt::check!(_cmp, V8_Fatal, c"std::numeric_limits<int>::max() >= size()");
        self.size() as i32
    }
}

impl Vector_const_isize {
    // Returns the length of the vector as a size_t.
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_const_i16 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_const_i8 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_const_PrecomputedFixed {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_const_PrecomputedPrecision {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_const_PrecomputedShortest {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl base_Vector_const_Snapshot_1e005 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl base_Vector_const_Snapshot_da176 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_i32_ptr {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_NonTrivial_i32 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl base_Vector_Entry_0c17b {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl base_Vector_Entry_8ef97 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl base_Vector_Entry_95733 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl Vector_CharacterRange {
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }
}

impl base_Vector_const_Snapshot_1e005 {
    // Returns whether or not the vector is empty.
    #[inline]
    pub unsafe fn empty(self) -> bool { self.span_.empty() }
}

impl base_Vector_const_Snapshot_da176 {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.span_.empty() }
}

impl Vector_i32 {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.span_.empty() }
}

impl Vector_const_isize {
    // Access individual vector elements - checks bounds in debug mode.
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *const isize { self.span_.op_index(index) }
}

impl Vector_const_i16 {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *const i16 { self.span_.op_index(index) }
}

impl Vector_const_i8 {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *const i8 { self.span_.op_index(index) }
}

impl Vector_const_PrecomputedFixed {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *const PrecomputedFixed { self.span_.op_index(index) }
}

impl Vector_const_PrecomputedPrecision {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *const PrecomputedPrecision { self.span_.op_index(index) }
}

impl Vector_const_PrecomputedShortest {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *const PrecomputedShortest { self.span_.op_index(index) }
}

impl Vector_const_Float32 {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *const Float32 { self.span_.op_index(index) }
}

impl Vector_const_Simd128 {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *const Simd128 { self.span_.op_index(index) }
}

impl base_Vector_const_Snapshot_1e005 {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *const SnapshotTable_bool_KeyData_Snapshot {
        self.span_.op_index(index)
    }
}

impl base_Vector_const_Snapshot_da176 {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *const SnapshotTable_i32_Snapshot { self.span_.op_index(index) }
}

impl Vector_i32_ptr {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *mut *mut i32 { self.span_.op_index(index) }
}

impl base_Vector_Entry_0c17b {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_73d97 {
        self.span_.op_index(index)
    }
}

impl base_Vector_Entry_8ef97 {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_eedc8 {
        self.span_.op_index(index)
    }
}

impl base_Vector_Entry_95733 {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *mut ValueNumberingReducer_c194_Entry { self.span_.op_index(index) }
}

impl Vector_CharacterRange {
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *mut CharacterRange { self.span_.op_index(index) }
}

impl Vector_i32_ptr {
    #[inline]
    pub unsafe fn at(self, index: usize) -> *const *mut i32 { self.op_index(index) }
}

impl base_Vector_const_Snapshot_1e005 {
    #[inline]
    pub unsafe fn front(self) -> *const SnapshotTable_bool_KeyData_Snapshot { self.span_.front() }
}

impl base_Vector_const_Snapshot_da176 {
    #[inline]
    pub unsafe fn front(self) -> *const SnapshotTable_i32_Snapshot { self.span_.front() }
}

impl Vector_i32 {
    #[inline]
    pub unsafe fn front(self) -> *mut i32 { self.span_.front() }

    #[inline]
    pub unsafe fn back(self) -> *mut i32 { self.span_.back() }
}

impl Vector_const_i32 {
    #[inline]
    pub unsafe fn first(self, count: usize) -> Self {
        Self::new_const_i32_18446744073709551615(self.span_.first(count))
    }

    #[inline]
    pub unsafe fn last(self, count: usize) -> Self { Self::new_const_i32_18446744073709551615(self.span_.last(count)) }

    #[inline]
    pub unsafe fn subspan(self, offset: usize, count: usize) -> Self {
        Self::new_const_i32_18446744073709551615(self.span_.subspan(offset, count))
    }
}

impl base_Vector_const_Snapshot_1e005 {
    #[inline]
    pub unsafe fn subspan(self, offset: usize, count: usize) -> Self {
        Self::new_const_Snapshot_6d06(self.span_.subspan(offset, count))
    }
}

impl base_Vector_const_Snapshot_da176 {
    #[inline]
    pub unsafe fn subspan(self, offset: usize, count: usize) -> Self {
        Self::new_const_Snapshot_cec1(self.span_.subspan(offset, count))
    }
}

impl Vector_i32 {
    #[inline]
    pub unsafe fn subspan(self, offset: usize, count: usize) -> Self {
        Self::new_i32_18446744073709551615(self.span_.subspan(offset, count))
    }
}

impl Vector_const_isize {
    // Returns a pointer to the start of the data in the vector.
    #[inline]
    pub unsafe fn begin(self) -> *const isize { self.span_.data() }
}

impl Vector_const_i16 {
    #[inline]
    pub unsafe fn begin(self) -> *const i16 { self.span_.data() }
}

impl Vector_const_i8 {
    #[inline]
    pub unsafe fn begin(self) -> *const i8 { self.span_.data() }
}

impl Vector_const_Float32 {
    #[inline]
    pub unsafe fn begin(self) -> *const Float32 { self.span_.data() }
}

impl Vector_const_Simd128 {
    #[inline]
    pub unsafe fn begin(self) -> *const Simd128 { self.span_.data() }
}

impl base_Vector_const_Snapshot_1e005 {
    #[inline]
    pub unsafe fn begin(self) -> *const SnapshotTable_bool_KeyData_Snapshot { self.span_.data() }
}

impl base_Vector_const_Snapshot_da176 {
    #[inline]
    pub unsafe fn begin(self) -> *const SnapshotTable_i32_Snapshot { self.span_.data() }
}

impl Vector_const_Value {
    #[inline]
    pub unsafe fn begin(self) -> *const DebugSideTable_Entry_Value { self.span_.data() }
}

impl Vector_const_FMOperation_f64 {
    #[inline]
    pub unsafe fn begin(self) -> *const FMOperation_f64 { self.span_.data() }
}

impl Vector_const_FMOperation_f32 {
    #[inline]
    pub unsafe fn begin(self) -> *const FMOperation_f32 { self.span_.data() }
}

impl Vector_const_FMOperation {
    #[inline]
    pub unsafe fn begin(self) -> *const FMOperation { self.span_.data() }
}

impl Vector_const_SwizzleTestArgs {
    #[inline]
    pub unsafe fn begin(self) -> *const SwizzleTestArgs { self.span_.data() }
}

impl Vector_i32_ptr {
    #[inline]
    pub unsafe fn begin(self) -> *mut *mut i32 { self.span_.data() }
}

impl Vector_Float32 {
    #[inline]
    pub unsafe fn begin(self) -> *mut Float32 { self.span_.data() }
}

impl Vector_Simd128 {
    #[inline]
    pub unsafe fn begin(self) -> *mut Simd128 { self.span_.data() }
}

impl base_Vector_LogEntry_e719f {
    #[inline]
    pub unsafe fn begin(self) -> *mut SnapshotTable_bool_KeyData_LogEntry { self.span_.data() }
}

impl base_Vector_LogEntry_0f1cb {
    #[inline]
    pub unsafe fn begin(self) -> *mut SnapshotTable_i32_LogEntry { self.span_.data() }
}

impl Vector_i32 {
    // For consistency with other containers, do also provide a {data} accessor.
    #[inline]
    pub unsafe fn data(self) -> *mut i32 { self.span_.data() }
}

impl Vector_u16 {
    #[inline]
    pub unsafe fn data(self) -> *mut u16 { self.span_.data() }
}

impl Vector_NonTrivial_i32 {
    #[inline]
    pub unsafe fn data(self) -> *mut NonTrivial_i32 { self.span_.data() }
}

impl Vector_const_isize {
    // Returns a pointer past the end of the data in the vector.
    #[inline]
    pub unsafe fn end(self) -> *const isize { self.span_.data().add(self.span_.size()) }
}

impl Vector_const_i16 {
    #[inline]
    pub unsafe fn end(self) -> *const i16 { self.span_.data().add(self.span_.size()) }
}

impl Vector_const_i8 {
    #[inline]
    pub unsafe fn end(self) -> *const i8 { self.span_.data().add(self.span_.size()) }
}

impl Vector_const_Float32 {
    #[inline]
    pub unsafe fn end(self) -> *const Float32 { self.span_.data().add(self.span_.size()) }
}

impl Vector_const_Simd128 {
    #[inline]
    pub unsafe fn end(self) -> *const Simd128 { self.span_.data().add(self.span_.size()) }
}

impl base_Vector_const_Snapshot_1e005 {
    #[inline]
    pub unsafe fn end(self) -> *const SnapshotTable_bool_KeyData_Snapshot { self.span_.data().add(self.span_.size()) }
}

impl base_Vector_const_Snapshot_da176 {
    #[inline]
    pub unsafe fn end(self) -> *const SnapshotTable_i32_Snapshot { self.span_.data().add(self.span_.size()) }
}

impl Vector_const_Value {
    #[inline]
    pub unsafe fn end(self) -> *const DebugSideTable_Entry_Value { self.span_.data().add(self.span_.size()) }
}

impl Vector_const_FMOperation_f64 {
    #[inline]
    pub unsafe fn end(self) -> *const FMOperation_f64 { self.span_.data().add(self.span_.size()) }
}

impl Vector_const_FMOperation_f32 {
    #[inline]
    pub unsafe fn end(self) -> *const FMOperation_f32 { self.span_.data().add(self.span_.size()) }
}

impl Vector_const_FMOperation {
    #[inline]
    pub unsafe fn end(self) -> *const FMOperation { self.span_.data().add(self.span_.size()) }
}

impl Vector_const_SwizzleTestArgs {
    #[inline]
    pub unsafe fn end(self) -> *const SwizzleTestArgs { self.span_.data().add(self.span_.size()) }
}

impl Vector_i32_ptr {
    #[inline]
    pub unsafe fn end(self) -> *mut *mut i32 { self.span_.data().add(self.span_.size()) }
}

impl Vector_Float32 {
    #[inline]
    pub unsafe fn end(self) -> *mut Float32 { self.span_.data().add(self.span_.size()) }
}

impl Vector_Simd128 {
    #[inline]
    pub unsafe fn end(self) -> *mut Simd128 { self.span_.data().add(self.span_.size()) }
}

impl base_Vector_LogEntry_e719f {
    #[inline]
    pub unsafe fn end(self) -> *mut SnapshotTable_bool_KeyData_LogEntry { self.span_.data().add(self.span_.size()) }
}

impl base_Vector_LogEntry_0f1cb {
    #[inline]
    pub unsafe fn end(self) -> *mut SnapshotTable_i32_LogEntry { self.span_.data().add(self.span_.size()) }
}

impl base_Vector_LogEntry_e719f {
    #[inline]
    pub unsafe fn rbegin(self) -> __Cr_reverse_iterator_LogEntry_ptr_72bbd {
        __Cr_make_reverse_iterator_LogEntry_ptr_LogEntry_ptr_306_70b4a(self.end())
    }
}

impl base_Vector_LogEntry_0f1cb {
    #[inline]
    pub unsafe fn rbegin(self) -> __Cr_reverse_iterator_LogEntry_ptr_c1a6e {
        __Cr_make_reverse_iterator_LogEntry_ptr_LogEntry_ptr_306_bcfb0(self.end())
    }
}

impl base_Vector_LogEntry_e719f {
    #[inline]
    pub unsafe fn rend(self) -> __Cr_reverse_iterator_LogEntry_ptr_72bbd {
        __Cr_make_reverse_iterator_LogEntry_ptr_LogEntry_ptr_306_70b4a(self.begin())
    }
}

impl base_Vector_LogEntry_0f1cb {
    #[inline]
    pub unsafe fn rend(self) -> __Cr_reverse_iterator_LogEntry_ptr_c1a6e {
        __Cr_make_reverse_iterator_LogEntry_ptr_LogEntry_ptr_306_bcfb0(self.begin())
    }
}

impl crate::src::base::vector::Vector_const_i8 {
    #[inline]
    pub unsafe fn Truncate(this: *mut Self, length: usize) { (*this).span_ = (*this).span_.first(length); }

    #[inline]
    pub unsafe fn op_add(self, offset: usize) -> Self { self.SubVectorFrom(offset) }
}

impl Vector_const_V_Word32 {
    // Implicit conversion from Vector<T> to Vector<const U> if
    // - T* is convertible to const U*, and
    // - U and T have the same size.
    // Note that this conversion is only safe for `*const* U`; writes would
    // violate covariance.
    #[inline]
    pub unsafe fn to_Vector_const_OpIndex_OpIndex(self) -> Vector_const_OpIndex {
        Vector_const_OpIndex::new_OpIndex_ptr(self.span_.data() as *const OpIndex, self.span_.size())
    }
}

impl Vector_Float32 {
    #[inline]
    pub unsafe fn to_Vector_const_Float32_Float32(self) -> Vector_const_Float32 {
        Vector_const_Float32::new(self.span_.data(), self.span_.size())
    }
}

impl Vector_Simd128 {
    #[inline]
    pub unsafe fn to_Vector_const_Simd128_Simd128(self) -> Vector_const_Simd128 {
        Vector_const_Simd128::new(self.span_.data(), self.span_.size())
    }
}

impl Vector_FMOperation {
    #[inline]
    pub unsafe fn to_Vector_const_FMOperation_FMOperation(self) -> Vector_const_FMOperation {
        Vector_const_FMOperation::new(self.span_.data(), self.span_.size())
    }
}

impl Vector_const_i32 {
    #[inline]
    pub unsafe fn cast_const_u32(input: Vector_const_u32) -> Self {
        // Casting is potentially dangerous, so be really restrictive here. This
        // might be lifted once we have use cases for that.
        Self::new_i32_ptr(input.begin() as *const i32, input.size().wrapping_mul(size_of::<u32>()) / size_of::<i32>())
    }
}

impl Vector_const_isize {
    #[inline]
    pub unsafe fn cast_const_usize(input: Vector_const_usize) -> Self {
        // Casting is potentially dangerous, so be really restrictive here. This
        // might be lifted once we have use cases for that.
        Self::new(input.begin() as *const isize, input.size().wrapping_mul(size_of::<usize>()) / size_of::<isize>())
    }
}

impl Vector_const_u8 {
    #[inline]
    pub unsafe fn base_cast_const_i8_Vector_const_i8_189_5f5f7(input: Vector_const_i8) -> Self {
        // Casting is potentially dangerous, so be really restrictive here. This
        // might be lifted once we have use cases for that.
        Self::new_u8_ptr(input.begin() as *const u8, input.size().wrapping_mul(size_of::<i8>()))
    }
}

impl Vector_const_u16 {
    #[inline]
    pub unsafe fn cast_const_i16(input: Vector_const_i16) -> Self {
        // Casting is potentially dangerous, so be really restrictive here. This
        // might be lifted once we have use cases for that.
        Self::new_u16_ptr(input.begin() as *const u16, input.size().wrapping_mul(size_of::<i16>()) / size_of::<u16>())
    }
}

impl Vector_i8 {
    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool {
        equal_i8_ptr_i8_ptr(self.begin(), self.end(), other.begin(), other.end())
    }
}

impl crate::src::base::vector::Vector_const_i8 {
    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool {
        equal_const_i8_ptr_const_i8_ptr(self.begin(), self.end(), other.begin(), other.end())
    }
}

impl Vector_const_i32 {
    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool {
        equal_const_i32_ptr_const_i32_ptr(self.begin(), self.end(), other.begin(), other.end())
    }
}

impl Vector_const_Value {
    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool {
        equal_const_Value_ptr_const_Value_ptr(self.begin(), self.end(), other.begin(), other.end())
    }
}

impl Vector_i32 {
    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool {
        equal_i32_ptr_i32_ptr(self.begin(), self.end(), other.begin(), other.end())
    }
}

impl Vector_u8 {
    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool {
        equal_u8_ptr_u8_ptr(self.begin(), self.end(), other.begin(), other.end())
    }
}

impl Vector_i8 {
    #[inline]
    pub unsafe fn op_eq_i8(self, other: crate::src::base::vector::Vector_const_i8) -> bool {
        equal_i8_ptr_const_i8_ptr(self.begin(), self.end(), other.begin(), other.end())
    }
}

impl Vector_i32 {
    #[inline]
    pub unsafe fn op_eq_i32(self, other: Vector_const_i32) -> bool {
        equal_i32_ptr_const_i32_ptr(self.begin(), self.end(), other.begin(), other.end())
    }
}

pub unsafe fn StaticOneByteVector_15(array: *const [i8; 15]) -> Vector_const_u8 {
    OneByteVector_usize(array as *const i8, 15 - 1)
}

pub unsafe fn StaticOneByteVector_31(array: *const [i8; 31]) -> Vector_const_u8 {
    OneByteVector_usize(array as *const i8, 31 - 1)
}

pub unsafe fn StaticOneByteVector_3(array: *const [i8; 3]) -> Vector_const_u8 {
    OneByteVector_usize(array as *const i8, 3 - 1)
}

pub unsafe fn StaticOneByteVector_53(array: *const [i8; 53]) -> Vector_const_u8 {
    OneByteVector_usize(array as *const i8, 53 - 1)
}

// For string literals, ArrayVector("foo") returns a vector ['f', 'o', 'o', \0]
// with length 4 and null-termination.
#[inline]
pub unsafe fn ArrayVector_i8_3(arr: *mut [i8; 3]) -> Vector_i8 { Vector_i8::new_i8_ptr(arr as *mut i8, 3) }

#[inline]
pub unsafe fn ArrayVector_const_i8_4(arr: *const [i8; 4]) -> crate::src::base::vector::Vector_const_i8 {
    crate::src::base::vector::Vector_const_i8::new(arr as *const i8, 4)
}

#[inline]
pub unsafe fn ArrayVector_const_i8_5(arr: *const [i8; 5]) -> crate::src::base::vector::Vector_const_i8 {
    crate::src::base::vector::Vector_const_i8::new(arr as *const i8, 5)
}

#[inline]
pub unsafe fn ArrayVector_const_f64_49(arr: *const [f64; 49]) -> Vector_const_f64 {
    Vector_const_f64::new(arr as *const f64, 49)
}

#[inline]
pub unsafe fn ArrayVector_const_f32_116(arr: *const [f32; 116]) -> Vector_const_f32 {
    Vector_const_f32::new(arr as *const f32, 116)
}

#[inline]
pub unsafe fn ArrayVector_const_i32_5(arr: *const [i32; 5]) -> Vector_const_i32 {
    Vector_const_i32::new_i32_ptr(arr as *const i32, 5)
}

#[inline]
pub unsafe fn ArrayVector_const_isize_7(arr: *const [isize; 7]) -> Vector_const_isize {
    Vector_const_isize::new(arr as *const isize, 7)
}

#[inline]
pub unsafe fn ArrayVector_const_i16_9(arr: *const [i16; 9]) -> Vector_const_i16 {
    Vector_const_i16::new(arr as *const i16, 9)
}

#[inline]
pub unsafe fn ArrayVector_const_i8_9(arr: *const [i8; 9]) -> Vector_const_i8 {
    Vector_const_i8::new(arr as *const i8, 9)
}

#[inline]
pub unsafe fn ArrayVector_const_u8_10(arr: *const [u8; 10]) -> Vector_const_u8 {
    Vector_const_u8::new_u8_ptr(arr as *const u8, 10)
}

#[inline]
pub unsafe fn ArrayVector_const_u8_1164(arr: *const [u8; 1164]) -> Vector_const_u8 {
    Vector_const_u8::new_u8_ptr(arr as *const u8, 1164)
}

#[inline]
pub unsafe fn ArrayVector_const_u8_1187(arr: *const [u8; 1187]) -> Vector_const_u8 {
    Vector_const_u8::new_u8_ptr(arr as *const u8, 1187)
}

#[inline]
pub unsafe fn ArrayVector_const_u8_11(arr: *const [u8; 11]) -> Vector_const_u8 {
    Vector_const_u8::new_u8_ptr(arr as *const u8, 11)
}

#[inline]
pub unsafe fn ArrayVector_const_u8_12(arr: *const [u8; 12]) -> Vector_const_u8 {
    Vector_const_u8::new_u8_ptr(arr as *const u8, 12)
}

#[inline]
pub unsafe fn ArrayVector_const_u8_13(arr: *const [u8; 13]) -> Vector_const_u8 {
    Vector_const_u8::new_u8_ptr(arr as *const u8, 13)
}

#[inline]
pub unsafe fn ArrayVector_const_u8_14(arr: *const [u8; 14]) -> Vector_const_u8 {
    Vector_const_u8::new_u8_ptr(arr as *const u8, 14)
}

#[inline]
pub unsafe fn ArrayVector_const_u8_159(arr: *const [u8; 159]) -> Vector_const_u8 {
    Vector_const_u8::new_u8_ptr(arr as *const u8, 159)
}

#[inline]
pub unsafe fn ArrayVector_const_u8_15(arr: *const [u8; 15]) -> Vector_const_u8 {
    Vector_const_u8::new_u8_ptr(arr as *const u8, 15)
}

#[inline]
pub unsafe fn ArrayVector_const_u8_16(arr: *const [u8; 16]) -> Vector_const_u8 {
    Vector_const_u8::new_u8_ptr(arr as *const u8, 16)
}

#[inline]
pub unsafe fn ArrayVector_const_u8_17(arr: *const [u8; 17]) -> Vector_const_u8 {
    Vector_const_u8::new_u8_ptr(arr as *const u8, 17)
}

#[inline]
pub unsafe fn ArrayVector_const_u8_18(arr: *const [u8; 18]) -> Vector_const_u8 {
    Vector_const_u8::new_u8_ptr(arr as *const u8, 18)
}

#[inline]
pub unsafe fn ArrayVector_const_u8_196(arr: *const [u8; 196]) -> Vector_const_u8 {
    Vector_const_u8::new_u8_ptr(arr as *const u8, 196)
}

#[inline]
pub unsafe fn ArrayVector_const_u8_19(arr: *const [u8; 19]) -> Vector_const_u8 {
    Vector_const_u8::new_u8_ptr(arr as *const u8, 19)
}

#[inline]
pub unsafe fn ArrayVector_const_u8_1(arr: *const [u8; 1]) -> Vector_const_u8 {
    Vector_const_u8::new_u8_ptr(arr as *const u8, 1)
}

#[inline]
pub unsafe fn ArrayVector_const_u8_20(arr: *const [u8; 20]) -> Vector_const_u8 {
    Vector_const_u8::new_u8_ptr(arr as *const u8, 20)
}

#[inline]
pub unsafe fn ArrayVector_const_u8_21(arr: *const [u8; 21]) -> Vector_const_u8 {
    Vector_const_u8::new_u8_ptr(arr as *const u8, 21)
}

#[inline]
pub unsafe fn ArrayVector_const_u8_22(arr: *const [u8; 22]) -> Vector_const_u8 {
    Vector_const_u8::new_u8_ptr(arr as *const u8, 22)
}

#[inline]
pub unsafe fn ArrayVector_const_u8_23(arr: *const [u8; 23]) -> Vector_const_u8 {
    Vector_const_u8::new_u8_ptr(arr as *const u8, 23)
}

#[inline]
pub unsafe fn ArrayVector_const_u8_24(arr: *const [u8; 24]) -> Vector_const_u8 {
    Vector_const_u8::new_u8_ptr(arr as *const u8, 24)
}

#[inline]
pub unsafe fn ArrayVector_const_u8_25(arr: *const [u8; 25]) -> Vector_const_u8 {
    Vector_const_u8::new_u8_ptr(arr as *const u8, 25)
}

#[inline]
pub unsafe fn ArrayVector_const_u8_26(arr: *const [u8; 26]) -> Vector_const_u8 {
    Vector_const_u8::new_u8_ptr(arr as *const u8, 26)
}

#[inline]
pub unsafe fn ArrayVector_const_u8_27(arr: *const [u8; 27]) -> Vector_const_u8 {
    Vector_const_u8::new_u8_ptr(arr as *const u8, 27)
}

#[inline]
pub unsafe fn ArrayVector_const_u8_28(arr: *const [u8; 28]) -> Vector_const_u8 {
    Vector_const_u8::new_u8_ptr(arr as *const u8, 28)
}

#[inline]
pub unsafe fn ArrayVector_const_u8_29(arr: *const [u8; 29]) -> Vector_const_u8 {
    Vector_const_u8::new_u8_ptr(arr as *const u8, 29)
}

#[inline]
pub unsafe fn ArrayVector_const_u8_2(arr: *const [u8; 2]) -> Vector_const_u8 {
    Vector_const_u8::new_u8_ptr(arr as *const u8, 2)
}

#[inline]
pub unsafe fn ArrayVector_const_u8_30(arr: *const [u8; 30]) -> Vector_const_u8 {
    Vector_const_u8::new_u8_ptr(arr as *const u8, 30)
}

#[inline]
pub unsafe fn ArrayVector_const_u8_312(arr: *const [u8; 312]) -> Vector_const_u8 {
    Vector_const_u8::new_u8_ptr(arr as *const u8, 312)
}

#[inline]
pub unsafe fn ArrayVector_const_u8_32(arr: *const [u8; 32]) -> Vector_const_u8 {
    Vector_const_u8::new_u8_ptr(arr as *const u8, 32)
}

#[inline]
pub unsafe fn ArrayVector_const_u8_33(arr: *const [u8; 33]) -> Vector_const_u8 {
    Vector_const_u8::new_u8_ptr(arr as *const u8, 33)
}

#[inline]
pub unsafe fn ArrayVector_const_u8_34(arr: *const [u8; 34]) -> Vector_const_u8 {
    Vector_const_u8::new_u8_ptr(arr as *const u8, 34)
}

#[inline]
pub unsafe fn ArrayVector_const_u8_35(arr: *const [u8; 35]) -> Vector_const_u8 {
    Vector_const_u8::new_u8_ptr(arr as *const u8, 35)
}

#[inline]
pub unsafe fn ArrayVector_const_u8_36(arr: *const [u8; 36]) -> Vector_const_u8 {
    Vector_const_u8::new_u8_ptr(arr as *const u8, 36)
}

#[inline]
pub unsafe fn ArrayVector_const_u8_37(arr: *const [u8; 37]) -> Vector_const_u8 {
    Vector_const_u8::new_u8_ptr(arr as *const u8, 37)
}

#[inline]
pub unsafe fn ArrayVector_const_u8_38(arr: *const [u8; 38]) -> Vector_const_u8 {
    Vector_const_u8::new_u8_ptr(arr as *const u8, 38)
}

#[inline]
pub unsafe fn ArrayVector_const_u8_39(arr: *const [u8; 39]) -> Vector_const_u8 {
    Vector_const_u8::new_u8_ptr(arr as *const u8, 39)
}

#[inline]
pub unsafe fn ArrayVector_const_u8_3(arr: *const [u8; 3]) -> Vector_const_u8 {
    Vector_const_u8::new_u8_ptr(arr as *const u8, 3)
}

#[inline]
pub unsafe fn ArrayVector_const_u8_40(arr: *const [u8; 40]) -> Vector_const_u8 {
    Vector_const_u8::new_u8_ptr(arr as *const u8, 40)
}

#[inline]
pub unsafe fn ArrayVector_const_u8_41(arr: *const [u8; 41]) -> Vector_const_u8 {
    Vector_const_u8::new_u8_ptr(arr as *const u8, 41)
}

#[inline]
pub unsafe fn ArrayVector_const_u8_42(arr: *const [u8; 42]) -> Vector_const_u8 {
    Vector_const_u8::new_u8_ptr(arr as *const u8, 42)
}

#[inline]
pub unsafe fn ArrayVector_const_u8_45(arr: *const [u8; 45]) -> Vector_const_u8 {
    Vector_const_u8::new_u8_ptr(arr as *const u8, 45)
}

#[inline]
pub unsafe fn ArrayVector_const_u8_46(arr: *const [u8; 46]) -> Vector_const_u8 {
    Vector_const_u8::new_u8_ptr(arr as *const u8, 46)
}

#[inline]
pub unsafe fn ArrayVector_const_u8_47(arr: *const [u8; 47]) -> Vector_const_u8 {
    Vector_const_u8::new_u8_ptr(arr as *const u8, 47)
}

#[inline]
pub unsafe fn ArrayVector_const_u8_4(arr: *const [u8; 4]) -> Vector_const_u8 {
    Vector_const_u8::new_u8_ptr(arr as *const u8, 4)
}

#[inline]
pub unsafe fn ArrayVector_const_u8_50(arr: *const [u8; 50]) -> Vector_const_u8 {
    Vector_const_u8::new_u8_ptr(arr as *const u8, 50)
}

#[inline]
pub unsafe fn ArrayVector_const_u8_51(arr: *const [u8; 51]) -> Vector_const_u8 {
    Vector_const_u8::new_u8_ptr(arr as *const u8, 51)
}

#[inline]
pub unsafe fn ArrayVector_const_u8_52(arr: *const [u8; 52]) -> Vector_const_u8 {
    Vector_const_u8::new_u8_ptr(arr as *const u8, 52)
}

#[inline]
pub unsafe fn ArrayVector_const_u8_538(arr: *const [u8; 538]) -> Vector_const_u8 {
    Vector_const_u8::new_u8_ptr(arr as *const u8, 538)
}

#[inline]
pub unsafe fn ArrayVector_const_u8_53(arr: *const [u8; 53]) -> Vector_const_u8 {
    Vector_const_u8::new_u8_ptr(arr as *const u8, 53)
}

#[inline]
pub unsafe fn ArrayVector_const_u8_54(arr: *const [u8; 54]) -> Vector_const_u8 {
    Vector_const_u8::new_u8_ptr(arr as *const u8, 54)
}

#[inline]
pub unsafe fn ArrayVector_const_u8_55(arr: *const [u8; 55]) -> Vector_const_u8 {
    Vector_const_u8::new_u8_ptr(arr as *const u8, 55)
}

#[inline]
pub unsafe fn ArrayVector_const_u8_56(arr: *const [u8; 56]) -> Vector_const_u8 {
    Vector_const_u8::new_u8_ptr(arr as *const u8, 56)
}

#[inline]
pub unsafe fn ArrayVector_const_u8_59(arr: *const [u8; 59]) -> Vector_const_u8 {
    Vector_const_u8::new_u8_ptr(arr as *const u8, 59)
}

#[inline]
pub unsafe fn ArrayVector_const_u8_5(arr: *const [u8; 5]) -> Vector_const_u8 {
    Vector_const_u8::new_u8_ptr(arr as *const u8, 5)
}

#[inline]
pub unsafe fn ArrayVector_const_u8_60(arr: *const [u8; 60]) -> Vector_const_u8 {
    Vector_const_u8::new_u8_ptr(arr as *const u8, 60)
}

#[inline]
pub unsafe fn ArrayVector_const_u8_65536(arr: *const [u8; 65536]) -> Vector_const_u8 {
    Vector_const_u8::new_u8_ptr(arr as *const u8, 65536)
}

#[inline]
pub unsafe fn ArrayVector_const_u8_66(arr: *const [u8; 66]) -> Vector_const_u8 {
    Vector_const_u8::new_u8_ptr(arr as *const u8, 66)
}

#[inline]
pub unsafe fn ArrayVector_const_u8_67(arr: *const [u8; 67]) -> Vector_const_u8 {
    Vector_const_u8::new_u8_ptr(arr as *const u8, 67)
}

#[inline]
pub unsafe fn ArrayVector_const_u8_68(arr: *const [u8; 68]) -> Vector_const_u8 {
    Vector_const_u8::new_u8_ptr(arr as *const u8, 68)
}

#[inline]
pub unsafe fn ArrayVector_const_u8_69(arr: *const [u8; 69]) -> Vector_const_u8 {
    Vector_const_u8::new_u8_ptr(arr as *const u8, 69)
}

#[inline]
pub unsafe fn ArrayVector_const_u8_6(arr: *const [u8; 6]) -> Vector_const_u8 {
    Vector_const_u8::new_u8_ptr(arr as *const u8, 6)
}

#[inline]
pub unsafe fn ArrayVector_const_u8_70(arr: *const [u8; 70]) -> Vector_const_u8 {
    Vector_const_u8::new_u8_ptr(arr as *const u8, 70)
}

#[inline]
pub unsafe fn ArrayVector_const_u8_71(arr: *const [u8; 71]) -> Vector_const_u8 {
    Vector_const_u8::new_u8_ptr(arr as *const u8, 71)
}

#[inline]
pub unsafe fn ArrayVector_const_u8_72(arr: *const [u8; 72]) -> Vector_const_u8 {
    Vector_const_u8::new_u8_ptr(arr as *const u8, 72)
}

#[inline]
pub unsafe fn ArrayVector_const_u8_77(arr: *const [u8; 77]) -> Vector_const_u8 {
    Vector_const_u8::new_u8_ptr(arr as *const u8, 77)
}

#[inline]
pub unsafe fn ArrayVector_const_u8_7(arr: *const [u8; 7]) -> Vector_const_u8 {
    Vector_const_u8::new_u8_ptr(arr as *const u8, 7)
}

#[inline]
pub unsafe fn ArrayVector_const_u8_83(arr: *const [u8; 83]) -> Vector_const_u8 {
    Vector_const_u8::new_u8_ptr(arr as *const u8, 83)
}

#[inline]
pub unsafe fn ArrayVector_const_u8_84(arr: *const [u8; 84]) -> Vector_const_u8 {
    Vector_const_u8::new_u8_ptr(arr as *const u8, 84)
}

#[inline]
pub unsafe fn ArrayVector_const_u8_8(arr: *const [u8; 8]) -> Vector_const_u8 {
    Vector_const_u8::new_u8_ptr(arr as *const u8, 8)
}

#[inline]
pub unsafe fn ArrayVector_const_u8_9(arr: *const [u8; 9]) -> Vector_const_u8 {
    Vector_const_u8::new_u8_ptr(arr as *const u8, 9)
}

#[inline]
pub unsafe fn ArrayVector_const_u32_60(arr: *const [u32; 60]) -> Vector_const_u32 {
    Vector_const_u32::new(arr as *const u32, 60)
}

#[inline]
pub unsafe fn ArrayVector_const_usize_83(arr: *const [usize; 83]) -> Vector_const_usize {
    Vector_const_usize::new(arr as *const usize, 83)
}

#[inline]
pub unsafe fn ArrayVector_const_FMOperation_f64_5(arr: *const [FMOperation_f64; 5]) -> Vector_const_FMOperation_f64 {
    Vector_const_FMOperation_f64::new(arr as *const FMOperation_f64, 5)
}

#[inline]
pub unsafe fn ArrayVector_const_FMOperation_f32_5(arr: *const [FMOperation_f32; 5]) -> Vector_const_FMOperation_f32 {
    Vector_const_FMOperation_f32::new(arr as *const FMOperation_f32, 5)
}

#[inline]
pub unsafe fn ArrayVector_i32_3(arr: *mut [i32; 3]) -> Vector_i32 { Vector_i32::new_i32_ptr(arr as *mut i32, 3) }

#[inline]
pub unsafe fn ArrayVector_u8_1(arr: *mut [u8; 1]) -> Vector_u8 { Vector_u8::new_u8_ptr(arr as *mut u8, 1) }

#[inline]
pub unsafe fn ArrayVector_u8_256(arr: *mut [u8; 256]) -> Vector_u8 { Vector_u8::new_u8_ptr(arr as *mut u8, 256) }

#[inline]
pub unsafe fn ArrayVector_u8_2(arr: *mut [u8; 2]) -> Vector_u8 { Vector_u8::new_u8_ptr(arr as *mut u8, 2) }

#[inline]
pub unsafe fn ArrayVector_u8_6(arr: *mut [u8; 6]) -> Vector_u8 { Vector_u8::new_u8_ptr(arr as *mut u8, 6) }

#[inline]
pub unsafe fn ArrayVector_u8_7(arr: *mut [u8; 7]) -> Vector_u8 { Vector_u8::new_u8_ptr(arr as *mut u8, 7) }

#[inline]
pub unsafe fn ArrayVector_DirectHandle_Object_1(arr: *mut [DirectHandle_Object; 1]) -> Vector_DirectHandle_Object {
    Vector_DirectHandle_Object::new_DirectHandle_Object_ptr(arr as *mut DirectHandle_Object, 1)
}

#[inline]
pub unsafe fn ArrayVector_FMOperation_5(arr: *mut [FMOperation; 5]) -> Vector_FMOperation {
    Vector_FMOperation::new(arr as *mut FMOperation, 5)
}

// Construct a Vector from a start pointer and a size.
#[inline]
pub unsafe fn VectorOf_const_i32(start: *const i32, size: usize) -> Vector_const_i32 {
    Vector_const_i32::new_i32_ptr(start, size)
}

#[inline]
pub unsafe fn VectorOf_const_u16(start: *const u16, size: usize) -> Vector_const_u16 {
    Vector_const_u16::new_u16_ptr(start, size)
}

#[inline]
pub unsafe fn VectorOf_const_DirectHandle_String_(
    start: *const DirectHandle_String_,
    size: usize,
) -> Vector_const_DirectHandle_String_ {
    Vector_const_DirectHandle_String_::new(start, size)
}

#[inline]
pub unsafe fn base_VectorOf_const_Snapshot_Snapshot_ptr_usize_249_58b3a(
    start: *const SnapshotTable_bool_KeyData_Snapshot,
    size: usize,
) -> base_Vector_const_Snapshot_1e005 {
    base_Vector_const_Snapshot_1e005::new(start, size)
}

#[inline]
pub unsafe fn base_VectorOf_const_Snapshot_Snapshot_ptr_usize_249_9cbf6(
    start: *const SnapshotTable_i32_Snapshot,
    size: usize,
) -> base_Vector_const_Snapshot_da176 {
    base_Vector_const_Snapshot_da176::new(start, size)
}

#[inline]
pub unsafe fn VectorOf_const_V_Word32(start: *const V_Word32, size: usize) -> Vector_const_V_Word32 {
    Vector_const_V_Word32::new(start, size)
}

#[inline]
pub unsafe fn VectorOf_const_Value(start: *const DebugSideTable_Entry_Value, size: usize) -> Vector_const_Value {
    Vector_const_Value::new(start, size)
}

#[inline]
pub unsafe fn VectorOf_NonTrivial_i32(start: *mut NonTrivial_i32, size: usize) -> Vector_NonTrivial_i32 {
    Vector_NonTrivial_i32::new(start, size)
}

#[inline]
pub unsafe fn VectorOf_Float32(start: *mut Float32, size: usize) -> Vector_Float32 { Vector_Float32::new(start, size) }

#[inline]
pub unsafe fn VectorOf_Simd128(start: *mut Simd128, size: usize) -> Vector_Simd128 { Vector_Simd128::new(start, size) }

#[inline]
pub unsafe fn base_VectorOf_LogEntry_LogEntry_ptr_usize_249_23d66(
    start: *mut SnapshotTable_bool_KeyData_LogEntry,
    size: usize,
) -> base_Vector_LogEntry_e719f {
    base_Vector_LogEntry_e719f::new(start, size)
}

#[inline]
pub unsafe fn base_VectorOf_LogEntry_LogEntry_ptr_usize_249_50ed4(
    start: *mut SnapshotTable_i32_LogEntry,
    size: usize,
) -> base_Vector_LogEntry_0f1cb {
    base_Vector_LogEntry_0f1cb::new(start, size)
}

// Construct a Vector from anything compatible with std::data and std::size (ie,
// an array, or a container providing a {data()} and {size()} accessor).
#[inline]
pub unsafe fn VectorOf_9681(c: *const array_RegisterRepresentation_4) -> Vector_const_RegisterRepresentation {
    VectorOf_const_RegisterRepresentation(
        data_array_RegisterRepresentation_4(c),
        size_array_RegisterRepresentation_4(*c),
    )
}

#[inline]
pub unsafe fn VectorOf_vector_Value_ref(c: *const vector_Value) -> Vector_const_Value {
    VectorOf_const_Value(data_vector_Value(c), size_vector_Value(c))
}

#[inline]
pub unsafe fn base_VectorOf_u8_array_ref_u8_array_ref_256_b834e(c: *const [u8; 22]) -> Vector_const_u8 {
    VectorOf_const_u8(data_const_u8_22(c), size_u8_22(c))
}

#[inline]
pub unsafe fn base_VectorOf_u8_array_ref_u8_array_ref_256_ae864(c: *const [u8; 23]) -> Vector_const_u8 {
    VectorOf_const_u8(data_const_u8_23(c), size_u8_23(c))
}

#[inline]
pub unsafe fn base_VectorOf_u8_array_ref_u8_array_ref_256_2839f(c: *const [u8; 24]) -> Vector_const_u8 {
    VectorOf_const_u8(data_const_u8_24(c), size_u8_24(c))
}

#[inline]
pub unsafe fn base_VectorOf_u8_array_ref_u8_array_ref_256_dcf31(c: *const [u8; 25]) -> Vector_const_u8 {
    VectorOf_const_u8(data_const_u8_25(c), size_u8_25(c))
}

#[inline]
pub unsafe fn base_VectorOf_u8_array_ref_u8_array_ref_256_4be77(c: *const [u8; 33]) -> Vector_const_u8 {
    VectorOf_const_u8(data_const_u8_33(c), size_u8_33(c))
}

#[inline]
pub unsafe fn base_VectorOf_u8_array_ref_u8_array_ref_256_3c9f9(c: *const [u8; 45]) -> Vector_const_u8 {
    VectorOf_const_u8(data_const_u8_45(c), size_u8_45(c))
}

#[inline]
pub unsafe fn base_VectorOf_u8_array_ref_u8_array_ref_256_d5133(c: *const [u8; 61]) -> Vector_const_u8 {
    VectorOf_const_u8(data_const_u8_61(c), size_u8_61(c))
}

#[inline]
pub unsafe fn VectorOf_i32_array_ref(c: *mut [i32; 3]) -> Vector_i32 {
    crate::src::base::vector::VectorOf_i32(data_i32_3(c), size_i32_3(c))
}

#[inline]
pub unsafe fn VectorOf_array_NonTrivial_i32_0_ref(c: *mut array_NonTrivial_i32_0) -> Vector_NonTrivial_i32 {
    VectorOf_NonTrivial_i32(data_array_NonTrivial_i32_0(c), size_array_NonTrivial_i32_0(*c))
}

#[inline]
pub unsafe fn VectorOf_array_NonTrivial_i32_10_ref(c: *mut array_NonTrivial_i32_10) -> Vector_NonTrivial_i32 {
    VectorOf_NonTrivial_i32(data_array_NonTrivial_i32_10(c), size_array_NonTrivial_i32_10(c))
}

#[inline]
pub unsafe fn VectorOf_array_NonTrivial_i32_15_ref(c: *mut array_NonTrivial_i32_15) -> Vector_NonTrivial_i32 {
    VectorOf_NonTrivial_i32(data_array_NonTrivial_i32_15(c), size_array_NonTrivial_i32_15(c))
}

#[inline]
pub unsafe fn VectorOf_array_NonTrivial_i32_17_ref(c: *mut array_NonTrivial_i32_17) -> Vector_NonTrivial_i32 {
    VectorOf_NonTrivial_i32(data_array_NonTrivial_i32_17(c), size_array_NonTrivial_i32_17(c))
}

#[inline]
pub unsafe fn VectorOf_array_NonTrivial_i32_19_ref(c: *mut array_NonTrivial_i32_19) -> Vector_NonTrivial_i32 {
    VectorOf_NonTrivial_i32(data_array_NonTrivial_i32_19(c), size_array_NonTrivial_i32_19(c))
}

#[inline]
pub unsafe fn VectorOf_array_NonTrivial_i32_2_ref(c: *mut array_NonTrivial_i32_2) -> Vector_NonTrivial_i32 {
    VectorOf_NonTrivial_i32(data_array_NonTrivial_i32_2(c), size_array_NonTrivial_i32_2(c))
}

#[inline]
pub unsafe fn VectorOf_array_NonTrivial_i32_5_ref(c: *mut array_NonTrivial_i32_5) -> Vector_NonTrivial_i32 {
    VectorOf_NonTrivial_i32(data_array_NonTrivial_i32_5(c), size_array_NonTrivial_i32_5(c))
}

#[inline]
pub unsafe fn VectorOf_array_NonTrivial_i32_7_ref(c: *mut array_NonTrivial_i32_7) -> Vector_NonTrivial_i32 {
    VectorOf_NonTrivial_i32(data_array_NonTrivial_i32_7(c), size_array_NonTrivial_i32_7(c))
}

#[inline]
pub unsafe fn VectorOf_array_NonTrivial_i32_9_ref(c: *mut array_NonTrivial_i32_9) -> Vector_NonTrivial_i32 {
    VectorOf_NonTrivial_i32(data_array_NonTrivial_i32_9(c), size_array_NonTrivial_i32_9(c))
}

#[inline]
pub unsafe fn VectorOf_array_DirectHandle_Object_3_ref(
    c: *mut array_DirectHandle_Object_3,
) -> Vector_DirectHandle_Object {
    VectorOf_DirectHandle_Object_DirectHandle_Object_ptr(
        data_array_DirectHandle_Object_3(c),
        size_array_DirectHandle_Object_3(c),
    )
}

#[inline]
pub unsafe fn VectorOf_array_DirectHandle_Object_4_ref(
    c: *mut array_DirectHandle_Object_4,
) -> Vector_DirectHandle_Object {
    VectorOf_DirectHandle_Object_DirectHandle_Object_ptr(
        data_array_DirectHandle_Object_4(c),
        size_array_DirectHandle_Object_4(c),
    )
}

#[inline]
pub unsafe fn base_VectorOf_u8_array_ref_u8_array_ref_256_0f6f6(c: *mut [u8; 115]) -> Vector_u8 {
    crate::src::base::vector::VectorOf_u8(data_u8_115(c), size_u8_115(c))
}

#[inline]
pub unsafe fn base_VectorOf_u8_array_ref_u8_array_ref_256_ad7e1(c: *mut [u8; 12]) -> Vector_u8 {
    crate::src::base::vector::VectorOf_u8(data_u8_12(c), size_u8_12(c))
}

#[inline]
pub unsafe fn base_VectorOf_u8_array_ref_u8_array_ref_256_21231(c: *mut [u8; 26]) -> Vector_u8 {
    crate::src::base::vector::VectorOf_u8(data_u8_26(c), size_u8_26(c))
}

#[inline]
pub unsafe fn base_VectorOf_u8_array_ref_u8_array_ref_256_e7b04(c: *mut [u8; 37]) -> Vector_u8 {
    crate::src::base::vector::VectorOf_u8(data_u8_37(c), size_u8_37(c))
}

#[inline]
pub unsafe fn VectorOf_SmallVector_u8_10_ref(c: *mut SmallVector_u8_10) -> Vector_u8 {
    crate::src::base::vector::VectorOf_u8(data_SmallVector_u8_10(c), size_SmallVector_u8_10(c))
}

#[inline]
pub unsafe fn VectorOf_SmallVector_u8_16_ref(c: *mut SmallVector_u8_16) -> Vector_u8 {
    crate::src::base::vector::VectorOf_u8(data_SmallVector_u8_16(c), size_SmallVector_u8_16(c))
}

#[inline]
pub unsafe fn VectorOf_SmallVector_u8_220_ref(c: *mut SmallVector_u8_220) -> Vector_u8 {
    crate::src::base::vector::VectorOf_u8(data_SmallVector_u8_220(c), size_SmallVector_u8_220(c))
}

#[inline]
pub unsafe fn VectorOf_SmallVector_u8_232_ref(c: *mut SmallVector_u8_232) -> Vector_u8 {
    crate::src::base::vector::VectorOf_u8(data_SmallVector_u8_232(c), size_SmallVector_u8_232(c))
}

#[inline]
pub unsafe fn VectorOf_SmallVector_u8_255_ref(c: *mut SmallVector_u8_255) -> Vector_u8 {
    crate::src::base::vector::VectorOf_u8(data_SmallVector_u8_255(c), size_SmallVector_u8_255(c))
}

#[inline]
pub unsafe fn VectorOf_SmallVector_u8_402_ref(c: *mut SmallVector_u8_402) -> Vector_u8 {
    crate::src::base::vector::VectorOf_u8(data_SmallVector_u8_402(c), size_SmallVector_u8_402(c))
}

#[inline]
pub unsafe fn VectorOf_SmallVector_u8_652_ref(c: *mut SmallVector_u8_652) -> Vector_u8 {
    crate::src::base::vector::VectorOf_u8(data_SmallVector_u8_652(c), size_SmallVector_u8_652(c))
}

#[inline]
pub unsafe fn VectorOf_SmallVector_Float32_5_ref(c: *mut SmallVector_Float32_5) -> Vector_Float32 {
    VectorOf_Float32(data_SmallVector_Float32_5(c), size_SmallVector_Float32_5(c))
}

#[inline]
pub unsafe fn VectorOf_SmallVector_Float32_9_ref(c: *mut SmallVector_Float32_9) -> Vector_Float32 {
    VectorOf_Float32(data_SmallVector_Float32_9(c), size_SmallVector_Float32_9(c))
}

#[inline]
pub unsafe fn VectorOf_ce73(c: *mut SmallVector_RegisterRepresentation_1) -> Vector_RegisterRepresentation {
    crate::src::base::vector::VectorOf_RegisterRepresentation(data_d0a3(c), size_f008(c))
}

#[inline]
pub unsafe fn VectorOf_2d65(c: *mut SmallVector_RegisterRepresentation_3) -> Vector_RegisterRepresentation {
    crate::src::base::vector::VectorOf_RegisterRepresentation(data_f586(c), size_fd18(c))
}

#[inline]
pub unsafe fn VectorOf_49e8(c: *mut SmallVector_RegisterRepresentation_9) -> Vector_RegisterRepresentation {
    crate::src::base::vector::VectorOf_RegisterRepresentation(data_04e2(c), size_49b0(c))
}

#[inline]
pub unsafe fn VectorOf_DirectHandle_Object_array_ref(c: *mut [DirectHandle_Object; 6]) -> Vector_DirectHandle_Object {
    VectorOf_DirectHandle_Object_DirectHandle_Object_ptr(data_DirectHandle_Object_6(c), size_DirectHandle_Object_6(c))
}

#[inline]
pub unsafe fn base_VectorOf_Simd128_array_ref_Simd128_array_ref_256_d838a(c: *mut [Simd128; 3]) -> Vector_Simd128 {
    VectorOf_Simd128(data_Simd128_3(c), size_Simd128_3(c))
}

#[inline]
pub unsafe fn base_VectorOf_Simd128_array_ref_Simd128_array_ref_256_30854(c: *mut [Simd128; 5]) -> Vector_Simd128 {
    VectorOf_Simd128(data_Simd128_5(c), size_Simd128_5(c))
}

#[inline]
pub unsafe fn base_VectorOf_Simd128_array_ref_Simd128_array_ref_256_dce2a(c: *mut [Simd128; 6]) -> Vector_Simd128 {
    VectorOf_Simd128(data_Simd128_6(c), size_Simd128_6(c))
}

#[inline]
pub unsafe fn VectorOf_ZoneVector_Case_ref(c: *mut ZoneVector_Case) -> Vector_Case {
    VectorOf_Case(data_ZoneVector_Case(c), size_ZoneVector_Case(c))
}

// Construct a Vector from an initializer list. The vector can obviously only be
// used as long as the initializer list is live. Valid uses include direct use
// in parameter lists: F(VectorOf({1, 2, 3}));
#[inline]
pub unsafe fn VectorOf_i32(list: initializer_list_i32) -> Vector_const_i32 {
    VectorOf_const_i32(list.begin(), list.size())
}

#[inline]
pub unsafe fn VectorOf_u8(list: initializer_list_u8) -> Vector_const_u8 { VectorOf_const_u8(list.begin(), list.size()) }

#[inline]
pub unsafe fn VectorOf_DirectHandle_String_(
    list: initializer_list_DirectHandle_String_,
) -> Vector_const_DirectHandle_String_ {
    VectorOf_const_DirectHandle_String_(list.begin(), list.size())
}

#[inline]
pub unsafe fn VectorOf_RegisterRepresentation(
    list: initializer_list_RegisterRepresentation,
) -> Vector_const_RegisterRepresentation {
    VectorOf_const_RegisterRepresentation(list.begin(), list.size())
}

#[inline]
pub unsafe fn base_VectorOf_Snapshot_initializer_list_Snapshot_265_44d1a(
    list: std__initializer_list_Snapshot_6f237,
) -> base_Vector_const_Snapshot_1e005 {
    base_VectorOf_const_Snapshot_Snapshot_ptr_usize_249_58b3a(list.begin(), list.size())
}

#[inline]
pub unsafe fn base_VectorOf_Snapshot_initializer_list_Snapshot_265_5c12a(
    list: std__initializer_list_Snapshot_fd8be,
) -> base_Vector_const_Snapshot_da176 {
    base_VectorOf_const_Snapshot_Snapshot_ptr_usize_249_9cbf6(list.begin(), list.size())
}

#[inline]
pub unsafe fn VectorOf_V_Word32(list: initializer_list_V_Word32) -> Vector_const_V_Word32 {
    VectorOf_const_V_Word32(list.begin(), list.size())
}
