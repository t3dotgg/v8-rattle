// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-number-gen.cc

use crate::builtin_definitions::builtin;
use crate::gen_::torque_generated::exported_macros_assembler::TorqueGeneratedExportedMacrosAssembler;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::source_location::source_location;
use crate::src::builtins::builtins::Generate;
use crate::src::builtins::copies::lib::__functional::function::{
    __Cr_function_fn_73995, __Cr_function_fn_964f8, __Cr_function_fn_baa93, __Cr_function_fn_d36d8,
};
use crate::src::builtins::copies::lib::source_location::{
    __Cr_source_location___impl_value_00d56, __Cr_source_location___impl_value_023a2,
    __Cr_source_location___impl_value_028d9, __Cr_source_location___impl_value_05049,
    __Cr_source_location___impl_value_065e5, __Cr_source_location___impl_value_08c65,
    __Cr_source_location___impl_value_09f2c, __Cr_source_location___impl_value_0b5f5,
    __Cr_source_location___impl_value_0d9ef, __Cr_source_location___impl_value_0ec39,
    __Cr_source_location___impl_value_12295, __Cr_source_location___impl_value_13845,
    __Cr_source_location___impl_value_15a7d, __Cr_source_location___impl_value_161dc,
    __Cr_source_location___impl_value_1baa1, __Cr_source_location___impl_value_1be63,
    __Cr_source_location___impl_value_1cfe8, __Cr_source_location___impl_value_1ef5f,
    __Cr_source_location___impl_value_2084f, __Cr_source_location___impl_value_24879,
    __Cr_source_location___impl_value_25b6a, __Cr_source_location___impl_value_26335,
    __Cr_source_location___impl_value_29943, __Cr_source_location___impl_value_2f108,
    __Cr_source_location___impl_value_303c7, __Cr_source_location___impl_value_30430,
    __Cr_source_location___impl_value_34210, __Cr_source_location___impl_value_345c3,
    __Cr_source_location___impl_value_39577, __Cr_source_location___impl_value_3b9f5,
    __Cr_source_location___impl_value_3cf73, __Cr_source_location___impl_value_3d1ea,
    __Cr_source_location___impl_value_3fbdb, __Cr_source_location___impl_value_41b60,
    __Cr_source_location___impl_value_42286, __Cr_source_location___impl_value_42376,
    __Cr_source_location___impl_value_45b7a, __Cr_source_location___impl_value_467a2,
    __Cr_source_location___impl_value_46b1e, __Cr_source_location___impl_value_4a455,
    __Cr_source_location___impl_value_4bed8, __Cr_source_location___impl_value_51e1f,
    __Cr_source_location___impl_value_51ea4, __Cr_source_location___impl_value_531ee,
    __Cr_source_location___impl_value_53b2e, __Cr_source_location___impl_value_53f79,
    __Cr_source_location___impl_value_554ed, __Cr_source_location___impl_value_56036,
    __Cr_source_location___impl_value_570cc, __Cr_source_location___impl_value_575d6,
    __Cr_source_location___impl_value_58427, __Cr_source_location___impl_value_5a204,
    __Cr_source_location___impl_value_5a674, __Cr_source_location___impl_value_5bf91,
    __Cr_source_location___impl_value_5c914, __Cr_source_location___impl_value_5d6c3,
    __Cr_source_location___impl_value_5dc5e, __Cr_source_location___impl_value_5dde9,
    __Cr_source_location___impl_value_5e422, __Cr_source_location___impl_value_5fb2d,
    __Cr_source_location___impl_value_5fefa, __Cr_source_location___impl_value_5ffa6,
    __Cr_source_location___impl_value_60649, __Cr_source_location___impl_value_61dce,
    __Cr_source_location___impl_value_622a7, __Cr_source_location___impl_value_629c2,
    __Cr_source_location___impl_value_65c52, __Cr_source_location___impl_value_66d98,
    __Cr_source_location___impl_value_66fd5, __Cr_source_location___impl_value_68891,
    __Cr_source_location___impl_value_6bd02, __Cr_source_location___impl_value_6c0ad,
    __Cr_source_location___impl_value_6c47b, __Cr_source_location___impl_value_6cad3,
    __Cr_source_location___impl_value_6cc4d, __Cr_source_location___impl_value_6de35,
    __Cr_source_location___impl_value_6efce, __Cr_source_location___impl_value_71eb6,
    __Cr_source_location___impl_value_71f49, __Cr_source_location___impl_value_71fd6,
    __Cr_source_location___impl_value_74f6b, __Cr_source_location___impl_value_75056,
    __Cr_source_location___impl_value_751ec, __Cr_source_location___impl_value_76d83,
    __Cr_source_location___impl_value_7702b, __Cr_source_location___impl_value_7713c,
    __Cr_source_location___impl_value_78586, __Cr_source_location___impl_value_798de,
    __Cr_source_location___impl_value_7bd9e, __Cr_source_location___impl_value_7c4b9,
    __Cr_source_location___impl_value_7e42e, __Cr_source_location___impl_value_7ee9b,
    __Cr_source_location___impl_value_7fb19, __Cr_source_location___impl_value_7fd27,
    __Cr_source_location___impl_value_844e4, __Cr_source_location___impl_value_8527c,
    __Cr_source_location___impl_value_859b8, __Cr_source_location___impl_value_8634c,
    __Cr_source_location___impl_value_86b8b, __Cr_source_location___impl_value_871d0,
    __Cr_source_location___impl_value_87444, __Cr_source_location___impl_value_8acbe,
    __Cr_source_location___impl_value_8c016, __Cr_source_location___impl_value_8c60e,
    __Cr_source_location___impl_value_8ef30, __Cr_source_location___impl_value_8ff10,
    __Cr_source_location___impl_value_91a3a, __Cr_source_location___impl_value_927d4,
    __Cr_source_location___impl_value_92c84, __Cr_source_location___impl_value_93646,
    __Cr_source_location___impl_value_936b1, __Cr_source_location___impl_value_94d67,
    __Cr_source_location___impl_value_95577, __Cr_source_location___impl_value_999bc,
    __Cr_source_location___impl_value_9b1b6, __Cr_source_location___impl_value_a1716,
    __Cr_source_location___impl_value_a3ada, __Cr_source_location___impl_value_aaa17,
    __Cr_source_location___impl_value_ab236, __Cr_source_location___impl_value_ad795,
    __Cr_source_location___impl_value_adf7f, __Cr_source_location___impl_value_ae06d,
    __Cr_source_location___impl_value_ae819, __Cr_source_location___impl_value_b022c,
    __Cr_source_location___impl_value_b1cc3, __Cr_source_location___impl_value_b1d09,
    __Cr_source_location___impl_value_b1dac, __Cr_source_location___impl_value_b2db0,
    __Cr_source_location___impl_value_b4bf4, __Cr_source_location___impl_value_b5132,
    __Cr_source_location___impl_value_b5882, __Cr_source_location___impl_value_b5cde,
    __Cr_source_location___impl_value_b7e16, __Cr_source_location___impl_value_bbab9,
    __Cr_source_location___impl_value_bd318, __Cr_source_location___impl_value_bd8b1,
    __Cr_source_location___impl_value_be28f, __Cr_source_location___impl_value_be426,
    __Cr_source_location___impl_value_bf1eb, __Cr_source_location___impl_value_c050d,
    __Cr_source_location___impl_value_c1b90, __Cr_source_location___impl_value_c27f3,
    __Cr_source_location___impl_value_c2f79, __Cr_source_location___impl_value_c381f,
    __Cr_source_location___impl_value_c3955, __Cr_source_location___impl_value_c3aaa,
    __Cr_source_location___impl_value_c5578, __Cr_source_location___impl_value_c77cd,
    __Cr_source_location___impl_value_c8ce4, __Cr_source_location___impl_value_c9f85,
    __Cr_source_location___impl_value_cb667, __Cr_source_location___impl_value_d6e09,
    __Cr_source_location___impl_value_d7c16, __Cr_source_location___impl_value_daee6,
    __Cr_source_location___impl_value_de632, __Cr_source_location___impl_value_decd9,
    __Cr_source_location___impl_value_e19bf, __Cr_source_location___impl_value_e29d5,
    __Cr_source_location___impl_value_e4467, __Cr_source_location___impl_value_e4677,
    __Cr_source_location___impl_value_e5c11, __Cr_source_location___impl_value_e8530,
    __Cr_source_location___impl_value_e8a88, __Cr_source_location___impl_value_e9aae,
    __Cr_source_location___impl_value_ea990, __Cr_source_location___impl_value_eb15c,
    __Cr_source_location___impl_value_eb485, __Cr_source_location___impl_value_f0ad5,
    __Cr_source_location___impl_value_f159c, __Cr_source_location___impl_value_f30c8,
    __Cr_source_location___impl_value_f328a, __Cr_source_location___impl_value_f4c93,
    __Cr_source_location___impl_value_f5bdc, __Cr_source_location___impl_value_f60d4,
    __Cr_source_location___impl_value_f79ee, __Cr_source_location___impl_value_f81cc,
    __Cr_source_location___impl_value_f9eec, __Cr_source_location___impl_value_fc2b2,
    __Cr_source_location___impl_value_fdef1,
};
use crate::src::builtins::copies::src::codegen::tnode::TNode_FeedbackVector;
use crate::src::builtins::copies::src::compiler::code_assembler::TypedCodeAssemblerVariable_Smi;
use crate::src::codegen::code_stub_assembler::CodeStubAssembler;
use crate::src::codegen::interface_descriptors::{
    AddStringConstantInternalizeTrampolineDescriptor,
    AddStringConstantInternalizeTrampolineDescriptor_ParameterIndices,
    AddStringConstantInternalizeWithVectorDescriptor,
    AddStringConstantInternalizeWithVectorDescriptor_ParameterIndices, BinaryOpAndTryPatchCodeDescriptor,
    BinaryOpAndTryPatchCodeDescriptor_ParameterIndices, BinaryOp_BaselineDescriptor,
    BinaryOp_BaselineDescriptor_ParameterIndices, BinaryOp_WithEmbeddedFeedbackDescriptor,
    BinaryOp_WithEmbeddedFeedbackDescriptor_ParameterIndices, BinaryOp_WithEmbeddedFeedbackOffsetDescriptor,
    BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices, BinaryOp_WithFeedbackDescriptor,
    BinaryOp_WithFeedbackDescriptor_ParameterIndices, CompareAndTryPatchCodeDescriptor,
    CompareAndTryPatchCodeDescriptor_ParameterIndices, Compare_WithEmbeddedFeedbackDescriptor,
    Compare_WithEmbeddedFeedbackDescriptor_ParameterIndices, Compare_WithEmbeddedFeedbackOffsetDescriptor,
    Compare_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices, UnaryOpAndTryPatchCodeDescriptor,
    UnaryOpAndTryPatchCodeDescriptor_ParameterIndices, UnaryOp_WithEmbeddedFeedbackDescriptor,
    UnaryOp_WithEmbeddedFeedbackDescriptor_ParameterIndices, UnaryOp_WithEmbeddedFeedbackOffsetDescriptor,
    UnaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
};
use crate::src::codegen::tnode::{
    TNode_BoolT, TNode_Boolean, TNode_BytecodeArray, TNode_Context, TNode_HeapObject, TNode_Int32T, TNode_IntPtrT,
    TNode_Object, TNode_Smi, TNode_String_, TNode_UintPtrT, TNode_WordT,
};
use crate::src::common::globals::{
    CompareOperationFeedback, binary_operation_feedback_type_index, compare_operation_feedback_type_index,
};
use crate::src::common::operation::operation;
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerLabel, CodeAssemblerState, ScopedExceptionHandler, TypedCodeAssemblerVariable_Object,
};
use crate::src::ic::binary_op_assembler::BinaryOpAssembler;
use crate::src::ic::unary_op_assembler::UnaryOpAssembler;
use crate::src::objects::feedback_vector::update_feedback_mode;
use crate::src::runtime::runtime::Runtime;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Add_LhsIsStringConstant_Internalize_WithFeedbackAssembler_GenerateAdd_LhsIsStringConstant_Internalize_WithFeedbackImpl_Lambda_36_89bdc
{
    pub context: *mut TNode_Context,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Add_LhsIsStringConstant_Internalize_WithFeedbackAssembler_GenerateAdd_LhsIsStringConstant_Internalize_WithFeedbackImpl_Lambda_36_2473b
{
    pub feedback_vector: *mut TNode_FeedbackVector,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Add_LhsIsStringConstant_Internalize_WithFeedbackAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for Add_LhsIsStringConstant_Internalize_WithFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Add_LhsIsStringConstant_Internalize_WithFeedbackAssembler) {
        Add_LhsIsStringConstant_Internalize_WithFeedbackAssembler::dtor(this)
    }
}

impl Add_LhsIsStringConstant_Internalize_WithFeedbackAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateAdd_LhsIsStringConstant_Internalize_WithFeedbackImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            BinaryOp_WithFeedbackDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f60d4.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            BinaryOp_WithFeedbackDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f60d4.p() }),
        );
        let mut context = Self::Parameter_Context(
            this,
            BinaryOp_WithFeedbackDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f60d4.p() }),
        );
        let mut feedback_vector = Self::Parameter_FeedbackVector(
            this,
            BinaryOp_WithFeedbackDescriptor::kFeedbackVector,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f60d4.p() }),
        );
        let slot = Self::UncheckedParameter_UintPtrT(this, BinaryOp_WithFeedbackDescriptor::kSlot);
        let mut binop_asm = rt::room!(BinaryOpAssembler);
        BinaryOpAssembler::ctor(&raw mut binop_asm, CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler));
        let _binop_asm = rt::guard(&raw mut binop_asm);
        let result: TNode_Object = {
            rt::large_temp!(t_1, __Cr_function_fn_baa93);
            rt::large_temp!(t_2, __Cr_function_fn_73995);
            __Cr_function_fn_baa93::__Cr_ctor_Lambda_void_Lambda_647_42acb(t_1.p(), internal_Add_LhsIsStringConstant_Internalize_WithFeedbackAssembler_GenerateAdd_LhsIsStringConstant_Internalize_WithFeedbackImpl_Lambda_36_89bdc { context: &raw mut context });
            BinaryOpAssembler::Generate_AddLhsIsStringConstantInternalizeWithFeedback(
                &raw mut binop_asm,
                t_1.live(),
                lhs,
                rhs,
                slot,
                {
                    __Cr_function_fn_73995::__Cr_ctor_Lambda_void_Lambda_647_defc7(t_2.p(), internal_Add_LhsIsStringConstant_Internalize_WithFeedbackAssembler_GenerateAdd_LhsIsStringConstant_Internalize_WithFeedbackImpl_Lambda_36_2473b { feedback_vector: &raw mut feedback_vector });
                    t_2.live()
                },
                update_feedback_mode::kGuaranteedFeedback,
                false,
            )
        };
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base_CodeAssembler, result);
    }
}

impl internal_Add_LhsIsStringConstant_Internalize_WithFeedbackAssembler_GenerateAdd_LhsIsStringConstant_Internalize_WithFeedbackImpl_Lambda_36_2473b {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_FeedbackVector { *(*this).feedback_vector }
}

impl internal_Add_LhsIsStringConstant_Internalize_WithFeedbackAssembler_GenerateAdd_LhsIsStringConstant_Internalize_WithFeedbackImpl_Lambda_36_89bdc {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Context { *(*this).context }
}

impl Add_LhsIsStringConstant_Internalize_WithFeedbackAssembler {
    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: BinaryOp_WithFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_FeedbackVector(
        this: *mut Self,
        index: BinaryOp_WithFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_FeedbackVector {
        CodeAssembler::Parameter_FeedbackVector(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BinaryOp_WithFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: BinaryOp_WithFeedbackDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn Add_LhsIsStringConstant_Internalize_WithFeedback(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(Add_LhsIsStringConstant_Internalize_WithFeedbackAssembler);
        Add_LhsIsStringConstant_Internalize_WithFeedbackAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Add_LhsIsStringConstant_Internalize_WithFeedback".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            37,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut assembler.base,
            builtin::Add_LhsIsStringConstant_Internalize_WithFeedback,
        );
        Add_LhsIsStringConstant_Internalize_WithFeedbackAssembler::GenerateAdd_LhsIsStringConstant_Internalize_WithFeedbackImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Add_RhsIsStringConstant_Internalize_WithFeedbackAssembler_GenerateAdd_RhsIsStringConstant_Internalize_WithFeedbackImpl_Lambda_38_0ffad
{
    pub context: *mut TNode_Context,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Add_RhsIsStringConstant_Internalize_WithFeedbackAssembler_GenerateAdd_RhsIsStringConstant_Internalize_WithFeedbackImpl_Lambda_38_efe3c
{
    pub feedback_vector: *mut TNode_FeedbackVector,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Add_RhsIsStringConstant_Internalize_WithFeedbackAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for Add_RhsIsStringConstant_Internalize_WithFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Add_RhsIsStringConstant_Internalize_WithFeedbackAssembler) {
        Add_RhsIsStringConstant_Internalize_WithFeedbackAssembler::dtor(this)
    }
}

impl Add_RhsIsStringConstant_Internalize_WithFeedbackAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateAdd_RhsIsStringConstant_Internalize_WithFeedbackImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            BinaryOp_WithFeedbackDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7fd27.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            BinaryOp_WithFeedbackDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7fd27.p() }),
        );
        let mut context = Self::Parameter_Context(
            this,
            BinaryOp_WithFeedbackDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7fd27.p() }),
        );
        let mut feedback_vector = Self::Parameter_FeedbackVector(
            this,
            BinaryOp_WithFeedbackDescriptor::kFeedbackVector,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7fd27.p() }),
        );
        let slot = Self::UncheckedParameter_UintPtrT(this, BinaryOp_WithFeedbackDescriptor::kSlot);
        let mut binop_asm = rt::room!(BinaryOpAssembler);
        BinaryOpAssembler::ctor(&raw mut binop_asm, CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler));
        let _binop_asm = rt::guard(&raw mut binop_asm);
        let result: TNode_Object = {
            rt::large_temp!(t_1, __Cr_function_fn_baa93);
            rt::large_temp!(t_2, __Cr_function_fn_73995);
            __Cr_function_fn_baa93::__Cr_ctor_Lambda_void_Lambda_647_2be20(t_1.p(), internal_Add_RhsIsStringConstant_Internalize_WithFeedbackAssembler_GenerateAdd_RhsIsStringConstant_Internalize_WithFeedbackImpl_Lambda_38_0ffad { context: &raw mut context });
            BinaryOpAssembler::Generate_AddRhsIsStringConstantInternalizeWithFeedback(
                &raw mut binop_asm,
                t_1.live(),
                lhs,
                rhs,
                slot,
                {
                    __Cr_function_fn_73995::__Cr_ctor_Lambda_void_Lambda_647_4a9db(t_2.p(), internal_Add_RhsIsStringConstant_Internalize_WithFeedbackAssembler_GenerateAdd_RhsIsStringConstant_Internalize_WithFeedbackImpl_Lambda_38_efe3c { feedback_vector: &raw mut feedback_vector });
                    t_2.live()
                },
                update_feedback_mode::kGuaranteedFeedback,
                false,
            )
        };
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base_CodeAssembler, result);
    }
}

impl internal_Add_RhsIsStringConstant_Internalize_WithFeedbackAssembler_GenerateAdd_RhsIsStringConstant_Internalize_WithFeedbackImpl_Lambda_38_efe3c {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_FeedbackVector { *(*this).feedback_vector }
}

impl internal_Add_RhsIsStringConstant_Internalize_WithFeedbackAssembler_GenerateAdd_RhsIsStringConstant_Internalize_WithFeedbackImpl_Lambda_38_0ffad {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Context { *(*this).context }
}

impl Add_RhsIsStringConstant_Internalize_WithFeedbackAssembler {
    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: BinaryOp_WithFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_FeedbackVector(
        this: *mut Self,
        index: BinaryOp_WithFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_FeedbackVector {
        CodeAssembler::Parameter_FeedbackVector(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BinaryOp_WithFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: BinaryOp_WithFeedbackDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn Add_RhsIsStringConstant_Internalize_WithFeedback(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(Add_RhsIsStringConstant_Internalize_WithFeedbackAssembler);
        Add_RhsIsStringConstant_Internalize_WithFeedbackAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Add_RhsIsStringConstant_Internalize_WithFeedback".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            39,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut assembler.base,
            builtin::Add_RhsIsStringConstant_Internalize_WithFeedback,
        );
        Add_RhsIsStringConstant_Internalize_WithFeedbackAssembler::GenerateAdd_RhsIsStringConstant_Internalize_WithFeedbackImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Add_LhsIsStringConstant_Internalize_BaselineAssembler_GenerateAdd_LhsIsStringConstant_Internalize_BaselineImpl_Lambda_56_ebb7c
{
    pub this_: *mut Add_LhsIsStringConstant_Internalize_BaselineAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Add_LhsIsStringConstant_Internalize_BaselineAssembler_GenerateAdd_LhsIsStringConstant_Internalize_BaselineImpl_Lambda_56_0fae1
{
    pub this_: *mut Add_LhsIsStringConstant_Internalize_BaselineAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Add_LhsIsStringConstant_Internalize_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for Add_LhsIsStringConstant_Internalize_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Add_LhsIsStringConstant_Internalize_BaselineAssembler) {
        Add_LhsIsStringConstant_Internalize_BaselineAssembler::dtor(this)
    }
}

impl Add_LhsIsStringConstant_Internalize_BaselineAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateAdd_LhsIsStringConstant_Internalize_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            BinaryOp_BaselineDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_daee6.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            BinaryOp_BaselineDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_daee6.p() }),
        );
        let slot = Self::UncheckedParameter_UintPtrT(this, BinaryOp_BaselineDescriptor::kSlot);
        let mut binop_asm = rt::room!(BinaryOpAssembler);
        BinaryOpAssembler::ctor(&raw mut binop_asm, CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler));
        let _binop_asm = rt::guard(&raw mut binop_asm);
        let result: TNode_Object = {
            rt::large_temp!(t_1, __Cr_function_fn_baa93);
            rt::large_temp!(t_2, __Cr_function_fn_73995);
            __Cr_function_fn_baa93::__Cr_ctor_Lambda_void_Lambda_647_71af6(t_1.p(), internal_Add_LhsIsStringConstant_Internalize_BaselineAssembler_GenerateAdd_LhsIsStringConstant_Internalize_BaselineImpl_Lambda_56_ebb7c { this_: this });
            BinaryOpAssembler::Generate_AddLhsIsStringConstantInternalizeWithFeedback(
                &raw mut binop_asm,
                t_1.live(),
                lhs,
                rhs,
                slot,
                {
                    __Cr_function_fn_73995::__Cr_ctor_Lambda_void_Lambda_647_cf3f6(t_2.p(), internal_Add_LhsIsStringConstant_Internalize_BaselineAssembler_GenerateAdd_LhsIsStringConstant_Internalize_BaselineImpl_Lambda_56_0fae1 { this_: this });
                    t_2.live()
                },
                update_feedback_mode::kGuaranteedFeedback,
                false,
            )
        };
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base_CodeAssembler, result);
    }
}

impl internal_Add_LhsIsStringConstant_Internalize_BaselineAssembler_GenerateAdd_LhsIsStringConstant_Internalize_BaselineImpl_Lambda_56_ebb7c {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Context { CodeStubAssembler::LoadContextFromBaseline((*this).this_ as *mut CodeStubAssembler) }
}

impl internal_Add_LhsIsStringConstant_Internalize_BaselineAssembler_GenerateAdd_LhsIsStringConstant_Internalize_BaselineImpl_Lambda_56_0fae1 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_FeedbackVector { CodeStubAssembler::LoadFeedbackVectorFromBaseline((*this).this_ as *mut CodeStubAssembler) }
}

impl Add_LhsIsStringConstant_Internalize_BaselineAssembler {
    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BinaryOp_BaselineDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: BinaryOp_BaselineDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn Add_LhsIsStringConstant_Internalize_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(Add_LhsIsStringConstant_Internalize_BaselineAssembler);
        Add_LhsIsStringConstant_Internalize_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Add_LhsIsStringConstant_Internalize_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            57,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut assembler.base,
            builtin::Add_LhsIsStringConstant_Internalize_Baseline,
        );
        Add_LhsIsStringConstant_Internalize_BaselineAssembler::GenerateAdd_LhsIsStringConstant_Internalize_BaselineImpl(
            &raw mut assembler,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Add_RhsIsStringConstant_Internalize_BaselineAssembler_GenerateAdd_RhsIsStringConstant_Internalize_BaselineImpl_Lambda_58_7e750
{
    pub this_: *mut Add_RhsIsStringConstant_Internalize_BaselineAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_Add_RhsIsStringConstant_Internalize_BaselineAssembler_GenerateAdd_RhsIsStringConstant_Internalize_BaselineImpl_Lambda_58_906d0
{
    pub this_: *mut Add_RhsIsStringConstant_Internalize_BaselineAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Add_RhsIsStringConstant_Internalize_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for Add_RhsIsStringConstant_Internalize_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Add_RhsIsStringConstant_Internalize_BaselineAssembler) {
        Add_RhsIsStringConstant_Internalize_BaselineAssembler::dtor(this)
    }
}

impl Add_RhsIsStringConstant_Internalize_BaselineAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateAdd_RhsIsStringConstant_Internalize_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            BinaryOp_BaselineDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5dde9.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            BinaryOp_BaselineDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5dde9.p() }),
        );
        let slot = Self::UncheckedParameter_UintPtrT(this, BinaryOp_BaselineDescriptor::kSlot);
        let mut binop_asm = rt::room!(BinaryOpAssembler);
        BinaryOpAssembler::ctor(&raw mut binop_asm, CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler));
        let _binop_asm = rt::guard(&raw mut binop_asm);
        let result: TNode_Object = {
            rt::large_temp!(t_1, __Cr_function_fn_baa93);
            rt::large_temp!(t_2, __Cr_function_fn_73995);
            __Cr_function_fn_baa93::__Cr_ctor_Lambda_void_Lambda_647_7e241(t_1.p(), internal_Add_RhsIsStringConstant_Internalize_BaselineAssembler_GenerateAdd_RhsIsStringConstant_Internalize_BaselineImpl_Lambda_58_7e750 { this_: this });
            BinaryOpAssembler::Generate_AddRhsIsStringConstantInternalizeWithFeedback(
                &raw mut binop_asm,
                t_1.live(),
                lhs,
                rhs,
                slot,
                {
                    __Cr_function_fn_73995::__Cr_ctor_Lambda_void_Lambda_647_07a50(t_2.p(), internal_Add_RhsIsStringConstant_Internalize_BaselineAssembler_GenerateAdd_RhsIsStringConstant_Internalize_BaselineImpl_Lambda_58_906d0 { this_: this });
                    t_2.live()
                },
                update_feedback_mode::kGuaranteedFeedback,
                false,
            )
        };
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base_CodeAssembler, result);
    }
}

impl internal_Add_RhsIsStringConstant_Internalize_BaselineAssembler_GenerateAdd_RhsIsStringConstant_Internalize_BaselineImpl_Lambda_58_7e750 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Context { CodeStubAssembler::LoadContextFromBaseline((*this).this_ as *mut CodeStubAssembler) }
}

impl internal_Add_RhsIsStringConstant_Internalize_BaselineAssembler_GenerateAdd_RhsIsStringConstant_Internalize_BaselineImpl_Lambda_58_906d0 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_FeedbackVector { CodeStubAssembler::LoadFeedbackVectorFromBaseline((*this).this_ as *mut CodeStubAssembler) }
}

impl Add_RhsIsStringConstant_Internalize_BaselineAssembler {
    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BinaryOp_BaselineDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: BinaryOp_BaselineDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn Add_RhsIsStringConstant_Internalize_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(Add_RhsIsStringConstant_Internalize_BaselineAssembler);
        Add_RhsIsStringConstant_Internalize_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Add_RhsIsStringConstant_Internalize_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            59,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut assembler.base,
            builtin::Add_RhsIsStringConstant_Internalize_Baseline,
        );
        Add_RhsIsStringConstant_Internalize_BaselineAssembler::GenerateAdd_RhsIsStringConstant_Internalize_BaselineImpl(
            &raw mut assembler,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Add_WithFeedbackAssembler_GenerateAdd_WithFeedbackImpl_Lambda {
    pub context: *mut TNode_Context,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Add_WithFeedbackAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for Add_WithFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Add_WithFeedbackAssembler) { Add_WithFeedbackAssembler::dtor(this) }
}

impl Add_WithFeedbackAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateAdd_WithFeedbackImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_45b7a.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_45b7a.p() }),
        );
        let mut context = Self::Parameter_Context(
            this,
            BinaryOp_WithEmbeddedFeedbackDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_45b7a.p() }),
        );
        let bytecode_array = Self::Parameter_BytecodeArray(
            this,
            BinaryOp_WithEmbeddedFeedbackDescriptor::kBytecodeArray,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_45b7a.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_IntPtrT(this, BinaryOp_WithEmbeddedFeedbackDescriptor::kFeedbackOffset);
        let mut binop_asm = rt::room!(BinaryOpAssembler);
        BinaryOpAssembler::ctor(&raw mut binop_asm, CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler));
        let _binop_asm = rt::guard(&raw mut binop_asm);
        let result: TNode_Object = {
            rt::large_temp!(t_1, __Cr_function_fn_baa93);
            rt::large_temp!(t_2, __Cr_function_fn_964f8);
            __Cr_function_fn_baa93::__Cr_ctor_Lambda_void_Lambda_647_59061(
                t_1.p(),
                Add_WithFeedbackAssembler_GenerateAdd_WithFeedbackImpl_Lambda { context: &raw mut context },
            );
            BinaryOpAssembler::Generate_AddWithFeedback(
                &raw mut binop_asm,
                t_1.live(),
                lhs,
                rhs,
                {
                    BinaryOpAssembler::MakeEmbeddedFeedbackUpdater(
                        t_2.p(),
                        &raw mut binop_asm,
                        bytecode_array,
                        feedback_offset,
                    );
                    t_2.live()
                },
                false,
            )
        };
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base_CodeAssembler, result);
    }
}

impl Add_WithFeedbackAssembler_GenerateAdd_WithFeedbackImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Context { *(*this).context }
}

impl Add_WithFeedbackAssembler {
    #[inline]
    pub unsafe fn Parameter_BytecodeArray(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_BytecodeArray {
        CodeAssembler::Parameter_BytecodeArray(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_IntPtrT(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackDescriptor_ParameterIndices,
    ) -> TNode_IntPtrT {
        CodeAssembler::UncheckedParameter_IntPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn Add_WithFeedback(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(Add_WithFeedbackAssembler);
        Add_WithFeedbackAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Add_WithFeedback".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            82,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::Add_WithFeedback);
        Add_WithFeedbackAssembler::GenerateAdd_WithFeedbackImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Subtract_WithFeedbackAssembler_GenerateSubtract_WithFeedbackImpl_Lambda {
    pub context: *mut TNode_Context,
}

impl Generate {
    pub unsafe fn Subtract_WithFeedback(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(Subtract_WithFeedbackAssembler);
        Subtract_WithFeedbackAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Subtract_WithFeedback".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            84,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::Subtract_WithFeedback);
        Subtract_WithFeedbackAssembler::GenerateSubtract_WithFeedbackImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Subtract_WithFeedbackAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for Subtract_WithFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Subtract_WithFeedbackAssembler) { Subtract_WithFeedbackAssembler::dtor(this) }
}

impl Subtract_WithFeedbackAssembler {
    pub unsafe fn GenerateSubtract_WithFeedbackImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_66fd5.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_66fd5.p() }),
        );
        let mut context = Self::Parameter_Context(
            this,
            BinaryOp_WithEmbeddedFeedbackDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_66fd5.p() }),
        );
        let bytecode_array = Self::Parameter_BytecodeArray(
            this,
            BinaryOp_WithEmbeddedFeedbackDescriptor::kBytecodeArray,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_66fd5.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_IntPtrT(this, BinaryOp_WithEmbeddedFeedbackDescriptor::kFeedbackOffset);
        let mut binop_asm = rt::room!(BinaryOpAssembler);
        BinaryOpAssembler::ctor(&raw mut binop_asm, CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler));
        let _binop_asm = rt::guard(&raw mut binop_asm);
        let result: TNode_Object = {
            rt::large_temp!(t_1, __Cr_function_fn_baa93);
            rt::large_temp!(t_2, __Cr_function_fn_964f8);
            __Cr_function_fn_baa93::__Cr_ctor_Lambda_void_Lambda_647_a67ee(
                t_1.p(),
                Subtract_WithFeedbackAssembler_GenerateSubtract_WithFeedbackImpl_Lambda { context: &raw mut context },
            );
            BinaryOpAssembler::Generate_SubtractWithFeedback(
                &raw mut binop_asm,
                t_1.live(),
                lhs,
                rhs,
                {
                    BinaryOpAssembler::MakeEmbeddedFeedbackUpdater(
                        t_2.p(),
                        &raw mut binop_asm,
                        bytecode_array,
                        feedback_offset,
                    );
                    t_2.live()
                },
                false,
            )
        };
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base_CodeAssembler, result);
    }
}

impl Subtract_WithFeedbackAssembler_GenerateSubtract_WithFeedbackImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Context { *(*this).context }
}

impl Subtract_WithFeedbackAssembler {
    #[inline]
    pub unsafe fn Parameter_BytecodeArray(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_BytecodeArray {
        CodeAssembler::Parameter_BytecodeArray(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn UncheckedParameter_IntPtrT(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackDescriptor_ParameterIndices,
    ) -> TNode_IntPtrT {
        CodeAssembler::UncheckedParameter_IntPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Multiply_WithFeedbackAssembler_GenerateMultiply_WithFeedbackImpl_Lambda {
    pub context: *mut TNode_Context,
}

impl Generate {
    pub unsafe fn Multiply_WithFeedback(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(Multiply_WithFeedbackAssembler);
        Multiply_WithFeedbackAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Multiply_WithFeedback".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            85,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::Multiply_WithFeedback);
        Multiply_WithFeedbackAssembler::GenerateMultiply_WithFeedbackImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Multiply_WithFeedbackAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for Multiply_WithFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Multiply_WithFeedbackAssembler) { Multiply_WithFeedbackAssembler::dtor(this) }
}

impl Multiply_WithFeedbackAssembler {
    pub unsafe fn GenerateMultiply_WithFeedbackImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_76d83.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_76d83.p() }),
        );
        let mut context = Self::Parameter_Context(
            this,
            BinaryOp_WithEmbeddedFeedbackDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_76d83.p() }),
        );
        let bytecode_array = Self::Parameter_BytecodeArray(
            this,
            BinaryOp_WithEmbeddedFeedbackDescriptor::kBytecodeArray,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_76d83.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_IntPtrT(this, BinaryOp_WithEmbeddedFeedbackDescriptor::kFeedbackOffset);
        let mut binop_asm = rt::room!(BinaryOpAssembler);
        BinaryOpAssembler::ctor(&raw mut binop_asm, CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler));
        let _binop_asm = rt::guard(&raw mut binop_asm);
        let result: TNode_Object = {
            rt::large_temp!(t_1, __Cr_function_fn_baa93);
            rt::large_temp!(t_2, __Cr_function_fn_964f8);
            __Cr_function_fn_baa93::__Cr_ctor_Lambda_void_Lambda_647_9a189(
                t_1.p(),
                Multiply_WithFeedbackAssembler_GenerateMultiply_WithFeedbackImpl_Lambda { context: &raw mut context },
            );
            BinaryOpAssembler::Generate_MultiplyWithFeedback(
                &raw mut binop_asm,
                t_1.live(),
                lhs,
                rhs,
                {
                    BinaryOpAssembler::MakeEmbeddedFeedbackUpdater(
                        t_2.p(),
                        &raw mut binop_asm,
                        bytecode_array,
                        feedback_offset,
                    );
                    t_2.live()
                },
                false,
            )
        };
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base_CodeAssembler, result);
    }
}

impl Multiply_WithFeedbackAssembler_GenerateMultiply_WithFeedbackImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Context { *(*this).context }
}

impl Multiply_WithFeedbackAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_BytecodeArray(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_BytecodeArray {
        CodeAssembler::Parameter_BytecodeArray(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_IntPtrT(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackDescriptor_ParameterIndices,
    ) -> TNode_IntPtrT {
        CodeAssembler::UncheckedParameter_IntPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Divide_WithFeedbackAssembler_GenerateDivide_WithFeedbackImpl_Lambda {
    pub context: *mut TNode_Context,
}

impl Generate {
    pub unsafe fn Divide_WithFeedback(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(Divide_WithFeedbackAssembler);
        Divide_WithFeedbackAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Divide_WithFeedback".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            86,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::Divide_WithFeedback);
        Divide_WithFeedbackAssembler::GenerateDivide_WithFeedbackImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Divide_WithFeedbackAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for Divide_WithFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Divide_WithFeedbackAssembler) { Divide_WithFeedbackAssembler::dtor(this) }
}

impl Divide_WithFeedbackAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateDivide_WithFeedbackImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b022c.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b022c.p() }),
        );
        let mut context = Self::Parameter_Context(
            this,
            BinaryOp_WithEmbeddedFeedbackDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b022c.p() }),
        );
        let bytecode_array = Self::Parameter_BytecodeArray(
            this,
            BinaryOp_WithEmbeddedFeedbackDescriptor::kBytecodeArray,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b022c.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_IntPtrT(this, BinaryOp_WithEmbeddedFeedbackDescriptor::kFeedbackOffset);
        let mut binop_asm = rt::room!(BinaryOpAssembler);
        BinaryOpAssembler::ctor(&raw mut binop_asm, CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler));
        let _binop_asm = rt::guard(&raw mut binop_asm);
        let result: TNode_Object = {
            rt::large_temp!(t_1, __Cr_function_fn_baa93);
            rt::large_temp!(t_2, __Cr_function_fn_964f8);
            __Cr_function_fn_baa93::__Cr_ctor_Lambda_void_Lambda_647_feb90(
                t_1.p(),
                Divide_WithFeedbackAssembler_GenerateDivide_WithFeedbackImpl_Lambda { context: &raw mut context },
            );
            BinaryOpAssembler::Generate_DivideWithFeedback(
                &raw mut binop_asm,
                t_1.live(),
                lhs,
                rhs,
                {
                    BinaryOpAssembler::MakeEmbeddedFeedbackUpdater(
                        t_2.p(),
                        &raw mut binop_asm,
                        bytecode_array,
                        feedback_offset,
                    );
                    t_2.live()
                },
                false,
            )
        };
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base_CodeAssembler, result);
    }
}

impl Divide_WithFeedbackAssembler_GenerateDivide_WithFeedbackImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Context { *(*this).context }
}

