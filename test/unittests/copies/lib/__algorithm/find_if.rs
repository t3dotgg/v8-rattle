// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/find_if.h

use crate::include::cppgc::member::BasicMember_const_GCed_a77d;
use crate::include::v8_unwinder::MemoryRange;
use crate::lib::__algorithm::all_of::{
    __all_of_5988_Lambda, __all_of_Lambda, __all_of_Regexp_ptr_ptr_6527_Lambda, __all_of_const_i32_ptr_e180_Lambda,
    __all_of_f1f7_Lambda,
};
use crate::lib::__algorithm::find::__find_generic_Lambda;
use crate::lib::__functional::identity::__identity;
use crate::lib::__iterator::reverse_iterator::{__Cr_op_ne_T_T_222_5f9c1, reverse_iterator};
use crate::lib::__iterator::wrap_iter::{
    __Cr_op_eq_T_T_1f82b, __Cr_op_eq_T_T_bc68b, __wrap_iter, __wrap_iter_cf9f, __wrap_iter_pair_i32_i32_ptr,
};
use crate::lib::__memory::valid_range::{__Cr___assume_valid_range_T_T_56_04ffb, __Cr___assume_valid_range_T_T_56_eac0f};
use crate::lib::__tree::{__tree_const_iterator_f0c6, __tree_node_1bd3};
use crate::lib::__type_traits::invoke::{__Cr___invoke_Lambda_ref_T_88_fbbbf, __invoke___identity_ref};
use crate::lib::__utility::pair::pair;
use crate::lib::map::{__Cr_op_ne_T_T_02a41, __map_const_iterator};
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::common::simd128::Simd128;
use crate::src::compiler::backend::instruction::{AllocatedOperand, LocationOperand};
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::parsing::scanner::Utf16CharacterStream_AdvanceUntil_Lambda;
use crate::src::utils::boxed_float::Float32;
use crate::src::wasm::wasm_code_manager::WasmCode;
use crate::test_::unittests::base::unique_array_unittest::UniqueArrayTest_Equals_Test_TestBody_Lambda;
use crate::test_::unittests::codegen::code_pages_unittest::{
    CodePagesTest_OptimizedCodeWithCodePages_Test_TestBody_Lambda_227,
    CodePagesTest_OptimizedCodeWithCodePages_Test_TestBody_Lambda_270, PagesContainsRange_Lambda,
    PagesHasExactPage_Lambda_64, PagesHasExactPage_Lambda_72,
};
use crate::test_::unittests::compiler::code_generator_unittest::{
    CodeGeneratorTester_GetSpillSlot_Lambda, TestEnvironment_AddStackSlots_Lambda,
    TestEnvironment_OperandToStatePosition_Lambda,
};
use crate::test_::unittests::copies::lib::__type_traits::invoke::{
    __Cr___invoke_Lambda_ref_Float32_ref_Lambda_ref_Float32_ref_88_04107,
    __Cr___invoke_Lambda_ref_MemoryRange_ref_Lambda_ref_MemoryRange_ref_88_050fd,
    __Cr___invoke_Lambda_ref_MemoryRange_ref_Lambda_ref_MemoryRange_ref_88_315df,
    __Cr___invoke_Lambda_ref_MemoryRange_ref_Lambda_ref_MemoryRange_ref_88_5fce5,
    __Cr___invoke_Lambda_ref_MemoryRange_ref_Lambda_ref_MemoryRange_ref_88_f390d,
    __Cr___invoke_Lambda_ref_MemoryRange_ref_Lambda_ref_MemoryRange_ref_88_f6da2,
    __Cr___invoke_Lambda_ref_MemoryRange_ref_Lambda_ref_MemoryRange_ref_88_fb7d0,
    __Cr___invoke_Lambda_ref_Simd128_ref_Lambda_ref_Simd128_ref_88_61856,
    __Cr___invoke_Lambda_ref_WasmCode_ptr_ref_Lambda_ref_WasmCode_ptr_ref_88_9dd07,
    __Cr___invoke_Lambda_ref_i32_ref_Lambda_ref_i32_ref_88_48b8b,
    __Cr___invoke_Lambda_ref_i32_ref_Lambda_ref_i32_ref_88_a2bec,
    __Cr___invoke_Lambda_ref_i8_ref_Lambda_ref_i8_ref_88_a4acd,
    __Cr___invoke_Lambda_ref_i8_ref_Lambda_ref_i8_ref_88_a7589,
    __Cr___invoke_Lambda_ref_u16_ref_Lambda_ref_u16_ref_88_352d4,
    __Cr___invoke_Lambda_ref_u16_ref_Lambda_ref_u16_ref_88_58d93,
    __Cr___invoke_Lambda_ref_u16_ref_Lambda_ref_u16_ref_88_809df, __invoke_Lambda_ref_6c2d,
    __invoke_Lambda_ref_AllocatedOperand_ref, __invoke_Lambda_ref_OldSignalHandler_ref,
    __invoke_Lambda_ref_Regexp_ptr_ref, __invoke_Lambda_ref_cb94, __invoke_Lambda_ref_ee1b,
    __invoke_Lambda_ref_pair_i32_i32_ref,
};
use crate::test_::unittests::execution::unwinder_code_pages_unittest::PagesContainsAddress_Lambda;
use crate::test_::unittests::heap::cppgc::member_unittest::GCed;
use crate::test_::unittests::interpreter::bytecode_generator_unittest::{ltrim_Lambda, rtrim_Lambda};
use crate::test_::unittests::parser::scanner_streams_unittest::{
    ScannerStreamsTest_AdvanceMatchAdvanceUntil_Test_TestBody_Lambda,
    ScannerStreamsTest_Utf8AdvanceUntilOverChunkBoundaries_Test_TestBody_Lambda,
    ScannerStreamsTest_Utf8AdvanceUntil_Test_TestBody_Lambda,
};
use crate::test_::unittests::wasm::float32_cross_compiler_determinism_fuzztest::AllResultsEqual_Lambda;
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::{HandleCrash_Lambda, OldSignalHandler};
use crate::third_party::re2::src::re2::prog::ByteMapBuilder_Recolor_Lambda;
use crate::third_party::re2::src::re2::regexp::Regexp;

