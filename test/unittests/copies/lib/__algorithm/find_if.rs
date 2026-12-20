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

use crate::include::v8_unwinder::MemoryRange;
use crate::lib::__functional::identity::__identity;
use crate::lib::__iterator::wrap_iter::__wrap_iter_i8_ptr;
use crate::src::common::simd128::Simd128;
use crate::src::compiler::node::Node;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::operations::EffectHandler;
use crate::src::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_MemoryRange_ptr, __wrap_iter_WasmCode_ptr_ptr, __wrap_iter_pair_i32_i32_ptr,
    op_eq___wrap_iter_MemoryRange_ptr_ref, op_eq___wrap_iter_i8_ptr_ref,
};
use crate::src::copies::lib::__memory::valid_range::{
    __Cr___assume_valid_range_u16_ptr_ref_u16_ptr_ref_u16_ptr_ref_u16_ptr_ref_56_97d05, __assume_valid_range_577b,
    __assume_valid_range_6bdf, __assume_valid_range_OpIndex_ptr_ref_OpIndex_ptr_ref, __assume_valid_range_ea9e,
};
use crate::src::copies::lib::__type_traits::invoke::{
    __Cr___invoke___identity_ref_BasePage_ptr_ref___identity_ref_BasePage_ptr_ref_88_e44a3,
    __Cr___invoke___identity_ref_i32_ref___identity_ref_i32_ref_88_10238,
    __Cr___invoke___identity_ref_i32_ref___identity_ref_i32_ref_88_ec429,
    __Cr___invoke___identity_ref_u16_ref___identity_ref_u16_ref_88_696ae, __invoke___identity_ref_CatchCase_ref,
    __invoke___identity_ref_EffectHandler_ref, __invoke___identity_ref_OpIndex_ref, __invoke___identity_ref_i8_ref,
};
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::utils::boxed_float::Float32;
use crate::src::wasm::function_body_decoder_impl::CatchCase;
use crate::test_::shared::copies::lib::__iterator::reverse_iterator::reverse_iterator___wrap_iter_i8_ptr;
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
use crate::test_::unittests::copies::include::cppgc::member::BasicMember_GCed_50b4;
use crate::test_::unittests::copies::lib::__algorithm::all_of::{
    __all_of_5414_Lambda, __all_of_5988_Lambda, __all_of_9121_Lambda, __all_of_9998_Lambda,
    __all_of_Regexp_ptr_ptr_6527_Lambda, __all_of_const_i32_ptr_e180_Lambda, __all_of_f1f7_Lambda,
};
use crate::test_::unittests::copies::lib::__algorithm::find::{
    __find_generic_571b_Lambda, __find_generic_BasePage_ptr_ptr_4ce4_Lambda,
    __find_generic_BasePage_ptr_ptr_7dbc_Lambda, __find_generic_BasePage_ptr_ptr_f176_Lambda,
    __find_generic_Node_ptr_ptr_e911_Lambda, __find_generic_dab2_Lambda, __find_generic_void_ptr_ptr_0bb7_Lambda,
    __find_generic_void_ptr_ptr_3062_Lambda, __find_generic_void_ptr_ptr_71be_Lambda,
    __find_generic_void_ptr_ptr_b4aa_Lambda, __find_generic_void_ptr_ptr_f9db_Lambda,
};
use crate::test_::unittests::copies::lib::__iterator::reverse_iterator::op_ne_b498;
use crate::test_::unittests::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_cf9f, __wrap_iter_const_AllocatedOperand_ptr, op_eq___wrap_iter_WasmCode_ptr_ptr_ref,
    op_eq___wrap_iter_cf9f_ref, op_eq___wrap_iter_const_AllocatedOperand_ptr_ref,
    op_eq___wrap_iter_pair_i32_i32_ptr_ref,
};
use crate::test_::unittests::copies::lib::__memory::valid_range::{
    __Cr___assume_valid_range_i32_ptr_ref_i32_ptr_ref_i32_ptr_ref_i32_ptr_ref_56_05a6c,
    __Cr___assume_valid_range_i32_ptr_ref_i32_ptr_ref_i32_ptr_ref_i32_ptr_ref_56_9ac5b, __assume_valid_range_0213,
    __assume_valid_range_28f2, __assume_valid_range_2b97, __assume_valid_range_4066, __assume_valid_range_456f,
    __assume_valid_range_6830, __assume_valid_range_72b5, __assume_valid_range_7901,
    __assume_valid_range_Float32_ptr_ref_Float32_ptr_ref, __assume_valid_range_Node_ptr_ptr_ref_8252,
    __assume_valid_range_Simd128_ptr_ref_Simd128_ptr_ref, __assume_valid_range_b5b7, __assume_valid_range_d058,
    __assume_valid_range_fe9b, __assume_valid_range_void_ptr_ptr_ref_fb3a,
};
use crate::test_::unittests::copies::lib::__type_traits::invoke::{
    __Cr___invoke_Lambda_ref_BasePage_ptr_ref_Lambda_ref_BasePage_ptr_ref_88_5426d,
    __Cr___invoke_Lambda_ref_BasePage_ptr_ref_Lambda_ref_BasePage_ptr_ref_88_641aa,
    __Cr___invoke_Lambda_ref_BasePage_ptr_ref_Lambda_ref_BasePage_ptr_ref_88_d23c2,
    __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_0a2bd,
    __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_26319,
    __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_40fc3,
    __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_5d3da,
    __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_69f4d,
    __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_70efe,
    __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_74469,
    __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_79cbd,
    __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_81d13,
    __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_95bc7,
    __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_960bc,
    __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_b802b,
    __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_bfc43,
    __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_d68d9,
    __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_e9bac,
    __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_e9dd1,
    __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_f3139,
    __Cr___invoke_Lambda_ref_Float32_ref_Lambda_ref_Float32_ref_88_04107,
    __Cr___invoke_Lambda_ref_MemoryRange_ref_Lambda_ref_MemoryRange_ref_88_050fd,
    __Cr___invoke_Lambda_ref_MemoryRange_ref_Lambda_ref_MemoryRange_ref_88_315df,
    __Cr___invoke_Lambda_ref_MemoryRange_ref_Lambda_ref_MemoryRange_ref_88_5fce5,
    __Cr___invoke_Lambda_ref_MemoryRange_ref_Lambda_ref_MemoryRange_ref_88_f390d,
    __Cr___invoke_Lambda_ref_MemoryRange_ref_Lambda_ref_MemoryRange_ref_88_f6da2,
    __Cr___invoke_Lambda_ref_MemoryRange_ref_Lambda_ref_MemoryRange_ref_88_fb7d0,
    __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_2d13b,
    __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_e29b6,
    __Cr___invoke_Lambda_ref_Simd128_ref_Lambda_ref_Simd128_ref_88_61856,
    __Cr___invoke_Lambda_ref_WasmCode_ptr_ref_Lambda_ref_WasmCode_ptr_ref_88_9dd07,
    __Cr___invoke_Lambda_ref_i32_ref_Lambda_ref_i32_ref_88_48b8b,
    __Cr___invoke_Lambda_ref_i32_ref_Lambda_ref_i32_ref_88_a2bec,
    __Cr___invoke_Lambda_ref_i8_ref_Lambda_ref_i8_ref_88_a4acd,
    __Cr___invoke_Lambda_ref_i8_ref_Lambda_ref_i8_ref_88_a7589,
    __Cr___invoke_Lambda_ref_u16_ref_Lambda_ref_u16_ref_88_352d4,
    __Cr___invoke_Lambda_ref_u16_ref_Lambda_ref_u16_ref_88_58d93,
    __Cr___invoke_Lambda_ref_u16_ref_Lambda_ref_u16_ref_88_809df,
    __Cr___invoke_Lambda_ref_void_ptr_ref_Lambda_ref_void_ptr_ref_88_33655,
    __Cr___invoke_Lambda_ref_void_ptr_ref_Lambda_ref_void_ptr_ref_88_863d0,
    __Cr___invoke_Lambda_ref_void_ptr_ref_Lambda_ref_void_ptr_ref_88_8cd24,
    __Cr___invoke_Lambda_ref_void_ptr_ref_Lambda_ref_void_ptr_ref_88_f4811,
    __Cr___invoke_Lambda_ref_void_ptr_ref_Lambda_ref_void_ptr_ref_88_f5782,
    __Cr___invoke___identity_ref_Node_ptr_ref___identity_ref_Node_ptr_ref_88_6fe98,
    __Cr___invoke___identity_ref_void_ptr_ref___identity_ref_void_ptr_ref_88_eba8c, __invoke_Lambda_ref_6c2d,
    __invoke_Lambda_ref_AllocatedOperand_ref, __invoke_Lambda_ref_CatchCase_ref, __invoke_Lambda_ref_HeapBase_ptr_ref,
    __invoke_Lambda_ref_Node_ptr_ref, __invoke_Lambda_ref_OldSignalHandler_ref, __invoke_Lambda_ref_Regexp_ptr_ref,
    __invoke_Lambda_ref_cb94, __invoke_Lambda_ref_ee1b, __invoke_Lambda_ref_pair_i32_i32_ref,
    __invoke___identity_ref_01a3, __invoke___identity_ref_3de9, __invoke___identity_ref_6a5f,
    __invoke___identity_ref_Float32_ref, __invoke___identity_ref_HeapBase_ptr_ref,
    __invoke___identity_ref_MemoryRange_ref, __invoke___identity_ref_Regexp_ptr_ref,
    __invoke___identity_ref_Simd128_ref, __invoke___identity_ref_WasmCode_ptr_ref, __invoke___identity_ref_a6ab,
    __invoke___identity_ref_e5f8, __invoke___identity_ref_pair_i32_i32_ref,
};
use crate::test_::unittests::copies::lib::map::{__map_const_iterator_d578, op_ne___map_const_iterator_d578_ref};
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::{
    Assembler_GraphVisitor_01e4_SplitEdge_Lambda, Assembler_GraphVisitor_04bb_SplitEdge_Lambda,
    Assembler_GraphVisitor_1320_SplitEdge_Lambda, Assembler_GraphVisitor_4f84_SplitEdge_Lambda,
    Assembler_GraphVisitor_79d5_SplitEdge_Lambda, Assembler_GraphVisitor_7f3a_SplitEdge_Lambda,
    Assembler_GraphVisitor_LoopPeelingReducer_SplitEdge_Lambda, Assembler_GraphVisitor_accf_SplitEdge_Lambda,
    Assembler_GraphVisitor_d259_SplitEdge_Lambda, Assembler_GraphVisitor_d67f_SplitEdge_Lambda,
    Assembler_GraphVisitor_edd0_SplitEdge_Lambda, Assembler_GraphVisitor_f472_SplitEdge_Lambda,
    Assembler_GraphVisitor_f4d1_SplitEdge_Lambda, Assembler_GraphVisitor_fe30_SplitEdge_Lambda,
    Assembler_LoadStoreSimplificationReducer_SplitEdge_Lambda, Assembler_VariableReducer_SplitEdge_Lambda,
    Assembler_bf97_SplitEdge_Lambda,
};
use crate::test_::unittests::copies::src::parsing::scanner::{
    internal_Utf16CharacterStream_AdvanceUntil_Lambda_Lambda_80_7981b,
    internal_Utf16CharacterStream_AdvanceUntil_Lambda_Lambda_80_a5445,
    internal_Utf16CharacterStream_AdvanceUntil_Lambda_Lambda_80_b0596,
};
use crate::test_::unittests::copies::src::wasm::function_body_decoder_impl::WasmFullDecoder_c1a8_HasCatchAll_Lambda;
use crate::test_::unittests::execution::unwinder_code_pages_unittest::PagesContainsAddress_Lambda;
use crate::test_::unittests::interpreter::bytecode_generator_unittest::{ltrim_Lambda, rtrim_Lambda};
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::{HandleCrash_Lambda, OldSignalHandler};
use crate::third_party::re2::src::re2::prog::ByteMapBuilder_Recolor_Lambda;
use crate::third_party::re2::src::re2::regexp::Regexp;