impl Divide_WithFeedbackAssembler {
    #[inline]
    pub unsafe fn Parameter_BytecodeArray(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_BytecodeArray {
        CodeAssembler::Parameter_BytecodeArray(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_IntPtrT(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackDescriptor_ParameterIndices,
    ) -> TNode_IntPtrT {
        CodeAssembler::UncheckedParameter_IntPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Modulus_WithFeedbackAssembler_GenerateModulus_WithFeedbackImpl_Lambda {
    pub context: *mut TNode_Context,
}

impl Generate {
    pub unsafe fn Modulus_WithFeedback(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(Modulus_WithFeedbackAssembler);
        Modulus_WithFeedbackAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Modulus_WithFeedback".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            87,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::Modulus_WithFeedback);
        Modulus_WithFeedbackAssembler::GenerateModulus_WithFeedbackImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Modulus_WithFeedbackAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for Modulus_WithFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Modulus_WithFeedbackAssembler) { Modulus_WithFeedbackAssembler::dtor(this) }
}

impl Modulus_WithFeedbackAssembler {
    pub unsafe fn GenerateModulus_WithFeedbackImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5ffa6.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5ffa6.p() }),
        );
        let mut context = Self::Parameter_Context(
            this,
            BinaryOp_WithEmbeddedFeedbackDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5ffa6.p() }),
        );
        let bytecode_array = Self::Parameter_BytecodeArray(
            this,
            BinaryOp_WithEmbeddedFeedbackDescriptor::kBytecodeArray,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5ffa6.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_IntPtrT(this, BinaryOp_WithEmbeddedFeedbackDescriptor::kFeedbackOffset);
        let mut binop_asm = rt::room!(BinaryOpAssembler);
        BinaryOpAssembler::ctor(&raw mut binop_asm, CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler));
        let _binop_asm = rt::guard(&raw mut binop_asm);
        let result: TNode_Object = {
            rt::large_temp!(t_1, __Cr_function_fn_baa93);
            rt::large_temp!(t_2, __Cr_function_fn_964f8);
            __Cr_function_fn_baa93::__Cr_ctor_Lambda_void_Lambda_647_30a24(
                t_1.p(),
                Modulus_WithFeedbackAssembler_GenerateModulus_WithFeedbackImpl_Lambda { context: &raw mut context },
            );
            BinaryOpAssembler::Generate_ModulusWithFeedback(
                &raw mut binop_asm,
                t_1.live(),
                lhs,
                rhs,
                {
                    BinaryOpAssembler::MakeEmbeddedFeedbackUpdater(
                        t_2.p(),
                        &raw mut binop_asm,
                        bytecode_array,
                        feedback_offset,
                    );
                    t_2.live()
                },
                false,
            )
        };
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base_CodeAssembler, result);
    }
}

impl Modulus_WithFeedbackAssembler_GenerateModulus_WithFeedbackImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Context { *(*this).context }
}

impl Modulus_WithFeedbackAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_BytecodeArray(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_BytecodeArray {
        CodeAssembler::Parameter_BytecodeArray(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_IntPtrT(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackDescriptor_ParameterIndices,
    ) -> TNode_IntPtrT {
        CodeAssembler::UncheckedParameter_IntPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Exponentiate_WithFeedbackAssembler_GenerateExponentiate_WithFeedbackImpl_Lambda {
    pub context: *mut TNode_Context,
}

impl Generate {
    pub unsafe fn Exponentiate_WithFeedback(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(Exponentiate_WithFeedbackAssembler);
        Exponentiate_WithFeedbackAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Exponentiate_WithFeedback".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            88,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::Exponentiate_WithFeedback);
        Exponentiate_WithFeedbackAssembler::GenerateExponentiate_WithFeedbackImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Exponentiate_WithFeedbackAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for Exponentiate_WithFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Exponentiate_WithFeedbackAssembler) { Exponentiate_WithFeedbackAssembler::dtor(this) }
}

impl Exponentiate_WithFeedbackAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateExponentiate_WithFeedbackImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_58427.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_58427.p() }),
        );
        let mut context = Self::Parameter_Context(
            this,
            BinaryOp_WithEmbeddedFeedbackDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_58427.p() }),
        );
        let bytecode_array = Self::Parameter_BytecodeArray(
            this,
            BinaryOp_WithEmbeddedFeedbackDescriptor::kBytecodeArray,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_58427.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_IntPtrT(this, BinaryOp_WithEmbeddedFeedbackDescriptor::kFeedbackOffset);
        let mut binop_asm = rt::room!(BinaryOpAssembler);
        BinaryOpAssembler::ctor(&raw mut binop_asm, CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler));
        let _binop_asm = rt::guard(&raw mut binop_asm);
        let result: TNode_Object = {
            rt::large_temp!(t_1, __Cr_function_fn_baa93);
            rt::large_temp!(t_2, __Cr_function_fn_964f8);
            __Cr_function_fn_baa93::__Cr_ctor_Lambda_void_Lambda_647_4f5eb(
                t_1.p(),
                Exponentiate_WithFeedbackAssembler_GenerateExponentiate_WithFeedbackImpl_Lambda {
                    context: &raw mut context,
                },
            );
            BinaryOpAssembler::Generate_ExponentiateWithFeedback(
                &raw mut binop_asm,
                t_1.live(),
                lhs,
                rhs,
                {
                    BinaryOpAssembler::MakeEmbeddedFeedbackUpdater(
                        t_2.p(),
                        &raw mut binop_asm,
                        bytecode_array,
                        feedback_offset,
                    );
                    t_2.live()
                },
                false,
            )
        };
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base_CodeAssembler, result);
    }
}

impl Exponentiate_WithFeedbackAssembler_GenerateExponentiate_WithFeedbackImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Context { *(*this).context }
}

impl Exponentiate_WithFeedbackAssembler {
    #[inline]
    pub unsafe fn Parameter_BytecodeArray(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_BytecodeArray {
        CodeAssembler::Parameter_BytecodeArray(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_IntPtrT(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackDescriptor_ParameterIndices,
    ) -> TNode_IntPtrT {
        CodeAssembler::UncheckedParameter_IntPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseOr_WithFeedbackAssembler_GenerateBitwiseOr_WithFeedbackImpl_Lambda {
    pub context: *mut TNode_Context,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseOr_WithFeedbackAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for BitwiseOr_WithFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseOr_WithFeedbackAssembler) { BitwiseOr_WithFeedbackAssembler::dtor(this) }
}

impl BitwiseOr_WithFeedbackAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateBitwiseOr_WithFeedbackImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e4467.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e4467.p() }),
        );
        let mut context = Self::Parameter_Context(
            this,
            BinaryOp_WithEmbeddedFeedbackDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e4467.p() }),
        );
        let bytecode_array = Self::Parameter_BytecodeArray(
            this,
            BinaryOp_WithEmbeddedFeedbackDescriptor::kBytecodeArray,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e4467.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_IntPtrT(this, BinaryOp_WithEmbeddedFeedbackDescriptor::kFeedbackOffset);
        let mut binop_asm = rt::room!(BinaryOpAssembler);
        BinaryOpAssembler::ctor(&raw mut binop_asm, CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler));
        let _binop_asm = rt::guard(&raw mut binop_asm);
        let result: TNode_Object = {
            rt::large_temp!(t_1, __Cr_function_fn_baa93);
            rt::large_temp!(t_2, __Cr_function_fn_964f8);
            __Cr_function_fn_baa93::__Cr_ctor_Lambda_void_Lambda_647_bdd09(
                t_1.p(),
                BitwiseOr_WithFeedbackAssembler_GenerateBitwiseOr_WithFeedbackImpl_Lambda { context: &raw mut context },
            );
            BinaryOpAssembler::Generate_BitwiseOrWithFeedback(
                &raw mut binop_asm,
                t_1.live(),
                lhs,
                rhs,
                {
                    BinaryOpAssembler::MakeEmbeddedFeedbackUpdater(
                        t_2.p(),
                        &raw mut binop_asm,
                        bytecode_array,
                        feedback_offset,
                    );
                    t_2.live()
                },
                false,
            )
        };
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base_CodeAssembler, result);
    }
}

impl BitwiseOr_WithFeedbackAssembler_GenerateBitwiseOr_WithFeedbackImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Context { *(*this).context }
}

impl BitwiseOr_WithFeedbackAssembler {
    #[inline]
    pub unsafe fn Parameter_BytecodeArray(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_BytecodeArray {
        CodeAssembler::Parameter_BytecodeArray(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_IntPtrT(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackDescriptor_ParameterIndices,
    ) -> TNode_IntPtrT {
        CodeAssembler::UncheckedParameter_IntPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn BitwiseOr_WithFeedback(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(BitwiseOr_WithFeedbackAssembler);
        BitwiseOr_WithFeedbackAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"BitwiseOr_WithFeedback".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            89,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::BitwiseOr_WithFeedback);
        BitwiseOr_WithFeedbackAssembler::GenerateBitwiseOr_WithFeedbackImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseXor_WithFeedbackAssembler_GenerateBitwiseXor_WithFeedbackImpl_Lambda {
    pub context: *mut TNode_Context,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseXor_WithFeedbackAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for BitwiseXor_WithFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseXor_WithFeedbackAssembler) { BitwiseXor_WithFeedbackAssembler::dtor(this) }
}

impl BitwiseXor_WithFeedbackAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateBitwiseXor_WithFeedbackImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e29d5.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e29d5.p() }),
        );
        let mut context = Self::Parameter_Context(
            this,
            BinaryOp_WithEmbeddedFeedbackDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e29d5.p() }),
        );
        let bytecode_array = Self::Parameter_BytecodeArray(
            this,
            BinaryOp_WithEmbeddedFeedbackDescriptor::kBytecodeArray,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e29d5.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_IntPtrT(this, BinaryOp_WithEmbeddedFeedbackDescriptor::kFeedbackOffset);
        let mut binop_asm = rt::room!(BinaryOpAssembler);
        BinaryOpAssembler::ctor(&raw mut binop_asm, CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler));
        let _binop_asm = rt::guard(&raw mut binop_asm);
        let result: TNode_Object = {
            rt::large_temp!(t_1, __Cr_function_fn_baa93);
            rt::large_temp!(t_2, __Cr_function_fn_964f8);
            __Cr_function_fn_baa93::__Cr_ctor_Lambda_void_Lambda_647_a7b20(
                t_1.p(),
                BitwiseXor_WithFeedbackAssembler_GenerateBitwiseXor_WithFeedbackImpl_Lambda {
                    context: &raw mut context,
                },
            );
            BinaryOpAssembler::Generate_BitwiseXorWithFeedback(
                &raw mut binop_asm,
                t_1.live(),
                lhs,
                rhs,
                {
                    BinaryOpAssembler::MakeEmbeddedFeedbackUpdater(
                        t_2.p(),
                        &raw mut binop_asm,
                        bytecode_array,
                        feedback_offset,
                    );
                    t_2.live()
                },
                false,
            )
        };
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base_CodeAssembler, result);
    }
}

impl BitwiseXor_WithFeedbackAssembler_GenerateBitwiseXor_WithFeedbackImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Context { *(*this).context }
}

impl BitwiseXor_WithFeedbackAssembler {
    #[inline]
    pub unsafe fn Parameter_BytecodeArray(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_BytecodeArray {
        CodeAssembler::Parameter_BytecodeArray(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_IntPtrT(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackDescriptor_ParameterIndices,
    ) -> TNode_IntPtrT {
        CodeAssembler::UncheckedParameter_IntPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn BitwiseXor_WithFeedback(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(BitwiseXor_WithFeedbackAssembler);
        BitwiseXor_WithFeedbackAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"BitwiseXor_WithFeedback".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            90,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::BitwiseXor_WithFeedback);
        BitwiseXor_WithFeedbackAssembler::GenerateBitwiseXor_WithFeedbackImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseAnd_WithFeedbackAssembler_GenerateBitwiseAnd_WithFeedbackImpl_Lambda {
    pub context: *mut TNode_Context,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseAnd_WithFeedbackAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for BitwiseAnd_WithFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseAnd_WithFeedbackAssembler) { BitwiseAnd_WithFeedbackAssembler::dtor(this) }
}

impl BitwiseAnd_WithFeedbackAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateBitwiseAnd_WithFeedbackImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5dc5e.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5dc5e.p() }),
        );
        let mut context = Self::Parameter_Context(
            this,
            BinaryOp_WithEmbeddedFeedbackDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5dc5e.p() }),
        );
        let bytecode_array = Self::Parameter_BytecodeArray(
            this,
            BinaryOp_WithEmbeddedFeedbackDescriptor::kBytecodeArray,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5dc5e.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_IntPtrT(this, BinaryOp_WithEmbeddedFeedbackDescriptor::kFeedbackOffset);
        let mut binop_asm = rt::room!(BinaryOpAssembler);
        BinaryOpAssembler::ctor(&raw mut binop_asm, CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler));
        let _binop_asm = rt::guard(&raw mut binop_asm);
        let result: TNode_Object = {
            rt::large_temp!(t_1, __Cr_function_fn_baa93);
            rt::large_temp!(t_2, __Cr_function_fn_964f8);
            __Cr_function_fn_baa93::__Cr_ctor_Lambda_void_Lambda_647_f06c7(
                t_1.p(),
                BitwiseAnd_WithFeedbackAssembler_GenerateBitwiseAnd_WithFeedbackImpl_Lambda {
                    context: &raw mut context,
                },
            );
            BinaryOpAssembler::Generate_BitwiseAndWithFeedback(
                &raw mut binop_asm,
                t_1.live(),
                lhs,
                rhs,
                {
                    BinaryOpAssembler::MakeEmbeddedFeedbackUpdater(
                        t_2.p(),
                        &raw mut binop_asm,
                        bytecode_array,
                        feedback_offset,
                    );
                    t_2.live()
                },
                false,
            )
        };
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base_CodeAssembler, result);
    }
}

impl BitwiseAnd_WithFeedbackAssembler_GenerateBitwiseAnd_WithFeedbackImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Context { *(*this).context }
}

impl BitwiseAnd_WithFeedbackAssembler {
    #[inline]
    pub unsafe fn Parameter_BytecodeArray(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_BytecodeArray {
        CodeAssembler::Parameter_BytecodeArray(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_IntPtrT(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackDescriptor_ParameterIndices,
    ) -> TNode_IntPtrT {
        CodeAssembler::UncheckedParameter_IntPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn BitwiseAnd_WithFeedback(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(BitwiseAnd_WithFeedbackAssembler);
        BitwiseAnd_WithFeedbackAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"BitwiseAnd_WithFeedback".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            91,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::BitwiseAnd_WithFeedback);
        BitwiseAnd_WithFeedbackAssembler::GenerateBitwiseAnd_WithFeedbackImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShiftLeft_WithFeedbackAssembler_GenerateShiftLeft_WithFeedbackImpl_Lambda {
    pub context: *mut TNode_Context,
}

impl Generate {
    pub unsafe fn ShiftLeft_WithFeedback(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(ShiftLeft_WithFeedbackAssembler);
        ShiftLeft_WithFeedbackAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ShiftLeft_WithFeedback".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            92,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::ShiftLeft_WithFeedback);
        ShiftLeft_WithFeedbackAssembler::GenerateShiftLeft_WithFeedbackImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShiftLeft_WithFeedbackAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for ShiftLeft_WithFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShiftLeft_WithFeedbackAssembler) { ShiftLeft_WithFeedbackAssembler::dtor(this) }
}

impl ShiftLeft_WithFeedbackAssembler {
    pub unsafe fn GenerateShiftLeft_WithFeedbackImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_91a3a.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_91a3a.p() }),
        );
        let mut context = Self::Parameter_Context(
            this,
            BinaryOp_WithEmbeddedFeedbackDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_91a3a.p() }),
        );
        let bytecode_array = Self::Parameter_BytecodeArray(
            this,
            BinaryOp_WithEmbeddedFeedbackDescriptor::kBytecodeArray,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_91a3a.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_IntPtrT(this, BinaryOp_WithEmbeddedFeedbackDescriptor::kFeedbackOffset);
        let mut binop_asm = rt::room!(BinaryOpAssembler);
        BinaryOpAssembler::ctor(&raw mut binop_asm, CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler));
        let _binop_asm = rt::guard(&raw mut binop_asm);
        let result: TNode_Object = {
            rt::large_temp!(t_1, __Cr_function_fn_baa93);
            rt::large_temp!(t_2, __Cr_function_fn_964f8);
            __Cr_function_fn_baa93::__Cr_ctor_Lambda_void_Lambda_647_c6a00(
                t_1.p(),
                ShiftLeft_WithFeedbackAssembler_GenerateShiftLeft_WithFeedbackImpl_Lambda { context: &raw mut context },
            );
            BinaryOpAssembler::Generate_ShiftLeftWithFeedback(
                &raw mut binop_asm,
                t_1.live(),
                lhs,
                rhs,
                {
                    BinaryOpAssembler::MakeEmbeddedFeedbackUpdater(
                        t_2.p(),
                        &raw mut binop_asm,
                        bytecode_array,
                        feedback_offset,
                    );
                    t_2.live()
                },
                false,
            )
        };
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base_CodeAssembler, result);
    }
}

impl ShiftLeft_WithFeedbackAssembler_GenerateShiftLeft_WithFeedbackImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Context { *(*this).context }
}

impl ShiftLeft_WithFeedbackAssembler {
    #[inline]
    pub unsafe fn Parameter_BytecodeArray(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_BytecodeArray {
        CodeAssembler::Parameter_BytecodeArray(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn UncheckedParameter_IntPtrT(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackDescriptor_ParameterIndices,
    ) -> TNode_IntPtrT {
        CodeAssembler::UncheckedParameter_IntPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShiftRight_WithFeedbackAssembler_GenerateShiftRight_WithFeedbackImpl_Lambda {
    pub context: *mut TNode_Context,
}

impl Generate {
    pub unsafe fn ShiftRight_WithFeedback(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(ShiftRight_WithFeedbackAssembler);
        ShiftRight_WithFeedbackAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ShiftRight_WithFeedback".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            93,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::ShiftRight_WithFeedback);
        ShiftRight_WithFeedbackAssembler::GenerateShiftRight_WithFeedbackImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShiftRight_WithFeedbackAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for ShiftRight_WithFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShiftRight_WithFeedbackAssembler) { ShiftRight_WithFeedbackAssembler::dtor(this) }
}

impl ShiftRight_WithFeedbackAssembler {
    pub unsafe fn GenerateShiftRight_WithFeedbackImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1ef5f.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1ef5f.p() }),
        );
        let mut context = Self::Parameter_Context(
            this,
            BinaryOp_WithEmbeddedFeedbackDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1ef5f.p() }),
        );
        let bytecode_array = Self::Parameter_BytecodeArray(
            this,
            BinaryOp_WithEmbeddedFeedbackDescriptor::kBytecodeArray,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1ef5f.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_IntPtrT(this, BinaryOp_WithEmbeddedFeedbackDescriptor::kFeedbackOffset);
        let mut binop_asm = rt::room!(BinaryOpAssembler);
        BinaryOpAssembler::ctor(&raw mut binop_asm, CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler));
        let _binop_asm = rt::guard(&raw mut binop_asm);
        let result: TNode_Object = {
            rt::large_temp!(t_1, __Cr_function_fn_baa93);
            rt::large_temp!(t_2, __Cr_function_fn_964f8);
            __Cr_function_fn_baa93::__Cr_ctor_Lambda_void_Lambda_647_326da(
                t_1.p(),
                ShiftRight_WithFeedbackAssembler_GenerateShiftRight_WithFeedbackImpl_Lambda {
                    context: &raw mut context,
                },
            );
            BinaryOpAssembler::Generate_ShiftRightWithFeedback(
                &raw mut binop_asm,
                t_1.live(),
                lhs,
                rhs,
                {
                    BinaryOpAssembler::MakeEmbeddedFeedbackUpdater(
                        t_2.p(),
                        &raw mut binop_asm,
                        bytecode_array,
                        feedback_offset,
                    );
                    t_2.live()
                },
                false,
            )
        };
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base_CodeAssembler, result);
    }
}

impl ShiftRight_WithFeedbackAssembler_GenerateShiftRight_WithFeedbackImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Context { *(*this).context }
}

impl ShiftRight_WithFeedbackAssembler {
    #[inline]
    pub unsafe fn Parameter_BytecodeArray(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_BytecodeArray {
        CodeAssembler::Parameter_BytecodeArray(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn UncheckedParameter_IntPtrT(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackDescriptor_ParameterIndices,
    ) -> TNode_IntPtrT {
        CodeAssembler::UncheckedParameter_IntPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShiftRightLogical_WithFeedbackAssembler_GenerateShiftRightLogical_WithFeedbackImpl_Lambda {
    pub context: *mut TNode_Context,
}

impl Generate {
    pub unsafe fn ShiftRightLogical_WithFeedback(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(ShiftRightLogical_WithFeedbackAssembler);
        ShiftRightLogical_WithFeedbackAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ShiftRightLogical_WithFeedback".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            95,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::ShiftRightLogical_WithFeedback);
        ShiftRightLogical_WithFeedbackAssembler::GenerateShiftRightLogical_WithFeedbackImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShiftRightLogical_WithFeedbackAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for ShiftRightLogical_WithFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShiftRightLogical_WithFeedbackAssembler) {
        ShiftRightLogical_WithFeedbackAssembler::dtor(this)
    }
}

impl ShiftRightLogical_WithFeedbackAssembler {
    pub unsafe fn GenerateShiftRightLogical_WithFeedbackImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b1dac.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b1dac.p() }),
        );
        let mut context = Self::Parameter_Context(
            this,
            BinaryOp_WithEmbeddedFeedbackDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b1dac.p() }),
        );
        let bytecode_array = Self::Parameter_BytecodeArray(
            this,
            BinaryOp_WithEmbeddedFeedbackDescriptor::kBytecodeArray,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b1dac.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_IntPtrT(this, BinaryOp_WithEmbeddedFeedbackDescriptor::kFeedbackOffset);
        let mut binop_asm = rt::room!(BinaryOpAssembler);
        BinaryOpAssembler::ctor(&raw mut binop_asm, CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler));
        let _binop_asm = rt::guard(&raw mut binop_asm);
        let result: TNode_Object = {
            rt::large_temp!(t_1, __Cr_function_fn_baa93);
            rt::large_temp!(t_2, __Cr_function_fn_964f8);
            __Cr_function_fn_baa93::__Cr_ctor_Lambda_void_Lambda_647_01171(
                t_1.p(),
                ShiftRightLogical_WithFeedbackAssembler_GenerateShiftRightLogical_WithFeedbackImpl_Lambda {
                    context: &raw mut context,
                },
            );
            BinaryOpAssembler::Generate_ShiftRightLogicalWithFeedback(
                &raw mut binop_asm,
                t_1.live(),
                lhs,
                rhs,
                {
                    BinaryOpAssembler::MakeEmbeddedFeedbackUpdater(
                        t_2.p(),
                        &raw mut binop_asm,
                        bytecode_array,
                        feedback_offset,
                    );
                    t_2.live()
                },
                false,
            )
        };
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base_CodeAssembler, result);
    }
}

impl ShiftRightLogical_WithFeedbackAssembler_GenerateShiftRightLogical_WithFeedbackImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Context { *(*this).context }
}

impl ShiftRightLogical_WithFeedbackAssembler {
    #[inline]
    pub unsafe fn Parameter_BytecodeArray(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_BytecodeArray {
        CodeAssembler::Parameter_BytecodeArray(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn UncheckedParameter_IntPtrT(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackDescriptor_ParameterIndices,
    ) -> TNode_IntPtrT {
        CodeAssembler::UncheckedParameter_IntPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Add_Generic_BaselineAssembler_GenerateAdd_Generic_BaselineImpl_Lambda {
    pub this_: *mut Add_Generic_BaselineAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Add_Generic_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for Add_Generic_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Add_Generic_BaselineAssembler) { Add_Generic_BaselineAssembler::dtor(this) }
}

impl Add_Generic_BaselineAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateAdd_Generic_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_575d6.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_575d6.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_IntPtrT(this, BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        let mut binop_asm = rt::room!(BinaryOpAssembler);
        BinaryOpAssembler::ctor(&raw mut binop_asm, CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler));
        let _binop_asm = rt::guard(&raw mut binop_asm);
        let result: TNode_Object = {
            rt::large_temp!(t_1, __Cr_function_fn_baa93);
            rt::large_temp!(t_2, __Cr_function_fn_964f8);
            __Cr_function_fn_baa93::__Cr_ctor_Lambda_void_Lambda_647_29d7f(
                t_1.p(),
                Add_Generic_BaselineAssembler_GenerateAdd_Generic_BaselineImpl_Lambda { this_: this },
            );
            BinaryOpAssembler::Generate_AddWithFeedback(
                &raw mut binop_asm,
                t_1.live(),
                lhs,
                rhs,
                {
                    BinaryOpAssembler::MakeEmbeddedFeedbackUpdater(
                        t_2.p(),
                        &raw mut binop_asm,
                        CodeStubAssembler::LoadBytecodeArrayFromBaseline(this as *mut CodeStubAssembler),
                        feedback_offset,
                    );
                    t_2.live()
                },
                false,
            )
        };
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base_CodeAssembler, result);
    }
}

impl Add_Generic_BaselineAssembler_GenerateAdd_Generic_BaselineImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Context {
        CodeStubAssembler::LoadContextFromBaseline((*this).this_ as *mut CodeStubAssembler)
    }
}

impl Add_Generic_BaselineAssembler {
    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_IntPtrT(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_IntPtrT {
        CodeAssembler::UncheckedParameter_IntPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn Add_Generic_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(Add_Generic_BaselineAssembler);
        Add_Generic_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Add_Generic_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            114,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::Add_Generic_Baseline);
        Add_Generic_BaselineAssembler::GenerateAdd_Generic_BaselineImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Subtract_Generic_BaselineAssembler_GenerateSubtract_Generic_BaselineImpl_Lambda {
    pub this_: *mut Subtract_Generic_BaselineAssembler,
}

impl Generate {
    pub unsafe fn Subtract_Generic_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(Subtract_Generic_BaselineAssembler);
        Subtract_Generic_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Subtract_Generic_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            115,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::Subtract_Generic_Baseline);
        Subtract_Generic_BaselineAssembler::GenerateSubtract_Generic_BaselineImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Subtract_Generic_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for Subtract_Generic_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Subtract_Generic_BaselineAssembler) { Subtract_Generic_BaselineAssembler::dtor(this) }
}

impl Subtract_Generic_BaselineAssembler {
    pub unsafe fn GenerateSubtract_Generic_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d6e09.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d6e09.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_IntPtrT(this, BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        let mut binop_asm = rt::room!(BinaryOpAssembler);
        BinaryOpAssembler::ctor(&raw mut binop_asm, CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler));
        let _binop_asm = rt::guard(&raw mut binop_asm);
        let result: TNode_Object = {
            rt::large_temp!(t_1, __Cr_function_fn_baa93);
            rt::large_temp!(t_2, __Cr_function_fn_964f8);
            __Cr_function_fn_baa93::__Cr_ctor_Lambda_void_Lambda_647_470c9(
                t_1.p(),
                Subtract_Generic_BaselineAssembler_GenerateSubtract_Generic_BaselineImpl_Lambda { this_: this },
            );
            BinaryOpAssembler::Generate_SubtractWithFeedback(
                &raw mut binop_asm,
                t_1.live(),
                lhs,
                rhs,
                {
                    BinaryOpAssembler::MakeEmbeddedFeedbackUpdater(
                        t_2.p(),
                        &raw mut binop_asm,
                        CodeStubAssembler::LoadBytecodeArrayFromBaseline(this as *mut CodeStubAssembler),
                        feedback_offset,
                    );
                    t_2.live()
                },
                false,
            )
        };
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base_CodeAssembler, result);
    }
}

impl Subtract_Generic_BaselineAssembler_GenerateSubtract_Generic_BaselineImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Context {
        CodeStubAssembler::LoadContextFromBaseline((*this).this_ as *mut CodeStubAssembler)
    }
}

impl Subtract_Generic_BaselineAssembler {
    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn UncheckedParameter_IntPtrT(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_IntPtrT {
        CodeAssembler::UncheckedParameter_IntPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Multiply_Generic_BaselineAssembler_GenerateMultiply_Generic_BaselineImpl_Lambda {
    pub this_: *mut Multiply_Generic_BaselineAssembler,
}

impl Generate {
    pub unsafe fn Multiply_Generic_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(Multiply_Generic_BaselineAssembler);
        Multiply_Generic_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Multiply_Generic_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            116,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::Multiply_Generic_Baseline);
        Multiply_Generic_BaselineAssembler::GenerateMultiply_Generic_BaselineImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Multiply_Generic_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for Multiply_Generic_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Multiply_Generic_BaselineAssembler) { Multiply_Generic_BaselineAssembler::dtor(this) }
}

impl Multiply_Generic_BaselineAssembler {
    pub unsafe fn GenerateMultiply_Generic_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c3955.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c3955.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_IntPtrT(this, BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        let mut binop_asm = rt::room!(BinaryOpAssembler);
        BinaryOpAssembler::ctor(&raw mut binop_asm, CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler));
        let _binop_asm = rt::guard(&raw mut binop_asm);
        let result: TNode_Object = {
            rt::large_temp!(t_1, __Cr_function_fn_baa93);
            rt::large_temp!(t_2, __Cr_function_fn_964f8);
            __Cr_function_fn_baa93::__Cr_ctor_Lambda_void_Lambda_647_c35be(
                t_1.p(),
                Multiply_Generic_BaselineAssembler_GenerateMultiply_Generic_BaselineImpl_Lambda { this_: this },
            );
            BinaryOpAssembler::Generate_MultiplyWithFeedback(
                &raw mut binop_asm,
                t_1.live(),
                lhs,
                rhs,
                {
                    BinaryOpAssembler::MakeEmbeddedFeedbackUpdater(
                        t_2.p(),
                        &raw mut binop_asm,
                        CodeStubAssembler::LoadBytecodeArrayFromBaseline(this as *mut CodeStubAssembler),
                        feedback_offset,
                    );
                    t_2.live()
                },
                false,
            )
        };
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base_CodeAssembler, result);
    }
}

impl Multiply_Generic_BaselineAssembler_GenerateMultiply_Generic_BaselineImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Context {
        CodeStubAssembler::LoadContextFromBaseline((*this).this_ as *mut CodeStubAssembler)
    }
}

impl Multiply_Generic_BaselineAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_IntPtrT(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_IntPtrT {
        CodeAssembler::UncheckedParameter_IntPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Divide_Generic_BaselineAssembler_GenerateDivide_Generic_BaselineImpl_Lambda {
    pub this_: *mut Divide_Generic_BaselineAssembler,
}

impl Generate {
    pub unsafe fn Divide_Generic_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(Divide_Generic_BaselineAssembler);
        Divide_Generic_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Divide_Generic_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            117,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::Divide_Generic_Baseline);
        Divide_Generic_BaselineAssembler::GenerateDivide_Generic_BaselineImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Divide_Generic_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for Divide_Generic_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Divide_Generic_BaselineAssembler) { Divide_Generic_BaselineAssembler::dtor(this) }
}

impl Divide_Generic_BaselineAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateDivide_Generic_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5a674.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5a674.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_IntPtrT(this, BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        let mut binop_asm = rt::room!(BinaryOpAssembler);
        BinaryOpAssembler::ctor(&raw mut binop_asm, CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler));
        let _binop_asm = rt::guard(&raw mut binop_asm);
        let result: TNode_Object = {
            rt::large_temp!(t_1, __Cr_function_fn_baa93);
            rt::large_temp!(t_2, __Cr_function_fn_964f8);
            __Cr_function_fn_baa93::__Cr_ctor_Lambda_void_Lambda_647_7b6a8(
                t_1.p(),
                Divide_Generic_BaselineAssembler_GenerateDivide_Generic_BaselineImpl_Lambda { this_: this },
            );
            BinaryOpAssembler::Generate_DivideWithFeedback(
                &raw mut binop_asm,
                t_1.live(),
                lhs,
                rhs,
                {
                    BinaryOpAssembler::MakeEmbeddedFeedbackUpdater(
                        t_2.p(),
                        &raw mut binop_asm,
                        CodeStubAssembler::LoadBytecodeArrayFromBaseline(this as *mut CodeStubAssembler),
                        feedback_offset,
                    );
                    t_2.live()
                },
                false,
            )
        };
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base_CodeAssembler, result);
    }
}

impl Divide_Generic_BaselineAssembler_GenerateDivide_Generic_BaselineImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Context {
        CodeStubAssembler::LoadContextFromBaseline((*this).this_ as *mut CodeStubAssembler)
    }
}

impl Divide_Generic_BaselineAssembler {
    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_IntPtrT(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_IntPtrT {
        CodeAssembler::UncheckedParameter_IntPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Modulus_Generic_BaselineAssembler_GenerateModulus_Generic_BaselineImpl_Lambda {
    pub this_: *mut Modulus_Generic_BaselineAssembler,
}

impl Generate {
    pub unsafe fn Modulus_Generic_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(Modulus_Generic_BaselineAssembler);
        Modulus_Generic_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Modulus_Generic_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            118,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::Modulus_Generic_Baseline);
        Modulus_Generic_BaselineAssembler::GenerateModulus_Generic_BaselineImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Modulus_Generic_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for Modulus_Generic_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Modulus_Generic_BaselineAssembler) { Modulus_Generic_BaselineAssembler::dtor(this) }
}

impl Modulus_Generic_BaselineAssembler {
    pub unsafe fn GenerateModulus_Generic_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_6c47b.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_6c47b.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_IntPtrT(this, BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        let mut binop_asm = rt::room!(BinaryOpAssembler);
        BinaryOpAssembler::ctor(&raw mut binop_asm, CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler));
        let _binop_asm = rt::guard(&raw mut binop_asm);
        let result: TNode_Object = {
            rt::large_temp!(t_1, __Cr_function_fn_baa93);
            rt::large_temp!(t_2, __Cr_function_fn_964f8);
            __Cr_function_fn_baa93::__Cr_ctor_Lambda_void_Lambda_647_1192b(
                t_1.p(),
                Modulus_Generic_BaselineAssembler_GenerateModulus_Generic_BaselineImpl_Lambda { this_: this },
            );
            BinaryOpAssembler::Generate_ModulusWithFeedback(
                &raw mut binop_asm,
                t_1.live(),
                lhs,
                rhs,
                {
                    BinaryOpAssembler::MakeEmbeddedFeedbackUpdater(
                        t_2.p(),
                        &raw mut binop_asm,
                        CodeStubAssembler::LoadBytecodeArrayFromBaseline(this as *mut CodeStubAssembler),
                        feedback_offset,
                    );
                    t_2.live()
                },
                false,
            )
        };
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base_CodeAssembler, result);
    }
}

impl Modulus_Generic_BaselineAssembler_GenerateModulus_Generic_BaselineImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Context {
        CodeStubAssembler::LoadContextFromBaseline((*this).this_ as *mut CodeStubAssembler)
    }
}

impl Modulus_Generic_BaselineAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_IntPtrT(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_IntPtrT {
        CodeAssembler::UncheckedParameter_IntPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Exponentiate_Generic_BaselineAssembler_GenerateExponentiate_Generic_BaselineImpl_Lambda {
    pub this_: *mut Exponentiate_Generic_BaselineAssembler,
}

impl Generate {
    pub unsafe fn Exponentiate_Generic_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(Exponentiate_Generic_BaselineAssembler);
        Exponentiate_Generic_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Exponentiate_Generic_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            119,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::Exponentiate_Generic_Baseline);
        Exponentiate_Generic_BaselineAssembler::GenerateExponentiate_Generic_BaselineImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Exponentiate_Generic_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for Exponentiate_Generic_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Exponentiate_Generic_BaselineAssembler) {
        Exponentiate_Generic_BaselineAssembler::dtor(this)
    }
}

impl Exponentiate_Generic_BaselineAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateExponentiate_Generic_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_09f2c.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_09f2c.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_IntPtrT(this, BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        let mut binop_asm = rt::room!(BinaryOpAssembler);
        BinaryOpAssembler::ctor(&raw mut binop_asm, CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler));
        let _binop_asm = rt::guard(&raw mut binop_asm);
        let result: TNode_Object = {
            rt::large_temp!(t_1, __Cr_function_fn_baa93);
            rt::large_temp!(t_2, __Cr_function_fn_964f8);
            __Cr_function_fn_baa93::__Cr_ctor_Lambda_void_Lambda_647_eafe7(
                t_1.p(),
                Exponentiate_Generic_BaselineAssembler_GenerateExponentiate_Generic_BaselineImpl_Lambda { this_: this },
            );
            BinaryOpAssembler::Generate_ExponentiateWithFeedback(
                &raw mut binop_asm,
                t_1.live(),
                lhs,
                rhs,
                {
                    BinaryOpAssembler::MakeEmbeddedFeedbackUpdater(
                        t_2.p(),
                        &raw mut binop_asm,
                        CodeStubAssembler::LoadBytecodeArrayFromBaseline(this as *mut CodeStubAssembler),
                        feedback_offset,
                    );
                    t_2.live()
                },
                false,
            )
        };
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base_CodeAssembler, result);
    }
}

impl Exponentiate_Generic_BaselineAssembler_GenerateExponentiate_Generic_BaselineImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Context {
        CodeStubAssembler::LoadContextFromBaseline((*this).this_ as *mut CodeStubAssembler)
    }
}

impl Exponentiate_Generic_BaselineAssembler {
    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_IntPtrT(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_IntPtrT {
        CodeAssembler::UncheckedParameter_IntPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseOr_Generic_BaselineAssembler_GenerateBitwiseOr_Generic_BaselineImpl_Lambda {
    pub this_: *mut BitwiseOr_Generic_BaselineAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseOr_Generic_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for BitwiseOr_Generic_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseOr_Generic_BaselineAssembler) {
        BitwiseOr_Generic_BaselineAssembler::dtor(this)
    }
}

impl BitwiseOr_Generic_BaselineAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateBitwiseOr_Generic_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_78586.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_78586.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_IntPtrT(this, BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        let mut binop_asm = rt::room!(BinaryOpAssembler);
        BinaryOpAssembler::ctor(&raw mut binop_asm, CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler));
        let _binop_asm = rt::guard(&raw mut binop_asm);
        let result: TNode_Object = {
            rt::large_temp!(t_1, __Cr_function_fn_baa93);
            rt::large_temp!(t_2, __Cr_function_fn_964f8);
            __Cr_function_fn_baa93::__Cr_ctor_Lambda_void_Lambda_647_0e969(
                t_1.p(),
                BitwiseOr_Generic_BaselineAssembler_GenerateBitwiseOr_Generic_BaselineImpl_Lambda { this_: this },
            );
            BinaryOpAssembler::Generate_BitwiseOrWithFeedback(
                &raw mut binop_asm,
                t_1.live(),
                lhs,
                rhs,
                {
                    BinaryOpAssembler::MakeEmbeddedFeedbackUpdater(
                        t_2.p(),
                        &raw mut binop_asm,
                        CodeStubAssembler::LoadBytecodeArrayFromBaseline(this as *mut CodeStubAssembler),
                        feedback_offset,
                    );
                    t_2.live()
                },
                false,
            )
        };
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base_CodeAssembler, result);
    }
}

