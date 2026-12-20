//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/layout.h

use crate::lib::__split_buffer::{
    __Cr___split_buffer_03b59, __Cr___split_buffer_size_layout_7fc1_07fc1, __split_buffer_size_layout_0254,
    __split_buffer_size_layout_05c1, __split_buffer_size_layout_1150, __split_buffer_size_layout_2232,
    __split_buffer_size_layout_2ffe, __split_buffer_size_layout_3f83, __split_buffer_size_layout_56bd,
    __split_buffer_size_layout_5929, __split_buffer_size_layout_5ad0, __split_buffer_size_layout_5f2e,
    __split_buffer_size_layout_6238, __split_buffer_size_layout_662f, __split_buffer_size_layout_7aaa,
    __split_buffer_size_layout_97b6, __split_buffer_size_layout_a00d, __split_buffer_size_layout_b980,
    __split_buffer_size_layout_ce14, __split_buffer_size_layout_d14c, __split_buffer_size_layout_f3d5,
};
use crate::lib::__utility::pair::pair_const_string_JsonValue;
use crate::lib::__vector::layout::{
    __Cr___vector_layout_Entry_allocator_Entry_db9b2, __Cr___vector_layout_JsonValue_allocator_JsonValue_4297e,
    __vector_layout_52c1, __vector_layout_Annotation_allocator_Annotation, __vector_layout_BitField_allocator_BitField,
    __vector_layout_EnumDescription_4920, __vector_layout_EnumEntry_allocator_EnumEntry,
    __vector_layout_Field_allocator_Field, __vector_layout_Instruction_cd50, __vector_layout_LabelAndTypes_b7e7,
    __vector_layout_LabelDeclaration_7336, __vector_layout_Parameter_allocator_Parameter,
    __vector_layout_ParseResult_6e89, __vector_layout_Signature_allocator_Signature,
    __vector_layout_TorqueMessage_b263, __vector_layout_TypeChecker_8518, __vector_layout_VisitResult_736a,
    __vector_layout_cee8, __vector_layout_e20e, __vector_layout_f4ac,
};
use crate::src::torque::ast::{
    Annotation, ClassFieldExpression, ConditionalAnnotation, EnumDescription, EnumDescription_Entry, LabelAndTypes,
};
use crate::src::torque::cpp_builder::Function_Parameter;
use crate::src::torque::earley_parser::ParseResult;
use crate::src::torque::global_context::GlobalContext_KytheInlineMetadata;
use crate::src::torque::instructions::Instruction;
use crate::src::torque::ls::json::JsonValue;
use crate::src::torque::torque_parser::EnumEntry;
use crate::src::torque::types::{BitField, Field, LabelDeclaration, Signature, TypeChecker, VisitResult};
use crate::src::torque::utils::TorqueMessage;