#[inline]
pub unsafe fn __find_if_1573(
    mut __first: *const BasicMember_const_GCed_a77d,
    mut __last: *const BasicMember_const_GCed_a77d,
    __pred: *mut __find_generic_Lambda<*const BasicMember_const_GCed_a77d, *const GCed>,
    __proj: __identity,
) -> *const BasicMember_const_GCed_a77d {
    __Cr___assume_valid_range_T_T_56_04ffb::<*const BasicMember_const_GCed_a77d>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_Lambda_ref_6c2d(
            __pred,
            __invoke___identity_ref::<*const BasicMember_const_GCed_a77d>(__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_const_i32_ptr_b916(
    mut __first: *const i32,
    mut __last: *const i32,
    __pred: *mut __all_of_const_i32_ptr_e180_Lambda,
    __proj: __identity,
) -> *const i32 {
    __Cr___assume_valid_range_T_T_56_04ffb::<*const i32>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_i32_ref_Lambda_ref_i32_ref_88_a2bec(
            __pred,
            *__invoke___identity_ref::<*const i32>(__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_const_u16_ptr_6e3e(
    mut __first: *const u16,
    mut __last: *const u16,
    __pred: *mut Utf16CharacterStream_AdvanceUntil_Lambda<
        ScannerStreamsTest_Utf8AdvanceUntilOverChunkBoundaries_Test_TestBody_Lambda,
    >,
    __proj: __identity,
) -> *const u16 {
    __Cr___assume_valid_range_T_T_56_04ffb::<*const u16>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_u16_ref_Lambda_ref_u16_ref_88_809df(
            __pred,
            *__invoke___identity_ref::<*const u16>(__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_const_u16_ptr_234d(
    mut __first: *const u16,
    mut __last: *const u16,
    __pred: *mut Utf16CharacterStream_AdvanceUntil_Lambda<ScannerStreamsTest_Utf8AdvanceUntil_Test_TestBody_Lambda>,
    __proj: __identity,
) -> *const u16 {
    __Cr___assume_valid_range_T_T_56_04ffb::<*const u16>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_u16_ref_Lambda_ref_u16_ref_88_58d93(
            __pred,
            *__invoke___identity_ref::<*const u16>(__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_const_u16_ptr_9849(
    mut __first: *const u16,
    mut __last: *const u16,
    __pred: *mut Utf16CharacterStream_AdvanceUntil_Lambda<
        ScannerStreamsTest_AdvanceMatchAdvanceUntil_Test_TestBody_Lambda,
    >,
    __proj: __identity,
) -> *const u16 {
    __Cr___assume_valid_range_T_T_56_04ffb::<*const u16>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_u16_ref_Lambda_ref_u16_ref_88_352d4(
            __pred,
            *__invoke___identity_ref::<*const u16>(__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_331d(
    mut __first: *const Float32,
    mut __last: *const Float32,
    __pred: *mut __all_of_Lambda<*const Float32, AllResultsEqual_Lambda>,
    __proj: __identity,
) -> *const Float32 {
    __Cr___assume_valid_range_T_T_56_04ffb::<*const Float32>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_Float32_ref_Lambda_ref_Float32_ref_88_04107(
            __pred,
            *__invoke___identity_ref::<*const Float32>(__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_1b21(
    mut __first: *const Simd128,
    mut __last: *const Simd128,
    __pred: *mut __all_of_f1f7_Lambda,
    __proj: __identity,
) -> *const Simd128 {
    __Cr___assume_valid_range_T_T_56_04ffb::<*const Simd128>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_Simd128_ref_Lambda_ref_Simd128_ref_88_61856(
            __pred,
            *__invoke___identity_ref::<*const Simd128>(__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_d3d2(
    mut __first: *const *mut HeapBase,
    mut __last: *const *mut HeapBase,
    __pred: *mut __find_generic_Lambda<*const *mut HeapBase, *const HeapBase>,
    __proj: __identity,
) -> *const *mut HeapBase {
    __Cr___assume_valid_range_T_T_56_04ffb::<*const *mut HeapBase>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_T_88_fbbbf::<*const *mut HeapBase, HeapBase>(
            __pred,
            *__invoke___identity_ref::<*const *mut HeapBase>(__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_1fb6(
    mut __first: *mut OldSignalHandler,
    mut __last: *mut OldSignalHandler,
    __pred: *mut HandleCrash_Lambda,
    __proj: __identity,
) -> *mut OldSignalHandler {
    __Cr___assume_valid_range_T_T_56_04ffb::<*mut OldSignalHandler>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_Lambda_ref_OldSignalHandler_ref(
            __pred,
            __invoke___identity_ref::<*mut OldSignalHandler>(__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_i32_ptr_i32_ptr_0042(
    mut __first: *mut i32,
    mut __last: *mut i32,
    __pred: *mut UniqueArrayTest_Equals_Test_TestBody_Lambda,
    __proj: __identity,
) -> *mut i32 {
    __Cr___assume_valid_range_T_T_56_04ffb::<*mut i32>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_i32_ref_Lambda_ref_i32_ref_88_48b8b(
            __pred,
            *__invoke___identity_ref::<*mut i32>(__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_Regexp_ptr_ptr_8421(
    mut __first: *mut *mut Regexp,
    mut __last: *mut *mut Regexp,
    __pred: *mut __all_of_Regexp_ptr_ptr_6527_Lambda,
    __proj: *mut __identity,
) -> *mut *mut Regexp {
    __Cr___assume_valid_range_T_T_56_04ffb::<*mut *mut Regexp>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_Lambda_ref_Regexp_ptr_ref(__pred, *__invoke___identity_ref::<*mut *mut Regexp>(*__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_8119(
    mut __first: __map_const_iterator<__tree_const_iterator_f0c6>,
    __last: __map_const_iterator<__tree_const_iterator_f0c6>,
    __pred: *mut TestEnvironment_AddStackSlots_Lambda,
    __proj: __identity,
) -> __map_const_iterator<__tree_const_iterator_f0c6> {
    while __Cr_op_ne_T_T_02a41::<MachineRepresentation, i32, __tree_node_1bd3>(__first, __last) {
        if __invoke_Lambda_ref_ee1b(
            __pred,
            *__invoke___identity_ref::<*const pair<u8, i32>>(
                __proj,
                __map_const_iterator::<__tree_const_iterator_f0c6>::__Cr_op_deref_const_cfabb(&raw const __first),
            ),
        ) {
            break;
        }
        __map_const_iterator::<__tree_const_iterator_f0c6>::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_cde5(
    mut __first: __wrap_iter<*mut i8>,
    mut __last: __wrap_iter<*mut i8>,
    __pred: *mut ltrim_Lambda,
    __proj: __identity,
) -> __wrap_iter<*mut i8> {
    __Cr___assume_valid_range_T_T_56_eac0f::<*mut i8>(&raw mut __first, &raw mut __last);
    while !__Cr_op_eq_T_T_bc68b::<i8>(__first, __last) {
        if __Cr___invoke_Lambda_ref_i8_ref_Lambda_ref_i8_ref_88_a4acd(
            __pred,
            *__invoke___identity_ref::<*mut i8>(__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter::<*mut i8>::__Cr_op_inc_0be8d(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_27aa(
    mut __first: __wrap_iter<*const AllocatedOperand>,
    mut __last: __wrap_iter<*const AllocatedOperand>,
    __pred: *mut TestEnvironment_OperandToStatePosition_Lambda,
    __proj: __identity,
) -> __wrap_iter<*const AllocatedOperand> {
    __Cr___assume_valid_range_T_T_56_eac0f::<*const AllocatedOperand>(&raw mut __first, &raw mut __last);
    while !__Cr_op_eq_T_T_1f82b::<AllocatedOperand>(__first, __last) {
        if __invoke_Lambda_ref_AllocatedOperand_ref(
            __pred,
            __invoke___identity_ref::<*const AllocatedOperand>(__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter::<*const AllocatedOperand>::__Cr_op_inc_9f5ff(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_ed8d(
    mut __first: __wrap_iter_pair_i32_i32_ptr,
    mut __last: __wrap_iter_pair_i32_i32_ptr,
    __pred: *mut ByteMapBuilder_Recolor_Lambda,
    __proj: __identity,
) -> __wrap_iter_pair_i32_i32_ptr {
    __Cr___assume_valid_range_T_T_56_eac0f::<*mut pair<i32, i32>>(&raw mut __first, &raw mut __last);
    while !__Cr_op_eq_T_T_bc68b::<pair<i32, i32>>(__first, __last) {
        if __invoke_Lambda_ref_pair_i32_i32_ref(
            __pred,
            *__invoke___identity_ref::<*mut pair<i32, i32>>(__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter_pair_i32_i32_ptr::__Cr_op_inc_0be8d(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_6049(
    mut __first: __wrap_iter_cf9f,
    mut __last: __wrap_iter_cf9f,
    __pred: *mut CodeGeneratorTester_GetSpillSlot_Lambda,
    __proj: __identity,
) -> __wrap_iter_cf9f {
    __Cr___assume_valid_range_T_T_56_eac0f::<*mut pair<LocationOperand, LocationOperand>>(
        &raw mut __first,
        &raw mut __last,
    );
    while !__Cr_op_eq_T_T_bc68b::<pair<LocationOperand, LocationOperand>>(__first, __last) {
        if __invoke_Lambda_ref_cb94(
            __pred,
            *__invoke___identity_ref::<*mut pair<LocationOperand, LocationOperand>>(__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter_cf9f::__Cr_op_inc_0be8d(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_85a7(
    mut __first: __wrap_iter<*mut MemoryRange>,
    mut __last: __wrap_iter<*mut MemoryRange>,
    __pred: *mut CodePagesTest_OptimizedCodeWithCodePages_Test_TestBody_Lambda_227,
    __proj: __identity,
) -> __wrap_iter<*mut MemoryRange> {
    __Cr___assume_valid_range_T_T_56_eac0f::<*mut MemoryRange>(&raw mut __first, &raw mut __last);
    while !__Cr_op_eq_T_T_bc68b::<MemoryRange>(__first, __last) {
        if __Cr___invoke_Lambda_ref_MemoryRange_ref_Lambda_ref_MemoryRange_ref_88_f6da2(
            __pred,
            *__invoke___identity_ref::<*mut MemoryRange>(__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter::<*mut MemoryRange>::__Cr_op_inc_0be8d(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_05da(
    mut __first: __wrap_iter<*mut MemoryRange>,
    mut __last: __wrap_iter<*mut MemoryRange>,
    __pred: *mut CodePagesTest_OptimizedCodeWithCodePages_Test_TestBody_Lambda_270,
    __proj: __identity,
) -> __wrap_iter<*mut MemoryRange> {
    __Cr___assume_valid_range_T_T_56_eac0f::<*mut MemoryRange>(&raw mut __first, &raw mut __last);
    while !__Cr_op_eq_T_T_bc68b::<MemoryRange>(__first, __last) {
        if __Cr___invoke_Lambda_ref_MemoryRange_ref_Lambda_ref_MemoryRange_ref_88_fb7d0(
            __pred,
            *__invoke___identity_ref::<*mut MemoryRange>(__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter::<*mut MemoryRange>::__Cr_op_inc_0be8d(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_2fcd(
    mut __first: __wrap_iter<*mut MemoryRange>,
    mut __last: __wrap_iter<*mut MemoryRange>,
    __pred: *mut PagesHasExactPage_Lambda_64,
    __proj: __identity,
) -> __wrap_iter<*mut MemoryRange> {
    __Cr___assume_valid_range_T_T_56_eac0f::<*mut MemoryRange>(&raw mut __first, &raw mut __last);
    while !__Cr_op_eq_T_T_bc68b::<MemoryRange>(__first, __last) {
        if __Cr___invoke_Lambda_ref_MemoryRange_ref_Lambda_ref_MemoryRange_ref_88_315df(
            __pred,
            *__invoke___identity_ref::<*mut MemoryRange>(__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter::<*mut MemoryRange>::__Cr_op_inc_0be8d(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_f7d5(
    mut __first: __wrap_iter<*mut MemoryRange>,
    mut __last: __wrap_iter<*mut MemoryRange>,
    __pred: *mut PagesHasExactPage_Lambda_72,
    __proj: __identity,
) -> __wrap_iter<*mut MemoryRange> {
    __Cr___assume_valid_range_T_T_56_eac0f::<*mut MemoryRange>(&raw mut __first, &raw mut __last);
    while !__Cr_op_eq_T_T_bc68b::<MemoryRange>(__first, __last) {
        if __Cr___invoke_Lambda_ref_MemoryRange_ref_Lambda_ref_MemoryRange_ref_88_5fce5(
            __pred,
            *__invoke___identity_ref::<*mut MemoryRange>(__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter::<*mut MemoryRange>::__Cr_op_inc_0be8d(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_9a55(
    mut __first: __wrap_iter<*mut MemoryRange>,
    mut __last: __wrap_iter<*mut MemoryRange>,
    __pred: *mut PagesContainsRange_Lambda,
    __proj: __identity,
) -> __wrap_iter<*mut MemoryRange> {
    __Cr___assume_valid_range_T_T_56_eac0f::<*mut MemoryRange>(&raw mut __first, &raw mut __last);
    while !__Cr_op_eq_T_T_bc68b::<MemoryRange>(__first, __last) {
        if __Cr___invoke_Lambda_ref_MemoryRange_ref_Lambda_ref_MemoryRange_ref_88_f390d(
            __pred,
            *__invoke___identity_ref::<*mut MemoryRange>(__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter::<*mut MemoryRange>::__Cr_op_inc_0be8d(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_0472(
    mut __first: __wrap_iter<*mut *mut WasmCode>,
    mut __last: __wrap_iter<*mut *mut WasmCode>,
    __pred: *mut __all_of_5988_Lambda,
    __proj: __identity,
) -> __wrap_iter<*mut *mut WasmCode> {
    __Cr___assume_valid_range_T_T_56_eac0f::<*mut *mut WasmCode>(&raw mut __first, &raw mut __last);
    while !__Cr_op_eq_T_T_bc68b::<*mut WasmCode>(__first, __last) {
        if __Cr___invoke_Lambda_ref_WasmCode_ptr_ref_Lambda_ref_WasmCode_ptr_ref_88_9dd07(
            __pred,
            *__invoke___identity_ref::<*mut *mut WasmCode>(__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter::<*mut *mut WasmCode>::__Cr_op_inc_0be8d(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_dc54(
    mut __first: reverse_iterator<__wrap_iter<*mut i8>>,
    __last: reverse_iterator<__wrap_iter<*mut i8>>,
    __pred: *mut rtrim_Lambda,
    __proj: __identity,
) -> reverse_iterator<__wrap_iter<*mut i8>> {
    while __Cr_op_ne_T_T_222_5f9c1::<i8>(__first, __last) {
        if __Cr___invoke_Lambda_ref_i8_ref_Lambda_ref_i8_ref_88_a7589(
            __pred,
            *__invoke___identity_ref::<*mut i8>(__proj, __first.__Cr_op_deref_const_390b9()),
        ) {
            break;
        }
        reverse_iterator::<__wrap_iter<*mut i8>>::__Cr_op_inc_993af(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_MemoryRange_ptr_105a(
    mut __first: *mut MemoryRange,
    mut __last: *mut MemoryRange,
    __pred: *mut PagesContainsAddress_Lambda,
    __proj: __identity,
) -> *mut MemoryRange {
    __Cr___assume_valid_range_T_T_56_04ffb::<*mut MemoryRange>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_MemoryRange_ref_Lambda_ref_MemoryRange_ref_88_050fd(
            __pred,
            *__invoke___identity_ref::<*mut MemoryRange>(__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_void_ptr_ptr_37dc(
    mut __first: *mut *mut rt::c_void,
    mut __last: *mut *mut rt::c_void,
    __pred: *mut __find_generic_Lambda<*mut *mut rt::c_void, *const rt::c_void>,
    __proj: __identity,
) -> *mut *mut rt::c_void {
    __Cr___assume_valid_range_T_T_56_04ffb::<*mut *mut rt::c_void>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_T_88_fbbbf::<*mut *mut rt::c_void, rt::c_void>(
            __pred,
            *__invoke___identity_ref::<*mut *mut rt::c_void>(__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __Cr_find_if_const_u16_ptr_Lambda_u16_ptr_u16_ptr_Lambda_37_3b0e5(
    __first: *const u16,
    __last: *const u16,
    mut __pred: Utf16CharacterStream_AdvanceUntil_Lambda<
        ScannerStreamsTest_Utf8AdvanceUntilOverChunkBoundaries_Test_TestBody_Lambda,
    >,
) -> *const u16 {
    __find_if_const_u16_ptr_6e3e(__first, __last, &raw mut __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if_const_u16_ptr_Lambda_u16_ptr_u16_ptr_Lambda_37_1570d(
    __first: *const u16,
    __last: *const u16,
    mut __pred: Utf16CharacterStream_AdvanceUntil_Lambda<ScannerStreamsTest_Utf8AdvanceUntil_Test_TestBody_Lambda>,
) -> *const u16 {
    __find_if_const_u16_ptr_234d(__first, __last, &raw mut __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if_const_u16_ptr_Lambda_u16_ptr_u16_ptr_Lambda_37_da58e(
    __first: *const u16,
    __last: *const u16,
    mut __pred: Utf16CharacterStream_AdvanceUntil_Lambda<
        ScannerStreamsTest_AdvanceMatchAdvanceUntil_Test_TestBody_Lambda,
    >,
) -> *const u16 {
    __find_if_const_u16_ptr_9849(__first, __last, &raw mut __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_OldSignalHandler_ptr_Lambda(
    __first: *mut OldSignalHandler,
    __last: *mut OldSignalHandler,
    mut __pred: HandleCrash_Lambda,
) -> *mut OldSignalHandler {
    __find_if_1fb6(__first, __last, &raw mut __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_i32_ptr_Lambda(
    __first: *mut i32,
    __last: *mut i32,
    mut __pred: UniqueArrayTest_Equals_Test_TestBody_Lambda,
) -> *mut i32 {
    __find_if_i32_ptr_i32_ptr_0042(__first, __last, &raw mut __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if___wrap_iter_i8_ptr_Lambda(
    __first: __wrap_iter<*mut i8>,
    __last: __wrap_iter<*mut i8>,
    mut __pred: ltrim_Lambda,
) -> __wrap_iter<*mut i8> {
    __find_if_cde5(__first, __last, &raw mut __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_8d0e(
    __first: __wrap_iter<*const AllocatedOperand>,
    __last: __wrap_iter<*const AllocatedOperand>,
    mut __pred: TestEnvironment_OperandToStatePosition_Lambda,
) -> __wrap_iter<*const AllocatedOperand> {
    __find_if_27aa(__first, __last, &raw mut __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_b51f(
    __first: __wrap_iter_pair_i32_i32_ptr,
    __last: __wrap_iter_pair_i32_i32_ptr,
    mut __pred: ByteMapBuilder_Recolor_Lambda,
) -> __wrap_iter_pair_i32_i32_ptr {
    __find_if_ed8d(__first, __last, &raw mut __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_8478(
    __first: __wrap_iter_cf9f,
    __last: __wrap_iter_cf9f,
    mut __pred: CodeGeneratorTester_GetSpillSlot_Lambda,
) -> __wrap_iter_cf9f {
    __find_if_6049(__first, __last, &raw mut __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_da43(
    __first: __wrap_iter<*mut MemoryRange>,
    __last: __wrap_iter<*mut MemoryRange>,
    mut __pred: CodePagesTest_OptimizedCodeWithCodePages_Test_TestBody_Lambda_227,
) -> __wrap_iter<*mut MemoryRange> {
    __find_if_85a7(__first, __last, &raw mut __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_ac41(
    __first: __wrap_iter<*mut MemoryRange>,
    __last: __wrap_iter<*mut MemoryRange>,
    mut __pred: CodePagesTest_OptimizedCodeWithCodePages_Test_TestBody_Lambda_270,
) -> __wrap_iter<*mut MemoryRange> {
    __find_if_05da(__first, __last, &raw mut __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_2b56(
    __first: __wrap_iter<*mut MemoryRange>,
    __last: __wrap_iter<*mut MemoryRange>,
    mut __pred: PagesHasExactPage_Lambda_64,
) -> __wrap_iter<*mut MemoryRange> {
    __find_if_2fcd(__first, __last, &raw mut __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_4561(
    __first: __wrap_iter<*mut MemoryRange>,
    __last: __wrap_iter<*mut MemoryRange>,
    mut __pred: PagesHasExactPage_Lambda_72,
) -> __wrap_iter<*mut MemoryRange> {
    __find_if_f7d5(__first, __last, &raw mut __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_797a(
    __first: __wrap_iter<*mut MemoryRange>,
    __last: __wrap_iter<*mut MemoryRange>,
    mut __pred: PagesContainsRange_Lambda,
) -> __wrap_iter<*mut MemoryRange> {
    __find_if_9a55(__first, __last, &raw mut __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_ea40(
    __first: reverse_iterator<__wrap_iter<*mut i8>>,
    __last: reverse_iterator<__wrap_iter<*mut i8>>,
    mut __pred: rtrim_Lambda,
) -> reverse_iterator<__wrap_iter<*mut i8>> {
    __find_if_dc54(__first, __last, &raw mut __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_MemoryRange_ptr_Lambda(
    __first: *mut MemoryRange,
    __last: *mut MemoryRange,
    mut __pred: PagesContainsAddress_Lambda,
) -> *mut MemoryRange {
    __find_if_MemoryRange_ptr_105a(__first, __last, &raw mut __pred, rt::zeroed!(__identity))
}