impl BitwiseOr_Generic_BaselineAssembler_GenerateBitwiseOr_Generic_BaselineImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Context {
        CodeStubAssembler::LoadContextFromBaseline((*this).this_ as *mut CodeStubAssembler)
    }
}

impl BitwiseOr_Generic_BaselineAssembler {
    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_IntPtrT(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_IntPtrT {
        CodeAssembler::UncheckedParameter_IntPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn BitwiseOr_Generic_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(BitwiseOr_Generic_BaselineAssembler);
        BitwiseOr_Generic_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"BitwiseOr_Generic_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            120,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::BitwiseOr_Generic_Baseline);
        BitwiseOr_Generic_BaselineAssembler::GenerateBitwiseOr_Generic_BaselineImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseXor_Generic_BaselineAssembler_GenerateBitwiseXor_Generic_BaselineImpl_Lambda {
    pub this_: *mut BitwiseXor_Generic_BaselineAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseXor_Generic_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for BitwiseXor_Generic_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseXor_Generic_BaselineAssembler) {
        BitwiseXor_Generic_BaselineAssembler::dtor(this)
    }
}

impl BitwiseXor_Generic_BaselineAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateBitwiseXor_Generic_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_eb485.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_eb485.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_IntPtrT(this, BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        let mut binop_asm = rt::room!(BinaryOpAssembler);
        BinaryOpAssembler::ctor(&raw mut binop_asm, CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler));
        let _binop_asm = rt::guard(&raw mut binop_asm);
        let result: TNode_Object = {
            rt::large_temp!(t_1, __Cr_function_fn_baa93);
            rt::large_temp!(t_2, __Cr_function_fn_964f8);
            __Cr_function_fn_baa93::__Cr_ctor_Lambda_void_Lambda_647_cd680(
                t_1.p(),
                BitwiseXor_Generic_BaselineAssembler_GenerateBitwiseXor_Generic_BaselineImpl_Lambda { this_: this },
            );
            BinaryOpAssembler::Generate_BitwiseXorWithFeedback(
                &raw mut binop_asm,
                t_1.live(),
                lhs,
                rhs,
                {
                    BinaryOpAssembler::MakeEmbeddedFeedbackUpdater(
                        t_2.p(),
                        &raw mut binop_asm,
                        CodeStubAssembler::LoadBytecodeArrayFromBaseline(this as *mut CodeStubAssembler),
                        feedback_offset,
                    );
                    t_2.live()
                },
                false,
            )
        };
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base_CodeAssembler, result);
    }
}

impl BitwiseXor_Generic_BaselineAssembler_GenerateBitwiseXor_Generic_BaselineImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Context {
        CodeStubAssembler::LoadContextFromBaseline((*this).this_ as *mut CodeStubAssembler)
    }
}

impl BitwiseXor_Generic_BaselineAssembler {
    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_IntPtrT(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_IntPtrT {
        CodeAssembler::UncheckedParameter_IntPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn BitwiseXor_Generic_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(BitwiseXor_Generic_BaselineAssembler);
        BitwiseXor_Generic_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"BitwiseXor_Generic_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            121,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::BitwiseXor_Generic_Baseline);
        BitwiseXor_Generic_BaselineAssembler::GenerateBitwiseXor_Generic_BaselineImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseAnd_Generic_BaselineAssembler_GenerateBitwiseAnd_Generic_BaselineImpl_Lambda {
    pub this_: *mut BitwiseAnd_Generic_BaselineAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseAnd_Generic_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for BitwiseAnd_Generic_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseAnd_Generic_BaselineAssembler) {
        BitwiseAnd_Generic_BaselineAssembler::dtor(this)
    }
}

impl BitwiseAnd_Generic_BaselineAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateBitwiseAnd_Generic_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_de632.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_de632.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_IntPtrT(this, BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        let mut binop_asm = rt::room!(BinaryOpAssembler);
        BinaryOpAssembler::ctor(&raw mut binop_asm, CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler));
        let _binop_asm = rt::guard(&raw mut binop_asm);
        let result: TNode_Object = {
            rt::large_temp!(t_1, __Cr_function_fn_baa93);
            rt::large_temp!(t_2, __Cr_function_fn_964f8);
            __Cr_function_fn_baa93::__Cr_ctor_Lambda_void_Lambda_647_7cfa2(
                t_1.p(),
                BitwiseAnd_Generic_BaselineAssembler_GenerateBitwiseAnd_Generic_BaselineImpl_Lambda { this_: this },
            );
            BinaryOpAssembler::Generate_BitwiseAndWithFeedback(
                &raw mut binop_asm,
                t_1.live(),
                lhs,
                rhs,
                {
                    BinaryOpAssembler::MakeEmbeddedFeedbackUpdater(
                        t_2.p(),
                        &raw mut binop_asm,
                        CodeStubAssembler::LoadBytecodeArrayFromBaseline(this as *mut CodeStubAssembler),
                        feedback_offset,
                    );
                    t_2.live()
                },
                false,
            )
        };
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base_CodeAssembler, result);
    }
}

impl BitwiseAnd_Generic_BaselineAssembler_GenerateBitwiseAnd_Generic_BaselineImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Context {
        CodeStubAssembler::LoadContextFromBaseline((*this).this_ as *mut CodeStubAssembler)
    }
}

impl BitwiseAnd_Generic_BaselineAssembler {
    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_IntPtrT(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_IntPtrT {
        CodeAssembler::UncheckedParameter_IntPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn BitwiseAnd_Generic_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(BitwiseAnd_Generic_BaselineAssembler);
        BitwiseAnd_Generic_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"BitwiseAnd_Generic_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            122,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::BitwiseAnd_Generic_Baseline);
        BitwiseAnd_Generic_BaselineAssembler::GenerateBitwiseAnd_Generic_BaselineImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShiftLeft_Generic_BaselineAssembler_GenerateShiftLeft_Generic_BaselineImpl_Lambda {
    pub this_: *mut ShiftLeft_Generic_BaselineAssembler,
}

impl Generate {
    pub unsafe fn ShiftLeft_Generic_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(ShiftLeft_Generic_BaselineAssembler);
        ShiftLeft_Generic_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ShiftLeft_Generic_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            123,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::ShiftLeft_Generic_Baseline);
        ShiftLeft_Generic_BaselineAssembler::GenerateShiftLeft_Generic_BaselineImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShiftLeft_Generic_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for ShiftLeft_Generic_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShiftLeft_Generic_BaselineAssembler) {
        ShiftLeft_Generic_BaselineAssembler::dtor(this)
    }
}

impl ShiftLeft_Generic_BaselineAssembler {
    pub unsafe fn GenerateShiftLeft_Generic_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_2084f.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_2084f.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_IntPtrT(this, BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        let mut binop_asm = rt::room!(BinaryOpAssembler);
        BinaryOpAssembler::ctor(&raw mut binop_asm, CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler));
        let _binop_asm = rt::guard(&raw mut binop_asm);
        let result: TNode_Object = {
            rt::large_temp!(t_1, __Cr_function_fn_baa93);
            rt::large_temp!(t_2, __Cr_function_fn_964f8);
            __Cr_function_fn_baa93::__Cr_ctor_Lambda_void_Lambda_647_b1333(
                t_1.p(),
                ShiftLeft_Generic_BaselineAssembler_GenerateShiftLeft_Generic_BaselineImpl_Lambda { this_: this },
            );
            BinaryOpAssembler::Generate_ShiftLeftWithFeedback(
                &raw mut binop_asm,
                t_1.live(),
                lhs,
                rhs,
                {
                    BinaryOpAssembler::MakeEmbeddedFeedbackUpdater(
                        t_2.p(),
                        &raw mut binop_asm,
                        CodeStubAssembler::LoadBytecodeArrayFromBaseline(this as *mut CodeStubAssembler),
                        feedback_offset,
                    );
                    t_2.live()
                },
                false,
            )
        };
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base_CodeAssembler, result);
    }
}

impl ShiftLeft_Generic_BaselineAssembler_GenerateShiftLeft_Generic_BaselineImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Context {
        CodeStubAssembler::LoadContextFromBaseline((*this).this_ as *mut CodeStubAssembler)
    }
}

impl ShiftLeft_Generic_BaselineAssembler {
    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn UncheckedParameter_IntPtrT(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_IntPtrT {
        CodeAssembler::UncheckedParameter_IntPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShiftRight_Generic_BaselineAssembler_GenerateShiftRight_Generic_BaselineImpl_Lambda {
    pub this_: *mut ShiftRight_Generic_BaselineAssembler,
}

impl Generate {
    pub unsafe fn ShiftRight_Generic_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(ShiftRight_Generic_BaselineAssembler);
        ShiftRight_Generic_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ShiftRight_Generic_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            124,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::ShiftRight_Generic_Baseline);
        ShiftRight_Generic_BaselineAssembler::GenerateShiftRight_Generic_BaselineImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShiftRight_Generic_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for ShiftRight_Generic_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShiftRight_Generic_BaselineAssembler) {
        ShiftRight_Generic_BaselineAssembler::dtor(this)
    }
}

impl ShiftRight_Generic_BaselineAssembler {
    pub unsafe fn GenerateShiftRight_Generic_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_94d67.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_94d67.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_IntPtrT(this, BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        let mut binop_asm = rt::room!(BinaryOpAssembler);
        BinaryOpAssembler::ctor(&raw mut binop_asm, CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler));
        let _binop_asm = rt::guard(&raw mut binop_asm);
        let result: TNode_Object = {
            rt::large_temp!(t_1, __Cr_function_fn_baa93);
            rt::large_temp!(t_2, __Cr_function_fn_964f8);
            __Cr_function_fn_baa93::__Cr_ctor_Lambda_void_Lambda_647_bc614(
                t_1.p(),
                ShiftRight_Generic_BaselineAssembler_GenerateShiftRight_Generic_BaselineImpl_Lambda { this_: this },
            );
            BinaryOpAssembler::Generate_ShiftRightWithFeedback(
                &raw mut binop_asm,
                t_1.live(),
                lhs,
                rhs,
                {
                    BinaryOpAssembler::MakeEmbeddedFeedbackUpdater(
                        t_2.p(),
                        &raw mut binop_asm,
                        CodeStubAssembler::LoadBytecodeArrayFromBaseline(this as *mut CodeStubAssembler),
                        feedback_offset,
                    );
                    t_2.live()
                },
                false,
            )
        };
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base_CodeAssembler, result);
    }
}

impl ShiftRight_Generic_BaselineAssembler_GenerateShiftRight_Generic_BaselineImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Context {
        CodeStubAssembler::LoadContextFromBaseline((*this).this_ as *mut CodeStubAssembler)
    }
}

impl ShiftRight_Generic_BaselineAssembler {
    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn UncheckedParameter_IntPtrT(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_IntPtrT {
        CodeAssembler::UncheckedParameter_IntPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShiftRightLogical_Generic_BaselineAssembler_GenerateShiftRightLogical_Generic_BaselineImpl_Lambda {
    pub this_: *mut ShiftRightLogical_Generic_BaselineAssembler,
}

impl Generate {
    pub unsafe fn ShiftRightLogical_Generic_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(ShiftRightLogical_Generic_BaselineAssembler);
        ShiftRightLogical_Generic_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ShiftRightLogical_Generic_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            125,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::ShiftRightLogical_Generic_Baseline);
        ShiftRightLogical_Generic_BaselineAssembler::GenerateShiftRightLogical_Generic_BaselineImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShiftRightLogical_Generic_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for ShiftRightLogical_Generic_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShiftRightLogical_Generic_BaselineAssembler) {
        ShiftRightLogical_Generic_BaselineAssembler::dtor(this)
    }
}

impl ShiftRightLogical_Generic_BaselineAssembler {
    pub unsafe fn GenerateShiftRightLogical_Generic_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c27f3.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c27f3.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_IntPtrT(this, BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        let mut binop_asm = rt::room!(BinaryOpAssembler);
        BinaryOpAssembler::ctor(&raw mut binop_asm, CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler));
        let _binop_asm = rt::guard(&raw mut binop_asm);
        let result: TNode_Object = {
            rt::large_temp!(t_1, __Cr_function_fn_baa93);
            rt::large_temp!(t_2, __Cr_function_fn_964f8);
            __Cr_function_fn_baa93::__Cr_ctor_Lambda_void_Lambda_647_cb3e5(
                t_1.p(),
                ShiftRightLogical_Generic_BaselineAssembler_GenerateShiftRightLogical_Generic_BaselineImpl_Lambda {
                    this_: this,
                },
            );
            BinaryOpAssembler::Generate_ShiftRightLogicalWithFeedback(
                &raw mut binop_asm,
                t_1.live(),
                lhs,
                rhs,
                {
                    BinaryOpAssembler::MakeEmbeddedFeedbackUpdater(
                        t_2.p(),
                        &raw mut binop_asm,
                        CodeStubAssembler::LoadBytecodeArrayFromBaseline(this as *mut CodeStubAssembler),
                        feedback_offset,
                    );
                    t_2.live()
                },
                false,
            )
        };
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base_CodeAssembler, result);
    }
}

impl ShiftRightLogical_Generic_BaselineAssembler_GenerateShiftRightLogical_Generic_BaselineImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Context {
        CodeStubAssembler::LoadContextFromBaseline((*this).this_ as *mut CodeStubAssembler)
    }
}

impl ShiftRightLogical_Generic_BaselineAssembler {
    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn UncheckedParameter_IntPtrT(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_IntPtrT {
        CodeAssembler::UncheckedParameter_IntPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddSmi_Generic_BaselineAssembler_GenerateAddSmi_Generic_BaselineImpl_Lambda {
    pub this_: *mut AddSmi_Generic_BaselineAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddSmi_Generic_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for AddSmi_Generic_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AddSmi_Generic_BaselineAssembler) { AddSmi_Generic_BaselineAssembler::dtor(this) }
}

impl AddSmi_Generic_BaselineAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateAddSmi_Generic_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_be426.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_be426.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_IntPtrT(this, BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        let mut binop_asm = rt::room!(BinaryOpAssembler);
        BinaryOpAssembler::ctor(&raw mut binop_asm, CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler));
        let _binop_asm = rt::guard(&raw mut binop_asm);
        let result: TNode_Object = {
            rt::large_temp!(t_1, __Cr_function_fn_baa93);
            rt::large_temp!(t_2, __Cr_function_fn_964f8);
            __Cr_function_fn_baa93::__Cr_ctor_Lambda_void_Lambda_647_b1cd6(
                t_1.p(),
                AddSmi_Generic_BaselineAssembler_GenerateAddSmi_Generic_BaselineImpl_Lambda { this_: this },
            );
            BinaryOpAssembler::Generate_AddWithFeedback(
                &raw mut binop_asm,
                t_1.live(),
                lhs,
                rhs,
                {
                    BinaryOpAssembler::MakeEmbeddedFeedbackUpdater(
                        t_2.p(),
                        &raw mut binop_asm,
                        CodeStubAssembler::LoadBytecodeArrayFromBaseline(this as *mut CodeStubAssembler),
                        feedback_offset,
                    );
                    t_2.live()
                },
                true,
            )
        };
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base_CodeAssembler, result);
    }
}

impl AddSmi_Generic_BaselineAssembler_GenerateAddSmi_Generic_BaselineImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Context {
        CodeStubAssembler::LoadContextFromBaseline((*this).this_ as *mut CodeStubAssembler)
    }
}

impl AddSmi_Generic_BaselineAssembler {
    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_IntPtrT(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_IntPtrT {
        CodeAssembler::UncheckedParameter_IntPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn AddSmi_Generic_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AddSmi_Generic_BaselineAssembler);
        AddSmi_Generic_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"AddSmi_Generic_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            126,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::AddSmi_Generic_Baseline);
        AddSmi_Generic_BaselineAssembler::GenerateAddSmi_Generic_BaselineImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SubtractSmi_Generic_BaselineAssembler_GenerateSubtractSmi_Generic_BaselineImpl_Lambda {
    pub this_: *mut SubtractSmi_Generic_BaselineAssembler,
}

impl Generate {
    pub unsafe fn SubtractSmi_Generic_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(SubtractSmi_Generic_BaselineAssembler);
        SubtractSmi_Generic_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"SubtractSmi_Generic_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            127,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::SubtractSmi_Generic_Baseline);
        SubtractSmi_Generic_BaselineAssembler::GenerateSubtractSmi_Generic_BaselineImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SubtractSmi_Generic_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for SubtractSmi_Generic_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SubtractSmi_Generic_BaselineAssembler) {
        SubtractSmi_Generic_BaselineAssembler::dtor(this)
    }
}

impl SubtractSmi_Generic_BaselineAssembler {
    pub unsafe fn GenerateSubtractSmi_Generic_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7e42e.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7e42e.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_IntPtrT(this, BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        let mut binop_asm = rt::room!(BinaryOpAssembler);
        BinaryOpAssembler::ctor(&raw mut binop_asm, CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler));
        let _binop_asm = rt::guard(&raw mut binop_asm);
        let result: TNode_Object = {
            rt::large_temp!(t_1, __Cr_function_fn_baa93);
            rt::large_temp!(t_2, __Cr_function_fn_964f8);
            __Cr_function_fn_baa93::__Cr_ctor_Lambda_void_Lambda_647_bb424(
                t_1.p(),
                SubtractSmi_Generic_BaselineAssembler_GenerateSubtractSmi_Generic_BaselineImpl_Lambda { this_: this },
            );
            BinaryOpAssembler::Generate_SubtractWithFeedback(
                &raw mut binop_asm,
                t_1.live(),
                lhs,
                rhs,
                {
                    BinaryOpAssembler::MakeEmbeddedFeedbackUpdater(
                        t_2.p(),
                        &raw mut binop_asm,
                        CodeStubAssembler::LoadBytecodeArrayFromBaseline(this as *mut CodeStubAssembler),
                        feedback_offset,
                    );
                    t_2.live()
                },
                true,
            )
        };
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base_CodeAssembler, result);
    }
}

impl SubtractSmi_Generic_BaselineAssembler_GenerateSubtractSmi_Generic_BaselineImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Context {
        CodeStubAssembler::LoadContextFromBaseline((*this).this_ as *mut CodeStubAssembler)
    }
}

impl SubtractSmi_Generic_BaselineAssembler {
    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn UncheckedParameter_IntPtrT(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_IntPtrT {
        CodeAssembler::UncheckedParameter_IntPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultiplySmi_Generic_BaselineAssembler_GenerateMultiplySmi_Generic_BaselineImpl_Lambda {
    pub this_: *mut MultiplySmi_Generic_BaselineAssembler,
}

impl Generate {
    pub unsafe fn MultiplySmi_Generic_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(MultiplySmi_Generic_BaselineAssembler);
        MultiplySmi_Generic_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"MultiplySmi_Generic_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            128,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::MultiplySmi_Generic_Baseline);
        MultiplySmi_Generic_BaselineAssembler::GenerateMultiplySmi_Generic_BaselineImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultiplySmi_Generic_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for MultiplySmi_Generic_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut MultiplySmi_Generic_BaselineAssembler) {
        MultiplySmi_Generic_BaselineAssembler::dtor(this)
    }
}

impl MultiplySmi_Generic_BaselineAssembler {
    pub unsafe fn GenerateMultiplySmi_Generic_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_12295.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_12295.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_IntPtrT(this, BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        let mut binop_asm = rt::room!(BinaryOpAssembler);
        BinaryOpAssembler::ctor(&raw mut binop_asm, CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler));
        let _binop_asm = rt::guard(&raw mut binop_asm);
        let result: TNode_Object = {
            rt::large_temp!(t_1, __Cr_function_fn_baa93);
            rt::large_temp!(t_2, __Cr_function_fn_964f8);
            __Cr_function_fn_baa93::__Cr_ctor_Lambda_void_Lambda_647_bd88e(
                t_1.p(),
                MultiplySmi_Generic_BaselineAssembler_GenerateMultiplySmi_Generic_BaselineImpl_Lambda { this_: this },
            );
            BinaryOpAssembler::Generate_MultiplyWithFeedback(
                &raw mut binop_asm,
                t_1.live(),
                lhs,
                rhs,
                {
                    BinaryOpAssembler::MakeEmbeddedFeedbackUpdater(
                        t_2.p(),
                        &raw mut binop_asm,
                        CodeStubAssembler::LoadBytecodeArrayFromBaseline(this as *mut CodeStubAssembler),
                        feedback_offset,
                    );
                    t_2.live()
                },
                true,
            )
        };
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base_CodeAssembler, result);
    }
}

impl MultiplySmi_Generic_BaselineAssembler_GenerateMultiplySmi_Generic_BaselineImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Context {
        CodeStubAssembler::LoadContextFromBaseline((*this).this_ as *mut CodeStubAssembler)
    }
}

impl MultiplySmi_Generic_BaselineAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_IntPtrT(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_IntPtrT {
        CodeAssembler::UncheckedParameter_IntPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DivideSmi_Generic_BaselineAssembler_GenerateDivideSmi_Generic_BaselineImpl_Lambda {
    pub this_: *mut DivideSmi_Generic_BaselineAssembler,
}

impl Generate {
    pub unsafe fn DivideSmi_Generic_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(DivideSmi_Generic_BaselineAssembler);
        DivideSmi_Generic_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"DivideSmi_Generic_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            129,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::DivideSmi_Generic_Baseline);
        DivideSmi_Generic_BaselineAssembler::GenerateDivideSmi_Generic_BaselineImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DivideSmi_Generic_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for DivideSmi_Generic_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DivideSmi_Generic_BaselineAssembler) {
        DivideSmi_Generic_BaselineAssembler::dtor(this)
    }
}

impl DivideSmi_Generic_BaselineAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateDivideSmi_Generic_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_6c0ad.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_6c0ad.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_IntPtrT(this, BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        let mut binop_asm = rt::room!(BinaryOpAssembler);
        BinaryOpAssembler::ctor(&raw mut binop_asm, CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler));
        let _binop_asm = rt::guard(&raw mut binop_asm);
        let result: TNode_Object = {
            rt::large_temp!(t_1, __Cr_function_fn_baa93);
            rt::large_temp!(t_2, __Cr_function_fn_964f8);
            __Cr_function_fn_baa93::__Cr_ctor_Lambda_void_Lambda_647_092a2(
                t_1.p(),
                DivideSmi_Generic_BaselineAssembler_GenerateDivideSmi_Generic_BaselineImpl_Lambda { this_: this },
            );
            BinaryOpAssembler::Generate_DivideWithFeedback(
                &raw mut binop_asm,
                t_1.live(),
                lhs,
                rhs,
                {
                    BinaryOpAssembler::MakeEmbeddedFeedbackUpdater(
                        t_2.p(),
                        &raw mut binop_asm,
                        CodeStubAssembler::LoadBytecodeArrayFromBaseline(this as *mut CodeStubAssembler),
                        feedback_offset,
                    );
                    t_2.live()
                },
                true,
            )
        };
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base_CodeAssembler, result);
    }
}

impl DivideSmi_Generic_BaselineAssembler_GenerateDivideSmi_Generic_BaselineImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Context {
        CodeStubAssembler::LoadContextFromBaseline((*this).this_ as *mut CodeStubAssembler)
    }
}

impl DivideSmi_Generic_BaselineAssembler {
    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_IntPtrT(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_IntPtrT {
        CodeAssembler::UncheckedParameter_IntPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModulusSmi_Generic_BaselineAssembler_GenerateModulusSmi_Generic_BaselineImpl_Lambda {
    pub this_: *mut ModulusSmi_Generic_BaselineAssembler,
}

impl Generate {
    pub unsafe fn ModulusSmi_Generic_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(ModulusSmi_Generic_BaselineAssembler);
        ModulusSmi_Generic_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ModulusSmi_Generic_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            130,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::ModulusSmi_Generic_Baseline);
        ModulusSmi_Generic_BaselineAssembler::GenerateModulusSmi_Generic_BaselineImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModulusSmi_Generic_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for ModulusSmi_Generic_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ModulusSmi_Generic_BaselineAssembler) {
        ModulusSmi_Generic_BaselineAssembler::dtor(this)
    }
}

impl ModulusSmi_Generic_BaselineAssembler {
    pub unsafe fn GenerateModulusSmi_Generic_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_74f6b.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_74f6b.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_IntPtrT(this, BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        let mut binop_asm = rt::room!(BinaryOpAssembler);
        BinaryOpAssembler::ctor(&raw mut binop_asm, CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler));
        let _binop_asm = rt::guard(&raw mut binop_asm);
        let result: TNode_Object = {
            rt::large_temp!(t_1, __Cr_function_fn_baa93);
            rt::large_temp!(t_2, __Cr_function_fn_964f8);
            __Cr_function_fn_baa93::__Cr_ctor_Lambda_void_Lambda_647_65b34(
                t_1.p(),
                ModulusSmi_Generic_BaselineAssembler_GenerateModulusSmi_Generic_BaselineImpl_Lambda { this_: this },
            );
            BinaryOpAssembler::Generate_ModulusWithFeedback(
                &raw mut binop_asm,
                t_1.live(),
                lhs,
                rhs,
                {
                    BinaryOpAssembler::MakeEmbeddedFeedbackUpdater(
                        t_2.p(),
                        &raw mut binop_asm,
                        CodeStubAssembler::LoadBytecodeArrayFromBaseline(this as *mut CodeStubAssembler),
                        feedback_offset,
                    );
                    t_2.live()
                },
                true,
            )
        };
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base_CodeAssembler, result);
    }
}

impl ModulusSmi_Generic_BaselineAssembler_GenerateModulusSmi_Generic_BaselineImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Context {
        CodeStubAssembler::LoadContextFromBaseline((*this).this_ as *mut CodeStubAssembler)
    }
}

impl ModulusSmi_Generic_BaselineAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_IntPtrT(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_IntPtrT {
        CodeAssembler::UncheckedParameter_IntPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExponentiateSmi_Generic_BaselineAssembler_GenerateExponentiateSmi_Generic_BaselineImpl_Lambda {
    pub this_: *mut ExponentiateSmi_Generic_BaselineAssembler,
}

impl Generate {
    pub unsafe fn ExponentiateSmi_Generic_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(ExponentiateSmi_Generic_BaselineAssembler);
        ExponentiateSmi_Generic_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ExponentiateSmi_Generic_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            131,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::ExponentiateSmi_Generic_Baseline);
        ExponentiateSmi_Generic_BaselineAssembler::GenerateExponentiateSmi_Generic_BaselineImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExponentiateSmi_Generic_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for ExponentiateSmi_Generic_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExponentiateSmi_Generic_BaselineAssembler) {
        ExponentiateSmi_Generic_BaselineAssembler::dtor(this)
    }
}

impl ExponentiateSmi_Generic_BaselineAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateExponentiateSmi_Generic_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_3fbdb.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_3fbdb.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_IntPtrT(this, BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        let mut binop_asm = rt::room!(BinaryOpAssembler);
        BinaryOpAssembler::ctor(&raw mut binop_asm, CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler));
        let _binop_asm = rt::guard(&raw mut binop_asm);
        let result: TNode_Object = {
            rt::large_temp!(t_1, __Cr_function_fn_baa93);
            rt::large_temp!(t_2, __Cr_function_fn_964f8);
            __Cr_function_fn_baa93::__Cr_ctor_Lambda_void_Lambda_647_b5021(
                t_1.p(),
                ExponentiateSmi_Generic_BaselineAssembler_GenerateExponentiateSmi_Generic_BaselineImpl_Lambda {
                    this_: this,
                },
            );
            BinaryOpAssembler::Generate_ExponentiateWithFeedback(
                &raw mut binop_asm,
                t_1.live(),
                lhs,
                rhs,
                {
                    BinaryOpAssembler::MakeEmbeddedFeedbackUpdater(
                        t_2.p(),
                        &raw mut binop_asm,
                        CodeStubAssembler::LoadBytecodeArrayFromBaseline(this as *mut CodeStubAssembler),
                        feedback_offset,
                    );
                    t_2.live()
                },
                true,
            )
        };
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base_CodeAssembler, result);
    }
}

impl ExponentiateSmi_Generic_BaselineAssembler_GenerateExponentiateSmi_Generic_BaselineImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Context {
        CodeStubAssembler::LoadContextFromBaseline((*this).this_ as *mut CodeStubAssembler)
    }
}

impl ExponentiateSmi_Generic_BaselineAssembler {
    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_IntPtrT(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_IntPtrT {
        CodeAssembler::UncheckedParameter_IntPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseOrSmi_Generic_BaselineAssembler_GenerateBitwiseOrSmi_Generic_BaselineImpl_Lambda {
    pub this_: *mut BitwiseOrSmi_Generic_BaselineAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseOrSmi_Generic_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for BitwiseOrSmi_Generic_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseOrSmi_Generic_BaselineAssembler) {
        BitwiseOrSmi_Generic_BaselineAssembler::dtor(this)
    }
}

impl BitwiseOrSmi_Generic_BaselineAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateBitwiseOrSmi_Generic_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_56036.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_56036.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_IntPtrT(this, BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        let mut binop_asm = rt::room!(BinaryOpAssembler);
        BinaryOpAssembler::ctor(&raw mut binop_asm, CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler));
        let _binop_asm = rt::guard(&raw mut binop_asm);
        let result: TNode_Object = {
            rt::large_temp!(t_1, __Cr_function_fn_baa93);
            rt::large_temp!(t_2, __Cr_function_fn_964f8);
            __Cr_function_fn_baa93::__Cr_ctor_Lambda_void_Lambda_647_38847(
                t_1.p(),
                BitwiseOrSmi_Generic_BaselineAssembler_GenerateBitwiseOrSmi_Generic_BaselineImpl_Lambda { this_: this },
            );
            BinaryOpAssembler::Generate_BitwiseOrWithFeedback(
                &raw mut binop_asm,
                t_1.live(),
                lhs,
                rhs,
                {
                    BinaryOpAssembler::MakeEmbeddedFeedbackUpdater(
                        t_2.p(),
                        &raw mut binop_asm,
                        CodeStubAssembler::LoadBytecodeArrayFromBaseline(this as *mut CodeStubAssembler),
                        feedback_offset,
                    );
                    t_2.live()
                },
                true,
            )
        };
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base_CodeAssembler, result);
    }
}

impl BitwiseOrSmi_Generic_BaselineAssembler_GenerateBitwiseOrSmi_Generic_BaselineImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Context {
        CodeStubAssembler::LoadContextFromBaseline((*this).this_ as *mut CodeStubAssembler)
    }
}

impl BitwiseOrSmi_Generic_BaselineAssembler {
    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_IntPtrT(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_IntPtrT {
        CodeAssembler::UncheckedParameter_IntPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn BitwiseOrSmi_Generic_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(BitwiseOrSmi_Generic_BaselineAssembler);
        BitwiseOrSmi_Generic_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"BitwiseOrSmi_Generic_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            132,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::BitwiseOrSmi_Generic_Baseline);
        BitwiseOrSmi_Generic_BaselineAssembler::GenerateBitwiseOrSmi_Generic_BaselineImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseXorSmi_Generic_BaselineAssembler_GenerateBitwiseXorSmi_Generic_BaselineImpl_Lambda {
    pub this_: *mut BitwiseXorSmi_Generic_BaselineAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseXorSmi_Generic_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for BitwiseXorSmi_Generic_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseXorSmi_Generic_BaselineAssembler) {
        BitwiseXorSmi_Generic_BaselineAssembler::dtor(this)
    }
}

impl BitwiseXorSmi_Generic_BaselineAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateBitwiseXorSmi_Generic_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e8a88.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e8a88.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_IntPtrT(this, BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        let mut binop_asm = rt::room!(BinaryOpAssembler);
        BinaryOpAssembler::ctor(&raw mut binop_asm, CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler));
        let _binop_asm = rt::guard(&raw mut binop_asm);
        let result: TNode_Object = {
            rt::large_temp!(t_1, __Cr_function_fn_baa93);
            rt::large_temp!(t_2, __Cr_function_fn_964f8);
            __Cr_function_fn_baa93::__Cr_ctor_Lambda_void_Lambda_647_a1ca5(
                t_1.p(),
                BitwiseXorSmi_Generic_BaselineAssembler_GenerateBitwiseXorSmi_Generic_BaselineImpl_Lambda {
                    this_: this,
                },
            );
            BinaryOpAssembler::Generate_BitwiseXorWithFeedback(
                &raw mut binop_asm,
                t_1.live(),
                lhs,
                rhs,
                {
                    BinaryOpAssembler::MakeEmbeddedFeedbackUpdater(
                        t_2.p(),
                        &raw mut binop_asm,
                        CodeStubAssembler::LoadBytecodeArrayFromBaseline(this as *mut CodeStubAssembler),
                        feedback_offset,
                    );
                    t_2.live()
                },
                true,
            )
        };
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base_CodeAssembler, result);
    }
}

impl BitwiseXorSmi_Generic_BaselineAssembler_GenerateBitwiseXorSmi_Generic_BaselineImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Context {
        CodeStubAssembler::LoadContextFromBaseline((*this).this_ as *mut CodeStubAssembler)
    }
}

impl BitwiseXorSmi_Generic_BaselineAssembler {
    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_IntPtrT(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_IntPtrT {
        CodeAssembler::UncheckedParameter_IntPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn BitwiseXorSmi_Generic_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(BitwiseXorSmi_Generic_BaselineAssembler);
        BitwiseXorSmi_Generic_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"BitwiseXorSmi_Generic_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            133,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::BitwiseXorSmi_Generic_Baseline);
        BitwiseXorSmi_Generic_BaselineAssembler::GenerateBitwiseXorSmi_Generic_BaselineImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseAndSmi_Generic_BaselineAssembler_GenerateBitwiseAndSmi_Generic_BaselineImpl_Lambda {
    pub this_: *mut BitwiseAndSmi_Generic_BaselineAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseAndSmi_Generic_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for BitwiseAndSmi_Generic_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseAndSmi_Generic_BaselineAssembler) {
        BitwiseAndSmi_Generic_BaselineAssembler::dtor(this)
    }
}

impl BitwiseAndSmi_Generic_BaselineAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateBitwiseAndSmi_Generic_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_570cc.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_570cc.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_IntPtrT(this, BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        let mut binop_asm = rt::room!(BinaryOpAssembler);
        BinaryOpAssembler::ctor(&raw mut binop_asm, CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler));
        let _binop_asm = rt::guard(&raw mut binop_asm);
        let result: TNode_Object = {
            rt::large_temp!(t_1, __Cr_function_fn_baa93);
            rt::large_temp!(t_2, __Cr_function_fn_964f8);
            __Cr_function_fn_baa93::__Cr_ctor_Lambda_void_Lambda_647_c35a6(
                t_1.p(),
                BitwiseAndSmi_Generic_BaselineAssembler_GenerateBitwiseAndSmi_Generic_BaselineImpl_Lambda {
                    this_: this,
                },
            );
            BinaryOpAssembler::Generate_BitwiseAndWithFeedback(
                &raw mut binop_asm,
                t_1.live(),
                lhs,
                rhs,
                {
                    BinaryOpAssembler::MakeEmbeddedFeedbackUpdater(
                        t_2.p(),
                        &raw mut binop_asm,
                        CodeStubAssembler::LoadBytecodeArrayFromBaseline(this as *mut CodeStubAssembler),
                        feedback_offset,
                    );
                    t_2.live()
                },
                true,
            )
        };
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base_CodeAssembler, result);
    }
}

impl BitwiseAndSmi_Generic_BaselineAssembler_GenerateBitwiseAndSmi_Generic_BaselineImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Context {
        CodeStubAssembler::LoadContextFromBaseline((*this).this_ as *mut CodeStubAssembler)
    }
}

impl BitwiseAndSmi_Generic_BaselineAssembler {
    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_IntPtrT(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_IntPtrT {
        CodeAssembler::UncheckedParameter_IntPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn BitwiseAndSmi_Generic_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(BitwiseAndSmi_Generic_BaselineAssembler);
        BitwiseAndSmi_Generic_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"BitwiseAndSmi_Generic_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            134,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::BitwiseAndSmi_Generic_Baseline);
        BitwiseAndSmi_Generic_BaselineAssembler::GenerateBitwiseAndSmi_Generic_BaselineImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShiftLeftSmi_Generic_BaselineAssembler_GenerateShiftLeftSmi_Generic_BaselineImpl_Lambda {
    pub this_: *mut ShiftLeftSmi_Generic_BaselineAssembler,
}

impl Generate {
    pub unsafe fn ShiftLeftSmi_Generic_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(ShiftLeftSmi_Generic_BaselineAssembler);
        ShiftLeftSmi_Generic_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ShiftLeftSmi_Generic_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            135,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::ShiftLeftSmi_Generic_Baseline);
        ShiftLeftSmi_Generic_BaselineAssembler::GenerateShiftLeftSmi_Generic_BaselineImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShiftLeftSmi_Generic_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for ShiftLeftSmi_Generic_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShiftLeftSmi_Generic_BaselineAssembler) {
        ShiftLeftSmi_Generic_BaselineAssembler::dtor(this)
    }
}

impl ShiftLeftSmi_Generic_BaselineAssembler {
    pub unsafe fn GenerateShiftLeftSmi_Generic_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_554ed.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_554ed.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_IntPtrT(this, BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        let mut binop_asm = rt::room!(BinaryOpAssembler);
        BinaryOpAssembler::ctor(&raw mut binop_asm, CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler));
        let _binop_asm = rt::guard(&raw mut binop_asm);
        let result: TNode_Object = {
            rt::large_temp!(t_1, __Cr_function_fn_baa93);
            rt::large_temp!(t_2, __Cr_function_fn_964f8);
            __Cr_function_fn_baa93::__Cr_ctor_Lambda_void_Lambda_647_beec8(
                t_1.p(),
                ShiftLeftSmi_Generic_BaselineAssembler_GenerateShiftLeftSmi_Generic_BaselineImpl_Lambda { this_: this },
            );
            BinaryOpAssembler::Generate_ShiftLeftWithFeedback(
                &raw mut binop_asm,
                t_1.live(),
                lhs,
                rhs,
                {
                    BinaryOpAssembler::MakeEmbeddedFeedbackUpdater(
                        t_2.p(),
                        &raw mut binop_asm,
                        CodeStubAssembler::LoadBytecodeArrayFromBaseline(this as *mut CodeStubAssembler),
                        feedback_offset,
                    );
                    t_2.live()
                },
                true,
            )
        };
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base_CodeAssembler, result);
    }
}