#[inline]
pub unsafe fn __find_if_1573(
    mut __first: *const BasicMember_GCed_50b4,
    mut __last: *const BasicMember_GCed_50b4,
    __pred: *mut __find_generic_571b_Lambda,
    __proj: *mut __identity,
) -> *const BasicMember_GCed_50b4 {
    __assume_valid_range_72b5(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_Lambda_ref_6c2d(__pred, __invoke___identity_ref_a6ab(*__proj, __first)) {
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
    __proj: *mut __identity,
) -> *const i32 {
    __Cr___assume_valid_range_i32_ptr_ref_i32_ptr_ref_i32_ptr_ref_i32_ptr_ref_56_9ac5b(
        &raw mut __first,
        &raw mut __last,
    );
    while __first != __last {
        if __Cr___invoke_Lambda_ref_i32_ref_Lambda_ref_i32_ref_88_a2bec(
            __pred,
            *__Cr___invoke___identity_ref_i32_ref___identity_ref_i32_ref_88_10238(*__proj, __first),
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
    __pred: *mut internal_Utf16CharacterStream_AdvanceUntil_Lambda_Lambda_80_a5445,
    __proj: *mut __identity,
) -> *const u16 {
    __Cr___assume_valid_range_u16_ptr_ref_u16_ptr_ref_u16_ptr_ref_u16_ptr_ref_56_97d05(
        &raw mut __first,
        &raw mut __last,
    );
    while __first != __last {
        if __Cr___invoke_Lambda_ref_u16_ref_Lambda_ref_u16_ref_88_809df(
            __pred,
            *__Cr___invoke___identity_ref_u16_ref___identity_ref_u16_ref_88_696ae(*__proj, __first),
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
    __pred: *mut internal_Utf16CharacterStream_AdvanceUntil_Lambda_Lambda_80_7981b,
    __proj: *mut __identity,
) -> *const u16 {
    __Cr___assume_valid_range_u16_ptr_ref_u16_ptr_ref_u16_ptr_ref_u16_ptr_ref_56_97d05(
        &raw mut __first,
        &raw mut __last,
    );
    while __first != __last {
        if __Cr___invoke_Lambda_ref_u16_ref_Lambda_ref_u16_ref_88_58d93(
            __pred,
            *__Cr___invoke___identity_ref_u16_ref___identity_ref_u16_ref_88_696ae(*__proj, __first),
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
    __pred: *mut internal_Utf16CharacterStream_AdvanceUntil_Lambda_Lambda_80_b0596,
    __proj: *mut __identity,
) -> *const u16 {
    __Cr___assume_valid_range_u16_ptr_ref_u16_ptr_ref_u16_ptr_ref_u16_ptr_ref_56_97d05(
        &raw mut __first,
        &raw mut __last,
    );
    while __first != __last {
        if __Cr___invoke_Lambda_ref_u16_ref_Lambda_ref_u16_ref_88_352d4(
            __pred,
            *__Cr___invoke___identity_ref_u16_ref___identity_ref_u16_ref_88_696ae(*__proj, __first),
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
    __pred: *mut __all_of_9998_Lambda,
    __proj: *mut __identity,
) -> *const Float32 {
    __assume_valid_range_Float32_ptr_ref_Float32_ptr_ref(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_Float32_ref_Lambda_ref_Float32_ref_88_04107(
            __pred,
            *__invoke___identity_ref_Float32_ref(*__proj, __first),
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
    __proj: *mut __identity,
) -> *const Simd128 {
    __assume_valid_range_Simd128_ptr_ref_Simd128_ptr_ref(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_Simd128_ref_Lambda_ref_Simd128_ref_88_61856(
            __pred,
            *__invoke___identity_ref_Simd128_ref(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_5c17(
    mut __first: *const OpIndex,
    mut __last: *const OpIndex,
    __pred: *mut __all_of_9121_Lambda,
    __proj: *mut __identity,
) -> *const OpIndex {
    __assume_valid_range_OpIndex_ptr_ref_OpIndex_ptr_ref(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_e29b6(
            __pred,
            *__invoke___identity_ref_OpIndex_ref(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_ed4a(
    mut __first: *const OpIndex,
    mut __last: *const OpIndex,
    __pred: *mut __all_of_5414_Lambda,
    __proj: *mut __identity,
) -> *const OpIndex {
    __assume_valid_range_OpIndex_ptr_ref_OpIndex_ptr_ref(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_2d13b(
            __pred,
            *__invoke___identity_ref_OpIndex_ref(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_BasePage_ptr_ptr_dd6f(
    mut __first: *mut *mut BasePage,
    mut __last: *mut *mut BasePage,
    __pred: *mut __find_generic_BasePage_ptr_ptr_7dbc_Lambda,
    __proj: *mut __identity,
) -> *mut *mut BasePage {
    __assume_valid_range_b5b7(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_BasePage_ptr_ref_Lambda_ref_BasePage_ptr_ref_88_5426d(
            __pred,
            *__Cr___invoke___identity_ref_BasePage_ptr_ref___identity_ref_BasePage_ptr_ref_88_e44a3(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_BasePage_ptr_ptr_6a36(
    mut __first: *mut *mut BasePage,
    mut __last: *mut *mut BasePage,
    __pred: *mut __find_generic_BasePage_ptr_ptr_4ce4_Lambda,
    __proj: *mut __identity,
) -> *mut *mut BasePage {
    __assume_valid_range_b5b7(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_BasePage_ptr_ref_Lambda_ref_BasePage_ptr_ref_88_641aa(
            __pred,
            *__Cr___invoke___identity_ref_BasePage_ptr_ref___identity_ref_BasePage_ptr_ref_88_e44a3(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_BasePage_ptr_ptr_039e(
    mut __first: *mut *mut BasePage,
    mut __last: *mut *mut BasePage,
    __pred: *mut __find_generic_BasePage_ptr_ptr_f176_Lambda,
    __proj: *mut __identity,
) -> *mut *mut BasePage {
    __assume_valid_range_b5b7(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_BasePage_ptr_ref_Lambda_ref_BasePage_ptr_ref_88_d23c2(
            __pred,
            *__Cr___invoke___identity_ref_BasePage_ptr_ref___identity_ref_BasePage_ptr_ref_88_e44a3(*__proj, __first),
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
    __pred: *mut __find_generic_dab2_Lambda,
    __proj: *mut __identity,
) -> *const *mut HeapBase {
    __assume_valid_range_456f(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_Lambda_ref_HeapBase_ptr_ref(__pred, *__invoke___identity_ref_HeapBase_ptr_ref(*__proj, __first)) {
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
    __proj: *mut __identity,
) -> *mut OldSignalHandler {
    __assume_valid_range_0213(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_Lambda_ref_OldSignalHandler_ref(__pred, __invoke___identity_ref_3de9(*__proj, __first)) {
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
    __proj: *mut __identity,
) -> *mut i32 {
    __Cr___assume_valid_range_i32_ptr_ref_i32_ptr_ref_i32_ptr_ref_i32_ptr_ref_56_05a6c(
        &raw mut __first,
        &raw mut __last,
    );
    while __first != __last {
        if __Cr___invoke_Lambda_ref_i32_ref_Lambda_ref_i32_ref_88_48b8b(
            __pred,
            *__Cr___invoke___identity_ref_i32_ref___identity_ref_i32_ref_88_ec429(*__proj, __first),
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
    __assume_valid_range_d058(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_Lambda_ref_Regexp_ptr_ref(__pred, *__invoke___identity_ref_Regexp_ptr_ref(*__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_8119(
    mut __first: __map_const_iterator_d578,
    __last: __map_const_iterator_d578,
    __pred: *mut TestEnvironment_AddStackSlots_Lambda,
    __proj: __identity,
) -> __map_const_iterator_d578 {
    while op_ne___map_const_iterator_d578_ref(__first, __last) {
        if __invoke_Lambda_ref_ee1b(
            __pred,
            *__invoke___identity_ref_01a3(__proj, __map_const_iterator_d578::op_deref(&raw const __first)),
        ) {
            break;
        }
        __map_const_iterator_d578::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_cde5(
    mut __first: __wrap_iter_i8_ptr,
    mut __last: __wrap_iter_i8_ptr,
    __pred: *mut ltrim_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_i8_ptr {
    __assume_valid_range_ea9e(&raw mut __first, &raw mut __last);
    while !op_eq___wrap_iter_i8_ptr_ref(__first, __last) {
        if __Cr___invoke_Lambda_ref_i8_ref_Lambda_ref_i8_ref_88_a4acd(
            __pred,
            *__invoke___identity_ref_i8_ref(*__proj, __first.__Cr_op_deref_const_31ed8()),
        ) {
            break;
        }
        __wrap_iter_i8_ptr::__Cr_op_inc_da4c3(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_27aa(
    mut __first: __wrap_iter_const_AllocatedOperand_ptr,
    mut __last: __wrap_iter_const_AllocatedOperand_ptr,
    __pred: *mut TestEnvironment_OperandToStatePosition_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_const_AllocatedOperand_ptr {
    __assume_valid_range_7901(&raw mut __first, &raw mut __last);
    while !op_eq___wrap_iter_const_AllocatedOperand_ptr_ref(__first, __last) {
        if __invoke_Lambda_ref_AllocatedOperand_ref(__pred, __invoke___identity_ref_6a5f(*__proj, __first.op_deref())) {
            break;
        }
        __wrap_iter_const_AllocatedOperand_ptr::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_ed8d(
    mut __first: __wrap_iter_pair_i32_i32_ptr,
    mut __last: __wrap_iter_pair_i32_i32_ptr,
    __pred: *mut ByteMapBuilder_Recolor_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_pair_i32_i32_ptr {
    __assume_valid_range_2b97(&raw mut __first, &raw mut __last);
    while !op_eq___wrap_iter_pair_i32_i32_ptr_ref(__first, __last) {
        if __invoke_Lambda_ref_pair_i32_i32_ref(
            __pred,
            *__invoke___identity_ref_pair_i32_i32_ref(*__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter_pair_i32_i32_ptr::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_6049(
    mut __first: __wrap_iter_cf9f,
    mut __last: __wrap_iter_cf9f,
    __pred: *mut CodeGeneratorTester_GetSpillSlot_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_cf9f {
    __assume_valid_range_6830(&raw mut __first, &raw mut __last);
    while !op_eq___wrap_iter_cf9f_ref(__first, __last) {
        if __invoke_Lambda_ref_cb94(__pred, *__invoke___identity_ref_e5f8(*__proj, __first.op_deref())) {
            break;
        }
        __wrap_iter_cf9f::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_85a7(
    mut __first: __wrap_iter_MemoryRange_ptr,
    mut __last: __wrap_iter_MemoryRange_ptr,
    __pred: *mut CodePagesTest_OptimizedCodeWithCodePages_Test_TestBody_Lambda_227,
    __proj: *mut __identity,
) -> __wrap_iter_MemoryRange_ptr {
    __assume_valid_range_28f2(&raw mut __first, &raw mut __last);
    while !op_eq___wrap_iter_MemoryRange_ptr_ref(__first, __last) {
        if __Cr___invoke_Lambda_ref_MemoryRange_ref_Lambda_ref_MemoryRange_ref_88_f6da2(
            __pred,
            *__invoke___identity_ref_MemoryRange_ref(*__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter_MemoryRange_ptr::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_05da(
    mut __first: __wrap_iter_MemoryRange_ptr,
    mut __last: __wrap_iter_MemoryRange_ptr,
    __pred: *mut CodePagesTest_OptimizedCodeWithCodePages_Test_TestBody_Lambda_270,
    __proj: *mut __identity,
) -> __wrap_iter_MemoryRange_ptr {
    __assume_valid_range_28f2(&raw mut __first, &raw mut __last);
    while !op_eq___wrap_iter_MemoryRange_ptr_ref(__first, __last) {
        if __Cr___invoke_Lambda_ref_MemoryRange_ref_Lambda_ref_MemoryRange_ref_88_fb7d0(
            __pred,
            *__invoke___identity_ref_MemoryRange_ref(*__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter_MemoryRange_ptr::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_2fcd(
    mut __first: __wrap_iter_MemoryRange_ptr,
    mut __last: __wrap_iter_MemoryRange_ptr,
    __pred: *mut PagesHasExactPage_Lambda_64,
    __proj: *mut __identity,
) -> __wrap_iter_MemoryRange_ptr {
    __assume_valid_range_28f2(&raw mut __first, &raw mut __last);
    while !op_eq___wrap_iter_MemoryRange_ptr_ref(__first, __last) {
        if __Cr___invoke_Lambda_ref_MemoryRange_ref_Lambda_ref_MemoryRange_ref_88_315df(
            __pred,
            *__invoke___identity_ref_MemoryRange_ref(*__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter_MemoryRange_ptr::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_f7d5(
    mut __first: __wrap_iter_MemoryRange_ptr,
    mut __last: __wrap_iter_MemoryRange_ptr,
    __pred: *mut PagesHasExactPage_Lambda_72,
    __proj: *mut __identity,
) -> __wrap_iter_MemoryRange_ptr {
    __assume_valid_range_28f2(&raw mut __first, &raw mut __last);
    while !op_eq___wrap_iter_MemoryRange_ptr_ref(__first, __last) {
        if __Cr___invoke_Lambda_ref_MemoryRange_ref_Lambda_ref_MemoryRange_ref_88_5fce5(
            __pred,
            *__invoke___identity_ref_MemoryRange_ref(*__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter_MemoryRange_ptr::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_9a55(
    mut __first: __wrap_iter_MemoryRange_ptr,
    mut __last: __wrap_iter_MemoryRange_ptr,
    __pred: *mut PagesContainsRange_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_MemoryRange_ptr {
    __assume_valid_range_28f2(&raw mut __first, &raw mut __last);
    while !op_eq___wrap_iter_MemoryRange_ptr_ref(__first, __last) {
        if __Cr___invoke_Lambda_ref_MemoryRange_ref_Lambda_ref_MemoryRange_ref_88_f390d(
            __pred,
            *__invoke___identity_ref_MemoryRange_ref(*__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter_MemoryRange_ptr::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_0472(
    mut __first: __wrap_iter_WasmCode_ptr_ptr,
    mut __last: __wrap_iter_WasmCode_ptr_ptr,
    __pred: *mut __all_of_5988_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_WasmCode_ptr_ptr {
    __assume_valid_range_4066(&raw mut __first, &raw mut __last);
    while !op_eq___wrap_iter_WasmCode_ptr_ptr_ref(__first, __last) {
        if __Cr___invoke_Lambda_ref_WasmCode_ptr_ref_Lambda_ref_WasmCode_ptr_ref_88_9dd07(
            __pred,
            *__invoke___identity_ref_WasmCode_ptr_ref(*__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter_WasmCode_ptr_ptr::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_dc54(
    mut __first: reverse_iterator___wrap_iter_i8_ptr,
    __last: reverse_iterator___wrap_iter_i8_ptr,
    __pred: *mut rtrim_Lambda,
    __proj: __identity,
) -> reverse_iterator___wrap_iter_i8_ptr {
    while op_ne_b498(__first, __last) {
        if __Cr___invoke_Lambda_ref_i8_ref_Lambda_ref_i8_ref_88_a7589(
            __pred,
            *__invoke___identity_ref_i8_ref(__proj, __first.op_deref()),
        ) {
            break;
        }
        reverse_iterator___wrap_iter_i8_ptr::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_MemoryRange_ptr_105a(
    mut __first: *mut MemoryRange,
    mut __last: *mut MemoryRange,
    __pred: *mut PagesContainsAddress_Lambda,
    __proj: *mut __identity,
) -> *mut MemoryRange {
    __assume_valid_range_fe9b(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_MemoryRange_ref_Lambda_ref_MemoryRange_ref_88_050fd(
            __pred,
            *__invoke___identity_ref_MemoryRange_ref(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_Node_ptr_ptr_1607(
    mut __first: *mut *mut Node,
    mut __last: *mut *mut Node,
    __pred: *mut __find_generic_Node_ptr_ptr_e911_Lambda,
    __proj: *mut __identity,
) -> *mut *mut Node {
    __assume_valid_range_Node_ptr_ptr_ref_8252(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_Lambda_ref_Node_ptr_ref(
            __pred,
            *__Cr___invoke___identity_ref_Node_ptr_ref___identity_ref_Node_ptr_ref_88_6fe98(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_2f62(
    mut __first: *mut EffectHandler,
    mut __last: *mut EffectHandler,
    __pred: *mut Assembler_GraphVisitor_fe30_SplitEdge_Lambda,
    __proj: *mut __identity,
) -> *mut EffectHandler {
    __assume_valid_range_6bdf(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_95bc7(
            __pred,
            __invoke___identity_ref_EffectHandler_ref(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_781e(
    mut __first: *mut EffectHandler,
    mut __last: *mut EffectHandler,
    __pred: *mut Assembler_GraphVisitor_04bb_SplitEdge_Lambda,
    __proj: *mut __identity,
) -> *mut EffectHandler {
    __assume_valid_range_6bdf(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_74469(
            __pred,
            __invoke___identity_ref_EffectHandler_ref(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_40d5(
    mut __first: *mut EffectHandler,
    mut __last: *mut EffectHandler,
    __pred: *mut Assembler_GraphVisitor_f4d1_SplitEdge_Lambda,
    __proj: *mut __identity,
) -> *mut EffectHandler {
    __assume_valid_range_6bdf(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_d68d9(
            __pred,
            __invoke___identity_ref_EffectHandler_ref(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_5d5c(
    mut __first: *mut EffectHandler,
    mut __last: *mut EffectHandler,
    __pred: *mut Assembler_GraphVisitor_LoopPeelingReducer_SplitEdge_Lambda,
    __proj: *mut __identity,
) -> *mut EffectHandler {
    __assume_valid_range_6bdf(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_79cbd(
            __pred,
            __invoke___identity_ref_EffectHandler_ref(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_8f60(
    mut __first: *mut EffectHandler,
    mut __last: *mut EffectHandler,
    __pred: *mut Assembler_GraphVisitor_7f3a_SplitEdge_Lambda,
    __proj: *mut __identity,
) -> *mut EffectHandler {
    __assume_valid_range_6bdf(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_81d13(
            __pred,
            __invoke___identity_ref_EffectHandler_ref(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_48b3(
    mut __first: *mut EffectHandler,
    mut __last: *mut EffectHandler,
    __pred: *mut Assembler_VariableReducer_SplitEdge_Lambda,
    __proj: *mut __identity,
) -> *mut EffectHandler {
    __assume_valid_range_6bdf(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_f3139(
            __pred,
            __invoke___identity_ref_EffectHandler_ref(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_e281(
    mut __first: *mut EffectHandler,
    mut __last: *mut EffectHandler,
    __pred: *mut Assembler_GraphVisitor_edd0_SplitEdge_Lambda,
    __proj: *mut __identity,
) -> *mut EffectHandler {
    __assume_valid_range_6bdf(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_b802b(
            __pred,
            __invoke___identity_ref_EffectHandler_ref(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_5283(
    mut __first: *mut EffectHandler,
    mut __last: *mut EffectHandler,
    __pred: *mut Assembler_GraphVisitor_accf_SplitEdge_Lambda,
    __proj: *mut __identity,
) -> *mut EffectHandler {
    __assume_valid_range_6bdf(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_70efe(
            __pred,
            __invoke___identity_ref_EffectHandler_ref(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_ff72(
    mut __first: *mut EffectHandler,
    mut __last: *mut EffectHandler,
    __pred: *mut Assembler_GraphVisitor_4f84_SplitEdge_Lambda,
    __proj: *mut __identity,
) -> *mut EffectHandler {
    __assume_valid_range_6bdf(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_40fc3(
            __pred,
            __invoke___identity_ref_EffectHandler_ref(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_5e60(
    mut __first: *mut EffectHandler,
    mut __last: *mut EffectHandler,
    __pred: *mut Assembler_GraphVisitor_f472_SplitEdge_Lambda,
    __proj: *mut __identity,
) -> *mut EffectHandler {
    __assume_valid_range_6bdf(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_e9bac(
            __pred,
            __invoke___identity_ref_EffectHandler_ref(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_fa36(
    mut __first: *mut EffectHandler,
    mut __last: *mut EffectHandler,
    __pred: *mut Assembler_GraphVisitor_d259_SplitEdge_Lambda,
    __proj: *mut __identity,
) -> *mut EffectHandler {
    __assume_valid_range_6bdf(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_bfc43(
            __pred,
            __invoke___identity_ref_EffectHandler_ref(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_0a5d(
    mut __first: *mut EffectHandler,
    mut __last: *mut EffectHandler,
    __pred: *mut Assembler_GraphVisitor_01e4_SplitEdge_Lambda,
    __proj: *mut __identity,
) -> *mut EffectHandler {
    __assume_valid_range_6bdf(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_26319(
            __pred,
            __invoke___identity_ref_EffectHandler_ref(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_e27f(
    mut __first: *mut EffectHandler,
    mut __last: *mut EffectHandler,
    __pred: *mut Assembler_LoadStoreSimplificationReducer_SplitEdge_Lambda,
    __proj: *mut __identity,
) -> *mut EffectHandler {
    __assume_valid_range_6bdf(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_5d3da(
            __pred,
            __invoke___identity_ref_EffectHandler_ref(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_8984(
    mut __first: *mut EffectHandler,
    mut __last: *mut EffectHandler,
    __pred: *mut Assembler_GraphVisitor_d67f_SplitEdge_Lambda,
    __proj: *mut __identity,
) -> *mut EffectHandler {
    __assume_valid_range_6bdf(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_960bc(
            __pred,
            __invoke___identity_ref_EffectHandler_ref(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_e71d(
    mut __first: *mut EffectHandler,
    mut __last: *mut EffectHandler,
    __pred: *mut Assembler_GraphVisitor_79d5_SplitEdge_Lambda,
    __proj: *mut __identity,
) -> *mut EffectHandler {
    __assume_valid_range_6bdf(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_69f4d(
            __pred,
            __invoke___identity_ref_EffectHandler_ref(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_a998(
    mut __first: *mut EffectHandler,
    mut __last: *mut EffectHandler,
    __pred: *mut Assembler_GraphVisitor_1320_SplitEdge_Lambda,
    __proj: *mut __identity,
) -> *mut EffectHandler {
    __assume_valid_range_6bdf(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_0a2bd(
            __pred,
            __invoke___identity_ref_EffectHandler_ref(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_761a(
    mut __first: *mut EffectHandler,
    mut __last: *mut EffectHandler,
    __pred: *mut Assembler_bf97_SplitEdge_Lambda,
    __proj: *mut __identity,
) -> *mut EffectHandler {
    __assume_valid_range_6bdf(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_e9dd1(
            __pred,
            __invoke___identity_ref_EffectHandler_ref(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_CatchCase_ptr_bbbe(
    mut __first: *mut CatchCase,
    mut __last: *mut CatchCase,
    __pred: *mut WasmFullDecoder_c1a8_HasCatchAll_Lambda,
    __proj: *mut __identity,
) -> *mut CatchCase {
    __assume_valid_range_577b(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_Lambda_ref_CatchCase_ref(__pred, __invoke___identity_ref_CatchCase_ref(*__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_void_ptr_ptr_a74c(
    mut __first: *mut *mut rt::c_void,
    mut __last: *mut *mut rt::c_void,
    __pred: *mut __find_generic_void_ptr_ptr_3062_Lambda,
    __proj: *mut __identity,
) -> *mut *mut rt::c_void {
    __assume_valid_range_void_ptr_ptr_ref_fb3a(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_void_ptr_ref_Lambda_ref_void_ptr_ref_88_f5782(
            __pred,
            *__Cr___invoke___identity_ref_void_ptr_ref___identity_ref_void_ptr_ref_88_eba8c(*__proj, __first),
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
    __pred: *mut __find_generic_void_ptr_ptr_71be_Lambda,
    __proj: *mut __identity,
) -> *mut *mut rt::c_void {
    __assume_valid_range_void_ptr_ptr_ref_fb3a(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_void_ptr_ref_Lambda_ref_void_ptr_ref_88_f4811(
            __pred,
            *__Cr___invoke___identity_ref_void_ptr_ref___identity_ref_void_ptr_ref_88_eba8c(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_void_ptr_ptr_77ca(
    mut __first: *mut *mut rt::c_void,
    mut __last: *mut *mut rt::c_void,
    __pred: *mut __find_generic_void_ptr_ptr_f9db_Lambda,
    __proj: *mut __identity,
) -> *mut *mut rt::c_void {
    __assume_valid_range_void_ptr_ptr_ref_fb3a(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_void_ptr_ref_Lambda_ref_void_ptr_ref_88_863d0(
            __pred,
            *__Cr___invoke___identity_ref_void_ptr_ref___identity_ref_void_ptr_ref_88_eba8c(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_void_ptr_ptr_f6e2(
    mut __first: *mut *mut rt::c_void,
    mut __last: *mut *mut rt::c_void,
    __pred: *mut __find_generic_void_ptr_ptr_0bb7_Lambda,
    __proj: *mut __identity,
) -> *mut *mut rt::c_void {
    __assume_valid_range_void_ptr_ptr_ref_fb3a(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_void_ptr_ref_Lambda_ref_void_ptr_ref_88_8cd24(
            __pred,
            *__Cr___invoke___identity_ref_void_ptr_ref___identity_ref_void_ptr_ref_88_eba8c(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_void_ptr_ptr_e73b(
    mut __first: *mut *mut rt::c_void,
    mut __last: *mut *mut rt::c_void,
    __pred: *mut __find_generic_void_ptr_ptr_b4aa_Lambda,
    __proj: *mut __identity,
) -> *mut *mut rt::c_void {
    __assume_valid_range_void_ptr_ptr_ref_fb3a(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_void_ptr_ref_Lambda_ref_void_ptr_ref_88_33655(
            __pred,
            *__Cr___invoke___identity_ref_void_ptr_ref___identity_ref_void_ptr_ref_88_eba8c(*__proj, __first),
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
    mut __pred: internal_Utf16CharacterStream_AdvanceUntil_Lambda_Lambda_80_a5445,
) -> *const u16 {
    __find_if_const_u16_ptr_6e3e(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if_const_u16_ptr_Lambda_u16_ptr_u16_ptr_Lambda_37_1570d(
    __first: *const u16,
    __last: *const u16,
    mut __pred: internal_Utf16CharacterStream_AdvanceUntil_Lambda_Lambda_80_7981b,
) -> *const u16 {
    __find_if_const_u16_ptr_234d(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if_const_u16_ptr_Lambda_u16_ptr_u16_ptr_Lambda_37_da58e(
    __first: *const u16,
    __last: *const u16,
    mut __pred: internal_Utf16CharacterStream_AdvanceUntil_Lambda_Lambda_80_b0596,
) -> *const u16 {
    __find_if_const_u16_ptr_9849(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_OldSignalHandler_ptr_Lambda(
    __first: *mut OldSignalHandler,
    __last: *mut OldSignalHandler,
    mut __pred: HandleCrash_Lambda,
) -> *mut OldSignalHandler {
    __find_if_1fb6(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_i32_ptr_Lambda(
    __first: *mut i32,
    __last: *mut i32,
    mut __pred: UniqueArrayTest_Equals_Test_TestBody_Lambda,
) -> *mut i32 {
    __find_if_i32_ptr_i32_ptr_0042(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if___wrap_iter_i8_ptr_Lambda(
    __first: __wrap_iter_i8_ptr,
    __last: __wrap_iter_i8_ptr,
    mut __pred: ltrim_Lambda,
) -> __wrap_iter_i8_ptr {
    __find_if_cde5(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_8d0e(
    __first: __wrap_iter_const_AllocatedOperand_ptr,
    __last: __wrap_iter_const_AllocatedOperand_ptr,
    mut __pred: TestEnvironment_OperandToStatePosition_Lambda,
) -> __wrap_iter_const_AllocatedOperand_ptr {
    __find_if_27aa(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_b51f(
    __first: __wrap_iter_pair_i32_i32_ptr,
    __last: __wrap_iter_pair_i32_i32_ptr,
    mut __pred: ByteMapBuilder_Recolor_Lambda,
) -> __wrap_iter_pair_i32_i32_ptr {
    __find_if_ed8d(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_8478(
    __first: __wrap_iter_cf9f,
    __last: __wrap_iter_cf9f,
    mut __pred: CodeGeneratorTester_GetSpillSlot_Lambda,
) -> __wrap_iter_cf9f {
    __find_if_6049(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_da43(
    __first: __wrap_iter_MemoryRange_ptr,
    __last: __wrap_iter_MemoryRange_ptr,
    mut __pred: CodePagesTest_OptimizedCodeWithCodePages_Test_TestBody_Lambda_227,
) -> __wrap_iter_MemoryRange_ptr {
    __find_if_85a7(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_ac41(
    __first: __wrap_iter_MemoryRange_ptr,
    __last: __wrap_iter_MemoryRange_ptr,
    mut __pred: CodePagesTest_OptimizedCodeWithCodePages_Test_TestBody_Lambda_270,
) -> __wrap_iter_MemoryRange_ptr {
    __find_if_05da(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_2b56(
    __first: __wrap_iter_MemoryRange_ptr,
    __last: __wrap_iter_MemoryRange_ptr,
    mut __pred: PagesHasExactPage_Lambda_64,
) -> __wrap_iter_MemoryRange_ptr {
    __find_if_2fcd(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_4561(
    __first: __wrap_iter_MemoryRange_ptr,
    __last: __wrap_iter_MemoryRange_ptr,
    mut __pred: PagesHasExactPage_Lambda_72,
) -> __wrap_iter_MemoryRange_ptr {
    __find_if_f7d5(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_797a(
    __first: __wrap_iter_MemoryRange_ptr,
    __last: __wrap_iter_MemoryRange_ptr,
    mut __pred: PagesContainsRange_Lambda,
) -> __wrap_iter_MemoryRange_ptr {
    __find_if_9a55(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_ea40(
    __first: reverse_iterator___wrap_iter_i8_ptr,
    __last: reverse_iterator___wrap_iter_i8_ptr,
    mut __pred: rtrim_Lambda,
) -> reverse_iterator___wrap_iter_i8_ptr {
    __find_if_dc54(__first, __last, &raw mut __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_MemoryRange_ptr_Lambda(
    __first: *mut MemoryRange,
    __last: *mut MemoryRange,
    mut __pred: PagesContainsAddress_Lambda,
) -> *mut MemoryRange {
    __find_if_MemoryRange_ptr_105a(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if_EffectHandler_ptr_Lambda_EffectHandler_ptr_EffectHandler_ptr_Lambda_37_14662(
    __first: *mut EffectHandler,
    __last: *mut EffectHandler,
    mut __pred: Assembler_GraphVisitor_fe30_SplitEdge_Lambda,
) -> *mut EffectHandler {
    __find_if_2f62(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if_EffectHandler_ptr_Lambda_EffectHandler_ptr_EffectHandler_ptr_Lambda_37_109d2(
    __first: *mut EffectHandler,
    __last: *mut EffectHandler,
    mut __pred: Assembler_GraphVisitor_04bb_SplitEdge_Lambda,
) -> *mut EffectHandler {
    __find_if_781e(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if_EffectHandler_ptr_Lambda_EffectHandler_ptr_EffectHandler_ptr_Lambda_37_98382(
    __first: *mut EffectHandler,
    __last: *mut EffectHandler,
    mut __pred: Assembler_GraphVisitor_f4d1_SplitEdge_Lambda,
) -> *mut EffectHandler {
    __find_if_40d5(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if_EffectHandler_ptr_Lambda_EffectHandler_ptr_EffectHandler_ptr_Lambda_37_e40ce(
    __first: *mut EffectHandler,
    __last: *mut EffectHandler,
    mut __pred: Assembler_GraphVisitor_LoopPeelingReducer_SplitEdge_Lambda,
) -> *mut EffectHandler {
    __find_if_5d5c(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if_EffectHandler_ptr_Lambda_EffectHandler_ptr_EffectHandler_ptr_Lambda_37_a835b(
    __first: *mut EffectHandler,
    __last: *mut EffectHandler,
    mut __pred: Assembler_GraphVisitor_7f3a_SplitEdge_Lambda,
) -> *mut EffectHandler {
    __find_if_8f60(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if_EffectHandler_ptr_Lambda_EffectHandler_ptr_EffectHandler_ptr_Lambda_37_16427(
    __first: *mut EffectHandler,
    __last: *mut EffectHandler,
    mut __pred: Assembler_VariableReducer_SplitEdge_Lambda,
) -> *mut EffectHandler {
    __find_if_48b3(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if_EffectHandler_ptr_Lambda_EffectHandler_ptr_EffectHandler_ptr_Lambda_37_6d0f1(
    __first: *mut EffectHandler,
    __last: *mut EffectHandler,
    mut __pred: Assembler_GraphVisitor_edd0_SplitEdge_Lambda,
) -> *mut EffectHandler {
    __find_if_e281(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if_EffectHandler_ptr_Lambda_EffectHandler_ptr_EffectHandler_ptr_Lambda_37_e29ac(
    __first: *mut EffectHandler,
    __last: *mut EffectHandler,
    mut __pred: Assembler_GraphVisitor_accf_SplitEdge_Lambda,
) -> *mut EffectHandler {
    __find_if_5283(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if_EffectHandler_ptr_Lambda_EffectHandler_ptr_EffectHandler_ptr_Lambda_37_a8d46(
    __first: *mut EffectHandler,
    __last: *mut EffectHandler,
    mut __pred: Assembler_GraphVisitor_4f84_SplitEdge_Lambda,
) -> *mut EffectHandler {
    __find_if_ff72(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if_EffectHandler_ptr_Lambda_EffectHandler_ptr_EffectHandler_ptr_Lambda_37_a90e3(
    __first: *mut EffectHandler,
    __last: *mut EffectHandler,
    mut __pred: Assembler_GraphVisitor_f472_SplitEdge_Lambda,
) -> *mut EffectHandler {
    __find_if_5e60(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if_EffectHandler_ptr_Lambda_EffectHandler_ptr_EffectHandler_ptr_Lambda_37_f3b4c(
    __first: *mut EffectHandler,
    __last: *mut EffectHandler,
    mut __pred: Assembler_GraphVisitor_d259_SplitEdge_Lambda,
) -> *mut EffectHandler {
    __find_if_fa36(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if_EffectHandler_ptr_Lambda_EffectHandler_ptr_EffectHandler_ptr_Lambda_37_8852e(
    __first: *mut EffectHandler,
    __last: *mut EffectHandler,
    mut __pred: Assembler_GraphVisitor_01e4_SplitEdge_Lambda,
) -> *mut EffectHandler {
    __find_if_0a5d(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if_EffectHandler_ptr_Lambda_EffectHandler_ptr_EffectHandler_ptr_Lambda_37_02f00(
    __first: *mut EffectHandler,
    __last: *mut EffectHandler,
    mut __pred: Assembler_LoadStoreSimplificationReducer_SplitEdge_Lambda,
) -> *mut EffectHandler {
    __find_if_e27f(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if_EffectHandler_ptr_Lambda_EffectHandler_ptr_EffectHandler_ptr_Lambda_37_ea40d(
    __first: *mut EffectHandler,
    __last: *mut EffectHandler,
    mut __pred: Assembler_GraphVisitor_d67f_SplitEdge_Lambda,
) -> *mut EffectHandler {
    __find_if_8984(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if_EffectHandler_ptr_Lambda_EffectHandler_ptr_EffectHandler_ptr_Lambda_37_55b68(
    __first: *mut EffectHandler,
    __last: *mut EffectHandler,
    mut __pred: Assembler_GraphVisitor_79d5_SplitEdge_Lambda,
) -> *mut EffectHandler {
    __find_if_e71d(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if_EffectHandler_ptr_Lambda_EffectHandler_ptr_EffectHandler_ptr_Lambda_37_669d0(
    __first: *mut EffectHandler,
    __last: *mut EffectHandler,
    mut __pred: Assembler_GraphVisitor_1320_SplitEdge_Lambda,
) -> *mut EffectHandler {
    __find_if_a998(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if_EffectHandler_ptr_Lambda_EffectHandler_ptr_EffectHandler_ptr_Lambda_37_d7262(
    __first: *mut EffectHandler,
    __last: *mut EffectHandler,
    mut __pred: Assembler_bf97_SplitEdge_Lambda,
) -> *mut EffectHandler {
    __find_if_761a(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}