impl __vector_layout_e20e {
    #[inline]
    pub unsafe fn __relocate___split_buffer_c98e_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<pair_const_string_JsonValue>,
    ) {
        __split_buffer_size_layout_2232::__Cr___relocate_pair_string_JsonValue_ptr_ref_usize_ref_usize_r_2a792(
            __buffer as *mut __split_buffer_size_layout_2232,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_Annotation_allocator_Annotation {
    #[inline]
    pub unsafe fn __relocate___split_buffer_Annotation_5436_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<Annotation>,
    ) {
        __split_buffer_size_layout_3f83::__relocate_Annotation_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_3f83,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_BitField_allocator_BitField {
    #[inline]
    pub unsafe fn __relocate___split_buffer_BitField_3401_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<BitField>,
    ) {
        __split_buffer_size_layout_97b6::__relocate_BitField_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_97b6,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_cee8 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_7504_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<ClassFieldExpression>,
    ) {
        __split_buffer_size_layout_1150::__relocate_ClassFieldExpression_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_1150,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_f4ac {
    #[inline]
    pub unsafe fn __relocate___split_buffer_02ac_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<ConditionalAnnotation>,
    ) {
        __split_buffer_size_layout_5929::__relocate_ConditionalAnnotation_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_5929,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_EnumDescription_4920 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_EnumDescription_4f31_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<EnumDescription>,
    ) {
        __split_buffer_size_layout_05c1::__relocate_EnumDescription_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_05c1,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __Cr___vector_layout_Entry_allocator_Entry_db9b2 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_Entry_fb97_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<EnumDescription_Entry>,
    ) {
        __split_buffer_size_layout_662f::__Cr___relocate_Entry_ptr_ref_usize_ref_usize_ref_63b82(
            __buffer as *mut __split_buffer_size_layout_662f,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_EnumEntry_allocator_EnumEntry {
    #[inline]
    pub unsafe fn __relocate___split_buffer_EnumEntry_2e1e_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<EnumEntry>,
    ) {
        __split_buffer_size_layout_56bd::__relocate_EnumEntry_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_56bd,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_Field_allocator_Field {
    #[inline]
    pub unsafe fn __relocate___split_buffer_Field_3beb_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<Field>,
    ) {
        __split_buffer_size_layout_d14c::__relocate_Field_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_d14c,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }

    #[inline]
    pub unsafe fn __relocate_with_pivot___split_buffer_Field_3beb_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<Field>,
        __pivot: *mut Field,
    ) -> *mut Field {
        let result: *mut Field = __split_buffer_size_layout_d14c::__relocate_with_pivot_Field_ptr(
            __buffer as *mut __split_buffer_size_layout_d14c,
            __pivot,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
        result
    }
}

impl __vector_layout_52c1 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_cdc8_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<GlobalContext_KytheInlineMetadata>,
    ) {
        __split_buffer_size_layout_0254::__relocate_KytheInlineMetadata_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_0254,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_Instruction_cd50 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_Instruction_d9f4_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<Instruction>,
    ) {
        __split_buffer_size_layout_5ad0::__relocate_Instruction_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_5ad0,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }

    #[inline]
    pub unsafe fn __relocate_with_pivot___split_buffer_Instruction_d9f4_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<Instruction>,
        __pivot: *mut Instruction,
    ) -> *mut Instruction {
        let result: *mut Instruction = __split_buffer_size_layout_5ad0::__relocate_with_pivot_Instruction_ptr(
            __buffer as *mut __split_buffer_size_layout_5ad0,
            __pivot,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
        result
    }
}

impl __vector_layout_LabelAndTypes_b7e7 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_LabelAndTypes_4671_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<LabelAndTypes>,
    ) {
        __split_buffer_size_layout_7aaa::__relocate_LabelAndTypes_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_7aaa,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_LabelDeclaration_7336 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_LabelDeclaration_a540_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<LabelDeclaration>,
    ) {
        __split_buffer_size_layout_2ffe::__relocate_LabelDeclaration_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_2ffe,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_ParseResult_6e89 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_ParseResult_637d_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<ParseResult>,
    ) {
        __Cr___split_buffer_size_layout_7fc1_07fc1::__relocate_ParseResult_ptr_ref(
            __buffer as *mut __Cr___split_buffer_size_layout_7fc1_07fc1,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_Signature_allocator_Signature {
    #[inline]
    pub unsafe fn __relocate___split_buffer_Signature_f588_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<Signature>,
    ) {
        __split_buffer_size_layout_5f2e::__relocate_Signature_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_5f2e,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_TorqueMessage_b263 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_TorqueMessage_2cca_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<TorqueMessage>,
    ) {
        __split_buffer_size_layout_b980::__relocate_TorqueMessage_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_b980,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_TypeChecker_8518 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_TypeChecker_c211_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<TypeChecker>,
    ) {
        __split_buffer_size_layout_6238::__relocate_TypeChecker_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_6238,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }

    #[inline]
    pub unsafe fn __relocate_with_pivot___split_buffer_TypeChecker_c211_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<TypeChecker>,
        __pivot: *mut TypeChecker,
    ) -> *mut TypeChecker {
        let result: *mut TypeChecker = __split_buffer_size_layout_6238::__relocate_with_pivot_TypeChecker_ptr(
            __buffer as *mut __split_buffer_size_layout_6238,
            __pivot,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
        result
    }
}

impl __vector_layout_VisitResult_736a {
    #[inline]
    pub unsafe fn __relocate___split_buffer_VisitResult_f7bc_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<VisitResult>,
    ) {
        __split_buffer_size_layout_a00d::__relocate_VisitResult_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_a00d,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }

    #[inline]
    pub unsafe fn __relocate_with_pivot___split_buffer_VisitResult_f7bc_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<VisitResult>,
        __pivot: *mut VisitResult,
    ) -> *mut VisitResult {
        let result: *mut VisitResult = __split_buffer_size_layout_a00d::__relocate_with_pivot_VisitResult_ptr(
            __buffer as *mut __split_buffer_size_layout_a00d,
            __pivot,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
        result
    }
}

impl __vector_layout_Parameter_allocator_Parameter {
    #[inline]
    pub unsafe fn __relocate___split_buffer_Parameter_b8e8_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<Function_Parameter>,
    ) {
        __split_buffer_size_layout_ce14::__relocate_Parameter_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_ce14,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __Cr___vector_layout_JsonValue_allocator_JsonValue_4297e {
    #[inline]
    pub unsafe fn __relocate___split_buffer_JsonValue_5bd3_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<JsonValue>,
    ) {
        __split_buffer_size_layout_f3d5::__Cr___relocate_JsonValue_ptr_ref_usize_ref_usize_ref_744e7(
            __buffer as *mut __split_buffer_size_layout_f3d5,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}