impl ShiftLeftSmi_Generic_BaselineAssembler_GenerateShiftLeftSmi_Generic_BaselineImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Context {
        CodeStubAssembler::LoadContextFromBaseline((*this).this_ as *mut CodeStubAssembler)
    }
}

impl ShiftLeftSmi_Generic_BaselineAssembler {
    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn UncheckedParameter_IntPtrT(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_IntPtrT {
        CodeAssembler::UncheckedParameter_IntPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShiftRightSmi_Generic_BaselineAssembler_GenerateShiftRightSmi_Generic_BaselineImpl_Lambda {
    pub this_: *mut ShiftRightSmi_Generic_BaselineAssembler,
}

impl Generate {
    pub unsafe fn ShiftRightSmi_Generic_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(ShiftRightSmi_Generic_BaselineAssembler);
        ShiftRightSmi_Generic_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ShiftRightSmi_Generic_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            136,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::ShiftRightSmi_Generic_Baseline);
        ShiftRightSmi_Generic_BaselineAssembler::GenerateShiftRightSmi_Generic_BaselineImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShiftRightSmi_Generic_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for ShiftRightSmi_Generic_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShiftRightSmi_Generic_BaselineAssembler) {
        ShiftRightSmi_Generic_BaselineAssembler::dtor(this)
    }
}

impl ShiftRightSmi_Generic_BaselineAssembler {
    pub unsafe fn GenerateShiftRightSmi_Generic_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_39577.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_39577.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_IntPtrT(this, BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        let mut binop_asm = rt::room!(BinaryOpAssembler);
        BinaryOpAssembler::ctor(&raw mut binop_asm, CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler));
        let _binop_asm = rt::guard(&raw mut binop_asm);
        let result: TNode_Object = {
            rt::large_temp!(t_1, __Cr_function_fn_baa93);
            rt::large_temp!(t_2, __Cr_function_fn_964f8);
            __Cr_function_fn_baa93::__Cr_ctor_Lambda_void_Lambda_647_03b3f(
                t_1.p(),
                ShiftRightSmi_Generic_BaselineAssembler_GenerateShiftRightSmi_Generic_BaselineImpl_Lambda {
                    this_: this,
                },
            );
            BinaryOpAssembler::Generate_ShiftRightWithFeedback(
                &raw mut binop_asm,
                t_1.live(),
                lhs,
                rhs,
                {
                    BinaryOpAssembler::MakeEmbeddedFeedbackUpdater(
                        t_2.p(),
                        &raw mut binop_asm,
                        CodeStubAssembler::LoadBytecodeArrayFromBaseline(this as *mut CodeStubAssembler),
                        feedback_offset,
                    );
                    t_2.live()
                },
                true,
            )
        };
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base_CodeAssembler, result);
    }
}

impl ShiftRightSmi_Generic_BaselineAssembler_GenerateShiftRightSmi_Generic_BaselineImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Context {
        CodeStubAssembler::LoadContextFromBaseline((*this).this_ as *mut CodeStubAssembler)
    }
}

impl ShiftRightSmi_Generic_BaselineAssembler {
    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn UncheckedParameter_IntPtrT(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_IntPtrT {
        CodeAssembler::UncheckedParameter_IntPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShiftRightLogicalSmi_Generic_BaselineAssembler_GenerateShiftRightLogicalSmi_Generic_BaselineImpl_Lambda {
    pub this_: *mut ShiftRightLogicalSmi_Generic_BaselineAssembler,
}

impl Generate {
    pub unsafe fn ShiftRightLogicalSmi_Generic_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(ShiftRightLogicalSmi_Generic_BaselineAssembler);
        ShiftRightLogicalSmi_Generic_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ShiftRightLogicalSmi_Generic_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            137,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::ShiftRightLogicalSmi_Generic_Baseline);
        ShiftRightLogicalSmi_Generic_BaselineAssembler::GenerateShiftRightLogicalSmi_Generic_BaselineImpl(
            &raw mut assembler,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShiftRightLogicalSmi_Generic_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for ShiftRightLogicalSmi_Generic_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShiftRightLogicalSmi_Generic_BaselineAssembler) {
        ShiftRightLogicalSmi_Generic_BaselineAssembler::dtor(this)
    }
}

impl ShiftRightLogicalSmi_Generic_BaselineAssembler {
    pub unsafe fn GenerateShiftRightLogicalSmi_Generic_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c5578.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c5578.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_IntPtrT(this, BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        let mut binop_asm = rt::room!(BinaryOpAssembler);
        BinaryOpAssembler::ctor(&raw mut binop_asm, CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler));
        let _binop_asm = rt::guard(&raw mut binop_asm);
        let result: TNode_Object = {
            rt::large_temp!(t_1, __Cr_function_fn_baa93);
            rt::large_temp!(t_2, __Cr_function_fn_964f8);
            __Cr_function_fn_baa93::__Cr_ctor_Lambda_void_Lambda_647_e801a(t_1.p(), ShiftRightLogicalSmi_Generic_BaselineAssembler_GenerateShiftRightLogicalSmi_Generic_BaselineImpl_Lambda { this_: this });
            BinaryOpAssembler::Generate_ShiftRightLogicalWithFeedback(
                &raw mut binop_asm,
                t_1.live(),
                lhs,
                rhs,
                {
                    BinaryOpAssembler::MakeEmbeddedFeedbackUpdater(
                        t_2.p(),
                        &raw mut binop_asm,
                        CodeStubAssembler::LoadBytecodeArrayFromBaseline(this as *mut CodeStubAssembler),
                        feedback_offset,
                    );
                    t_2.live()
                },
                true,
            )
        };
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base_CodeAssembler, result);
    }
}

impl ShiftRightLogicalSmi_Generic_BaselineAssembler_GenerateShiftRightLogicalSmi_Generic_BaselineImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Context {
        CodeStubAssembler::LoadContextFromBaseline((*this).this_ as *mut CodeStubAssembler)
    }
}

impl ShiftRightLogicalSmi_Generic_BaselineAssembler {
    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn UncheckedParameter_IntPtrT(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_IntPtrT {
        CodeAssembler::UncheckedParameter_IntPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseNot_WithFeedbackAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for BitwiseNot_WithFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseNot_WithFeedbackAssembler) { BitwiseNot_WithFeedbackAssembler::dtor(this) }
}

impl BitwiseNot_WithFeedbackAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateBitwiseNot_WithFeedbackImpl(this: *mut Self) {
        let value = Self::Parameter_Object(
            this,
            UnaryOp_WithEmbeddedFeedbackDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_751ec.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            UnaryOp_WithEmbeddedFeedbackDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_751ec.p() }),
        );
        let bytecode_array = Self::Parameter_BytecodeArray(
            this,
            UnaryOp_WithEmbeddedFeedbackDescriptor::kBytecodeArray,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_751ec.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_IntPtrT(this, UnaryOp_WithEmbeddedFeedbackDescriptor::kFeedbackOffset);
        let mut a = rt::room!(UnaryOpAssembler);
        UnaryOpAssembler::ctor(&raw mut a, CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler));
        let _a = rt::guard(&raw mut a);
        let result: TNode_Object = {
            rt::large_temp!(t_1, __Cr_function_fn_964f8);
            UnaryOpAssembler::MakeEmbeddedFeedbackUpdater(t_1.p(), &raw mut a, bytecode_array, feedback_offset);
            UnaryOpAssembler::Generate_BitwiseNotWithFeedback(&raw mut a, context, value, t_1.live())
        };
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base_CodeAssembler, result);
    }

    #[inline]
    pub unsafe fn Parameter_BytecodeArray(
        this: *mut Self,
        index: UnaryOp_WithEmbeddedFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_BytecodeArray {
        CodeAssembler::Parameter_BytecodeArray(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: UnaryOp_WithEmbeddedFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: UnaryOp_WithEmbeddedFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_IntPtrT(
        this: *mut Self,
        index: UnaryOp_WithEmbeddedFeedbackDescriptor_ParameterIndices,
    ) -> TNode_IntPtrT {
        CodeAssembler::UncheckedParameter_IntPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn BitwiseNot_WithFeedback(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(BitwiseNot_WithFeedbackAssembler);
        BitwiseNot_WithFeedbackAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"BitwiseNot_WithFeedback".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            157,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::BitwiseNot_WithFeedback);
        BitwiseNot_WithFeedbackAssembler::GenerateBitwiseNot_WithFeedbackImpl(&raw mut assembler);
    }

    pub unsafe fn Decrement_WithFeedback(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(Decrement_WithFeedbackAssembler);
        Decrement_WithFeedbackAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Decrement_WithFeedback".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            159,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::Decrement_WithFeedback);
        Decrement_WithFeedbackAssembler::GenerateDecrement_WithFeedbackImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Decrement_WithFeedbackAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for Decrement_WithFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Decrement_WithFeedbackAssembler) { Decrement_WithFeedbackAssembler::dtor(this) }
}

impl Decrement_WithFeedbackAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateDecrement_WithFeedbackImpl(this: *mut Self) {
        let value = Self::Parameter_Object(
            this,
            UnaryOp_WithEmbeddedFeedbackDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_859b8.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            UnaryOp_WithEmbeddedFeedbackDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_859b8.p() }),
        );
        let bytecode_array = Self::Parameter_BytecodeArray(
            this,
            UnaryOp_WithEmbeddedFeedbackDescriptor::kBytecodeArray,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_859b8.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_IntPtrT(this, UnaryOp_WithEmbeddedFeedbackDescriptor::kFeedbackOffset);
        let mut a = rt::room!(UnaryOpAssembler);
        UnaryOpAssembler::ctor(&raw mut a, CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler));
        let _a = rt::guard(&raw mut a);
        let result: TNode_Object = {
            rt::large_temp!(t_1, __Cr_function_fn_964f8);
            UnaryOpAssembler::MakeEmbeddedFeedbackUpdater(t_1.p(), &raw mut a, bytecode_array, feedback_offset);
            UnaryOpAssembler::Generate_DecrementWithFeedback(&raw mut a, context, value, t_1.live())
        };
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base_CodeAssembler, result);
    }

    #[inline]
    pub unsafe fn Parameter_BytecodeArray(
        this: *mut Self,
        index: UnaryOp_WithEmbeddedFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_BytecodeArray {
        CodeAssembler::Parameter_BytecodeArray(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: UnaryOp_WithEmbeddedFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: UnaryOp_WithEmbeddedFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_IntPtrT(
        this: *mut Self,
        index: UnaryOp_WithEmbeddedFeedbackDescriptor_ParameterIndices,
    ) -> TNode_IntPtrT {
        CodeAssembler::UncheckedParameter_IntPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn Increment_WithFeedback(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(Increment_WithFeedbackAssembler);
        Increment_WithFeedbackAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Increment_WithFeedback".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            160,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::Increment_WithFeedback);
        Increment_WithFeedbackAssembler::GenerateIncrement_WithFeedbackImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Increment_WithFeedbackAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for Increment_WithFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Increment_WithFeedbackAssembler) { Increment_WithFeedbackAssembler::dtor(this) }
}

impl Increment_WithFeedbackAssembler {
    pub unsafe fn GenerateIncrement_WithFeedbackImpl(this: *mut Self) {
        let value = Self::Parameter_Object(
            this,
            UnaryOp_WithEmbeddedFeedbackDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f9eec.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            UnaryOp_WithEmbeddedFeedbackDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f9eec.p() }),
        );
        let bytecode_array = Self::Parameter_BytecodeArray(
            this,
            UnaryOp_WithEmbeddedFeedbackDescriptor::kBytecodeArray,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f9eec.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_IntPtrT(this, UnaryOp_WithEmbeddedFeedbackDescriptor::kFeedbackOffset);
        let mut a = rt::room!(UnaryOpAssembler);
        UnaryOpAssembler::ctor(&raw mut a, CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler));
        let _a = rt::guard(&raw mut a);
        let result: TNode_Object = {
            rt::large_temp!(t_1, __Cr_function_fn_964f8);
            UnaryOpAssembler::MakeEmbeddedFeedbackUpdater(t_1.p(), &raw mut a, bytecode_array, feedback_offset);
            UnaryOpAssembler::Generate_IncrementWithFeedback(&raw mut a, context, value, t_1.live())
        };
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base_CodeAssembler, result);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_BytecodeArray(
        this: *mut Self,
        index: UnaryOp_WithEmbeddedFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_BytecodeArray {
        CodeAssembler::Parameter_BytecodeArray(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: UnaryOp_WithEmbeddedFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: UnaryOp_WithEmbeddedFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_IntPtrT(
        this: *mut Self,
        index: UnaryOp_WithEmbeddedFeedbackDescriptor_ParameterIndices,
    ) -> TNode_IntPtrT {
        CodeAssembler::UncheckedParameter_IntPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn Negate_WithFeedback(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(Negate_WithFeedbackAssembler);
        Negate_WithFeedbackAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Negate_WithFeedback".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            161,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::Negate_WithFeedback);
        Negate_WithFeedbackAssembler::GenerateNegate_WithFeedbackImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Negate_WithFeedbackAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for Negate_WithFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Negate_WithFeedbackAssembler) { Negate_WithFeedbackAssembler::dtor(this) }
}

impl Negate_WithFeedbackAssembler {
    pub unsafe fn GenerateNegate_WithFeedbackImpl(this: *mut Self) {
        let value = Self::Parameter_Object(
            this,
            UnaryOp_WithEmbeddedFeedbackDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_927d4.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            UnaryOp_WithEmbeddedFeedbackDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_927d4.p() }),
        );
        let bytecode_array = Self::Parameter_BytecodeArray(
            this,
            UnaryOp_WithEmbeddedFeedbackDescriptor::kBytecodeArray,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_927d4.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_IntPtrT(this, UnaryOp_WithEmbeddedFeedbackDescriptor::kFeedbackOffset);
        let mut a = rt::room!(UnaryOpAssembler);
        UnaryOpAssembler::ctor(&raw mut a, CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler));
        let _a = rt::guard(&raw mut a);
        let result: TNode_Object = {
            rt::large_temp!(t_1, __Cr_function_fn_964f8);
            UnaryOpAssembler::MakeEmbeddedFeedbackUpdater(t_1.p(), &raw mut a, bytecode_array, feedback_offset);
            UnaryOpAssembler::Generate_NegateWithFeedback(&raw mut a, context, value, t_1.live())
        };
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base_CodeAssembler, result);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_BytecodeArray(
        this: *mut Self,
        index: UnaryOp_WithEmbeddedFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_BytecodeArray {
        CodeAssembler::Parameter_BytecodeArray(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: UnaryOp_WithEmbeddedFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: UnaryOp_WithEmbeddedFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_IntPtrT(
        this: *mut Self,
        index: UnaryOp_WithEmbeddedFeedbackDescriptor_ParameterIndices,
    ) -> TNode_IntPtrT {
        CodeAssembler::UncheckedParameter_IntPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseNot_Generic_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for BitwiseNot_Generic_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseNot_Generic_BaselineAssembler) {
        BitwiseNot_Generic_BaselineAssembler::dtor(this)
    }
}

impl BitwiseNot_Generic_BaselineAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateBitwiseNot_Generic_BaselineImpl(this: *mut Self) {
        let value = Self::Parameter_Object(
            this,
            UnaryOp_WithEmbeddedFeedbackOffsetDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ae06d.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_IntPtrT(this, UnaryOp_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        let mut a = rt::room!(UnaryOpAssembler);
        UnaryOpAssembler::ctor(&raw mut a, CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler));
        let _a = rt::guard(&raw mut a);
        let result: TNode_Object = {
            rt::large_temp!(t_1, __Cr_function_fn_964f8);
            UnaryOpAssembler::Generate_BitwiseNotWithFeedback(
                &raw mut a,
                CodeStubAssembler::LoadContextFromBaseline(this as *mut CodeStubAssembler),
                value,
                {
                    UnaryOpAssembler::MakeEmbeddedFeedbackUpdater(
                        t_1.p(),
                        &raw mut a,
                        CodeStubAssembler::LoadBytecodeArrayFromBaseline(this as *mut CodeStubAssembler),
                        feedback_offset,
                    );
                    t_1.live()
                },
            )
        };
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base_CodeAssembler, result);
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: UnaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_IntPtrT(
        this: *mut Self,
        index: UnaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_IntPtrT {
        CodeAssembler::UncheckedParameter_IntPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn BitwiseNot_Generic_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(BitwiseNot_Generic_BaselineAssembler);
        BitwiseNot_Generic_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"BitwiseNot_Generic_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            176,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::BitwiseNot_Generic_Baseline);
        BitwiseNot_Generic_BaselineAssembler::GenerateBitwiseNot_Generic_BaselineImpl(&raw mut assembler);
    }

    pub unsafe fn Decrement_Generic_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(Decrement_Generic_BaselineAssembler);
        Decrement_Generic_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Decrement_Generic_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            177,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::Decrement_Generic_Baseline);
        Decrement_Generic_BaselineAssembler::GenerateDecrement_Generic_BaselineImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Decrement_Generic_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for Decrement_Generic_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Decrement_Generic_BaselineAssembler) {
        Decrement_Generic_BaselineAssembler::dtor(this)
    }
}

impl Decrement_Generic_BaselineAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateDecrement_Generic_BaselineImpl(this: *mut Self) {
        let value = Self::Parameter_Object(
            this,
            UnaryOp_WithEmbeddedFeedbackOffsetDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_6de35.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_IntPtrT(this, UnaryOp_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        let mut a = rt::room!(UnaryOpAssembler);
        UnaryOpAssembler::ctor(&raw mut a, CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler));
        let _a = rt::guard(&raw mut a);
        let result: TNode_Object = {
            rt::large_temp!(t_1, __Cr_function_fn_964f8);
            UnaryOpAssembler::Generate_DecrementWithFeedback(
                &raw mut a,
                CodeStubAssembler::LoadContextFromBaseline(this as *mut CodeStubAssembler),
                value,
                {
                    UnaryOpAssembler::MakeEmbeddedFeedbackUpdater(
                        t_1.p(),
                        &raw mut a,
                        CodeStubAssembler::LoadBytecodeArrayFromBaseline(this as *mut CodeStubAssembler),
                        feedback_offset,
                    );
                    t_1.live()
                },
            )
        };
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base_CodeAssembler, result);
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: UnaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_IntPtrT(
        this: *mut Self,
        index: UnaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_IntPtrT {
        CodeAssembler::UncheckedParameter_IntPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn Increment_Generic_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(Increment_Generic_BaselineAssembler);
        Increment_Generic_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Increment_Generic_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            178,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::Increment_Generic_Baseline);
        Increment_Generic_BaselineAssembler::GenerateIncrement_Generic_BaselineImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Increment_Generic_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for Increment_Generic_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Increment_Generic_BaselineAssembler) {
        Increment_Generic_BaselineAssembler::dtor(this)
    }
}

impl Increment_Generic_BaselineAssembler {
    pub unsafe fn GenerateIncrement_Generic_BaselineImpl(this: *mut Self) {
        let value = Self::Parameter_Object(
            this,
            UnaryOp_WithEmbeddedFeedbackOffsetDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c2f79.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_IntPtrT(this, UnaryOp_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        let mut a = rt::room!(UnaryOpAssembler);
        UnaryOpAssembler::ctor(&raw mut a, CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler));
        let _a = rt::guard(&raw mut a);
        let result: TNode_Object = {
            rt::large_temp!(t_1, __Cr_function_fn_964f8);
            UnaryOpAssembler::Generate_IncrementWithFeedback(
                &raw mut a,
                CodeStubAssembler::LoadContextFromBaseline(this as *mut CodeStubAssembler),
                value,
                {
                    UnaryOpAssembler::MakeEmbeddedFeedbackUpdater(
                        t_1.p(),
                        &raw mut a,
                        CodeStubAssembler::LoadBytecodeArrayFromBaseline(this as *mut CodeStubAssembler),
                        feedback_offset,
                    );
                    t_1.live()
                },
            )
        };
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base_CodeAssembler, result);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: UnaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_IntPtrT(
        this: *mut Self,
        index: UnaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_IntPtrT {
        CodeAssembler::UncheckedParameter_IntPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn Negate_Generic_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(Negate_Generic_BaselineAssembler);
        Negate_Generic_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Negate_Generic_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            179,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::Negate_Generic_Baseline);
        Negate_Generic_BaselineAssembler::GenerateNegate_Generic_BaselineImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Negate_Generic_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for Negate_Generic_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Negate_Generic_BaselineAssembler) { Negate_Generic_BaselineAssembler::dtor(this) }
}

impl Negate_Generic_BaselineAssembler {
    pub unsafe fn GenerateNegate_Generic_BaselineImpl(this: *mut Self) {
        let value = Self::Parameter_Object(
            this,
            UnaryOp_WithEmbeddedFeedbackOffsetDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_15a7d.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_IntPtrT(this, UnaryOp_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        let mut a = rt::room!(UnaryOpAssembler);
        UnaryOpAssembler::ctor(&raw mut a, CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler));
        let _a = rt::guard(&raw mut a);
        let result: TNode_Object = {
            rt::large_temp!(t_1, __Cr_function_fn_964f8);
            UnaryOpAssembler::Generate_NegateWithFeedback(
                &raw mut a,
                CodeStubAssembler::LoadContextFromBaseline(this as *mut CodeStubAssembler),
                value,
                {
                    UnaryOpAssembler::MakeEmbeddedFeedbackUpdater(
                        t_1.p(),
                        &raw mut a,
                        CodeStubAssembler::LoadBytecodeArrayFromBaseline(this as *mut CodeStubAssembler),
                        feedback_offset,
                    );
                    t_1.live()
                },
            )
        };
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base_CodeAssembler, result);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: UnaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_IntPtrT(
        this: *mut Self,
        index: UnaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_IntPtrT {
        CodeAssembler::UncheckedParameter_IntPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn LessThan_WithEmbeddedFeedback(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(LessThan_WithEmbeddedFeedbackAssembler);
        LessThan_WithEmbeddedFeedbackAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"LessThan_WithEmbeddedFeedback".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            213,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::LessThan_WithEmbeddedFeedback);
        LessThan_WithEmbeddedFeedbackAssembler::GenerateLessThan_WithEmbeddedFeedbackImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LessThan_WithEmbeddedFeedbackAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for LessThan_WithEmbeddedFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LessThan_WithEmbeddedFeedbackAssembler) {
        LessThan_WithEmbeddedFeedbackAssembler::dtor(this)
    }
}

impl LessThan_WithEmbeddedFeedbackAssembler {
    pub unsafe fn GenerateLessThan_WithEmbeddedFeedbackImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            Compare_WithEmbeddedFeedbackDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f328a.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            Compare_WithEmbeddedFeedbackDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f328a.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            Compare_WithEmbeddedFeedbackDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f328a.p() }),
        );
        let bytecode_array = Self::Parameter_BytecodeArray(
            this,
            Compare_WithEmbeddedFeedbackDescriptor::kBytecodeArray,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f328a.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_IntPtrT(this, Compare_WithEmbeddedFeedbackDescriptor::kFeedbackOffset);
        let mut var_type_feedback = rt::room!(TypedCodeAssemblerVariable_Smi);
        TypedCodeAssemblerVariable_Smi::ctor(&raw mut var_type_feedback, &raw mut (*this).base.base_CodeAssembler);
        let _var_type_feedback = rt::guard(&raw mut var_type_feedback);
        let mut var_exception = rt::room!(TypedCodeAssemblerVariable_Object);
        TypedCodeAssemblerVariable_Object::ctor(&raw mut var_exception, &raw mut (*this).base.base_CodeAssembler);
        let _var_exception = rt::guard(&raw mut var_exception);
        let mut if_exception = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_exception,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_exception = rt::guard(&raw mut if_exception);
        let mut result = TNode_Boolean::new();
        {
            let mut handler = rt::room!(ScopedExceptionHandler);
            ScopedExceptionHandler::ctor_CodeAssemblerLabel_ptr(
                &raw mut handler,
                &raw mut (*this).base.base_CodeAssembler,
                &raw mut if_exception,
                &raw mut var_exception,
            );
            let _handler = rt::guard(&raw mut handler);
            result = CodeStubAssembler::RelationalComparison(
                this as *mut CodeStubAssembler,
                operation::kLessThan,
                lhs,
                rhs,
                context,
                &raw mut var_type_feedback,
            );
        }
        CodeStubAssembler::UpdateEmbeddedFeedback_CompareOperationFeedback(
            this as *mut CodeStubAssembler,
            TypedCodeAssemblerVariable_Smi::value(&raw const var_type_feedback),
            bytecode_array,
            feedback_offset,
        );
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base_CodeAssembler, TNode_Object::new_Boolean(result));
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_exception);
        CodeStubAssembler::UpdateEmbeddedFeedback_CompareOperationFeedback(
            this as *mut CodeStubAssembler,
            TypedCodeAssemblerVariable_Smi::value(&raw const var_type_feedback),
            bytecode_array,
            feedback_offset,
        );
        CodeAssembler::CallRuntime_Object_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kReThrow,
            TNode_Object::new_Context(context),
            TypedCodeAssemblerVariable_Object::value(&raw const var_exception),
        );
        CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_BytecodeArray(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_BytecodeArray {
        CodeAssembler::Parameter_BytecodeArray(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_IntPtrT(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackDescriptor_ParameterIndices,
    ) -> TNode_IntPtrT {
        CodeAssembler::UncheckedParameter_IntPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn LessThanOrEqual_WithEmbeddedFeedback(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(LessThanOrEqual_WithEmbeddedFeedbackAssembler);
        LessThanOrEqual_WithEmbeddedFeedbackAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"LessThanOrEqual_WithEmbeddedFeedback".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            214,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::LessThanOrEqual_WithEmbeddedFeedback);
        LessThanOrEqual_WithEmbeddedFeedbackAssembler::GenerateLessThanOrEqual_WithEmbeddedFeedbackImpl(
            &raw mut assembler,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LessThanOrEqual_WithEmbeddedFeedbackAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for LessThanOrEqual_WithEmbeddedFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LessThanOrEqual_WithEmbeddedFeedbackAssembler) {
        LessThanOrEqual_WithEmbeddedFeedbackAssembler::dtor(this)
    }
}

impl LessThanOrEqual_WithEmbeddedFeedbackAssembler {
    pub unsafe fn GenerateLessThanOrEqual_WithEmbeddedFeedbackImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            Compare_WithEmbeddedFeedbackDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ea990.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            Compare_WithEmbeddedFeedbackDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ea990.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            Compare_WithEmbeddedFeedbackDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ea990.p() }),
        );
        let bytecode_array = Self::Parameter_BytecodeArray(
            this,
            Compare_WithEmbeddedFeedbackDescriptor::kBytecodeArray,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ea990.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_IntPtrT(this, Compare_WithEmbeddedFeedbackDescriptor::kFeedbackOffset);
        let mut var_type_feedback = rt::room!(TypedCodeAssemblerVariable_Smi);
        TypedCodeAssemblerVariable_Smi::ctor(&raw mut var_type_feedback, &raw mut (*this).base.base_CodeAssembler);
        let _var_type_feedback = rt::guard(&raw mut var_type_feedback);
        let mut var_exception = rt::room!(TypedCodeAssemblerVariable_Object);
        TypedCodeAssemblerVariable_Object::ctor(&raw mut var_exception, &raw mut (*this).base.base_CodeAssembler);
        let _var_exception = rt::guard(&raw mut var_exception);
        let mut if_exception = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_exception,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_exception = rt::guard(&raw mut if_exception);
        let mut result = TNode_Boolean::new();
        {
            let mut handler = rt::room!(ScopedExceptionHandler);
            ScopedExceptionHandler::ctor_CodeAssemblerLabel_ptr(
                &raw mut handler,
                &raw mut (*this).base.base_CodeAssembler,
                &raw mut if_exception,
                &raw mut var_exception,
            );
            let _handler = rt::guard(&raw mut handler);
            result = CodeStubAssembler::RelationalComparison(
                this as *mut CodeStubAssembler,
                operation::kLessThanOrEqual,
                lhs,
                rhs,
                context,
                &raw mut var_type_feedback,
            );
        }
        CodeStubAssembler::UpdateEmbeddedFeedback_CompareOperationFeedback(
            this as *mut CodeStubAssembler,
            TypedCodeAssemblerVariable_Smi::value(&raw const var_type_feedback),
            bytecode_array,
            feedback_offset,
        );
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base_CodeAssembler, TNode_Object::new_Boolean(result));
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_exception);
        CodeStubAssembler::UpdateEmbeddedFeedback_CompareOperationFeedback(
            this as *mut CodeStubAssembler,
            TypedCodeAssemblerVariable_Smi::value(&raw const var_type_feedback),
            bytecode_array,
            feedback_offset,
        );
        CodeAssembler::CallRuntime_Object_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kReThrow,
            TNode_Object::new_Context(context),
            TypedCodeAssemblerVariable_Object::value(&raw const var_exception),
        );
        CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_BytecodeArray(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_BytecodeArray {
        CodeAssembler::Parameter_BytecodeArray(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_IntPtrT(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackDescriptor_ParameterIndices,
    ) -> TNode_IntPtrT {
        CodeAssembler::UncheckedParameter_IntPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn GreaterThan_WithEmbeddedFeedback(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(GreaterThan_WithEmbeddedFeedbackAssembler);
        GreaterThan_WithEmbeddedFeedbackAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"GreaterThan_WithEmbeddedFeedback".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            215,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::GreaterThan_WithEmbeddedFeedback);
        GreaterThan_WithEmbeddedFeedbackAssembler::GenerateGreaterThan_WithEmbeddedFeedbackImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GreaterThan_WithEmbeddedFeedbackAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for GreaterThan_WithEmbeddedFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GreaterThan_WithEmbeddedFeedbackAssembler) {
        GreaterThan_WithEmbeddedFeedbackAssembler::dtor(this)
    }
}

impl GreaterThan_WithEmbeddedFeedbackAssembler {
    pub unsafe fn GenerateGreaterThan_WithEmbeddedFeedbackImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            Compare_WithEmbeddedFeedbackDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_4a455.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            Compare_WithEmbeddedFeedbackDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_4a455.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            Compare_WithEmbeddedFeedbackDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_4a455.p() }),
        );
        let bytecode_array = Self::Parameter_BytecodeArray(
            this,
            Compare_WithEmbeddedFeedbackDescriptor::kBytecodeArray,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_4a455.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_IntPtrT(this, Compare_WithEmbeddedFeedbackDescriptor::kFeedbackOffset);
        let mut var_type_feedback = rt::room!(TypedCodeAssemblerVariable_Smi);
        TypedCodeAssemblerVariable_Smi::ctor(&raw mut var_type_feedback, &raw mut (*this).base.base_CodeAssembler);
        let _var_type_feedback = rt::guard(&raw mut var_type_feedback);
        let mut var_exception = rt::room!(TypedCodeAssemblerVariable_Object);
        TypedCodeAssemblerVariable_Object::ctor(&raw mut var_exception, &raw mut (*this).base.base_CodeAssembler);
        let _var_exception = rt::guard(&raw mut var_exception);
        let mut if_exception = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_exception,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_exception = rt::guard(&raw mut if_exception);
        let mut result = TNode_Boolean::new();
        {
            let mut handler = rt::room!(ScopedExceptionHandler);
            ScopedExceptionHandler::ctor_CodeAssemblerLabel_ptr(
                &raw mut handler,
                &raw mut (*this).base.base_CodeAssembler,
                &raw mut if_exception,
                &raw mut var_exception,
            );
            let _handler = rt::guard(&raw mut handler);
            result = CodeStubAssembler::RelationalComparison(
                this as *mut CodeStubAssembler,
                operation::kGreaterThan,
                lhs,
                rhs,
                context,
                &raw mut var_type_feedback,
            );
        }
        CodeStubAssembler::UpdateEmbeddedFeedback_CompareOperationFeedback(
            this as *mut CodeStubAssembler,
            TypedCodeAssemblerVariable_Smi::value(&raw const var_type_feedback),
            bytecode_array,
            feedback_offset,
        );
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base_CodeAssembler, TNode_Object::new_Boolean(result));
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_exception);
        CodeStubAssembler::UpdateEmbeddedFeedback_CompareOperationFeedback(
            this as *mut CodeStubAssembler,
            TypedCodeAssemblerVariable_Smi::value(&raw const var_type_feedback),
            bytecode_array,
            feedback_offset,
        );
        CodeAssembler::CallRuntime_Object_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kReThrow,
            TNode_Object::new_Context(context),
            TypedCodeAssemblerVariable_Object::value(&raw const var_exception),
        );
        CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_BytecodeArray(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_BytecodeArray {
        CodeAssembler::Parameter_BytecodeArray(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_IntPtrT(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackDescriptor_ParameterIndices,
    ) -> TNode_IntPtrT {
        CodeAssembler::UncheckedParameter_IntPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn GreaterThanOrEqual_WithEmbeddedFeedback(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(GreaterThanOrEqual_WithEmbeddedFeedbackAssembler);
        GreaterThanOrEqual_WithEmbeddedFeedbackAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"GreaterThanOrEqual_WithEmbeddedFeedback".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            216,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::GreaterThanOrEqual_WithEmbeddedFeedback);
        GreaterThanOrEqual_WithEmbeddedFeedbackAssembler::GenerateGreaterThanOrEqual_WithEmbeddedFeedbackImpl(
            &raw mut assembler,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GreaterThanOrEqual_WithEmbeddedFeedbackAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for GreaterThanOrEqual_WithEmbeddedFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GreaterThanOrEqual_WithEmbeddedFeedbackAssembler) {
        GreaterThanOrEqual_WithEmbeddedFeedbackAssembler::dtor(this)
    }
}

impl GreaterThanOrEqual_WithEmbeddedFeedbackAssembler {
    pub unsafe fn GenerateGreaterThanOrEqual_WithEmbeddedFeedbackImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            Compare_WithEmbeddedFeedbackDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_decd9.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            Compare_WithEmbeddedFeedbackDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_decd9.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            Compare_WithEmbeddedFeedbackDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_decd9.p() }),
        );
        let bytecode_array = Self::Parameter_BytecodeArray(
            this,
            Compare_WithEmbeddedFeedbackDescriptor::kBytecodeArray,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_decd9.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_IntPtrT(this, Compare_WithEmbeddedFeedbackDescriptor::kFeedbackOffset);
        let mut var_type_feedback = rt::room!(TypedCodeAssemblerVariable_Smi);
        TypedCodeAssemblerVariable_Smi::ctor(&raw mut var_type_feedback, &raw mut (*this).base.base_CodeAssembler);
        let _var_type_feedback = rt::guard(&raw mut var_type_feedback);
        let mut var_exception = rt::room!(TypedCodeAssemblerVariable_Object);
        TypedCodeAssemblerVariable_Object::ctor(&raw mut var_exception, &raw mut (*this).base.base_CodeAssembler);
        let _var_exception = rt::guard(&raw mut var_exception);
        let mut if_exception = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_exception,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_exception = rt::guard(&raw mut if_exception);
        let mut result = TNode_Boolean::new();
        {
            let mut handler = rt::room!(ScopedExceptionHandler);
            ScopedExceptionHandler::ctor_CodeAssemblerLabel_ptr(
                &raw mut handler,
                &raw mut (*this).base.base_CodeAssembler,
                &raw mut if_exception,
                &raw mut var_exception,
            );
            let _handler = rt::guard(&raw mut handler);
            result = CodeStubAssembler::RelationalComparison(
                this as *mut CodeStubAssembler,
                operation::kGreaterThanOrEqual,
                lhs,
                rhs,
                context,
                &raw mut var_type_feedback,
            );
        }
        CodeStubAssembler::UpdateEmbeddedFeedback_CompareOperationFeedback(
            this as *mut CodeStubAssembler,
            TypedCodeAssemblerVariable_Smi::value(&raw const var_type_feedback),
            bytecode_array,
            feedback_offset,
        );
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base_CodeAssembler, TNode_Object::new_Boolean(result));
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_exception);
        CodeStubAssembler::UpdateEmbeddedFeedback_CompareOperationFeedback(
            this as *mut CodeStubAssembler,
            TypedCodeAssemblerVariable_Smi::value(&raw const var_type_feedback),
            bytecode_array,
            feedback_offset,
        );
        CodeAssembler::CallRuntime_Object_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kReThrow,
            TNode_Object::new_Context(context),
            TypedCodeAssemblerVariable_Object::value(&raw const var_exception),
        );
        CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_BytecodeArray(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_BytecodeArray {
        CodeAssembler::Parameter_BytecodeArray(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_IntPtrT(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackDescriptor_ParameterIndices,
    ) -> TNode_IntPtrT {
        CodeAssembler::UncheckedParameter_IntPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LessThan_Generic_BaselineAssembler_GenerateLessThan_Generic_BaselineImpl_Lambda {
    pub this_: *mut LessThan_Generic_BaselineAssembler,
}

impl Generate {
    pub unsafe fn LessThan_Generic_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(LessThan_Generic_BaselineAssembler);
        LessThan_Generic_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"LessThan_Generic_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            251,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::LessThan_Generic_Baseline);
        LessThan_Generic_BaselineAssembler::GenerateLessThan_Generic_BaselineImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LessThan_Generic_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for LessThan_Generic_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LessThan_Generic_BaselineAssembler) { LessThan_Generic_BaselineAssembler::dtor(this) }
}

impl LessThan_Generic_BaselineAssembler {
    pub unsafe fn GenerateLessThan_Generic_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            Compare_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c77cd.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            Compare_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c77cd.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_IntPtrT(this, Compare_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        let mut var_type_feedback = rt::room!(TypedCodeAssemblerVariable_Smi);
        TypedCodeAssemblerVariable_Smi::ctor(&raw mut var_type_feedback, &raw mut (*this).base.base_CodeAssembler);
        let _var_type_feedback = rt::guard(&raw mut var_type_feedback);
        let mut var_exception = rt::room!(TypedCodeAssemblerVariable_Object);
        TypedCodeAssemblerVariable_Object::ctor(&raw mut var_exception, &raw mut (*this).base.base_CodeAssembler);
        let _var_exception = rt::guard(&raw mut var_exception);
        let mut if_exception = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_exception,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_exception = rt::guard(&raw mut if_exception);
        let mut result = TNode_Boolean::new();
        {
            let mut handler = rt::room!(ScopedExceptionHandler);
            ScopedExceptionHandler::ctor_CodeAssemblerLabel_ptr(
                &raw mut handler,
                &raw mut (*this).base.base_CodeAssembler,
                &raw mut if_exception,
                &raw mut var_exception,
            );
            let _handler = rt::guard(&raw mut handler);
            {
                rt::large_temp!(t_1, __Cr_function_fn_baa93);
                __Cr_function_fn_baa93::__Cr_ctor_Lambda_void_Lambda_647_f6717(
                    t_1.p(),
                    LessThan_Generic_BaselineAssembler_GenerateLessThan_Generic_BaselineImpl_Lambda { this_: this },
                );
                result = CodeStubAssembler::RelationalComparison_function_fn_ref(
                    this as *mut CodeStubAssembler,
                    operation::kLessThan,
                    lhs,
                    rhs,
                    t_1.live(),
                    &raw mut var_type_feedback,
                );
            }
        }
        let mut bytecode_array = CodeStubAssembler::LoadBytecodeArrayFromBaseline(this as *mut CodeStubAssembler);
        CodeStubAssembler::UpdateEmbeddedFeedback_CompareOperationFeedback(
            this as *mut CodeStubAssembler,
            TypedCodeAssemblerVariable_Smi::value(&raw const var_type_feedback),
            bytecode_array,
            feedback_offset,
        );
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base_CodeAssembler, TNode_Object::new_Boolean(result));
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_exception);
        bytecode_array = CodeStubAssembler::LoadBytecodeArrayFromBaseline(this as *mut CodeStubAssembler);
        CodeStubAssembler::UpdateEmbeddedFeedback_CompareOperationFeedback(
            this as *mut CodeStubAssembler,
            TypedCodeAssemblerVariable_Smi::value(&raw const var_type_feedback),
            bytecode_array,
            feedback_offset,
        );
        CodeAssembler::CallRuntime_Object_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kReThrow,
            TNode_Object::new_Context(CodeStubAssembler::LoadContextFromBaseline(this as *mut CodeStubAssembler)),
            TypedCodeAssemblerVariable_Object::value(&raw const var_exception),
        );
        CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
    }
}

impl LessThan_Generic_BaselineAssembler_GenerateLessThan_Generic_BaselineImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Context {
        CodeStubAssembler::LoadContextFromBaseline((*this).this_ as *mut CodeStubAssembler)
    }
}

impl LessThan_Generic_BaselineAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_IntPtrT(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_IntPtrT {
        CodeAssembler::UncheckedParameter_IntPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LessThanOrEqual_Generic_BaselineAssembler_GenerateLessThanOrEqual_Generic_BaselineImpl_Lambda {
    pub this_: *mut LessThanOrEqual_Generic_BaselineAssembler,
}

impl Generate {
    pub unsafe fn LessThanOrEqual_Generic_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(LessThanOrEqual_Generic_BaselineAssembler);
        LessThanOrEqual_Generic_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"LessThanOrEqual_Generic_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            252,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::LessThanOrEqual_Generic_Baseline);
        LessThanOrEqual_Generic_BaselineAssembler::GenerateLessThanOrEqual_Generic_BaselineImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LessThanOrEqual_Generic_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for LessThanOrEqual_Generic_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LessThanOrEqual_Generic_BaselineAssembler) {
        LessThanOrEqual_Generic_BaselineAssembler::dtor(this)
    }
}

impl LessThanOrEqual_Generic_BaselineAssembler {
    pub unsafe fn GenerateLessThanOrEqual_Generic_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            Compare_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_eb15c.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            Compare_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_eb15c.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_IntPtrT(this, Compare_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        let mut var_type_feedback = rt::room!(TypedCodeAssemblerVariable_Smi);
        TypedCodeAssemblerVariable_Smi::ctor(&raw mut var_type_feedback, &raw mut (*this).base.base_CodeAssembler);
        let _var_type_feedback = rt::guard(&raw mut var_type_feedback);
        let mut var_exception = rt::room!(TypedCodeAssemblerVariable_Object);
        TypedCodeAssemblerVariable_Object::ctor(&raw mut var_exception, &raw mut (*this).base.base_CodeAssembler);
        let _var_exception = rt::guard(&raw mut var_exception);
        let mut if_exception = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_exception,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_exception = rt::guard(&raw mut if_exception);
        let mut result = TNode_Boolean::new();
        {
            let mut handler = rt::room!(ScopedExceptionHandler);
            ScopedExceptionHandler::ctor_CodeAssemblerLabel_ptr(
                &raw mut handler,
                &raw mut (*this).base.base_CodeAssembler,
                &raw mut if_exception,
                &raw mut var_exception,
            );
            let _handler = rt::guard(&raw mut handler);
            {
                rt::large_temp!(t_1, __Cr_function_fn_baa93);
                __Cr_function_fn_baa93::__Cr_ctor_Lambda_void_Lambda_647_6a679(
                    t_1.p(),
                    LessThanOrEqual_Generic_BaselineAssembler_GenerateLessThanOrEqual_Generic_BaselineImpl_Lambda {
                        this_: this,
                    },
                );
                result = CodeStubAssembler::RelationalComparison_function_fn_ref(
                    this as *mut CodeStubAssembler,
                    operation::kLessThanOrEqual,
                    lhs,
                    rhs,
                    t_1.live(),
                    &raw mut var_type_feedback,
                );
            }
        }
        let mut bytecode_array = CodeStubAssembler::LoadBytecodeArrayFromBaseline(this as *mut CodeStubAssembler);
        CodeStubAssembler::UpdateEmbeddedFeedback_CompareOperationFeedback(
            this as *mut CodeStubAssembler,
            TypedCodeAssemblerVariable_Smi::value(&raw const var_type_feedback),
            bytecode_array,
            feedback_offset,
        );
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base_CodeAssembler, TNode_Object::new_Boolean(result));
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_exception);
        bytecode_array = CodeStubAssembler::LoadBytecodeArrayFromBaseline(this as *mut CodeStubAssembler);
        CodeStubAssembler::UpdateEmbeddedFeedback_CompareOperationFeedback(
            this as *mut CodeStubAssembler,
            TypedCodeAssemblerVariable_Smi::value(&raw const var_type_feedback),
            bytecode_array,
            feedback_offset,
        );
        CodeAssembler::CallRuntime_Object_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kReThrow,
            TNode_Object::new_Context(CodeStubAssembler::LoadContextFromBaseline(this as *mut CodeStubAssembler)),
            TypedCodeAssemblerVariable_Object::value(&raw const var_exception),
        );
        CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
    }
}

impl LessThanOrEqual_Generic_BaselineAssembler_GenerateLessThanOrEqual_Generic_BaselineImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Context {
        CodeStubAssembler::LoadContextFromBaseline((*this).this_ as *mut CodeStubAssembler)
    }
}

impl LessThanOrEqual_Generic_BaselineAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_IntPtrT(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_IntPtrT {
        CodeAssembler::UncheckedParameter_IntPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GreaterThan_Generic_BaselineAssembler_GenerateGreaterThan_Generic_BaselineImpl_Lambda {
    pub this_: *mut GreaterThan_Generic_BaselineAssembler,
}

impl Generate {
    pub unsafe fn GreaterThan_Generic_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(GreaterThan_Generic_BaselineAssembler);
        GreaterThan_Generic_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"GreaterThan_Generic_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            253,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::GreaterThan_Generic_Baseline);
        GreaterThan_Generic_BaselineAssembler::GenerateGreaterThan_Generic_BaselineImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GreaterThan_Generic_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for GreaterThan_Generic_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GreaterThan_Generic_BaselineAssembler) {
        GreaterThan_Generic_BaselineAssembler::dtor(this)
    }
}

impl GreaterThan_Generic_BaselineAssembler {
    pub unsafe fn GenerateGreaterThan_Generic_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            Compare_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c8ce4.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            Compare_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c8ce4.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_IntPtrT(this, Compare_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        let mut var_type_feedback = rt::room!(TypedCodeAssemblerVariable_Smi);
        TypedCodeAssemblerVariable_Smi::ctor(&raw mut var_type_feedback, &raw mut (*this).base.base_CodeAssembler);
        let _var_type_feedback = rt::guard(&raw mut var_type_feedback);
        let mut var_exception = rt::room!(TypedCodeAssemblerVariable_Object);
        TypedCodeAssemblerVariable_Object::ctor(&raw mut var_exception, &raw mut (*this).base.base_CodeAssembler);
        let _var_exception = rt::guard(&raw mut var_exception);
        let mut if_exception = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_exception,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_exception = rt::guard(&raw mut if_exception);
        let mut result = TNode_Boolean::new();
        {
            let mut handler = rt::room!(ScopedExceptionHandler);
            ScopedExceptionHandler::ctor_CodeAssemblerLabel_ptr(
                &raw mut handler,
                &raw mut (*this).base.base_CodeAssembler,
                &raw mut if_exception,
                &raw mut var_exception,
            );
            let _handler = rt::guard(&raw mut handler);
            {
                rt::large_temp!(t_1, __Cr_function_fn_baa93);
                __Cr_function_fn_baa93::__Cr_ctor_Lambda_void_Lambda_647_52fb6(
                    t_1.p(),
                    GreaterThan_Generic_BaselineAssembler_GenerateGreaterThan_Generic_BaselineImpl_Lambda {
                        this_: this,
                    },
                );
                result = CodeStubAssembler::RelationalComparison_function_fn_ref(
                    this as *mut CodeStubAssembler,
                    operation::kGreaterThan,
                    lhs,
                    rhs,
                    t_1.live(),
                    &raw mut var_type_feedback,
                );
            }
        }
        let mut bytecode_array = CodeStubAssembler::LoadBytecodeArrayFromBaseline(this as *mut CodeStubAssembler);
        CodeStubAssembler::UpdateEmbeddedFeedback_CompareOperationFeedback(
            this as *mut CodeStubAssembler,
            TypedCodeAssemblerVariable_Smi::value(&raw const var_type_feedback),
            bytecode_array,
            feedback_offset,
        );
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base_CodeAssembler, TNode_Object::new_Boolean(result));
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_exception);
        bytecode_array = CodeStubAssembler::LoadBytecodeArrayFromBaseline(this as *mut CodeStubAssembler);
        CodeStubAssembler::UpdateEmbeddedFeedback_CompareOperationFeedback(
            this as *mut CodeStubAssembler,
            TypedCodeAssemblerVariable_Smi::value(&raw const var_type_feedback),
            bytecode_array,
            feedback_offset,
        );
        CodeAssembler::CallRuntime_Object_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kReThrow,
            TNode_Object::new_Context(CodeStubAssembler::LoadContextFromBaseline(this as *mut CodeStubAssembler)),
            TypedCodeAssemblerVariable_Object::value(&raw const var_exception),
        );
        CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
    }
}

impl GreaterThan_Generic_BaselineAssembler_GenerateGreaterThan_Generic_BaselineImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Context {
        CodeStubAssembler::LoadContextFromBaseline((*this).this_ as *mut CodeStubAssembler)
    }
}

impl GreaterThan_Generic_BaselineAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_IntPtrT(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_IntPtrT {
        CodeAssembler::UncheckedParameter_IntPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GreaterThanOrEqual_Generic_BaselineAssembler_GenerateGreaterThanOrEqual_Generic_BaselineImpl_Lambda {
    pub this_: *mut GreaterThanOrEqual_Generic_BaselineAssembler,
}

impl Generate {
    pub unsafe fn GreaterThanOrEqual_Generic_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(GreaterThanOrEqual_Generic_BaselineAssembler);
        GreaterThanOrEqual_Generic_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"GreaterThanOrEqual_Generic_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            254,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::GreaterThanOrEqual_Generic_Baseline);
        GreaterThanOrEqual_Generic_BaselineAssembler::GenerateGreaterThanOrEqual_Generic_BaselineImpl(
            &raw mut assembler,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GreaterThanOrEqual_Generic_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for GreaterThanOrEqual_Generic_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GreaterThanOrEqual_Generic_BaselineAssembler) {
        GreaterThanOrEqual_Generic_BaselineAssembler::dtor(this)
    }
}

impl GreaterThanOrEqual_Generic_BaselineAssembler {
    pub unsafe fn GenerateGreaterThanOrEqual_Generic_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            Compare_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_303c7.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            Compare_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_303c7.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_IntPtrT(this, Compare_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        let mut var_type_feedback = rt::room!(TypedCodeAssemblerVariable_Smi);
        TypedCodeAssemblerVariable_Smi::ctor(&raw mut var_type_feedback, &raw mut (*this).base.base_CodeAssembler);
        let _var_type_feedback = rt::guard(&raw mut var_type_feedback);
        let mut var_exception = rt::room!(TypedCodeAssemblerVariable_Object);
        TypedCodeAssemblerVariable_Object::ctor(&raw mut var_exception, &raw mut (*this).base.base_CodeAssembler);
        let _var_exception = rt::guard(&raw mut var_exception);
        let mut if_exception = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_exception,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_exception = rt::guard(&raw mut if_exception);
        let mut result = TNode_Boolean::new();
        {
            let mut handler = rt::room!(ScopedExceptionHandler);
            ScopedExceptionHandler::ctor_CodeAssemblerLabel_ptr(
                &raw mut handler,
                &raw mut (*this).base.base_CodeAssembler,
                &raw mut if_exception,
                &raw mut var_exception,
            );
            let _handler = rt::guard(&raw mut handler);
            {
                rt::large_temp!(t_1, __Cr_function_fn_baa93);
                __Cr_function_fn_baa93::__Cr_ctor_Lambda_void_Lambda_647_cc35b(t_1.p(), GreaterThanOrEqual_Generic_BaselineAssembler_GenerateGreaterThanOrEqual_Generic_BaselineImpl_Lambda { this_: this });
                result = CodeStubAssembler::RelationalComparison_function_fn_ref(
                    this as *mut CodeStubAssembler,
                    operation::kGreaterThanOrEqual,
                    lhs,
                    rhs,
                    t_1.live(),
                    &raw mut var_type_feedback,
                );
            }
        }
        let mut bytecode_array = CodeStubAssembler::LoadBytecodeArrayFromBaseline(this as *mut CodeStubAssembler);
        CodeStubAssembler::UpdateEmbeddedFeedback_CompareOperationFeedback(
            this as *mut CodeStubAssembler,
            TypedCodeAssemblerVariable_Smi::value(&raw const var_type_feedback),
            bytecode_array,
            feedback_offset,
        );
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base_CodeAssembler, TNode_Object::new_Boolean(result));
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_exception);
        bytecode_array = CodeStubAssembler::LoadBytecodeArrayFromBaseline(this as *mut CodeStubAssembler);
        CodeStubAssembler::UpdateEmbeddedFeedback_CompareOperationFeedback(
            this as *mut CodeStubAssembler,
            TypedCodeAssemblerVariable_Smi::value(&raw const var_type_feedback),
            bytecode_array,
            feedback_offset,
        );
        CodeAssembler::CallRuntime_Object_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kReThrow,
            TNode_Object::new_Context(CodeStubAssembler::LoadContextFromBaseline(this as *mut CodeStubAssembler)),
            TypedCodeAssemblerVariable_Object::value(&raw const var_exception),
        );
        CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
    }
}

impl GreaterThanOrEqual_Generic_BaselineAssembler_GenerateGreaterThanOrEqual_Generic_BaselineImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Context {
        CodeStubAssembler::LoadContextFromBaseline((*this).this_ as *mut CodeStubAssembler)
    }
}

impl GreaterThanOrEqual_Generic_BaselineAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_IntPtrT(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_IntPtrT {
        CodeAssembler::UncheckedParameter_IntPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddLhsIsStringConstantInternalizeWithVectorAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for AddLhsIsStringConstantInternalizeWithVectorAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AddLhsIsStringConstantInternalizeWithVectorAssembler) {
        AddLhsIsStringConstantInternalizeWithVectorAssembler::dtor(this)
    }
}

impl AddLhsIsStringConstantInternalizeWithVectorAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateAddLhsIsStringConstantInternalizeWithVectorImpl(this: *mut Self) {
        let left = Self::Parameter_String_(
            this,
            AddStringConstantInternalizeWithVectorDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c9f85.p() }),
        );
        let right = Self::Parameter_Object(
            this,
            AddStringConstantInternalizeWithVectorDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_86b8b.p() }),
        );
        let slot = Self::Parameter_Smi(
            this,
            AddStringConstantInternalizeWithVectorDescriptor::kSlot,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ae819.p() }),
        );
        let mut vector = Self::Parameter_HeapObject(
            this,
            AddStringConstantInternalizeWithVectorDescriptor::kVector,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5d6c3.p() }),
        );
        let mut context = Self::Parameter_Context(
            this,
            AddStringConstantInternalizeWithVectorDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_61dce.p() }),
        );
        let mut binop_asm = rt::room!(BinaryOpAssembler);
        BinaryOpAssembler::ctor(&raw mut binop_asm, CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler));
        let _binop_asm = rt::guard(&raw mut binop_asm);
        let result: TNode_Object = {
            rt::large_temp!(t_1, __Cr_function_fn_baa93);
            rt::large_temp!(t_2, __Cr_function_fn_73995);
            __Cr_function_fn_baa93::__Cr_ctor_Lambda_void_Lambda_647_811d6(t_1.p(), AddLhsIsStringConstantInternalizeWithVectorAssembler_GenerateAddLhsIsStringConstantInternalizeWithVectorImpl_Lambda_266 { context: &raw mut context });
            BinaryOpAssembler::Generate_AddLhsIsStringConstantInternalizeWithFeedback(
                &raw mut binop_asm,
                t_1.live(),
                TNode_Object::new_String_(left),
                right,
                CodeAssembler::Unsigned(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_WordT::new_IntPtrT(CodeStubAssembler::SmiUntag(this as *mut CodeStubAssembler, slot)),
                ),
                {
                    __Cr_function_fn_73995::__Cr_ctor_Lambda_void_Lambda_647_34885(t_2.p(), AddLhsIsStringConstantInternalizeWithVectorAssembler_GenerateAddLhsIsStringConstantInternalizeWithVectorImpl_Lambda_267 { vector: &raw mut vector });
                    t_2.live()
                },
                update_feedback_mode::kGuaranteedFeedback,
                false,
            )
        };
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base_CodeAssembler, result);
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: AddStringConstantInternalizeWithVectorDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_HeapObject(
        this: *mut Self,
        index: AddStringConstantInternalizeWithVectorDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_HeapObject {
        CodeAssembler::Parameter_HeapObject(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: AddStringConstantInternalizeWithVectorDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Smi(
        this: *mut Self,
        index: AddStringConstantInternalizeWithVectorDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Smi {
        CodeAssembler::Parameter_Smi(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_String_(
        this: *mut Self,
        index: AddStringConstantInternalizeWithVectorDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_String_ {
        CodeAssembler::Parameter_String_(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn AddLhsIsStringConstantInternalizeWithVector(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AddLhsIsStringConstantInternalizeWithVectorAssembler);
        AddLhsIsStringConstantInternalizeWithVectorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"AddLhsIsStringConstantInternalizeWithVector".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            257,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut assembler.base,
            builtin::AddLhsIsStringConstantInternalizeWithVector,
        );
        AddLhsIsStringConstantInternalizeWithVectorAssembler::GenerateAddLhsIsStringConstantInternalizeWithVectorImpl(
            &raw mut assembler,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddLhsIsStringConstantInternalizeWithVectorAssembler_GenerateAddLhsIsStringConstantInternalizeWithVectorImpl_Lambda_266
{
    pub context: *mut TNode_Context,
}

impl AddLhsIsStringConstantInternalizeWithVectorAssembler_GenerateAddLhsIsStringConstantInternalizeWithVectorImpl_Lambda_266 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Context { *(*this).context }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddLhsIsStringConstantInternalizeWithVectorAssembler_GenerateAddLhsIsStringConstantInternalizeWithVectorImpl_Lambda_267
{
    pub vector: *mut TNode_HeapObject,
}

impl AddLhsIsStringConstantInternalizeWithVectorAssembler_GenerateAddLhsIsStringConstantInternalizeWithVectorImpl_Lambda_267 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_HeapObject { *(*this).vector }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddLhsIsStringConstantInternalizeTrampolineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for AddLhsIsStringConstantInternalizeTrampolineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AddLhsIsStringConstantInternalizeTrampolineAssembler) {
        AddLhsIsStringConstantInternalizeTrampolineAssembler::dtor(this)
    }
}

impl AddLhsIsStringConstantInternalizeTrampolineAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateAddLhsIsStringConstantInternalizeTrampolineImpl(this: *mut Self) {
        let left = Self::Parameter_String_(
            this,
            AddStringConstantInternalizeTrampolineDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_be28f.p() }),
        );
        let right = Self::Parameter_Object(
            this,
            AddStringConstantInternalizeTrampolineDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a1716.p() }),
        );
        let slot = Self::Parameter_Smi(
            this,
            AddStringConstantInternalizeTrampolineDescriptor::kSlot,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_53b2e.p() }),
        );
        let mut context = Self::Parameter_Context(
            this,
            AddStringConstantInternalizeTrampolineDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f0ad5.p() }),
        );
        let mut binop_asm = rt::room!(BinaryOpAssembler);
        BinaryOpAssembler::ctor(&raw mut binop_asm, CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler));
        let _binop_asm = rt::guard(&raw mut binop_asm);
        let result: TNode_Object = {
            rt::large_temp!(t_1, __Cr_function_fn_baa93);
            rt::large_temp!(t_2, __Cr_function_fn_73995);
            __Cr_function_fn_baa93::__Cr_ctor_Lambda_void_Lambda_647_3f76f(t_1.p(), AddLhsIsStringConstantInternalizeTrampolineAssembler_GenerateAddLhsIsStringConstantInternalizeTrampolineImpl_Lambda_280 { context: &raw mut context });
            BinaryOpAssembler::Generate_AddLhsIsStringConstantInternalizeWithFeedback(
                &raw mut binop_asm,
                t_1.live(),
                TNode_Object::new_String_(left),
                right,
                CodeAssembler::Unsigned(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_WordT::new_IntPtrT(CodeStubAssembler::SmiUntag(this as *mut CodeStubAssembler, slot)),
                ),
                {
                    __Cr_function_fn_73995::__Cr_ctor_Lambda_void_Lambda_647_75060(t_2.p(), AddLhsIsStringConstantInternalizeTrampolineAssembler_GenerateAddLhsIsStringConstantInternalizeTrampolineImpl_Lambda_281 { this_: this });
                    t_2.live()
                },
                update_feedback_mode::kGuaranteedFeedback,
                false,
            )
        };
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base_CodeAssembler, result);
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: AddStringConstantInternalizeTrampolineDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: AddStringConstantInternalizeTrampolineDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Smi(
        this: *mut Self,
        index: AddStringConstantInternalizeTrampolineDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Smi {
        CodeAssembler::Parameter_Smi(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_String_(
        this: *mut Self,
        index: AddStringConstantInternalizeTrampolineDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_String_ {
        CodeAssembler::Parameter_String_(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn AddLhsIsStringConstantInternalizeTrampoline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AddLhsIsStringConstantInternalizeTrampolineAssembler);
        AddLhsIsStringConstantInternalizeTrampolineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"AddLhsIsStringConstantInternalizeTrampoline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            272,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut assembler.base,
            builtin::AddLhsIsStringConstantInternalizeTrampoline,
        );
        AddLhsIsStringConstantInternalizeTrampolineAssembler::GenerateAddLhsIsStringConstantInternalizeTrampolineImpl(
            &raw mut assembler,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddLhsIsStringConstantInternalizeTrampolineAssembler_GenerateAddLhsIsStringConstantInternalizeTrampolineImpl_Lambda_280
{
    pub context: *mut TNode_Context,
}

impl AddLhsIsStringConstantInternalizeTrampolineAssembler_GenerateAddLhsIsStringConstantInternalizeTrampolineImpl_Lambda_280 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Context { *(*this).context }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddLhsIsStringConstantInternalizeTrampolineAssembler_GenerateAddLhsIsStringConstantInternalizeTrampolineImpl_Lambda_281
{
    pub this_: *mut AddLhsIsStringConstantInternalizeTrampolineAssembler,
}

impl AddLhsIsStringConstantInternalizeTrampolineAssembler_GenerateAddLhsIsStringConstantInternalizeTrampolineImpl_Lambda_281 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_FeedbackVector { CodeStubAssembler::LoadFeedbackVectorForStub((*this).this_ as *mut CodeStubAssembler) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddRhsIsStringConstantInternalizeWithVectorAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for AddRhsIsStringConstantInternalizeWithVectorAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AddRhsIsStringConstantInternalizeWithVectorAssembler) {
        AddRhsIsStringConstantInternalizeWithVectorAssembler::dtor(this)
    }
}

impl AddRhsIsStringConstantInternalizeWithVectorAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateAddRhsIsStringConstantInternalizeWithVectorImpl(this: *mut Self) {
        let left = Self::Parameter_Object(
            this,
            AddStringConstantInternalizeWithVectorDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_065e5.p() }),
        );
        let right = Self::Parameter_String_(
            this,
            AddStringConstantInternalizeWithVectorDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7fb19.p() }),
        );
        let slot = Self::Parameter_Smi(
            this,
            AddStringConstantInternalizeWithVectorDescriptor::kSlot,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_2f108.p() }),
        );
        let mut vector = Self::Parameter_HeapObject(
            this,
            AddStringConstantInternalizeWithVectorDescriptor::kVector,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_531ee.p() }),
        );
        let mut context = Self::Parameter_Context(
            this,
            AddStringConstantInternalizeWithVectorDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_fc2b2.p() }),
        );
        let mut binop_asm = rt::room!(BinaryOpAssembler);
        BinaryOpAssembler::ctor(&raw mut binop_asm, CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler));
        let _binop_asm = rt::guard(&raw mut binop_asm);
        let result: TNode_Object = {
            rt::large_temp!(t_1, __Cr_function_fn_baa93);
            rt::large_temp!(t_2, __Cr_function_fn_73995);
            __Cr_function_fn_baa93::__Cr_ctor_Lambda_void_Lambda_647_351f4(t_1.p(), AddRhsIsStringConstantInternalizeWithVectorAssembler_GenerateAddRhsIsStringConstantInternalizeWithVectorImpl_Lambda_295 { context: &raw mut context });
            BinaryOpAssembler::Generate_AddRhsIsStringConstantInternalizeWithFeedback(
                &raw mut binop_asm,
                t_1.live(),
                left,
                TNode_Object::new_String_(right),
                CodeAssembler::Unsigned(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_WordT::new_IntPtrT(CodeStubAssembler::SmiUntag(this as *mut CodeStubAssembler, slot)),
                ),
                {
                    __Cr_function_fn_73995::__Cr_ctor_Lambda_void_Lambda_647_1b7cf(t_2.p(), AddRhsIsStringConstantInternalizeWithVectorAssembler_GenerateAddRhsIsStringConstantInternalizeWithVectorImpl_Lambda_296 { vector: &raw mut vector });
                    t_2.live()
                },
                update_feedback_mode::kGuaranteedFeedback,
                false,
            )
        };
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base_CodeAssembler, result);
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: AddStringConstantInternalizeWithVectorDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_HeapObject(
        this: *mut Self,
        index: AddStringConstantInternalizeWithVectorDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_HeapObject {
        CodeAssembler::Parameter_HeapObject(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: AddStringConstantInternalizeWithVectorDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Smi(
        this: *mut Self,
        index: AddStringConstantInternalizeWithVectorDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Smi {
        CodeAssembler::Parameter_Smi(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_String_(
        this: *mut Self,
        index: AddStringConstantInternalizeWithVectorDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_String_ {
        CodeAssembler::Parameter_String_(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn AddRhsIsStringConstantInternalizeWithVector(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AddRhsIsStringConstantInternalizeWithVectorAssembler);
        AddRhsIsStringConstantInternalizeWithVectorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"AddRhsIsStringConstantInternalizeWithVector".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            286,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut assembler.base,
            builtin::AddRhsIsStringConstantInternalizeWithVector,
        );
        AddRhsIsStringConstantInternalizeWithVectorAssembler::GenerateAddRhsIsStringConstantInternalizeWithVectorImpl(
            &raw mut assembler,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddRhsIsStringConstantInternalizeWithVectorAssembler_GenerateAddRhsIsStringConstantInternalizeWithVectorImpl_Lambda_295
{
    pub context: *mut TNode_Context,
}

impl AddRhsIsStringConstantInternalizeWithVectorAssembler_GenerateAddRhsIsStringConstantInternalizeWithVectorImpl_Lambda_295 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Context { *(*this).context }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddRhsIsStringConstantInternalizeWithVectorAssembler_GenerateAddRhsIsStringConstantInternalizeWithVectorImpl_Lambda_296
{
    pub vector: *mut TNode_HeapObject,
}

impl AddRhsIsStringConstantInternalizeWithVectorAssembler_GenerateAddRhsIsStringConstantInternalizeWithVectorImpl_Lambda_296 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_HeapObject { *(*this).vector }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddRhsIsStringConstantInternalizeTrampolineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for AddRhsIsStringConstantInternalizeTrampolineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AddRhsIsStringConstantInternalizeTrampolineAssembler) {
        AddRhsIsStringConstantInternalizeTrampolineAssembler::dtor(this)
    }
}

impl AddRhsIsStringConstantInternalizeTrampolineAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateAddRhsIsStringConstantInternalizeTrampolineImpl(this: *mut Self) {
        let left = Self::Parameter_Object(
            this,
            AddStringConstantInternalizeTrampolineDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7713c.p() }),
        );
        let right = Self::Parameter_String_(
            this,
            AddStringConstantInternalizeTrampolineDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_95577.p() }),
        );
        let slot = Self::Parameter_Smi(
            this,
            AddStringConstantInternalizeTrampolineDescriptor::kSlot,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1be63.p() }),
        );
        let mut context = Self::Parameter_Context(
            this,
            AddStringConstantInternalizeTrampolineDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b4bf4.p() }),
        );
        let mut binop_asm = rt::room!(BinaryOpAssembler);
        BinaryOpAssembler::ctor(&raw mut binop_asm, CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler));
        let _binop_asm = rt::guard(&raw mut binop_asm);
        let result: TNode_Object = {
            rt::large_temp!(t_1, __Cr_function_fn_baa93);
            rt::large_temp!(t_2, __Cr_function_fn_73995);
            __Cr_function_fn_baa93::__Cr_ctor_Lambda_void_Lambda_647_66761(t_1.p(), AddRhsIsStringConstantInternalizeTrampolineAssembler_GenerateAddRhsIsStringConstantInternalizeTrampolineImpl_Lambda_309 { context: &raw mut context });
            BinaryOpAssembler::Generate_AddRhsIsStringConstantInternalizeWithFeedback(
                &raw mut binop_asm,
                t_1.live(),
                left,
                TNode_Object::new_String_(right),
                CodeAssembler::Unsigned(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_WordT::new_IntPtrT(CodeStubAssembler::SmiUntag(this as *mut CodeStubAssembler, slot)),
                ),
                {
                    __Cr_function_fn_73995::__Cr_ctor_Lambda_void_Lambda_647_01cfe(t_2.p(), AddRhsIsStringConstantInternalizeTrampolineAssembler_GenerateAddRhsIsStringConstantInternalizeTrampolineImpl_Lambda_310 { this_: this });
                    t_2.live()
                },
                update_feedback_mode::kGuaranteedFeedback,
                false,
            )
        };
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base_CodeAssembler, result);
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: AddStringConstantInternalizeTrampolineDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: AddStringConstantInternalizeTrampolineDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Smi(
        this: *mut Self,
        index: AddStringConstantInternalizeTrampolineDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Smi {
        CodeAssembler::Parameter_Smi(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_String_(
        this: *mut Self,
        index: AddStringConstantInternalizeTrampolineDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_String_ {
        CodeAssembler::Parameter_String_(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn AddRhsIsStringConstantInternalizeTrampoline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AddRhsIsStringConstantInternalizeTrampolineAssembler);
        AddRhsIsStringConstantInternalizeTrampolineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"AddRhsIsStringConstantInternalizeTrampoline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            301,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut assembler.base,
            builtin::AddRhsIsStringConstantInternalizeTrampoline,
        );
        AddRhsIsStringConstantInternalizeTrampolineAssembler::GenerateAddRhsIsStringConstantInternalizeTrampolineImpl(
            &raw mut assembler,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddRhsIsStringConstantInternalizeTrampolineAssembler_GenerateAddRhsIsStringConstantInternalizeTrampolineImpl_Lambda_309
{
    pub context: *mut TNode_Context,
}

impl AddRhsIsStringConstantInternalizeTrampolineAssembler_GenerateAddRhsIsStringConstantInternalizeTrampolineImpl_Lambda_309 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Context { *(*this).context }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddRhsIsStringConstantInternalizeTrampolineAssembler_GenerateAddRhsIsStringConstantInternalizeTrampolineImpl_Lambda_310
{
    pub this_: *mut AddRhsIsStringConstantInternalizeTrampolineAssembler,
}

impl AddRhsIsStringConstantInternalizeTrampolineAssembler_GenerateAddRhsIsStringConstantInternalizeTrampolineImpl_Lambda_310 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_FeedbackVector { CodeStubAssembler::LoadFeedbackVectorForStub((*this).this_ as *mut CodeStubAssembler) }
}

impl Generate {
    pub unsafe fn Equal_WithEmbeddedFeedback(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(Equal_WithEmbeddedFeedbackAssembler);
        Equal_WithEmbeddedFeedbackAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Equal_WithEmbeddedFeedback".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            315,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::Equal_WithEmbeddedFeedback);
        Equal_WithEmbeddedFeedbackAssembler::GenerateEqual_WithEmbeddedFeedbackImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Equal_WithEmbeddedFeedbackAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for Equal_WithEmbeddedFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Equal_WithEmbeddedFeedbackAssembler) {
        Equal_WithEmbeddedFeedbackAssembler::dtor(this)
    }
}

impl Equal_WithEmbeddedFeedbackAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateEqual_WithEmbeddedFeedbackImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            Compare_WithEmbeddedFeedbackDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_023a2.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            Compare_WithEmbeddedFeedbackDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_bd8b1.p() }),
        );
        let mut context = Self::Parameter_Context(
            this,
            Compare_WithEmbeddedFeedbackDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ad795.p() }),
        );
        let bytecode_array = Self::Parameter_BytecodeArray(
            this,
            Compare_WithEmbeddedFeedbackDescriptor::kBytecodeArray,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5e422.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_IntPtrT(this, Compare_WithEmbeddedFeedbackDescriptor::kFeedbackOffset);
        let mut var_type_feedback = rt::room!(TypedCodeAssemblerVariable_Smi);
        TypedCodeAssemblerVariable_Smi::ctor(&raw mut var_type_feedback, &raw mut (*this).base.base_CodeAssembler);
        let _var_type_feedback = rt::guard(&raw mut var_type_feedback);
        let mut var_exception = rt::room!(TypedCodeAssemblerVariable_Object);
        TypedCodeAssemblerVariable_Object::ctor(&raw mut var_exception, &raw mut (*this).base.base_CodeAssembler);
        let _var_exception = rt::guard(&raw mut var_exception);
        let mut if_exception = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_exception,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_exception = rt::guard(&raw mut if_exception);
        let mut result = TNode_Boolean::new();
        {
            let mut handler = rt::room!(ScopedExceptionHandler);
            ScopedExceptionHandler::ctor_CodeAssemblerLabel_ptr(
                &raw mut handler,
                &raw mut (*this).base.base_CodeAssembler,
                &raw mut if_exception,
                &raw mut var_exception,
            );
            let _handler = rt::guard(&raw mut handler);
            {
                rt::large_temp!(t_1, __Cr_function_fn_baa93);
                __Cr_function_fn_baa93::__Cr_ctor_Lambda_void_Lambda_647_ea530(
                    t_1.p(),
                    Equal_WithEmbeddedFeedbackAssembler_GenerateEqual_WithEmbeddedFeedbackImpl_Lambda {
                        context: &raw mut context,
                    },
                );
                result = CodeStubAssembler::Equal_function_fn_ref(
                    this as *mut CodeStubAssembler,
                    lhs,
                    rhs,
                    t_1.live(),
                    &raw mut var_type_feedback,
                );
            }
        }
        CodeStubAssembler::UpdateEmbeddedFeedback_CompareOperationFeedback(
            this as *mut CodeStubAssembler,
            TypedCodeAssemblerVariable_Smi::value(&raw const var_type_feedback),
            bytecode_array,
            feedback_offset,
        );
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base_CodeAssembler, TNode_Object::new_Boolean(result));
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_exception);
        CodeStubAssembler::UpdateEmbeddedFeedback_CompareOperationFeedback(
            this as *mut CodeStubAssembler,
            TypedCodeAssemblerVariable_Smi::value(&raw const var_type_feedback),
            bytecode_array,
            feedback_offset,
        );
        CodeAssembler::CallRuntime_Object_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kReThrow,
            TNode_Object::new_Context(CodeStubAssembler::LoadContextFromBaseline(this as *mut CodeStubAssembler)),
            TypedCodeAssemblerVariable_Object::value(&raw const var_exception),
        );
        CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
    }

    #[inline]
    pub unsafe fn Parameter_BytecodeArray(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_BytecodeArray {
        CodeAssembler::Parameter_BytecodeArray(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_IntPtrT(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackDescriptor_ParameterIndices,
    ) -> TNode_IntPtrT {
        CodeAssembler::UncheckedParameter_IntPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Equal_WithEmbeddedFeedbackAssembler_GenerateEqual_WithEmbeddedFeedbackImpl_Lambda {
    pub context: *mut TNode_Context,
}

impl Equal_WithEmbeddedFeedbackAssembler_GenerateEqual_WithEmbeddedFeedbackImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Context { *(*this).context }
}

impl Generate {
    pub unsafe fn StrictEqual_WithEmbeddedFeedback(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(StrictEqual_WithEmbeddedFeedbackAssembler);
        StrictEqual_WithEmbeddedFeedbackAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"StrictEqual_WithEmbeddedFeedback".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            343,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::StrictEqual_WithEmbeddedFeedback);
        StrictEqual_WithEmbeddedFeedbackAssembler::GenerateStrictEqual_WithEmbeddedFeedbackImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrictEqual_WithEmbeddedFeedbackAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for StrictEqual_WithEmbeddedFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StrictEqual_WithEmbeddedFeedbackAssembler) {
        StrictEqual_WithEmbeddedFeedbackAssembler::dtor(this)
    }
}

impl StrictEqual_WithEmbeddedFeedbackAssembler {
    pub unsafe fn GenerateStrictEqual_WithEmbeddedFeedbackImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            Compare_WithEmbeddedFeedbackDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8acbe.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            Compare_WithEmbeddedFeedbackDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7bd9e.p() }),
        );
        let bytecode_array = Self::Parameter_BytecodeArray(
            this,
            Compare_WithEmbeddedFeedbackDescriptor::kBytecodeArray,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f5bdc.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_IntPtrT(this, Compare_WithEmbeddedFeedbackDescriptor::kFeedbackOffset);
        let mut var_type_feedback = rt::room!(TypedCodeAssemblerVariable_Smi);
        TypedCodeAssemblerVariable_Smi::ctor(&raw mut var_type_feedback, &raw mut (*this).base.base_CodeAssembler);
        let _var_type_feedback = rt::guard(&raw mut var_type_feedback);
        let result =
            CodeStubAssembler::StrictEqual(this as *mut CodeStubAssembler, lhs, rhs, &raw mut var_type_feedback);
        CodeStubAssembler::UpdateEmbeddedFeedback_CompareOperationFeedback(
            this as *mut CodeStubAssembler,
            TypedCodeAssemblerVariable_Smi::value(&raw const var_type_feedback),
            bytecode_array,
            feedback_offset,
        );
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base_CodeAssembler, TNode_Object::new_Boolean(result));
    }

    #[inline]
    pub unsafe fn Parameter_BytecodeArray(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_BytecodeArray {
        CodeAssembler::Parameter_BytecodeArray(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn UncheckedParameter_IntPtrT(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackDescriptor_ParameterIndices,
    ) -> TNode_IntPtrT {
        CodeAssembler::UncheckedParameter_IntPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn Equal_Generic_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(Equal_Generic_BaselineAssembler);
        Equal_Generic_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Equal_Generic_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            358,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::Equal_Generic_Baseline);
        Equal_Generic_BaselineAssembler::GenerateEqual_Generic_BaselineImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Equal_Generic_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for Equal_Generic_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Equal_Generic_BaselineAssembler) { Equal_Generic_BaselineAssembler::dtor(this) }
}

impl Equal_Generic_BaselineAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateEqual_Generic_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            Compare_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5bf91.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            Compare_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7ee9b.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_IntPtrT(this, Compare_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        let mut var_type_feedback = rt::room!(TypedCodeAssemblerVariable_Smi);
        TypedCodeAssemblerVariable_Smi::ctor(&raw mut var_type_feedback, &raw mut (*this).base.base_CodeAssembler);
        let _var_type_feedback = rt::guard(&raw mut var_type_feedback);
        let mut var_exception = rt::room!(TypedCodeAssemblerVariable_Object);
        TypedCodeAssemblerVariable_Object::ctor(&raw mut var_exception, &raw mut (*this).base.base_CodeAssembler);
        let _var_exception = rt::guard(&raw mut var_exception);
        let mut if_exception = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_exception,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_exception = rt::guard(&raw mut if_exception);
        let mut result = TNode_Boolean::new();
        {
            let mut handler = rt::room!(ScopedExceptionHandler);
            ScopedExceptionHandler::ctor_CodeAssemblerLabel_ptr(
                &raw mut handler,
                &raw mut (*this).base.base_CodeAssembler,
                &raw mut if_exception,
                &raw mut var_exception,
            );
            let _handler = rt::guard(&raw mut handler);
            {
                rt::large_temp!(t_1, __Cr_function_fn_baa93);
                __Cr_function_fn_baa93::__Cr_ctor_Lambda_void_Lambda_647_a1827(
                    t_1.p(),
                    Equal_Generic_BaselineAssembler_GenerateEqual_Generic_BaselineImpl_Lambda { this_: this },
                );
                result = CodeStubAssembler::Equal_function_fn_ref(
                    this as *mut CodeStubAssembler,
                    lhs,
                    rhs,
                    t_1.live(),
                    &raw mut var_type_feedback,
                );
            }
        }
        let mut bytecode_array = CodeStubAssembler::LoadBytecodeArrayFromBaseline(this as *mut CodeStubAssembler);
        CodeStubAssembler::UpdateEmbeddedFeedback_CompareOperationFeedback(
            this as *mut CodeStubAssembler,
            TypedCodeAssemblerVariable_Smi::value(&raw const var_type_feedback),
            bytecode_array,
            feedback_offset,
        );
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base_CodeAssembler, TNode_Object::new_Boolean(result));
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_exception);
        bytecode_array = CodeStubAssembler::LoadBytecodeArrayFromBaseline(this as *mut CodeStubAssembler);
        CodeStubAssembler::UpdateEmbeddedFeedback_CompareOperationFeedback(
            this as *mut CodeStubAssembler,
            TypedCodeAssemblerVariable_Smi::value(&raw const var_type_feedback),
            bytecode_array,
            feedback_offset,
        );
        CodeAssembler::CallRuntime_Object_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kReThrow,
            TNode_Object::new_Context(CodeStubAssembler::LoadContextFromBaseline(this as *mut CodeStubAssembler)),
            TypedCodeAssemblerVariable_Object::value(&raw const var_exception),
        );
        CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_IntPtrT(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_IntPtrT {
        CodeAssembler::UncheckedParameter_IntPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Equal_Generic_BaselineAssembler_GenerateEqual_Generic_BaselineImpl_Lambda {
    pub this_: *mut Equal_Generic_BaselineAssembler,
}

impl Equal_Generic_BaselineAssembler_GenerateEqual_Generic_BaselineImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Context {
        CodeStubAssembler::LoadContextFromBaseline((*this).this_ as *mut CodeStubAssembler)
    }
}

impl Generate {
    pub unsafe fn StrictEqual_Generic_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(StrictEqual_Generic_BaselineAssembler);
        StrictEqual_Generic_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"StrictEqual_Generic_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            390,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::StrictEqual_Generic_Baseline);
        StrictEqual_Generic_BaselineAssembler::GenerateStrictEqual_Generic_BaselineImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrictEqual_Generic_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for StrictEqual_Generic_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StrictEqual_Generic_BaselineAssembler) {
        StrictEqual_Generic_BaselineAssembler::dtor(this)
    }
}

impl StrictEqual_Generic_BaselineAssembler {
    pub unsafe fn GenerateStrictEqual_Generic_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            Compare_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_08c65.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            Compare_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_936b1.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_IntPtrT(this, Compare_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        let mut var_type_feedback = rt::room!(TypedCodeAssemblerVariable_Smi);
        TypedCodeAssemblerVariable_Smi::ctor(&raw mut var_type_feedback, &raw mut (*this).base.base_CodeAssembler);
        let _var_type_feedback = rt::guard(&raw mut var_type_feedback);
        let result =
            CodeStubAssembler::StrictEqual(this as *mut CodeStubAssembler, lhs, rhs, &raw mut var_type_feedback);
        CodeStubAssembler::UpdateEmbeddedFeedback_CompareOperationFeedback(
            this as *mut CodeStubAssembler,
            TypedCodeAssemblerVariable_Smi::value(&raw const var_type_feedback),
            CodeStubAssembler::LoadBytecodeArrayFromBaseline(this as *mut CodeStubAssembler),
            feedback_offset,
        );
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base_CodeAssembler, TNode_Object::new_Boolean(result));
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn UncheckedParameter_IntPtrT(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_IntPtrT {
        CodeAssembler::UncheckedParameter_IntPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn IncrementAndTryPatchCode(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(IncrementAndTryPatchCodeAssembler);
        IncrementAndTryPatchCodeAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"IncrementAndTryPatchCode".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            433,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::IncrementAndTryPatchCode);
        IncrementAndTryPatchCodeAssembler::GenerateIncrementAndTryPatchCodeImpl(&raw mut assembler);
    }

    pub unsafe fn Increment_None_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(Increment_None_BaselineAssembler);
        Increment_None_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Increment_None_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            433,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::Increment_None_Baseline);
        Increment_None_BaselineAssembler::GenerateIncrement_None_BaselineImpl(&raw mut assembler);
    }

    pub unsafe fn Increment_SignedSmall_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(Increment_SignedSmall_BaselineAssembler);
        Increment_SignedSmall_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Increment_SignedSmall_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            433,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::Increment_SignedSmall_Baseline);
        Increment_SignedSmall_BaselineAssembler::GenerateIncrement_SignedSmall_BaselineImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementAndTryPatchCodeAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for IncrementAndTryPatchCodeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut IncrementAndTryPatchCodeAssembler) { IncrementAndTryPatchCodeAssembler::dtor(this) }
}

impl IncrementAndTryPatchCodeAssembler {
    pub unsafe fn GenerateIncrementAndTryPatchCodeImpl(this: *mut Self) {
        let value = Self::Parameter_Object(
            this,
            UnaryOpAndTryPatchCodeDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_0d9ef.p() }),
        );
        let current_feedback =
            Self::UncheckedParameter_Int32T(this, UnaryOpAndTryPatchCodeDescriptor::kCurrentFeedback);
        let feedback_offset =
            Self::UncheckedParameter_UintPtrT(this, UnaryOpAndTryPatchCodeDescriptor::kFeedbackOffset);
        CodeStubAssembler::GenerateUnaryOpAndTryPatchCode(
            this as *mut CodeStubAssembler,
            operation::kIncrement,
            value,
            current_feedback,
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: UnaryOpAndTryPatchCodeDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: UnaryOpAndTryPatchCodeDescriptor_ParameterIndices,
    ) -> TNode_Int32T {
        CodeAssembler::UncheckedParameter_Int32T(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: UnaryOpAndTryPatchCodeDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Increment_None_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for Increment_None_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Increment_None_BaselineAssembler) { Increment_None_BaselineAssembler::dtor(this) }
}

impl Increment_None_BaselineAssembler {
    pub unsafe fn GenerateIncrement_None_BaselineImpl(this: *mut Self) {
        let value = Self::Parameter_Object(
            this,
            UnaryOp_WithEmbeddedFeedbackOffsetDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_bf1eb.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_UintPtrT(this, UnaryOp_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        CodeAssembler::TailCallBuiltin_TNode_Object_77d2(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::IncrementAndTryPatchCode,
            TNode_Object::new_Context(CodeStubAssembler::LoadContextFromBaseline(this as *mut CodeStubAssembler)),
            value,
            CodeAssembler::Int32Constant(
                &raw mut (*this).base.base_CodeAssembler,
                binary_operation_feedback_type_index::kNone as i32,
            ),
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: UnaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: UnaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Increment_SignedSmall_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for Increment_SignedSmall_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Increment_SignedSmall_BaselineAssembler) {
        Increment_SignedSmall_BaselineAssembler::dtor(this)
    }
}

impl Increment_SignedSmall_BaselineAssembler {
    pub unsafe fn GenerateIncrement_SignedSmall_BaselineImpl(this: *mut Self) {
        let value = Self::Parameter_Object(
            this,
            UnaryOp_WithEmbeddedFeedbackOffsetDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_798de.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_UintPtrT(this, UnaryOp_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        CodeStubAssembler::GenerateSmiUnaryOp(
            this as *mut CodeStubAssembler,
            operation::kIncrement,
            value,
            feedback_offset,
            builtin::IncrementAndTryPatchCode,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: UnaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: UnaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn DecrementAndTryPatchCode(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(DecrementAndTryPatchCodeAssembler);
        DecrementAndTryPatchCodeAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"DecrementAndTryPatchCode".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            434,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::DecrementAndTryPatchCode);
        DecrementAndTryPatchCodeAssembler::GenerateDecrementAndTryPatchCodeImpl(&raw mut assembler);
    }

    pub unsafe fn Decrement_None_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(Decrement_None_BaselineAssembler);
        Decrement_None_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Decrement_None_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            434,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::Decrement_None_Baseline);
        Decrement_None_BaselineAssembler::GenerateDecrement_None_BaselineImpl(&raw mut assembler);
    }

    pub unsafe fn Decrement_SignedSmall_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(Decrement_SignedSmall_BaselineAssembler);
        Decrement_SignedSmall_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Decrement_SignedSmall_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            434,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::Decrement_SignedSmall_Baseline);
        Decrement_SignedSmall_BaselineAssembler::GenerateDecrement_SignedSmall_BaselineImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DecrementAndTryPatchCodeAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for DecrementAndTryPatchCodeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DecrementAndTryPatchCodeAssembler) { DecrementAndTryPatchCodeAssembler::dtor(this) }
}

impl DecrementAndTryPatchCodeAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateDecrementAndTryPatchCodeImpl(this: *mut Self) {
        let value = Self::Parameter_Object(
            this,
            UnaryOpAndTryPatchCodeDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b2db0.p() }),
        );
        let current_feedback =
            Self::UncheckedParameter_Int32T(this, UnaryOpAndTryPatchCodeDescriptor::kCurrentFeedback);
        let feedback_offset =
            Self::UncheckedParameter_UintPtrT(this, UnaryOpAndTryPatchCodeDescriptor::kFeedbackOffset);
        CodeStubAssembler::GenerateUnaryOpAndTryPatchCode(
            this as *mut CodeStubAssembler,
            operation::kDecrement,
            value,
            current_feedback,
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: UnaryOpAndTryPatchCodeDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: UnaryOpAndTryPatchCodeDescriptor_ParameterIndices,
    ) -> TNode_Int32T {
        CodeAssembler::UncheckedParameter_Int32T(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: UnaryOpAndTryPatchCodeDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Decrement_None_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for Decrement_None_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Decrement_None_BaselineAssembler) { Decrement_None_BaselineAssembler::dtor(this) }
}

impl Decrement_None_BaselineAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateDecrement_None_BaselineImpl(this: *mut Self) {
        let value = Self::Parameter_Object(
            this,
            UnaryOp_WithEmbeddedFeedbackOffsetDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_3d1ea.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_UintPtrT(this, UnaryOp_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        CodeAssembler::TailCallBuiltin_TNode_Object_77d2(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::DecrementAndTryPatchCode,
            TNode_Object::new_Context(CodeStubAssembler::LoadContextFromBaseline(this as *mut CodeStubAssembler)),
            value,
            CodeAssembler::Int32Constant(
                &raw mut (*this).base.base_CodeAssembler,
                binary_operation_feedback_type_index::kNone as i32,
            ),
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: UnaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: UnaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Decrement_SignedSmall_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for Decrement_SignedSmall_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Decrement_SignedSmall_BaselineAssembler) {
        Decrement_SignedSmall_BaselineAssembler::dtor(this)
    }
}

impl Decrement_SignedSmall_BaselineAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateDecrement_SignedSmall_BaselineImpl(this: *mut Self) {
        let value = Self::Parameter_Object(
            this,
            UnaryOp_WithEmbeddedFeedbackOffsetDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a3ada.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_UintPtrT(this, UnaryOp_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        CodeStubAssembler::GenerateSmiUnaryOp(
            this as *mut CodeStubAssembler,
            operation::kDecrement,
            value,
            feedback_offset,
            builtin::DecrementAndTryPatchCode,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: UnaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: UnaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn NegateAndTryPatchCode(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(NegateAndTryPatchCodeAssembler);
        NegateAndTryPatchCodeAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"NegateAndTryPatchCode".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            435,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::NegateAndTryPatchCode);
        NegateAndTryPatchCodeAssembler::GenerateNegateAndTryPatchCodeImpl(&raw mut assembler);
    }

    pub unsafe fn Negate_None_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(Negate_None_BaselineAssembler);
        Negate_None_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Negate_None_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            435,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::Negate_None_Baseline);
        Negate_None_BaselineAssembler::GenerateNegate_None_BaselineImpl(&raw mut assembler);
    }

    pub unsafe fn Negate_SignedSmall_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(Negate_SignedSmall_BaselineAssembler);
        Negate_SignedSmall_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Negate_SignedSmall_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            435,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::Negate_SignedSmall_Baseline);
        Negate_SignedSmall_BaselineAssembler::GenerateNegate_SignedSmall_BaselineImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NegateAndTryPatchCodeAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for NegateAndTryPatchCodeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut NegateAndTryPatchCodeAssembler) { NegateAndTryPatchCodeAssembler::dtor(this) }
}

impl NegateAndTryPatchCodeAssembler {
    pub unsafe fn GenerateNegateAndTryPatchCodeImpl(this: *mut Self) {
        let value = Self::Parameter_Object(
            this,
            UnaryOpAndTryPatchCodeDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_467a2.p() }),
        );
        let current_feedback =
            Self::UncheckedParameter_Int32T(this, UnaryOpAndTryPatchCodeDescriptor::kCurrentFeedback);
        let feedback_offset =
            Self::UncheckedParameter_UintPtrT(this, UnaryOpAndTryPatchCodeDescriptor::kFeedbackOffset);
        CodeStubAssembler::GenerateUnaryOpAndTryPatchCode(
            this as *mut CodeStubAssembler,
            operation::kNegate,
            value,
            current_feedback,
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: UnaryOpAndTryPatchCodeDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: UnaryOpAndTryPatchCodeDescriptor_ParameterIndices,
    ) -> TNode_Int32T {
        CodeAssembler::UncheckedParameter_Int32T(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: UnaryOpAndTryPatchCodeDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Negate_None_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for Negate_None_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Negate_None_BaselineAssembler) { Negate_None_BaselineAssembler::dtor(this) }
}

impl Negate_None_BaselineAssembler {
    pub unsafe fn GenerateNegate_None_BaselineImpl(this: *mut Self) {
        let value = Self::Parameter_Object(
            this,
            UnaryOp_WithEmbeddedFeedbackOffsetDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e19bf.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_UintPtrT(this, UnaryOp_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        CodeAssembler::TailCallBuiltin_TNode_Object_77d2(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::NegateAndTryPatchCode,
            TNode_Object::new_Context(CodeStubAssembler::LoadContextFromBaseline(this as *mut CodeStubAssembler)),
            value,
            CodeAssembler::Int32Constant(
                &raw mut (*this).base.base_CodeAssembler,
                binary_operation_feedback_type_index::kNone as i32,
            ),
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: UnaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: UnaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Negate_SignedSmall_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for Negate_SignedSmall_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Negate_SignedSmall_BaselineAssembler) {
        Negate_SignedSmall_BaselineAssembler::dtor(this)
    }
}

impl Negate_SignedSmall_BaselineAssembler {
    pub unsafe fn GenerateNegate_SignedSmall_BaselineImpl(this: *mut Self) {
        let value = Self::Parameter_Object(
            this,
            UnaryOp_WithEmbeddedFeedbackOffsetDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8ef30.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_UintPtrT(this, UnaryOp_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        CodeStubAssembler::GenerateSmiUnaryOp(
            this as *mut CodeStubAssembler,
            operation::kNegate,
            value,
            feedback_offset,
            builtin::NegateAndTryPatchCode,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: UnaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: UnaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseNotAndTryPatchCodeAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for BitwiseNotAndTryPatchCodeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseNotAndTryPatchCodeAssembler) { BitwiseNotAndTryPatchCodeAssembler::dtor(this) }
}

impl BitwiseNotAndTryPatchCodeAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateBitwiseNotAndTryPatchCodeImpl(this: *mut Self) {
        let value = Self::Parameter_Object(
            this,
            UnaryOpAndTryPatchCodeDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_fdef1.p() }),
        );
        let current_feedback =
            Self::UncheckedParameter_Int32T(this, UnaryOpAndTryPatchCodeDescriptor::kCurrentFeedback);
        let feedback_offset =
            Self::UncheckedParameter_UintPtrT(this, UnaryOpAndTryPatchCodeDescriptor::kFeedbackOffset);
        CodeStubAssembler::GenerateUnaryOpAndTryPatchCode(
            this as *mut CodeStubAssembler,
            operation::kBitwiseNot,
            value,
            current_feedback,
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: UnaryOpAndTryPatchCodeDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: UnaryOpAndTryPatchCodeDescriptor_ParameterIndices,
    ) -> TNode_Int32T {
        CodeAssembler::UncheckedParameter_Int32T(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: UnaryOpAndTryPatchCodeDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseNot_None_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for BitwiseNot_None_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseNot_None_BaselineAssembler) { BitwiseNot_None_BaselineAssembler::dtor(this) }
}

impl BitwiseNot_None_BaselineAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateBitwiseNot_None_BaselineImpl(this: *mut Self) {
        let value = Self::Parameter_Object(
            this,
            UnaryOp_WithEmbeddedFeedbackOffsetDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b5cde.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_UintPtrT(this, UnaryOp_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        CodeAssembler::TailCallBuiltin_TNode_Object_77d2(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::BitwiseNotAndTryPatchCode,
            TNode_Object::new_Context(CodeStubAssembler::LoadContextFromBaseline(this as *mut CodeStubAssembler)),
            value,
            CodeAssembler::Int32Constant(
                &raw mut (*this).base.base_CodeAssembler,
                binary_operation_feedback_type_index::kNone as i32,
            ),
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: UnaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: UnaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseNot_SignedSmall_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for BitwiseNot_SignedSmall_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseNot_SignedSmall_BaselineAssembler) {
        BitwiseNot_SignedSmall_BaselineAssembler::dtor(this)
    }
}

impl BitwiseNot_SignedSmall_BaselineAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateBitwiseNot_SignedSmall_BaselineImpl(this: *mut Self) {
        let value = Self::Parameter_Object(
            this,
            UnaryOp_WithEmbeddedFeedbackOffsetDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_9b1b6.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_UintPtrT(this, UnaryOp_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        CodeStubAssembler::GenerateSmiUnaryOp(
            this as *mut CodeStubAssembler,
            operation::kBitwiseNot,
            value,
            feedback_offset,
            builtin::BitwiseNotAndTryPatchCode,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: UnaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: UnaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn BitwiseNotAndTryPatchCode(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(BitwiseNotAndTryPatchCodeAssembler);
        BitwiseNotAndTryPatchCodeAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"BitwiseNotAndTryPatchCode".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            436,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::BitwiseNotAndTryPatchCode);
        BitwiseNotAndTryPatchCodeAssembler::GenerateBitwiseNotAndTryPatchCodeImpl(&raw mut assembler);
    }

    pub unsafe fn BitwiseNot_None_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(BitwiseNot_None_BaselineAssembler);
        BitwiseNot_None_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"BitwiseNot_None_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            436,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::BitwiseNot_None_Baseline);
        BitwiseNot_None_BaselineAssembler::GenerateBitwiseNot_None_BaselineImpl(&raw mut assembler);
    }

    pub unsafe fn BitwiseNot_SignedSmall_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(BitwiseNot_SignedSmall_BaselineAssembler);
        BitwiseNot_SignedSmall_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"BitwiseNot_SignedSmall_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            436,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::BitwiseNot_SignedSmall_Baseline);
        BitwiseNot_SignedSmall_BaselineAssembler::GenerateBitwiseNot_SignedSmall_BaselineImpl(&raw mut assembler);
    }

    pub unsafe fn Negate_Number_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(Negate_Number_BaselineAssembler);
        Negate_Number_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Negate_Number_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            440,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::Negate_Number_Baseline);
        Negate_Number_BaselineAssembler::GenerateNegate_Number_BaselineImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Negate_Number_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for Negate_Number_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Negate_Number_BaselineAssembler) { Negate_Number_BaselineAssembler::dtor(this) }
}

impl Negate_Number_BaselineAssembler {
    pub unsafe fn GenerateNegate_Number_BaselineImpl(this: *mut Self) {
        let value = Self::Parameter_Object(
            this,
            UnaryOp_WithEmbeddedFeedbackOffsetDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5fefa.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_UintPtrT(this, UnaryOp_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        CodeStubAssembler::GenerateNumberNegate(this as *mut CodeStubAssembler, value, feedback_offset);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: UnaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: UnaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn StrictEqualAndTryPatchCode(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(StrictEqualAndTryPatchCodeAssembler);
        StrictEqualAndTryPatchCodeAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"StrictEqualAndTryPatchCode".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            503,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::StrictEqualAndTryPatchCode);
        StrictEqualAndTryPatchCodeAssembler::GenerateStrictEqualAndTryPatchCodeImpl(&raw mut assembler);
    }

    pub unsafe fn StrictEqual_None_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(StrictEqual_None_BaselineAssembler);
        StrictEqual_None_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"StrictEqual_None_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            503,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::StrictEqual_None_Baseline);
        StrictEqual_None_BaselineAssembler::GenerateStrictEqual_None_BaselineImpl(&raw mut assembler);
    }

    pub unsafe fn StrictEqual_Number_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(StrictEqual_Number_BaselineAssembler);
        StrictEqual_Number_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"StrictEqual_Number_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            503,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::StrictEqual_Number_Baseline);
        StrictEqual_Number_BaselineAssembler::GenerateStrictEqual_Number_BaselineImpl(&raw mut assembler);
    }

    pub unsafe fn StrictEqual_SignedSmall_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(StrictEqual_SignedSmall_BaselineAssembler);
        StrictEqual_SignedSmall_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"StrictEqual_SignedSmall_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            503,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::StrictEqual_SignedSmall_Baseline);
        StrictEqual_SignedSmall_BaselineAssembler::GenerateStrictEqual_SignedSmall_BaselineImpl(&raw mut assembler);
    }

    pub unsafe fn StrictEqual_String_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(StrictEqual_String_BaselineAssembler);
        StrictEqual_String_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"StrictEqual_String_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            503,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::StrictEqual_String_Baseline);
        StrictEqual_String_BaselineAssembler::GenerateStrictEqual_String_BaselineImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrictEqualAndTryPatchCodeAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for StrictEqualAndTryPatchCodeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StrictEqualAndTryPatchCodeAssembler) {
        StrictEqualAndTryPatchCodeAssembler::dtor(this)
    }
}

impl StrictEqualAndTryPatchCodeAssembler {
    pub unsafe fn GenerateStrictEqualAndTryPatchCodeImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            CompareAndTryPatchCodeDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_622a7.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            CompareAndTryPatchCodeDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_622a7.p() }),
        );
        let current_feedback =
            Self::UncheckedParameter_Int32T(this, CompareAndTryPatchCodeDescriptor::kCurrentFeedback);
        let feedback_offset =
            Self::UncheckedParameter_UintPtrT(this, CompareAndTryPatchCodeDescriptor::kFeedbackOffset);
        CodeStubAssembler::GenerateStrictEqualAndTryPatchCode(
            this as *mut CodeStubAssembler,
            lhs,
            rhs,
            current_feedback,
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: CompareAndTryPatchCodeDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: CompareAndTryPatchCodeDescriptor_ParameterIndices,
    ) -> TNode_Int32T {
        CodeAssembler::UncheckedParameter_Int32T(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: CompareAndTryPatchCodeDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrictEqual_None_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for StrictEqual_None_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StrictEqual_None_BaselineAssembler) { StrictEqual_None_BaselineAssembler::dtor(this) }
}

impl StrictEqual_None_BaselineAssembler {
    pub unsafe fn GenerateStrictEqual_None_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            Compare_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e9aae.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            Compare_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e9aae.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_UintPtrT(this, Compare_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        CodeAssembler::TailCallBuiltin_TNode_Object_0206(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::StrictEqualAndTryPatchCode,
            TNode_Object::new_Context(CodeStubAssembler::LoadContextFromBaseline(this as *mut CodeStubAssembler)),
            lhs,
            rhs,
            CodeAssembler::Int32Constant(
                &raw mut (*this).base.base_CodeAssembler,
                CompareOperationFeedback::kNone as i32,
            ),
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrictEqual_Number_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for StrictEqual_Number_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StrictEqual_Number_BaselineAssembler) {
        StrictEqual_Number_BaselineAssembler::dtor(this)
    }
}

impl StrictEqual_Number_BaselineAssembler {
    pub unsafe fn GenerateStrictEqual_Number_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            Compare_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c050d.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            Compare_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c050d.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_UintPtrT(this, Compare_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        CodeStubAssembler::GenerateNumberEqual(
            this as *mut CodeStubAssembler,
            lhs,
            rhs,
            feedback_offset,
            builtin::StrictEqualAndTryPatchCode,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrictEqual_SignedSmall_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for StrictEqual_SignedSmall_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StrictEqual_SignedSmall_BaselineAssembler) {
        StrictEqual_SignedSmall_BaselineAssembler::dtor(this)
    }
}

impl StrictEqual_SignedSmall_BaselineAssembler {
    pub unsafe fn GenerateStrictEqual_SignedSmall_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            Compare_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_028d9.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            Compare_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_028d9.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_UintPtrT(this, Compare_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        CodeStubAssembler::GenerateSmiEqual(
            this as *mut CodeStubAssembler,
            lhs,
            rhs,
            feedback_offset,
            builtin::StrictEqualAndTryPatchCode,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrictEqual_String_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for StrictEqual_String_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StrictEqual_String_BaselineAssembler) {
        StrictEqual_String_BaselineAssembler::dtor(this)
    }
}

impl StrictEqual_String_BaselineAssembler {
    pub unsafe fn GenerateStrictEqual_String_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            Compare_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_999bc.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            Compare_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_999bc.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_UintPtrT(this, Compare_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        CodeStubAssembler::GenerateStringEqual(
            this as *mut CodeStubAssembler,
            lhs,
            rhs,
            feedback_offset,
            builtin::StrictEqualAndTryPatchCode,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn EqualAndTryPatchCode(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(EqualAndTryPatchCodeAssembler);
        EqualAndTryPatchCodeAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"EqualAndTryPatchCode".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            504,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::EqualAndTryPatchCode);
        EqualAndTryPatchCodeAssembler::GenerateEqualAndTryPatchCodeImpl(&raw mut assembler);
    }

    pub unsafe fn Equal_None_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(Equal_None_BaselineAssembler);
        Equal_None_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Equal_None_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            504,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::Equal_None_Baseline);
        Equal_None_BaselineAssembler::GenerateEqual_None_BaselineImpl(&raw mut assembler);
    }

    pub unsafe fn Equal_Number_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(Equal_Number_BaselineAssembler);
        Equal_Number_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Equal_Number_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            504,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::Equal_Number_Baseline);
        Equal_Number_BaselineAssembler::GenerateEqual_Number_BaselineImpl(&raw mut assembler);
    }

    pub unsafe fn Equal_SignedSmall_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(Equal_SignedSmall_BaselineAssembler);
        Equal_SignedSmall_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Equal_SignedSmall_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            504,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::Equal_SignedSmall_Baseline);
        Equal_SignedSmall_BaselineAssembler::GenerateEqual_SignedSmall_BaselineImpl(&raw mut assembler);
    }

    pub unsafe fn Equal_String_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(Equal_String_BaselineAssembler);
        Equal_String_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Equal_String_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            504,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::Equal_String_Baseline);
        Equal_String_BaselineAssembler::GenerateEqual_String_BaselineImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EqualAndTryPatchCodeAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for EqualAndTryPatchCodeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut EqualAndTryPatchCodeAssembler) { EqualAndTryPatchCodeAssembler::dtor(this) }
}

impl EqualAndTryPatchCodeAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateEqualAndTryPatchCodeImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            CompareAndTryPatchCodeDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_161dc.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            CompareAndTryPatchCodeDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_161dc.p() }),
        );
        let current_feedback =
            Self::UncheckedParameter_Int32T(this, CompareAndTryPatchCodeDescriptor::kCurrentFeedback);
        let feedback_offset =
            Self::UncheckedParameter_UintPtrT(this, CompareAndTryPatchCodeDescriptor::kFeedbackOffset);
        CodeStubAssembler::GenerateEqualAndTryPatchCode(
            this as *mut CodeStubAssembler,
            lhs,
            rhs,
            current_feedback,
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: CompareAndTryPatchCodeDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: CompareAndTryPatchCodeDescriptor_ParameterIndices,
    ) -> TNode_Int32T {
        CodeAssembler::UncheckedParameter_Int32T(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: CompareAndTryPatchCodeDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Equal_None_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for Equal_None_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Equal_None_BaselineAssembler) { Equal_None_BaselineAssembler::dtor(this) }
}

impl Equal_None_BaselineAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateEqual_None_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            Compare_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5fb2d.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            Compare_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5fb2d.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_UintPtrT(this, Compare_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        CodeAssembler::TailCallBuiltin_TNode_Object_0206(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::EqualAndTryPatchCode,
            TNode_Object::new_Context(CodeStubAssembler::LoadContextFromBaseline(this as *mut CodeStubAssembler)),
            lhs,
            rhs,
            CodeAssembler::Int32Constant(
                &raw mut (*this).base.base_CodeAssembler,
                CompareOperationFeedback::kNone as i32,
            ),
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Equal_Number_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for Equal_Number_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Equal_Number_BaselineAssembler) { Equal_Number_BaselineAssembler::dtor(this) }
}

impl Equal_Number_BaselineAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateEqual_Number_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            Compare_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5a204.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            Compare_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5a204.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_UintPtrT(this, Compare_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        CodeStubAssembler::GenerateNumberEqual(
            this as *mut CodeStubAssembler,
            lhs,
            rhs,
            feedback_offset,
            builtin::EqualAndTryPatchCode,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Equal_SignedSmall_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for Equal_SignedSmall_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Equal_SignedSmall_BaselineAssembler) {
        Equal_SignedSmall_BaselineAssembler::dtor(this)
    }
}

impl Equal_SignedSmall_BaselineAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateEqual_SignedSmall_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            Compare_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_0b5f5.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            Compare_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_0b5f5.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_UintPtrT(this, Compare_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        CodeStubAssembler::GenerateSmiEqual(
            this as *mut CodeStubAssembler,
            lhs,
            rhs,
            feedback_offset,
            builtin::EqualAndTryPatchCode,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Equal_String_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for Equal_String_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Equal_String_BaselineAssembler) { Equal_String_BaselineAssembler::dtor(this) }
}

impl Equal_String_BaselineAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateEqual_String_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            Compare_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8c016.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            Compare_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8c016.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_UintPtrT(this, Compare_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        CodeStubAssembler::GenerateStringEqual(
            this as *mut CodeStubAssembler,
            lhs,
            rhs,
            feedback_offset,
            builtin::EqualAndTryPatchCode,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrictEqual_Symbol_BaselineAssembler_GenerateStrictEqual_Symbol_BaselineImpl_Lambda {
    pub this_: *mut StrictEqual_Symbol_BaselineAssembler,
}

impl Generate {
    pub unsafe fn StrictEqual_Symbol_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(StrictEqual_Symbol_BaselineAssembler);
        StrictEqual_Symbol_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"StrictEqual_Symbol_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            522,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::StrictEqual_Symbol_Baseline);
        StrictEqual_Symbol_BaselineAssembler::GenerateStrictEqual_Symbol_BaselineImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrictEqual_Symbol_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for StrictEqual_Symbol_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StrictEqual_Symbol_BaselineAssembler) {
        StrictEqual_Symbol_BaselineAssembler::dtor(this)
    }
}

impl StrictEqual_Symbol_BaselineAssembler {
    pub unsafe fn GenerateStrictEqual_Symbol_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            Compare_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_46b1e.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            Compare_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_46b1e.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_UintPtrT(this, Compare_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        {
            rt::large_temp!(t_1, __Cr_function_fn_d36d8);
            __Cr_function_fn_d36d8::__Cr_ctor_Lambda_void_Lambda_647_2e815(
                t_1.p(),
                StrictEqual_Symbol_BaselineAssembler_GenerateStrictEqual_Symbol_BaselineImpl_Lambda { this_: this },
            );
            CodeStubAssembler::GenerateTypedTaggedEqual(
                this as *mut CodeStubAssembler,
                lhs,
                rhs,
                feedback_offset,
                t_1.live(),
                builtin::StrictEqualAndTryPatchCode,
                CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    compare_operation_feedback_type_index::kSymbol as i32,
                ),
            );
        }
    }
}

impl StrictEqual_Symbol_BaselineAssembler_GenerateStrictEqual_Symbol_BaselineImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, o: TNode_HeapObject) -> TNode_BoolT {
        TorqueGeneratedExportedMacrosAssembler::IsSymbol(
            &raw mut (*(*this).this_).base.base_TorqueGeneratedExportedMacrosAssembler,
            o,
        )
    }
}

impl StrictEqual_Symbol_BaselineAssembler {
    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrictEqual_Receiver_BaselineAssembler_GenerateStrictEqual_Receiver_BaselineImpl_Lambda {
    pub this_: *mut StrictEqual_Receiver_BaselineAssembler,
}

impl Generate {
    pub unsafe fn StrictEqual_Receiver_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(StrictEqual_Receiver_BaselineAssembler);
        StrictEqual_Receiver_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"StrictEqual_Receiver_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            523,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::StrictEqual_Receiver_Baseline);
        StrictEqual_Receiver_BaselineAssembler::GenerateStrictEqual_Receiver_BaselineImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrictEqual_Receiver_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for StrictEqual_Receiver_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StrictEqual_Receiver_BaselineAssembler) {
        StrictEqual_Receiver_BaselineAssembler::dtor(this)
    }
}

impl StrictEqual_Receiver_BaselineAssembler {
    pub unsafe fn GenerateStrictEqual_Receiver_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            Compare_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b5882.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            Compare_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b5882.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_UintPtrT(this, Compare_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        {
            rt::large_temp!(t_1, __Cr_function_fn_d36d8);
            __Cr_function_fn_d36d8::__Cr_ctor_Lambda_void_Lambda_647_39de3(
                t_1.p(),
                StrictEqual_Receiver_BaselineAssembler_GenerateStrictEqual_Receiver_BaselineImpl_Lambda { this_: this },
            );
            CodeStubAssembler::GenerateTypedTaggedEqual(
                this as *mut CodeStubAssembler,
                lhs,
                rhs,
                feedback_offset,
                t_1.live(),
                builtin::StrictEqualAndTryPatchCode,
                CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    compare_operation_feedback_type_index::kReceiver as i32,
                ),
            );
        }
    }
}

impl StrictEqual_Receiver_BaselineAssembler_GenerateStrictEqual_Receiver_BaselineImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, o: TNode_HeapObject) -> TNode_BoolT {
        CodeStubAssembler::IsJSReceiver((*this).this_ as *mut CodeStubAssembler, o)
    }
}

impl StrictEqual_Receiver_BaselineAssembler {
    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrictEqual_InternalizedString_BaselineAssembler_GenerateStrictEqual_InternalizedString_BaselineImpl_Lambda {
    pub this_: *mut StrictEqual_InternalizedString_BaselineAssembler,
}

impl Generate {
    pub unsafe fn StrictEqual_InternalizedString_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(StrictEqual_InternalizedString_BaselineAssembler);
        StrictEqual_InternalizedString_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"StrictEqual_InternalizedString_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            524,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::StrictEqual_InternalizedString_Baseline);
        StrictEqual_InternalizedString_BaselineAssembler::GenerateStrictEqual_InternalizedString_BaselineImpl(
            &raw mut assembler,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrictEqual_InternalizedString_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for StrictEqual_InternalizedString_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StrictEqual_InternalizedString_BaselineAssembler) {
        StrictEqual_InternalizedString_BaselineAssembler::dtor(this)
    }
}

impl StrictEqual_InternalizedString_BaselineAssembler {
    pub unsafe fn GenerateStrictEqual_InternalizedString_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            Compare_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_93646.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            Compare_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_93646.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_UintPtrT(this, Compare_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        {
            rt::large_temp!(t_1, __Cr_function_fn_d36d8);
            __Cr_function_fn_d36d8::__Cr_ctor_Lambda_void_Lambda_647_4b68c(t_1.p(), StrictEqual_InternalizedString_BaselineAssembler_GenerateStrictEqual_InternalizedString_BaselineImpl_Lambda { this_: this });
            CodeStubAssembler::GenerateTypedTaggedEqual(
                this as *mut CodeStubAssembler,
                lhs,
                rhs,
                feedback_offset,
                t_1.live(),
                builtin::StrictEqualAndTryPatchCode,
                CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    compare_operation_feedback_type_index::kInternalizedString as i32,
                ),
            );
        }
    }
}

impl StrictEqual_InternalizedString_BaselineAssembler_GenerateStrictEqual_InternalizedString_BaselineImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, o: TNode_HeapObject) -> TNode_BoolT {
        CodeStubAssembler::IsInternalizedString((*this).this_ as *mut CodeStubAssembler, o)
    }
}

impl StrictEqual_InternalizedString_BaselineAssembler {
    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Equal_Receiver_BaselineAssembler_GenerateEqual_Receiver_BaselineImpl_Lambda {
    pub this_: *mut Equal_Receiver_BaselineAssembler,
}

impl Generate {
    pub unsafe fn Equal_Receiver_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(Equal_Receiver_BaselineAssembler);
        Equal_Receiver_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Equal_Receiver_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            525,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::Equal_Receiver_Baseline);
        Equal_Receiver_BaselineAssembler::GenerateEqual_Receiver_BaselineImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Equal_Receiver_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for Equal_Receiver_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Equal_Receiver_BaselineAssembler) { Equal_Receiver_BaselineAssembler::dtor(this) }
}

impl Equal_Receiver_BaselineAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateEqual_Receiver_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            Compare_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f81cc.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            Compare_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f81cc.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_UintPtrT(this, Compare_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        {
            rt::large_temp!(t_1, __Cr_function_fn_d36d8);
            __Cr_function_fn_d36d8::__Cr_ctor_Lambda_void_Lambda_647_a83a3(
                t_1.p(),
                Equal_Receiver_BaselineAssembler_GenerateEqual_Receiver_BaselineImpl_Lambda { this_: this },
            );
            CodeStubAssembler::GenerateTypedTaggedEqual(
                this as *mut CodeStubAssembler,
                lhs,
                rhs,
                feedback_offset,
                t_1.live(),
                builtin::EqualAndTryPatchCode,
                CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    compare_operation_feedback_type_index::kReceiver as i32,
                ),
            );
        }
    }
}

impl Equal_Receiver_BaselineAssembler_GenerateEqual_Receiver_BaselineImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, o: TNode_HeapObject) -> TNode_BoolT {
        CodeStubAssembler::IsJSReceiver((*this).this_ as *mut CodeStubAssembler, o)
    }
}

impl Equal_Receiver_BaselineAssembler {
    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Equal_InternalizedString_BaselineAssembler_GenerateEqual_InternalizedString_BaselineImpl_Lambda {
    pub this_: *mut Equal_InternalizedString_BaselineAssembler,
}

impl Generate {
    pub unsafe fn Equal_InternalizedString_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(Equal_InternalizedString_BaselineAssembler);
        Equal_InternalizedString_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Equal_InternalizedString_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            526,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::Equal_InternalizedString_Baseline);
        Equal_InternalizedString_BaselineAssembler::GenerateEqual_InternalizedString_BaselineImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Equal_InternalizedString_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for Equal_InternalizedString_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Equal_InternalizedString_BaselineAssembler) {
        Equal_InternalizedString_BaselineAssembler::dtor(this)
    }
}

impl Equal_InternalizedString_BaselineAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateEqual_InternalizedString_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            Compare_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_60649.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            Compare_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_60649.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_UintPtrT(this, Compare_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        {
            rt::large_temp!(t_1, __Cr_function_fn_d36d8);
            __Cr_function_fn_d36d8::__Cr_ctor_Lambda_void_Lambda_647_fd807(
                t_1.p(),
                Equal_InternalizedString_BaselineAssembler_GenerateEqual_InternalizedString_BaselineImpl_Lambda {
                    this_: this,
                },
            );
            CodeStubAssembler::GenerateTypedTaggedEqual(
                this as *mut CodeStubAssembler,
                lhs,
                rhs,
                feedback_offset,
                t_1.live(),
                builtin::EqualAndTryPatchCode,
                CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    compare_operation_feedback_type_index::kInternalizedString as i32,
                ),
            );
        }
    }
}

impl Equal_InternalizedString_BaselineAssembler_GenerateEqual_InternalizedString_BaselineImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, o: TNode_HeapObject) -> TNode_BoolT {
        CodeStubAssembler::IsInternalizedString((*this).this_ as *mut CodeStubAssembler, o)
    }
}

impl Equal_InternalizedString_BaselineAssembler {
    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn StrictEqual_Any_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(StrictEqual_Any_BaselineAssembler);
        StrictEqual_Any_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"StrictEqual_Any_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            529,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::StrictEqual_Any_Baseline);
        StrictEqual_Any_BaselineAssembler::GenerateStrictEqual_Any_BaselineImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrictEqual_Any_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for StrictEqual_Any_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StrictEqual_Any_BaselineAssembler) { StrictEqual_Any_BaselineAssembler::dtor(this) }
}

impl StrictEqual_Any_BaselineAssembler {
    pub unsafe fn GenerateStrictEqual_Any_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            Compare_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1baa1.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            Compare_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_adf7f.p() }),
        );
        let result = CodeStubAssembler::StrictEqual(
            this as *mut CodeStubAssembler,
            lhs,
            rhs,
            std::ptr::null_mut::<TypedCodeAssemblerVariable_Smi>(),
        );
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base_CodeAssembler, TNode_Object::new_Boolean(result));
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn Equal_Any_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(Equal_Any_BaselineAssembler);
        Equal_Any_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Equal_Any_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            537,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::Equal_Any_Baseline);
        Equal_Any_BaselineAssembler::GenerateEqual_Any_BaselineImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Equal_Any_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for Equal_Any_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Equal_Any_BaselineAssembler) { Equal_Any_BaselineAssembler::dtor(this) }
}

impl Equal_Any_BaselineAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateEqual_Any_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            Compare_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_42286.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            Compare_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_68891.p() }),
        );
        let mut var_exception = rt::room!(TypedCodeAssemblerVariable_Object);
        TypedCodeAssemblerVariable_Object::ctor(&raw mut var_exception, &raw mut (*this).base.base_CodeAssembler);
        let _var_exception = rt::guard(&raw mut var_exception);
        let mut if_exception = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_exception,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_exception = rt::guard(&raw mut if_exception);
        let mut result = TNode_Boolean::new();
        {
            let mut handler = rt::room!(ScopedExceptionHandler);
            ScopedExceptionHandler::ctor_CodeAssemblerLabel_ptr(
                &raw mut handler,
                &raw mut (*this).base.base_CodeAssembler,
                &raw mut if_exception,
                &raw mut var_exception,
            );
            let _handler = rt::guard(&raw mut handler);
            {
                rt::large_temp!(t_1, __Cr_function_fn_baa93);
                __Cr_function_fn_baa93::__Cr_ctor_Lambda_void_Lambda_647_38bbd(
                    t_1.p(),
                    Equal_Any_BaselineAssembler_GenerateEqual_Any_BaselineImpl_Lambda { this_: this },
                );
                result = CodeStubAssembler::Equal_function_fn_ref(
                    this as *mut CodeStubAssembler,
                    lhs,
                    rhs,
                    t_1.live(),
                    std::ptr::null_mut::<TypedCodeAssemblerVariable_Smi>(),
                );
            }
        }
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base_CodeAssembler, TNode_Object::new_Boolean(result));
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_exception);
        CodeAssembler::CallRuntime_Object_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kReThrow,
            TNode_Object::new_Context(CodeStubAssembler::LoadContextFromBaseline(this as *mut CodeStubAssembler)),
            TypedCodeAssemblerVariable_Object::value(&raw const var_exception),
        );
        CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Equal_Any_BaselineAssembler_GenerateEqual_Any_BaselineImpl_Lambda {
    pub this_: *mut Equal_Any_BaselineAssembler,
}

impl Equal_Any_BaselineAssembler_GenerateEqual_Any_BaselineImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Context {
        CodeStubAssembler::LoadContextFromBaseline((*this).this_ as *mut CodeStubAssembler)
    }
}

impl Generate {
    pub unsafe fn LessThanAndTryPatchCode(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(LessThanAndTryPatchCodeAssembler);
        LessThanAndTryPatchCodeAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"LessThanAndTryPatchCode".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            606,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::LessThanAndTryPatchCode);
        LessThanAndTryPatchCodeAssembler::GenerateLessThanAndTryPatchCodeImpl(&raw mut assembler);
    }

    pub unsafe fn LessThan_None_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(LessThan_None_BaselineAssembler);
        LessThan_None_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"LessThan_None_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            606,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::LessThan_None_Baseline);
        LessThan_None_BaselineAssembler::GenerateLessThan_None_BaselineImpl(&raw mut assembler);
    }

    pub unsafe fn LessThan_Number_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(LessThan_Number_BaselineAssembler);
        LessThan_Number_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"LessThan_Number_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            606,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::LessThan_Number_Baseline);
        LessThan_Number_BaselineAssembler::GenerateLessThan_Number_BaselineImpl(&raw mut assembler);
    }

    pub unsafe fn LessThan_SignedSmall_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(LessThan_SignedSmall_BaselineAssembler);
        LessThan_SignedSmall_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"LessThan_SignedSmall_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            606,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::LessThan_SignedSmall_Baseline);
        LessThan_SignedSmall_BaselineAssembler::GenerateLessThan_SignedSmall_BaselineImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LessThanAndTryPatchCodeAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for LessThanAndTryPatchCodeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LessThanAndTryPatchCodeAssembler) { LessThanAndTryPatchCodeAssembler::dtor(this) }
}

impl LessThanAndTryPatchCodeAssembler {
    pub unsafe fn GenerateLessThanAndTryPatchCodeImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            CompareAndTryPatchCodeDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_13845.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            CompareAndTryPatchCodeDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_13845.p() }),
        );
        let current_feedback =
            Self::UncheckedParameter_Int32T(this, CompareAndTryPatchCodeDescriptor::kCurrentFeedback);
        let feedback_offset =
            Self::UncheckedParameter_UintPtrT(this, CompareAndTryPatchCodeDescriptor::kFeedbackOffset);
        CodeStubAssembler::GenerateLessThanAndTryPatchCode(
            this as *mut CodeStubAssembler,
            lhs,
            rhs,
            current_feedback,
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: CompareAndTryPatchCodeDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: CompareAndTryPatchCodeDescriptor_ParameterIndices,
    ) -> TNode_Int32T {
        CodeAssembler::UncheckedParameter_Int32T(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: CompareAndTryPatchCodeDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LessThan_None_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for LessThan_None_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LessThan_None_BaselineAssembler) { LessThan_None_BaselineAssembler::dtor(this) }
}

impl LessThan_None_BaselineAssembler {
    pub unsafe fn GenerateLessThan_None_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            Compare_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c3aaa.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            Compare_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c3aaa.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_IntPtrT(this, Compare_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        CodeAssembler::TailCallBuiltin_TNode_Object_a75d(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::LessThanAndTryPatchCode,
            TNode_Object::new_Context(CodeStubAssembler::LoadContextFromBaseline(this as *mut CodeStubAssembler)),
            lhs,
            rhs,
            CodeAssembler::Int32Constant(
                &raw mut (*this).base.base_CodeAssembler,
                compare_operation_feedback_type_index::kNone as i32,
            ),
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_IntPtrT(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_IntPtrT {
        CodeAssembler::UncheckedParameter_IntPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LessThan_Number_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for LessThan_Number_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LessThan_Number_BaselineAssembler) { LessThan_Number_BaselineAssembler::dtor(this) }
}

impl LessThan_Number_BaselineAssembler {
    pub unsafe fn GenerateLessThan_Number_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            Compare_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f159c.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            Compare_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f159c.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_UintPtrT(this, Compare_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        CodeStubAssembler::GenerateNumberRelationalCompare(
            this as *mut CodeStubAssembler,
            operation::kLessThan,
            lhs,
            rhs,
            feedback_offset,
            builtin::LessThanAndTryPatchCode,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LessThan_SignedSmall_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for LessThan_SignedSmall_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LessThan_SignedSmall_BaselineAssembler) {
        LessThan_SignedSmall_BaselineAssembler::dtor(this)
    }
}

impl LessThan_SignedSmall_BaselineAssembler {
    pub unsafe fn GenerateLessThan_SignedSmall_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            Compare_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_6bd02.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            Compare_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_6bd02.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_UintPtrT(this, Compare_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        CodeStubAssembler::GenerateSmiRelationalCompare(
            this as *mut CodeStubAssembler,
            operation::kLessThan,
            lhs,
            rhs,
            feedback_offset,
            builtin::LessThanAndTryPatchCode,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn LessThanOrEqualAndTryPatchCode(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(LessThanOrEqualAndTryPatchCodeAssembler);
        LessThanOrEqualAndTryPatchCodeAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"LessThanOrEqualAndTryPatchCode".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            607,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::LessThanOrEqualAndTryPatchCode);
        LessThanOrEqualAndTryPatchCodeAssembler::GenerateLessThanOrEqualAndTryPatchCodeImpl(&raw mut assembler);
    }

    pub unsafe fn LessThanOrEqual_None_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(LessThanOrEqual_None_BaselineAssembler);
        LessThanOrEqual_None_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"LessThanOrEqual_None_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            607,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::LessThanOrEqual_None_Baseline);
        LessThanOrEqual_None_BaselineAssembler::GenerateLessThanOrEqual_None_BaselineImpl(&raw mut assembler);
    }

    pub unsafe fn LessThanOrEqual_Number_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(LessThanOrEqual_Number_BaselineAssembler);
        LessThanOrEqual_Number_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"LessThanOrEqual_Number_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            607,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::LessThanOrEqual_Number_Baseline);
        LessThanOrEqual_Number_BaselineAssembler::GenerateLessThanOrEqual_Number_BaselineImpl(&raw mut assembler);
    }

    pub unsafe fn LessThanOrEqual_SignedSmall_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(LessThanOrEqual_SignedSmall_BaselineAssembler);
        LessThanOrEqual_SignedSmall_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"LessThanOrEqual_SignedSmall_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            607,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::LessThanOrEqual_SignedSmall_Baseline);
        LessThanOrEqual_SignedSmall_BaselineAssembler::GenerateLessThanOrEqual_SignedSmall_BaselineImpl(
            &raw mut assembler,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LessThanOrEqualAndTryPatchCodeAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for LessThanOrEqualAndTryPatchCodeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LessThanOrEqualAndTryPatchCodeAssembler) {
        LessThanOrEqualAndTryPatchCodeAssembler::dtor(this)
    }
}

impl LessThanOrEqualAndTryPatchCodeAssembler {
    pub unsafe fn GenerateLessThanOrEqualAndTryPatchCodeImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            CompareAndTryPatchCodeDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5c914.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            CompareAndTryPatchCodeDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5c914.p() }),
        );
        let current_feedback =
            Self::UncheckedParameter_Int32T(this, CompareAndTryPatchCodeDescriptor::kCurrentFeedback);
        let feedback_offset =
            Self::UncheckedParameter_UintPtrT(this, CompareAndTryPatchCodeDescriptor::kFeedbackOffset);
        CodeStubAssembler::GenerateLessThanOrEqualAndTryPatchCode(
            this as *mut CodeStubAssembler,
            lhs,
            rhs,
            current_feedback,
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: CompareAndTryPatchCodeDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: CompareAndTryPatchCodeDescriptor_ParameterIndices,
    ) -> TNode_Int32T {
        CodeAssembler::UncheckedParameter_Int32T(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: CompareAndTryPatchCodeDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LessThanOrEqual_None_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for LessThanOrEqual_None_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LessThanOrEqual_None_BaselineAssembler) {
        LessThanOrEqual_None_BaselineAssembler::dtor(this)
    }
}

impl LessThanOrEqual_None_BaselineAssembler {
    pub unsafe fn GenerateLessThanOrEqual_None_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            Compare_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b5132.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            Compare_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b5132.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_IntPtrT(this, Compare_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        CodeAssembler::TailCallBuiltin_TNode_Object_a75d(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::LessThanOrEqualAndTryPatchCode,
            TNode_Object::new_Context(CodeStubAssembler::LoadContextFromBaseline(this as *mut CodeStubAssembler)),
            lhs,
            rhs,
            CodeAssembler::Int32Constant(
                &raw mut (*this).base.base_CodeAssembler,
                compare_operation_feedback_type_index::kNone as i32,
            ),
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_IntPtrT(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_IntPtrT {
        CodeAssembler::UncheckedParameter_IntPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LessThanOrEqual_Number_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for LessThanOrEqual_Number_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LessThanOrEqual_Number_BaselineAssembler) {
        LessThanOrEqual_Number_BaselineAssembler::dtor(this)
    }
}

impl LessThanOrEqual_Number_BaselineAssembler {
    pub unsafe fn GenerateLessThanOrEqual_Number_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            Compare_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_6cc4d.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            Compare_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_6cc4d.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_UintPtrT(this, Compare_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        CodeStubAssembler::GenerateNumberRelationalCompare(
            this as *mut CodeStubAssembler,
            operation::kLessThanOrEqual,
            lhs,
            rhs,
            feedback_offset,
            builtin::LessThanOrEqualAndTryPatchCode,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LessThanOrEqual_SignedSmall_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for LessThanOrEqual_SignedSmall_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LessThanOrEqual_SignedSmall_BaselineAssembler) {
        LessThanOrEqual_SignedSmall_BaselineAssembler::dtor(this)
    }
}

impl LessThanOrEqual_SignedSmall_BaselineAssembler {
    pub unsafe fn GenerateLessThanOrEqual_SignedSmall_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            Compare_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_30430.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            Compare_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_30430.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_UintPtrT(this, Compare_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        CodeStubAssembler::GenerateSmiRelationalCompare(
            this as *mut CodeStubAssembler,
            operation::kLessThanOrEqual,
            lhs,
            rhs,
            feedback_offset,
            builtin::LessThanOrEqualAndTryPatchCode,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn GreaterThanAndTryPatchCode(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(GreaterThanAndTryPatchCodeAssembler);
        GreaterThanAndTryPatchCodeAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"GreaterThanAndTryPatchCode".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            608,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::GreaterThanAndTryPatchCode);
        GreaterThanAndTryPatchCodeAssembler::GenerateGreaterThanAndTryPatchCodeImpl(&raw mut assembler);
    }

    pub unsafe fn GreaterThan_None_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(GreaterThan_None_BaselineAssembler);
        GreaterThan_None_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"GreaterThan_None_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            608,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::GreaterThan_None_Baseline);
        GreaterThan_None_BaselineAssembler::GenerateGreaterThan_None_BaselineImpl(&raw mut assembler);
    }

    pub unsafe fn GreaterThan_Number_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(GreaterThan_Number_BaselineAssembler);
        GreaterThan_Number_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"GreaterThan_Number_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            608,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::GreaterThan_Number_Baseline);
        GreaterThan_Number_BaselineAssembler::GenerateGreaterThan_Number_BaselineImpl(&raw mut assembler);
    }

    pub unsafe fn GreaterThan_SignedSmall_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(GreaterThan_SignedSmall_BaselineAssembler);
        GreaterThan_SignedSmall_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"GreaterThan_SignedSmall_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            608,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::GreaterThan_SignedSmall_Baseline);
        GreaterThan_SignedSmall_BaselineAssembler::GenerateGreaterThan_SignedSmall_BaselineImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GreaterThanAndTryPatchCodeAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for GreaterThanAndTryPatchCodeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GreaterThanAndTryPatchCodeAssembler) {
        GreaterThanAndTryPatchCodeAssembler::dtor(this)
    }
}

impl GreaterThanAndTryPatchCodeAssembler {
    pub unsafe fn GenerateGreaterThanAndTryPatchCodeImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            CompareAndTryPatchCodeDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_41b60.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            CompareAndTryPatchCodeDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_41b60.p() }),
        );
        let current_feedback =
            Self::UncheckedParameter_Int32T(this, CompareAndTryPatchCodeDescriptor::kCurrentFeedback);
        let feedback_offset =
            Self::UncheckedParameter_UintPtrT(this, CompareAndTryPatchCodeDescriptor::kFeedbackOffset);
        CodeStubAssembler::GenerateGreaterThanAndTryPatchCode(
            this as *mut CodeStubAssembler,
            lhs,
            rhs,
            current_feedback,
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: CompareAndTryPatchCodeDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: CompareAndTryPatchCodeDescriptor_ParameterIndices,
    ) -> TNode_Int32T {
        CodeAssembler::UncheckedParameter_Int32T(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: CompareAndTryPatchCodeDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GreaterThan_None_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for GreaterThan_None_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GreaterThan_None_BaselineAssembler) { GreaterThan_None_BaselineAssembler::dtor(this) }
}

impl GreaterThan_None_BaselineAssembler {
    pub unsafe fn GenerateGreaterThan_None_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            Compare_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_871d0.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            Compare_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_871d0.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_IntPtrT(this, Compare_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        CodeAssembler::TailCallBuiltin_TNode_Object_a75d(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::GreaterThanAndTryPatchCode,
            TNode_Object::new_Context(CodeStubAssembler::LoadContextFromBaseline(this as *mut CodeStubAssembler)),
            lhs,
            rhs,
            CodeAssembler::Int32Constant(
                &raw mut (*this).base.base_CodeAssembler,
                compare_operation_feedback_type_index::kNone as i32,
            ),
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_IntPtrT(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_IntPtrT {
        CodeAssembler::UncheckedParameter_IntPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GreaterThan_Number_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for GreaterThan_Number_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GreaterThan_Number_BaselineAssembler) {
        GreaterThan_Number_BaselineAssembler::dtor(this)
    }
}

impl GreaterThan_Number_BaselineAssembler {
    pub unsafe fn GenerateGreaterThan_Number_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            Compare_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_bd318.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            Compare_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_bd318.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_UintPtrT(this, Compare_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        CodeStubAssembler::GenerateNumberRelationalCompare(
            this as *mut CodeStubAssembler,
            operation::kGreaterThan,
            lhs,
            rhs,
            feedback_offset,
            builtin::GreaterThanAndTryPatchCode,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GreaterThan_SignedSmall_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for GreaterThan_SignedSmall_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GreaterThan_SignedSmall_BaselineAssembler) {
        GreaterThan_SignedSmall_BaselineAssembler::dtor(this)
    }
}

impl GreaterThan_SignedSmall_BaselineAssembler {
    pub unsafe fn GenerateGreaterThan_SignedSmall_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            Compare_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_71f49.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            Compare_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_71f49.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_UintPtrT(this, Compare_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        CodeStubAssembler::GenerateSmiRelationalCompare(
            this as *mut CodeStubAssembler,
            operation::kGreaterThan,
            lhs,
            rhs,
            feedback_offset,
            builtin::GreaterThanAndTryPatchCode,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn GreaterThanOrEqualAndTryPatchCode(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(GreaterThanOrEqualAndTryPatchCodeAssembler);
        GreaterThanOrEqualAndTryPatchCodeAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"GreaterThanOrEqualAndTryPatchCode".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            609,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::GreaterThanOrEqualAndTryPatchCode);
        GreaterThanOrEqualAndTryPatchCodeAssembler::GenerateGreaterThanOrEqualAndTryPatchCodeImpl(&raw mut assembler);
    }

    pub unsafe fn GreaterThanOrEqual_None_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(GreaterThanOrEqual_None_BaselineAssembler);
        GreaterThanOrEqual_None_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"GreaterThanOrEqual_None_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            609,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::GreaterThanOrEqual_None_Baseline);
        GreaterThanOrEqual_None_BaselineAssembler::GenerateGreaterThanOrEqual_None_BaselineImpl(&raw mut assembler);
    }

    pub unsafe fn GreaterThanOrEqual_Number_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(GreaterThanOrEqual_Number_BaselineAssembler);
        GreaterThanOrEqual_Number_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"GreaterThanOrEqual_Number_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            609,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::GreaterThanOrEqual_Number_Baseline);
        GreaterThanOrEqual_Number_BaselineAssembler::GenerateGreaterThanOrEqual_Number_BaselineImpl(&raw mut assembler);
    }

    pub unsafe fn GreaterThanOrEqual_SignedSmall_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(GreaterThanOrEqual_SignedSmall_BaselineAssembler);
        GreaterThanOrEqual_SignedSmall_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"GreaterThanOrEqual_SignedSmall_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            609,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::GreaterThanOrEqual_SignedSmall_Baseline);
        GreaterThanOrEqual_SignedSmall_BaselineAssembler::GenerateGreaterThanOrEqual_SignedSmall_BaselineImpl(
            &raw mut assembler,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GreaterThanOrEqualAndTryPatchCodeAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for GreaterThanOrEqualAndTryPatchCodeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GreaterThanOrEqualAndTryPatchCodeAssembler) {
        GreaterThanOrEqualAndTryPatchCodeAssembler::dtor(this)
    }
}

impl GreaterThanOrEqualAndTryPatchCodeAssembler {
    pub unsafe fn GenerateGreaterThanOrEqualAndTryPatchCodeImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            CompareAndTryPatchCodeDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d7c16.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            CompareAndTryPatchCodeDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d7c16.p() }),
        );
        let current_feedback =
            Self::UncheckedParameter_Int32T(this, CompareAndTryPatchCodeDescriptor::kCurrentFeedback);
        let feedback_offset =
            Self::UncheckedParameter_UintPtrT(this, CompareAndTryPatchCodeDescriptor::kFeedbackOffset);
        CodeStubAssembler::GenerateGreaterThanOrEqualAndTryPatchCode(
            this as *mut CodeStubAssembler,
            lhs,
            rhs,
            current_feedback,
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: CompareAndTryPatchCodeDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: CompareAndTryPatchCodeDescriptor_ParameterIndices,
    ) -> TNode_Int32T {
        CodeAssembler::UncheckedParameter_Int32T(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: CompareAndTryPatchCodeDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GreaterThanOrEqual_None_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for GreaterThanOrEqual_None_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GreaterThanOrEqual_None_BaselineAssembler) {
        GreaterThanOrEqual_None_BaselineAssembler::dtor(this)
    }
}

impl GreaterThanOrEqual_None_BaselineAssembler {
    pub unsafe fn GenerateGreaterThanOrEqual_None_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            Compare_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1cfe8.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            Compare_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1cfe8.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_IntPtrT(this, Compare_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        CodeAssembler::TailCallBuiltin_TNode_Object_a75d(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::GreaterThanOrEqualAndTryPatchCode,
            TNode_Object::new_Context(CodeStubAssembler::LoadContextFromBaseline(this as *mut CodeStubAssembler)),
            lhs,
            rhs,
            CodeAssembler::Int32Constant(
                &raw mut (*this).base.base_CodeAssembler,
                compare_operation_feedback_type_index::kNone as i32,
            ),
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_IntPtrT(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_IntPtrT {
        CodeAssembler::UncheckedParameter_IntPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GreaterThanOrEqual_Number_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for GreaterThanOrEqual_Number_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GreaterThanOrEqual_Number_BaselineAssembler) {
        GreaterThanOrEqual_Number_BaselineAssembler::dtor(this)
    }
}

impl GreaterThanOrEqual_Number_BaselineAssembler {
    pub unsafe fn GenerateGreaterThanOrEqual_Number_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            Compare_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_0ec39.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            Compare_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_0ec39.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_UintPtrT(this, Compare_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        CodeStubAssembler::GenerateNumberRelationalCompare(
            this as *mut CodeStubAssembler,
            operation::kGreaterThanOrEqual,
            lhs,
            rhs,
            feedback_offset,
            builtin::GreaterThanOrEqualAndTryPatchCode,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GreaterThanOrEqual_SignedSmall_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for GreaterThanOrEqual_SignedSmall_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GreaterThanOrEqual_SignedSmall_BaselineAssembler) {
        GreaterThanOrEqual_SignedSmall_BaselineAssembler::dtor(this)
    }
}

impl GreaterThanOrEqual_SignedSmall_BaselineAssembler {
    pub unsafe fn GenerateGreaterThanOrEqual_SignedSmall_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            Compare_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f79ee.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            Compare_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f79ee.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_UintPtrT(this, Compare_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        CodeStubAssembler::GenerateSmiRelationalCompare(
            this as *mut CodeStubAssembler,
            operation::kGreaterThanOrEqual,
            lhs,
            rhs,
            feedback_offset,
            builtin::GreaterThanOrEqualAndTryPatchCode,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: Compare_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddAndTryPatchCodeAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for AddAndTryPatchCodeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AddAndTryPatchCodeAssembler) { AddAndTryPatchCodeAssembler::dtor(this) }
}

impl AddAndTryPatchCodeAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateAddAndTryPatchCodeImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            BinaryOpAndTryPatchCodeDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_345c3.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            BinaryOpAndTryPatchCodeDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_345c3.p() }),
        );
        let current_feedback =
            Self::UncheckedParameter_Int32T(this, BinaryOpAndTryPatchCodeDescriptor::kCurrentFeedback);
        let feedback_offset =
            Self::UncheckedParameter_UintPtrT(this, BinaryOpAndTryPatchCodeDescriptor::kFeedbackOffset);
        CodeStubAssembler::GenerateBinaryOpAndTryPatchCode(
            this as *mut CodeStubAssembler,
            operation::kAdd,
            lhs,
            rhs,
            current_feedback,
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BinaryOpAndTryPatchCodeDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: BinaryOpAndTryPatchCodeDescriptor_ParameterIndices,
    ) -> TNode_Int32T {
        CodeAssembler::UncheckedParameter_Int32T(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: BinaryOpAndTryPatchCodeDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Add_None_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for Add_None_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Add_None_BaselineAssembler) { Add_None_BaselineAssembler::dtor(this) }
}

impl Add_None_BaselineAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateAdd_None_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8634c.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8634c.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_UintPtrT(this, BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        CodeAssembler::TailCallBuiltin_TNode_Object_0206(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::AddAndTryPatchCode,
            TNode_Object::new_Context(CodeStubAssembler::LoadContextFromBaseline(this as *mut CodeStubAssembler)),
            lhs,
            rhs,
            CodeAssembler::Int32Constant(
                &raw mut (*this).base.base_CodeAssembler,
                binary_operation_feedback_type_index::kNone as i32,
            ),
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Add_Number_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for Add_Number_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Add_Number_BaselineAssembler) { Add_Number_BaselineAssembler::dtor(this) }
}

impl Add_Number_BaselineAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateAdd_Number_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_53f79.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_53f79.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_UintPtrT(this, BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        CodeStubAssembler::GenerateNumberBinaryOp(
            this as *mut CodeStubAssembler,
            operation::kAdd,
            lhs,
            rhs,
            feedback_offset,
            builtin::AddAndTryPatchCode,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Add_SignedSmall_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for Add_SignedSmall_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Add_SignedSmall_BaselineAssembler) { Add_SignedSmall_BaselineAssembler::dtor(this) }
}

impl Add_SignedSmall_BaselineAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateAdd_SignedSmall_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_3b9f5.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_3b9f5.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_UintPtrT(this, BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        CodeStubAssembler::GenerateSmiBinaryOp(
            this as *mut CodeStubAssembler,
            operation::kAdd,
            lhs,
            rhs,
            feedback_offset,
            builtin::AddAndTryPatchCode,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn AddAndTryPatchCode(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AddAndTryPatchCodeAssembler);
        AddAndTryPatchCodeAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"AddAndTryPatchCode".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            657,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::AddAndTryPatchCode);
        AddAndTryPatchCodeAssembler::GenerateAddAndTryPatchCodeImpl(&raw mut assembler);
    }

    pub unsafe fn Add_None_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(Add_None_BaselineAssembler);
        Add_None_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Add_None_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            657,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::Add_None_Baseline);
        Add_None_BaselineAssembler::GenerateAdd_None_BaselineImpl(&raw mut assembler);
    }

    pub unsafe fn Add_Number_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(Add_Number_BaselineAssembler);
        Add_Number_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Add_Number_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            657,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::Add_Number_Baseline);
        Add_Number_BaselineAssembler::GenerateAdd_Number_BaselineImpl(&raw mut assembler);
    }

    pub unsafe fn Add_SignedSmall_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(Add_SignedSmall_BaselineAssembler);
        Add_SignedSmall_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Add_SignedSmall_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            657,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::Add_SignedSmall_Baseline);
        Add_SignedSmall_BaselineAssembler::GenerateAdd_SignedSmall_BaselineImpl(&raw mut assembler);
    }

    pub unsafe fn SubtractAndTryPatchCode(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(SubtractAndTryPatchCodeAssembler);
        SubtractAndTryPatchCodeAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"SubtractAndTryPatchCode".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            658,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::SubtractAndTryPatchCode);
        SubtractAndTryPatchCodeAssembler::GenerateSubtractAndTryPatchCodeImpl(&raw mut assembler);
    }

    pub unsafe fn Subtract_None_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(Subtract_None_BaselineAssembler);
        Subtract_None_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Subtract_None_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            658,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::Subtract_None_Baseline);
        Subtract_None_BaselineAssembler::GenerateSubtract_None_BaselineImpl(&raw mut assembler);
    }

    pub unsafe fn Subtract_Number_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(Subtract_Number_BaselineAssembler);
        Subtract_Number_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Subtract_Number_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            658,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::Subtract_Number_Baseline);
        Subtract_Number_BaselineAssembler::GenerateSubtract_Number_BaselineImpl(&raw mut assembler);
    }

    pub unsafe fn Subtract_SignedSmall_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(Subtract_SignedSmall_BaselineAssembler);
        Subtract_SignedSmall_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Subtract_SignedSmall_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            658,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::Subtract_SignedSmall_Baseline);
        Subtract_SignedSmall_BaselineAssembler::GenerateSubtract_SignedSmall_BaselineImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SubtractAndTryPatchCodeAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for SubtractAndTryPatchCodeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SubtractAndTryPatchCodeAssembler) { SubtractAndTryPatchCodeAssembler::dtor(this) }
}

impl SubtractAndTryPatchCodeAssembler {
    pub unsafe fn GenerateSubtractAndTryPatchCodeImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            BinaryOpAndTryPatchCodeDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_66d98.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            BinaryOpAndTryPatchCodeDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_66d98.p() }),
        );
        let current_feedback =
            Self::UncheckedParameter_Int32T(this, BinaryOpAndTryPatchCodeDescriptor::kCurrentFeedback);
        let feedback_offset =
            Self::UncheckedParameter_UintPtrT(this, BinaryOpAndTryPatchCodeDescriptor::kFeedbackOffset);
        CodeStubAssembler::GenerateBinaryOpAndTryPatchCode(
            this as *mut CodeStubAssembler,
            operation::kSubtract,
            lhs,
            rhs,
            current_feedback,
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BinaryOpAndTryPatchCodeDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: BinaryOpAndTryPatchCodeDescriptor_ParameterIndices,
    ) -> TNode_Int32T {
        CodeAssembler::UncheckedParameter_Int32T(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: BinaryOpAndTryPatchCodeDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Subtract_None_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for Subtract_None_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Subtract_None_BaselineAssembler) { Subtract_None_BaselineAssembler::dtor(this) }
}

impl Subtract_None_BaselineAssembler {
    pub unsafe fn GenerateSubtract_None_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_cb667.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_cb667.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_UintPtrT(this, BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        CodeAssembler::TailCallBuiltin_TNode_Object_0206(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::SubtractAndTryPatchCode,
            TNode_Object::new_Context(CodeStubAssembler::LoadContextFromBaseline(this as *mut CodeStubAssembler)),
            lhs,
            rhs,
            CodeAssembler::Int32Constant(
                &raw mut (*this).base.base_CodeAssembler,
                binary_operation_feedback_type_index::kNone as i32,
            ),
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Subtract_Number_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for Subtract_Number_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Subtract_Number_BaselineAssembler) { Subtract_Number_BaselineAssembler::dtor(this) }
}

impl Subtract_Number_BaselineAssembler {
    pub unsafe fn GenerateSubtract_Number_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_65c52.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_65c52.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_UintPtrT(this, BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        CodeStubAssembler::GenerateNumberBinaryOp(
            this as *mut CodeStubAssembler,
            operation::kSubtract,
            lhs,
            rhs,
            feedback_offset,
            builtin::SubtractAndTryPatchCode,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Subtract_SignedSmall_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for Subtract_SignedSmall_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Subtract_SignedSmall_BaselineAssembler) {
        Subtract_SignedSmall_BaselineAssembler::dtor(this)
    }
}

impl Subtract_SignedSmall_BaselineAssembler {
    pub unsafe fn GenerateSubtract_SignedSmall_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_05049.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_05049.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_UintPtrT(this, BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        CodeStubAssembler::GenerateSmiBinaryOp(
            this as *mut CodeStubAssembler,
            operation::kSubtract,
            lhs,
            rhs,
            feedback_offset,
            builtin::SubtractAndTryPatchCode,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn MultiplyAndTryPatchCode(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(MultiplyAndTryPatchCodeAssembler);
        MultiplyAndTryPatchCodeAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"MultiplyAndTryPatchCode".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            659,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::MultiplyAndTryPatchCode);
        MultiplyAndTryPatchCodeAssembler::GenerateMultiplyAndTryPatchCodeImpl(&raw mut assembler);
    }

    pub unsafe fn Multiply_None_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(Multiply_None_BaselineAssembler);
        Multiply_None_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Multiply_None_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            659,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::Multiply_None_Baseline);
        Multiply_None_BaselineAssembler::GenerateMultiply_None_BaselineImpl(&raw mut assembler);
    }

    pub unsafe fn Multiply_Number_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(Multiply_Number_BaselineAssembler);
        Multiply_Number_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Multiply_Number_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            659,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::Multiply_Number_Baseline);
        Multiply_Number_BaselineAssembler::GenerateMultiply_Number_BaselineImpl(&raw mut assembler);
    }

    pub unsafe fn Multiply_SignedSmall_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(Multiply_SignedSmall_BaselineAssembler);
        Multiply_SignedSmall_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Multiply_SignedSmall_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            659,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::Multiply_SignedSmall_Baseline);
        Multiply_SignedSmall_BaselineAssembler::GenerateMultiply_SignedSmall_BaselineImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultiplyAndTryPatchCodeAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for MultiplyAndTryPatchCodeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut MultiplyAndTryPatchCodeAssembler) { MultiplyAndTryPatchCodeAssembler::dtor(this) }
}

impl MultiplyAndTryPatchCodeAssembler {
    pub unsafe fn GenerateMultiplyAndTryPatchCodeImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            BinaryOpAndTryPatchCodeDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_75056.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            BinaryOpAndTryPatchCodeDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_75056.p() }),
        );
        let current_feedback =
            Self::UncheckedParameter_Int32T(this, BinaryOpAndTryPatchCodeDescriptor::kCurrentFeedback);
        let feedback_offset =
            Self::UncheckedParameter_UintPtrT(this, BinaryOpAndTryPatchCodeDescriptor::kFeedbackOffset);
        CodeStubAssembler::GenerateBinaryOpAndTryPatchCode(
            this as *mut CodeStubAssembler,
            operation::kMultiply,
            lhs,
            rhs,
            current_feedback,
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BinaryOpAndTryPatchCodeDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: BinaryOpAndTryPatchCodeDescriptor_ParameterIndices,
    ) -> TNode_Int32T {
        CodeAssembler::UncheckedParameter_Int32T(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: BinaryOpAndTryPatchCodeDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Multiply_None_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for Multiply_None_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Multiply_None_BaselineAssembler) { Multiply_None_BaselineAssembler::dtor(this) }
}

impl Multiply_None_BaselineAssembler {
    pub unsafe fn GenerateMultiply_None_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_844e4.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_844e4.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_UintPtrT(this, BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        CodeAssembler::TailCallBuiltin_TNode_Object_0206(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::MultiplyAndTryPatchCode,
            TNode_Object::new_Context(CodeStubAssembler::LoadContextFromBaseline(this as *mut CodeStubAssembler)),
            lhs,
            rhs,
            CodeAssembler::Int32Constant(
                &raw mut (*this).base.base_CodeAssembler,
                binary_operation_feedback_type_index::kNone as i32,
            ),
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Multiply_Number_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for Multiply_Number_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Multiply_Number_BaselineAssembler) { Multiply_Number_BaselineAssembler::dtor(this) }
}

impl Multiply_Number_BaselineAssembler {
    pub unsafe fn GenerateMultiply_Number_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c381f.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c381f.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_UintPtrT(this, BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        CodeStubAssembler::GenerateNumberBinaryOp(
            this as *mut CodeStubAssembler,
            operation::kMultiply,
            lhs,
            rhs,
            feedback_offset,
            builtin::MultiplyAndTryPatchCode,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Multiply_SignedSmall_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for Multiply_SignedSmall_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Multiply_SignedSmall_BaselineAssembler) {
        Multiply_SignedSmall_BaselineAssembler::dtor(this)
    }
}

impl Multiply_SignedSmall_BaselineAssembler {
    pub unsafe fn GenerateMultiply_SignedSmall_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e4677.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e4677.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_UintPtrT(this, BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        CodeStubAssembler::GenerateSmiBinaryOp(
            this as *mut CodeStubAssembler,
            operation::kMultiply,
            lhs,
            rhs,
            feedback_offset,
            builtin::MultiplyAndTryPatchCode,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn DivideAndTryPatchCode(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(DivideAndTryPatchCodeAssembler);
        DivideAndTryPatchCodeAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"DivideAndTryPatchCode".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            660,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::DivideAndTryPatchCode);
        DivideAndTryPatchCodeAssembler::GenerateDivideAndTryPatchCodeImpl(&raw mut assembler);
    }

    pub unsafe fn Divide_None_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(Divide_None_BaselineAssembler);
        Divide_None_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Divide_None_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            660,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::Divide_None_Baseline);
        Divide_None_BaselineAssembler::GenerateDivide_None_BaselineImpl(&raw mut assembler);
    }

    pub unsafe fn Divide_Number_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(Divide_Number_BaselineAssembler);
        Divide_Number_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Divide_Number_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            660,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::Divide_Number_Baseline);
        Divide_Number_BaselineAssembler::GenerateDivide_Number_BaselineImpl(&raw mut assembler);
    }

    pub unsafe fn Divide_SignedSmall_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(Divide_SignedSmall_BaselineAssembler);
        Divide_SignedSmall_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Divide_SignedSmall_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            660,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::Divide_SignedSmall_Baseline);
        Divide_SignedSmall_BaselineAssembler::GenerateDivide_SignedSmall_BaselineImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DivideAndTryPatchCodeAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for DivideAndTryPatchCodeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DivideAndTryPatchCodeAssembler) { DivideAndTryPatchCodeAssembler::dtor(this) }
}

impl DivideAndTryPatchCodeAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateDivideAndTryPatchCodeImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            BinaryOpAndTryPatchCodeDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_87444.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            BinaryOpAndTryPatchCodeDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_87444.p() }),
        );
        let current_feedback =
            Self::UncheckedParameter_Int32T(this, BinaryOpAndTryPatchCodeDescriptor::kCurrentFeedback);
        let feedback_offset =
            Self::UncheckedParameter_UintPtrT(this, BinaryOpAndTryPatchCodeDescriptor::kFeedbackOffset);
        CodeStubAssembler::GenerateBinaryOpAndTryPatchCode(
            this as *mut CodeStubAssembler,
            operation::kDivide,
            lhs,
            rhs,
            current_feedback,
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BinaryOpAndTryPatchCodeDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: BinaryOpAndTryPatchCodeDescriptor_ParameterIndices,
    ) -> TNode_Int32T {
        CodeAssembler::UncheckedParameter_Int32T(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: BinaryOpAndTryPatchCodeDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Divide_None_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for Divide_None_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Divide_None_BaselineAssembler) { Divide_None_BaselineAssembler::dtor(this) }
}

impl Divide_None_BaselineAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateDivide_None_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f4c93.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f4c93.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_UintPtrT(this, BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        CodeAssembler::TailCallBuiltin_TNode_Object_0206(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::DivideAndTryPatchCode,
            TNode_Object::new_Context(CodeStubAssembler::LoadContextFromBaseline(this as *mut CodeStubAssembler)),
            lhs,
            rhs,
            CodeAssembler::Int32Constant(
                &raw mut (*this).base.base_CodeAssembler,
                binary_operation_feedback_type_index::kNone as i32,
            ),
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Divide_Number_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for Divide_Number_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Divide_Number_BaselineAssembler) { Divide_Number_BaselineAssembler::dtor(this) }
}

impl Divide_Number_BaselineAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateDivide_Number_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8527c.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8527c.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_UintPtrT(this, BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        CodeStubAssembler::GenerateNumberBinaryOp(
            this as *mut CodeStubAssembler,
            operation::kDivide,
            lhs,
            rhs,
            feedback_offset,
            builtin::DivideAndTryPatchCode,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Divide_SignedSmall_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for Divide_SignedSmall_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Divide_SignedSmall_BaselineAssembler) {
        Divide_SignedSmall_BaselineAssembler::dtor(this)
    }
}

impl Divide_SignedSmall_BaselineAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateDivide_SignedSmall_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8c60e.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8c60e.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_UintPtrT(this, BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        CodeStubAssembler::GenerateSmiBinaryOp(
            this as *mut CodeStubAssembler,
            operation::kDivide,
            lhs,
            rhs,
            feedback_offset,
            builtin::DivideAndTryPatchCode,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn ModulusAndTryPatchCode(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(ModulusAndTryPatchCodeAssembler);
        ModulusAndTryPatchCodeAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ModulusAndTryPatchCode".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            661,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::ModulusAndTryPatchCode);
        ModulusAndTryPatchCodeAssembler::GenerateModulusAndTryPatchCodeImpl(&raw mut assembler);
    }

    pub unsafe fn Modulus_None_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(Modulus_None_BaselineAssembler);
        Modulus_None_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Modulus_None_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            661,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::Modulus_None_Baseline);
        Modulus_None_BaselineAssembler::GenerateModulus_None_BaselineImpl(&raw mut assembler);
    }

    pub unsafe fn Modulus_Number_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(Modulus_Number_BaselineAssembler);
        Modulus_Number_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Modulus_Number_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            661,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::Modulus_Number_Baseline);
        Modulus_Number_BaselineAssembler::GenerateModulus_Number_BaselineImpl(&raw mut assembler);
    }

    pub unsafe fn Modulus_SignedSmall_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(Modulus_SignedSmall_BaselineAssembler);
        Modulus_SignedSmall_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Modulus_SignedSmall_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            661,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::Modulus_SignedSmall_Baseline);
        Modulus_SignedSmall_BaselineAssembler::GenerateModulus_SignedSmall_BaselineImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModulusAndTryPatchCodeAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for ModulusAndTryPatchCodeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ModulusAndTryPatchCodeAssembler) { ModulusAndTryPatchCodeAssembler::dtor(this) }
}

impl ModulusAndTryPatchCodeAssembler {
    pub unsafe fn GenerateModulusAndTryPatchCodeImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            BinaryOpAndTryPatchCodeDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_aaa17.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            BinaryOpAndTryPatchCodeDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_aaa17.p() }),
        );
        let current_feedback =
            Self::UncheckedParameter_Int32T(this, BinaryOpAndTryPatchCodeDescriptor::kCurrentFeedback);
        let feedback_offset =
            Self::UncheckedParameter_UintPtrT(this, BinaryOpAndTryPatchCodeDescriptor::kFeedbackOffset);
        CodeStubAssembler::GenerateBinaryOpAndTryPatchCode(
            this as *mut CodeStubAssembler,
            operation::kModulus,
            lhs,
            rhs,
            current_feedback,
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BinaryOpAndTryPatchCodeDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: BinaryOpAndTryPatchCodeDescriptor_ParameterIndices,
    ) -> TNode_Int32T {
        CodeAssembler::UncheckedParameter_Int32T(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: BinaryOpAndTryPatchCodeDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Modulus_None_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for Modulus_None_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Modulus_None_BaselineAssembler) { Modulus_None_BaselineAssembler::dtor(this) }
}

impl Modulus_None_BaselineAssembler {
    pub unsafe fn GenerateModulus_None_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_26335.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_26335.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_UintPtrT(this, BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        CodeAssembler::TailCallBuiltin_TNode_Object_0206(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::ModulusAndTryPatchCode,
            TNode_Object::new_Context(CodeStubAssembler::LoadContextFromBaseline(this as *mut CodeStubAssembler)),
            lhs,
            rhs,
            CodeAssembler::Int32Constant(
                &raw mut (*this).base.base_CodeAssembler,
                binary_operation_feedback_type_index::kNone as i32,
            ),
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Modulus_Number_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for Modulus_Number_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Modulus_Number_BaselineAssembler) { Modulus_Number_BaselineAssembler::dtor(this) }
}

impl Modulus_Number_BaselineAssembler {
    pub unsafe fn GenerateModulus_Number_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_29943.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_29943.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_UintPtrT(this, BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        CodeStubAssembler::GenerateNumberBinaryOp(
            this as *mut CodeStubAssembler,
            operation::kModulus,
            lhs,
            rhs,
            feedback_offset,
            builtin::ModulusAndTryPatchCode,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Modulus_SignedSmall_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for Modulus_SignedSmall_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Modulus_SignedSmall_BaselineAssembler) {
        Modulus_SignedSmall_BaselineAssembler::dtor(this)
    }
}

impl Modulus_SignedSmall_BaselineAssembler {
    pub unsafe fn GenerateModulus_SignedSmall_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_51e1f.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_51e1f.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_UintPtrT(this, BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        CodeStubAssembler::GenerateSmiBinaryOp(
            this as *mut CodeStubAssembler,
            operation::kModulus,
            lhs,
            rhs,
            feedback_offset,
            builtin::ModulusAndTryPatchCode,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Add_String_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for Add_String_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Add_String_BaselineAssembler) { Add_String_BaselineAssembler::dtor(this) }
}

impl Add_String_BaselineAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateAdd_String_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_6efce.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_00d56.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_UintPtrT(this, BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        CodeStubAssembler::GenerateStringAdd(this as *mut CodeStubAssembler, lhs, rhs, feedback_offset);
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn Add_String_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(Add_String_BaselineAssembler);
        Add_String_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Add_String_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            664,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::Add_String_Baseline);
        Add_String_BaselineAssembler::GenerateAdd_String_BaselineImpl(&raw mut assembler);
    }

    pub unsafe fn ExponentiateAndTryPatchCode(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(ExponentiateAndTryPatchCodeAssembler);
        ExponentiateAndTryPatchCodeAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ExponentiateAndTryPatchCode".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            672,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::ExponentiateAndTryPatchCode);
        ExponentiateAndTryPatchCodeAssembler::GenerateExponentiateAndTryPatchCodeImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExponentiateAndTryPatchCodeAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for ExponentiateAndTryPatchCodeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExponentiateAndTryPatchCodeAssembler) {
        ExponentiateAndTryPatchCodeAssembler::dtor(this)
    }
}

impl ExponentiateAndTryPatchCodeAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateExponentiateAndTryPatchCodeImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            BinaryOpAndTryPatchCodeDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_3cf73.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            BinaryOpAndTryPatchCodeDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_24879.p() }),
        );
        let current_feedback =
            Self::UncheckedParameter_Int32T(this, BinaryOpAndTryPatchCodeDescriptor::kCurrentFeedback);
        let feedback_offset =
            Self::UncheckedParameter_UintPtrT(this, BinaryOpAndTryPatchCodeDescriptor::kFeedbackOffset);
        CodeStubAssembler::GenerateBinaryOpAndTryPatchCode(
            this as *mut CodeStubAssembler,
            operation::kExponentiate,
            lhs,
            rhs,
            current_feedback,
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BinaryOpAndTryPatchCodeDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: BinaryOpAndTryPatchCodeDescriptor_ParameterIndices,
    ) -> TNode_Int32T {
        CodeAssembler::UncheckedParameter_Int32T(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: BinaryOpAndTryPatchCodeDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn Exponentiate_None_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(Exponentiate_None_BaselineAssembler);
        Exponentiate_None_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Exponentiate_None_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            683,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::Exponentiate_None_Baseline);
        Exponentiate_None_BaselineAssembler::GenerateExponentiate_None_BaselineImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Exponentiate_None_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for Exponentiate_None_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Exponentiate_None_BaselineAssembler) {
        Exponentiate_None_BaselineAssembler::dtor(this)
    }
}

impl Exponentiate_None_BaselineAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateExponentiate_None_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7702b.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7c4b9.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_UintPtrT(this, BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        CodeAssembler::TailCallBuiltin_TNode_Object_0206(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::ExponentiateAndTryPatchCode,
            TNode_Object::new_Context(CodeStubAssembler::LoadContextFromBaseline(this as *mut CodeStubAssembler)),
            lhs,
            rhs,
            CodeAssembler::Int32Constant(
                &raw mut (*this).base.base_CodeAssembler,
                binary_operation_feedback_type_index::kNone as i32,
            ),
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn Exponentiate_Number_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(Exponentiate_Number_BaselineAssembler);
        Exponentiate_Number_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Exponentiate_Number_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            695,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::Exponentiate_Number_Baseline);
        Exponentiate_Number_BaselineAssembler::GenerateExponentiate_Number_BaselineImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Exponentiate_Number_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for Exponentiate_Number_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Exponentiate_Number_BaselineAssembler) {
        Exponentiate_Number_BaselineAssembler::dtor(this)
    }
}

impl Exponentiate_Number_BaselineAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateExponentiate_Number_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_bbab9.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_6cad3.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_UintPtrT(this, BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        CodeStubAssembler::GenerateNumberBinaryOp(
            this as *mut CodeStubAssembler,
            operation::kExponentiate,
            lhs,
            rhs,
            feedback_offset,
            builtin::ExponentiateAndTryPatchCode,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseOrAndTryPatchCodeAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for BitwiseOrAndTryPatchCodeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseOrAndTryPatchCodeAssembler) { BitwiseOrAndTryPatchCodeAssembler::dtor(this) }
}

impl BitwiseOrAndTryPatchCodeAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateBitwiseOrAndTryPatchCodeImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            BinaryOpAndTryPatchCodeDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_71eb6.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            BinaryOpAndTryPatchCodeDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_71eb6.p() }),
        );
        let current_feedback =
            Self::UncheckedParameter_Int32T(this, BinaryOpAndTryPatchCodeDescriptor::kCurrentFeedback);
        let feedback_offset =
            Self::UncheckedParameter_UintPtrT(this, BinaryOpAndTryPatchCodeDescriptor::kFeedbackOffset);
        CodeStubAssembler::GenerateBinaryOpAndTryPatchCode(
            this as *mut CodeStubAssembler,
            operation::kBitwiseOr,
            lhs,
            rhs,
            current_feedback,
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BinaryOpAndTryPatchCodeDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: BinaryOpAndTryPatchCodeDescriptor_ParameterIndices,
    ) -> TNode_Int32T {
        CodeAssembler::UncheckedParameter_Int32T(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: BinaryOpAndTryPatchCodeDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseOr_None_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for BitwiseOr_None_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseOr_None_BaselineAssembler) { BitwiseOr_None_BaselineAssembler::dtor(this) }
}

impl BitwiseOr_None_BaselineAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateBitwiseOr_None_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f30c8.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f30c8.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_UintPtrT(this, BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        CodeAssembler::TailCallBuiltin_TNode_Object_0206(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::BitwiseOrAndTryPatchCode,
            TNode_Object::new_Context(CodeStubAssembler::LoadContextFromBaseline(this as *mut CodeStubAssembler)),
            lhs,
            rhs,
            CodeAssembler::Int32Constant(
                &raw mut (*this).base.base_CodeAssembler,
                binary_operation_feedback_type_index::kNone as i32,
            ),
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseOr_SignedSmall_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for BitwiseOr_SignedSmall_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseOr_SignedSmall_BaselineAssembler) {
        BitwiseOr_SignedSmall_BaselineAssembler::dtor(this)
    }
}

impl BitwiseOr_SignedSmall_BaselineAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateBitwiseOr_SignedSmall_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b1cc3.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b1cc3.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_UintPtrT(this, BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        CodeStubAssembler::GenerateSmiBinaryOp(
            this as *mut CodeStubAssembler,
            operation::kBitwiseOr,
            lhs,
            rhs,
            feedback_offset,
            builtin::BitwiseOrAndTryPatchCode,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn BitwiseOrAndTryPatchCode(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(BitwiseOrAndTryPatchCodeAssembler);
        BitwiseOrAndTryPatchCodeAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"BitwiseOrAndTryPatchCode".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            736,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::BitwiseOrAndTryPatchCode);
        BitwiseOrAndTryPatchCodeAssembler::GenerateBitwiseOrAndTryPatchCodeImpl(&raw mut assembler);
    }

    pub unsafe fn BitwiseOr_None_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(BitwiseOr_None_BaselineAssembler);
        BitwiseOr_None_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"BitwiseOr_None_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            736,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::BitwiseOr_None_Baseline);
        BitwiseOr_None_BaselineAssembler::GenerateBitwiseOr_None_BaselineImpl(&raw mut assembler);
    }

    pub unsafe fn BitwiseOr_SignedSmall_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(BitwiseOr_SignedSmall_BaselineAssembler);
        BitwiseOr_SignedSmall_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"BitwiseOr_SignedSmall_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            736,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::BitwiseOr_SignedSmall_Baseline);
        BitwiseOr_SignedSmall_BaselineAssembler::GenerateBitwiseOr_SignedSmall_BaselineImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseXorAndTryPatchCodeAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for BitwiseXorAndTryPatchCodeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseXorAndTryPatchCodeAssembler) { BitwiseXorAndTryPatchCodeAssembler::dtor(this) }
}

impl BitwiseXorAndTryPatchCodeAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateBitwiseXorAndTryPatchCodeImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            BinaryOpAndTryPatchCodeDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b7e16.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            BinaryOpAndTryPatchCodeDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b7e16.p() }),
        );
        let current_feedback =
            Self::UncheckedParameter_Int32T(this, BinaryOpAndTryPatchCodeDescriptor::kCurrentFeedback);
        let feedback_offset =
            Self::UncheckedParameter_UintPtrT(this, BinaryOpAndTryPatchCodeDescriptor::kFeedbackOffset);
        CodeStubAssembler::GenerateBinaryOpAndTryPatchCode(
            this as *mut CodeStubAssembler,
            operation::kBitwiseXor,
            lhs,
            rhs,
            current_feedback,
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BinaryOpAndTryPatchCodeDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: BinaryOpAndTryPatchCodeDescriptor_ParameterIndices,
    ) -> TNode_Int32T {
        CodeAssembler::UncheckedParameter_Int32T(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: BinaryOpAndTryPatchCodeDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseXor_None_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for BitwiseXor_None_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseXor_None_BaselineAssembler) { BitwiseXor_None_BaselineAssembler::dtor(this) }
}

impl BitwiseXor_None_BaselineAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateBitwiseXor_None_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_25b6a.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_25b6a.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_UintPtrT(this, BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        CodeAssembler::TailCallBuiltin_TNode_Object_0206(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::BitwiseXorAndTryPatchCode,
            TNode_Object::new_Context(CodeStubAssembler::LoadContextFromBaseline(this as *mut CodeStubAssembler)),
            lhs,
            rhs,
            CodeAssembler::Int32Constant(
                &raw mut (*this).base.base_CodeAssembler,
                binary_operation_feedback_type_index::kNone as i32,
            ),
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseXor_SignedSmall_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for BitwiseXor_SignedSmall_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseXor_SignedSmall_BaselineAssembler) {
        BitwiseXor_SignedSmall_BaselineAssembler::dtor(this)
    }
}

impl BitwiseXor_SignedSmall_BaselineAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateBitwiseXor_SignedSmall_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_42376.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_42376.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_UintPtrT(this, BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        CodeStubAssembler::GenerateSmiBinaryOp(
            this as *mut CodeStubAssembler,
            operation::kBitwiseXor,
            lhs,
            rhs,
            feedback_offset,
            builtin::BitwiseXorAndTryPatchCode,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn BitwiseXorAndTryPatchCode(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(BitwiseXorAndTryPatchCodeAssembler);
        BitwiseXorAndTryPatchCodeAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"BitwiseXorAndTryPatchCode".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            737,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::BitwiseXorAndTryPatchCode);
        BitwiseXorAndTryPatchCodeAssembler::GenerateBitwiseXorAndTryPatchCodeImpl(&raw mut assembler);
    }

    pub unsafe fn BitwiseXor_None_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(BitwiseXor_None_BaselineAssembler);
        BitwiseXor_None_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"BitwiseXor_None_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            737,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::BitwiseXor_None_Baseline);
        BitwiseXor_None_BaselineAssembler::GenerateBitwiseXor_None_BaselineImpl(&raw mut assembler);
    }

    pub unsafe fn BitwiseXor_SignedSmall_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(BitwiseXor_SignedSmall_BaselineAssembler);
        BitwiseXor_SignedSmall_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"BitwiseXor_SignedSmall_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            737,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::BitwiseXor_SignedSmall_Baseline);
        BitwiseXor_SignedSmall_BaselineAssembler::GenerateBitwiseXor_SignedSmall_BaselineImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseAndAndTryPatchCodeAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for BitwiseAndAndTryPatchCodeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseAndAndTryPatchCodeAssembler) { BitwiseAndAndTryPatchCodeAssembler::dtor(this) }
}

impl BitwiseAndAndTryPatchCodeAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateBitwiseAndAndTryPatchCodeImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            BinaryOpAndTryPatchCodeDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_92c84.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            BinaryOpAndTryPatchCodeDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_92c84.p() }),
        );
        let current_feedback =
            Self::UncheckedParameter_Int32T(this, BinaryOpAndTryPatchCodeDescriptor::kCurrentFeedback);
        let feedback_offset =
            Self::UncheckedParameter_UintPtrT(this, BinaryOpAndTryPatchCodeDescriptor::kFeedbackOffset);
        CodeStubAssembler::GenerateBinaryOpAndTryPatchCode(
            this as *mut CodeStubAssembler,
            operation::kBitwiseAnd,
            lhs,
            rhs,
            current_feedback,
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BinaryOpAndTryPatchCodeDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: BinaryOpAndTryPatchCodeDescriptor_ParameterIndices,
    ) -> TNode_Int32T {
        CodeAssembler::UncheckedParameter_Int32T(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: BinaryOpAndTryPatchCodeDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseAnd_None_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for BitwiseAnd_None_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseAnd_None_BaselineAssembler) { BitwiseAnd_None_BaselineAssembler::dtor(this) }
}

impl BitwiseAnd_None_BaselineAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateBitwiseAnd_None_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e5c11.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e5c11.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_UintPtrT(this, BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        CodeAssembler::TailCallBuiltin_TNode_Object_0206(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::BitwiseAndAndTryPatchCode,
            TNode_Object::new_Context(CodeStubAssembler::LoadContextFromBaseline(this as *mut CodeStubAssembler)),
            lhs,
            rhs,
            CodeAssembler::Int32Constant(
                &raw mut (*this).base.base_CodeAssembler,
                binary_operation_feedback_type_index::kNone as i32,
            ),
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseAnd_SignedSmall_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for BitwiseAnd_SignedSmall_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseAnd_SignedSmall_BaselineAssembler) {
        BitwiseAnd_SignedSmall_BaselineAssembler::dtor(this)
    }
}

impl BitwiseAnd_SignedSmall_BaselineAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateBitwiseAnd_SignedSmall_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_629c2.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_629c2.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_UintPtrT(this, BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        CodeStubAssembler::GenerateSmiBinaryOp(
            this as *mut CodeStubAssembler,
            operation::kBitwiseAnd,
            lhs,
            rhs,
            feedback_offset,
            builtin::BitwiseAndAndTryPatchCode,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn BitwiseAndAndTryPatchCode(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(BitwiseAndAndTryPatchCodeAssembler);
        BitwiseAndAndTryPatchCodeAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"BitwiseAndAndTryPatchCode".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            738,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::BitwiseAndAndTryPatchCode);
        BitwiseAndAndTryPatchCodeAssembler::GenerateBitwiseAndAndTryPatchCodeImpl(&raw mut assembler);
    }

    pub unsafe fn BitwiseAnd_None_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(BitwiseAnd_None_BaselineAssembler);
        BitwiseAnd_None_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"BitwiseAnd_None_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            738,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::BitwiseAnd_None_Baseline);
        BitwiseAnd_None_BaselineAssembler::GenerateBitwiseAnd_None_BaselineImpl(&raw mut assembler);
    }

    pub unsafe fn BitwiseAnd_SignedSmall_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(BitwiseAnd_SignedSmall_BaselineAssembler);
        BitwiseAnd_SignedSmall_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"BitwiseAnd_SignedSmall_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            738,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::BitwiseAnd_SignedSmall_Baseline);
        BitwiseAnd_SignedSmall_BaselineAssembler::GenerateBitwiseAnd_SignedSmall_BaselineImpl(&raw mut assembler);
    }

    pub unsafe fn ShiftLeftAndTryPatchCode(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(ShiftLeftAndTryPatchCodeAssembler);
        ShiftLeftAndTryPatchCodeAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ShiftLeftAndTryPatchCode".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            739,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::ShiftLeftAndTryPatchCode);
        ShiftLeftAndTryPatchCodeAssembler::GenerateShiftLeftAndTryPatchCodeImpl(&raw mut assembler);
    }

    pub unsafe fn ShiftLeft_None_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(ShiftLeft_None_BaselineAssembler);
        ShiftLeft_None_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ShiftLeft_None_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            739,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::ShiftLeft_None_Baseline);
        ShiftLeft_None_BaselineAssembler::GenerateShiftLeft_None_BaselineImpl(&raw mut assembler);
    }

    pub unsafe fn ShiftLeft_SignedSmall_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(ShiftLeft_SignedSmall_BaselineAssembler);
        ShiftLeft_SignedSmall_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ShiftLeft_SignedSmall_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            739,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::ShiftLeft_SignedSmall_Baseline);
        ShiftLeft_SignedSmall_BaselineAssembler::GenerateShiftLeft_SignedSmall_BaselineImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShiftLeftAndTryPatchCodeAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for ShiftLeftAndTryPatchCodeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShiftLeftAndTryPatchCodeAssembler) { ShiftLeftAndTryPatchCodeAssembler::dtor(this) }
}

impl ShiftLeftAndTryPatchCodeAssembler {
    pub unsafe fn GenerateShiftLeftAndTryPatchCodeImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            BinaryOpAndTryPatchCodeDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ab236.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            BinaryOpAndTryPatchCodeDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ab236.p() }),
        );
        let current_feedback =
            Self::UncheckedParameter_Int32T(this, BinaryOpAndTryPatchCodeDescriptor::kCurrentFeedback);
        let feedback_offset =
            Self::UncheckedParameter_UintPtrT(this, BinaryOpAndTryPatchCodeDescriptor::kFeedbackOffset);
        CodeStubAssembler::GenerateBinaryOpAndTryPatchCode(
            this as *mut CodeStubAssembler,
            operation::kShiftLeft,
            lhs,
            rhs,
            current_feedback,
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BinaryOpAndTryPatchCodeDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: BinaryOpAndTryPatchCodeDescriptor_ParameterIndices,
    ) -> TNode_Int32T {
        CodeAssembler::UncheckedParameter_Int32T(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: BinaryOpAndTryPatchCodeDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShiftLeft_None_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for ShiftLeft_None_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShiftLeft_None_BaselineAssembler) { ShiftLeft_None_BaselineAssembler::dtor(this) }
}

impl ShiftLeft_None_BaselineAssembler {
    pub unsafe fn GenerateShiftLeft_None_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c1b90.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c1b90.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_UintPtrT(this, BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        CodeAssembler::TailCallBuiltin_TNode_Object_0206(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::ShiftLeftAndTryPatchCode,
            TNode_Object::new_Context(CodeStubAssembler::LoadContextFromBaseline(this as *mut CodeStubAssembler)),
            lhs,
            rhs,
            CodeAssembler::Int32Constant(
                &raw mut (*this).base.base_CodeAssembler,
                binary_operation_feedback_type_index::kNone as i32,
            ),
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShiftLeft_SignedSmall_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for ShiftLeft_SignedSmall_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShiftLeft_SignedSmall_BaselineAssembler) {
        ShiftLeft_SignedSmall_BaselineAssembler::dtor(this)
    }
}

impl ShiftLeft_SignedSmall_BaselineAssembler {
    pub unsafe fn GenerateShiftLeft_SignedSmall_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_4bed8.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_4bed8.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_UintPtrT(this, BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        CodeStubAssembler::GenerateSmiBinaryOp(
            this as *mut CodeStubAssembler,
            operation::kShiftLeft,
            lhs,
            rhs,
            feedback_offset,
            builtin::ShiftLeftAndTryPatchCode,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn ShiftRightAndTryPatchCode(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(ShiftRightAndTryPatchCodeAssembler);
        ShiftRightAndTryPatchCodeAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ShiftRightAndTryPatchCode".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            740,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::ShiftRightAndTryPatchCode);
        ShiftRightAndTryPatchCodeAssembler::GenerateShiftRightAndTryPatchCodeImpl(&raw mut assembler);
    }

    pub unsafe fn ShiftRight_None_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(ShiftRight_None_BaselineAssembler);
        ShiftRight_None_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ShiftRight_None_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            740,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::ShiftRight_None_Baseline);
        ShiftRight_None_BaselineAssembler::GenerateShiftRight_None_BaselineImpl(&raw mut assembler);
    }

    pub unsafe fn ShiftRight_SignedSmall_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(ShiftRight_SignedSmall_BaselineAssembler);
        ShiftRight_SignedSmall_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ShiftRight_SignedSmall_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            740,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::ShiftRight_SignedSmall_Baseline);
        ShiftRight_SignedSmall_BaselineAssembler::GenerateShiftRight_SignedSmall_BaselineImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShiftRightAndTryPatchCodeAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for ShiftRightAndTryPatchCodeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShiftRightAndTryPatchCodeAssembler) { ShiftRightAndTryPatchCodeAssembler::dtor(this) }
}

impl ShiftRightAndTryPatchCodeAssembler {
    pub unsafe fn GenerateShiftRightAndTryPatchCodeImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            BinaryOpAndTryPatchCodeDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8ff10.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            BinaryOpAndTryPatchCodeDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8ff10.p() }),
        );
        let current_feedback =
            Self::UncheckedParameter_Int32T(this, BinaryOpAndTryPatchCodeDescriptor::kCurrentFeedback);
        let feedback_offset =
            Self::UncheckedParameter_UintPtrT(this, BinaryOpAndTryPatchCodeDescriptor::kFeedbackOffset);
        CodeStubAssembler::GenerateBinaryOpAndTryPatchCode(
            this as *mut CodeStubAssembler,
            operation::kShiftRight,
            lhs,
            rhs,
            current_feedback,
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BinaryOpAndTryPatchCodeDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: BinaryOpAndTryPatchCodeDescriptor_ParameterIndices,
    ) -> TNode_Int32T {
        CodeAssembler::UncheckedParameter_Int32T(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: BinaryOpAndTryPatchCodeDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShiftRight_None_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for ShiftRight_None_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShiftRight_None_BaselineAssembler) { ShiftRight_None_BaselineAssembler::dtor(this) }
}

impl ShiftRight_None_BaselineAssembler {
    pub unsafe fn GenerateShiftRight_None_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b1d09.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b1d09.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_UintPtrT(this, BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        CodeAssembler::TailCallBuiltin_TNode_Object_0206(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::ShiftRightAndTryPatchCode,
            TNode_Object::new_Context(CodeStubAssembler::LoadContextFromBaseline(this as *mut CodeStubAssembler)),
            lhs,
            rhs,
            CodeAssembler::Int32Constant(
                &raw mut (*this).base.base_CodeAssembler,
                binary_operation_feedback_type_index::kNone as i32,
            ),
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShiftRight_SignedSmall_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for ShiftRight_SignedSmall_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShiftRight_SignedSmall_BaselineAssembler) {
        ShiftRight_SignedSmall_BaselineAssembler::dtor(this)
    }
}

impl ShiftRight_SignedSmall_BaselineAssembler {
    pub unsafe fn GenerateShiftRight_SignedSmall_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_34210.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_34210.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_UintPtrT(this, BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        CodeStubAssembler::GenerateSmiBinaryOp(
            this as *mut CodeStubAssembler,
            operation::kShiftRight,
            lhs,
            rhs,
            feedback_offset,
            builtin::ShiftRightAndTryPatchCode,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn ShiftRightLogicalAndTryPatchCode(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(ShiftRightLogicalAndTryPatchCodeAssembler);
        ShiftRightLogicalAndTryPatchCodeAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ShiftRightLogicalAndTryPatchCode".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            741,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::ShiftRightLogicalAndTryPatchCode);
        ShiftRightLogicalAndTryPatchCodeAssembler::GenerateShiftRightLogicalAndTryPatchCodeImpl(&raw mut assembler);
    }

    pub unsafe fn ShiftRightLogical_None_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(ShiftRightLogical_None_BaselineAssembler);
        ShiftRightLogical_None_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ShiftRightLogical_None_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            741,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::ShiftRightLogical_None_Baseline);
        ShiftRightLogical_None_BaselineAssembler::GenerateShiftRightLogical_None_BaselineImpl(&raw mut assembler);
    }

    pub unsafe fn ShiftRightLogical_SignedSmall_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(ShiftRightLogical_SignedSmall_BaselineAssembler);
        ShiftRightLogical_SignedSmall_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ShiftRightLogical_SignedSmall_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            741,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::ShiftRightLogical_SignedSmall_Baseline);
        ShiftRightLogical_SignedSmall_BaselineAssembler::GenerateShiftRightLogical_SignedSmall_BaselineImpl(
            &raw mut assembler,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShiftRightLogicalAndTryPatchCodeAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for ShiftRightLogicalAndTryPatchCodeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShiftRightLogicalAndTryPatchCodeAssembler) {
        ShiftRightLogicalAndTryPatchCodeAssembler::dtor(this)
    }
}

impl ShiftRightLogicalAndTryPatchCodeAssembler {
    pub unsafe fn GenerateShiftRightLogicalAndTryPatchCodeImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            BinaryOpAndTryPatchCodeDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e8530.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            BinaryOpAndTryPatchCodeDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e8530.p() }),
        );
        let current_feedback =
            Self::UncheckedParameter_Int32T(this, BinaryOpAndTryPatchCodeDescriptor::kCurrentFeedback);
        let feedback_offset =
            Self::UncheckedParameter_UintPtrT(this, BinaryOpAndTryPatchCodeDescriptor::kFeedbackOffset);
        CodeStubAssembler::GenerateBinaryOpAndTryPatchCode(
            this as *mut CodeStubAssembler,
            operation::kShiftRightLogical,
            lhs,
            rhs,
            current_feedback,
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BinaryOpAndTryPatchCodeDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: BinaryOpAndTryPatchCodeDescriptor_ParameterIndices,
    ) -> TNode_Int32T {
        CodeAssembler::UncheckedParameter_Int32T(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: BinaryOpAndTryPatchCodeDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShiftRightLogical_None_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for ShiftRightLogical_None_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShiftRightLogical_None_BaselineAssembler) {
        ShiftRightLogical_None_BaselineAssembler::dtor(this)
    }
}

impl ShiftRightLogical_None_BaselineAssembler {
    pub unsafe fn GenerateShiftRightLogical_None_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_71fd6.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_71fd6.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_UintPtrT(this, BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        CodeAssembler::TailCallBuiltin_TNode_Object_0206(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::ShiftRightLogicalAndTryPatchCode,
            TNode_Object::new_Context(CodeStubAssembler::LoadContextFromBaseline(this as *mut CodeStubAssembler)),
            lhs,
            rhs,
            CodeAssembler::Int32Constant(
                &raw mut (*this).base.base_CodeAssembler,
                binary_operation_feedback_type_index::kNone as i32,
            ),
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShiftRightLogical_SignedSmall_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for ShiftRightLogical_SignedSmall_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShiftRightLogical_SignedSmall_BaselineAssembler) {
        ShiftRightLogical_SignedSmall_BaselineAssembler::dtor(this)
    }
}

impl ShiftRightLogical_SignedSmall_BaselineAssembler {
    pub unsafe fn GenerateShiftRightLogical_SignedSmall_BaselineImpl(this: *mut Self) {
        let lhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kLeft,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_51ea4.p() }),
        );
        let rhs = Self::Parameter_Object(
            this,
            BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kRight,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_51ea4.p() }),
        );
        let feedback_offset =
            Self::UncheckedParameter_UintPtrT(this, BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kFeedbackOffset);
        CodeStubAssembler::GenerateSmiBinaryOp(
            this as *mut CodeStubAssembler,
            operation::kShiftRightLogical,
            lhs,
            rhs,
            feedback_offset,
            builtin::ShiftRightLogicalAndTryPatchCode,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: BinaryOp_WithEmbeddedFeedbackOffsetDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}
