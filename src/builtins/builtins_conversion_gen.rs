// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-conversion-gen.cc

use crate::builtin_definitions::builtin;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__functional::function::__Cr_function_7c2b3;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::source_location::source_location;
use crate::src::builtins::builtins::Generate;
use crate::src::builtins::copies::lib::source_location::{
    __Cr_source_location___impl_value_00248, __Cr_source_location___impl_value_1968a,
    __Cr_source_location___impl_value_20115, __Cr_source_location___impl_value_2a1aa,
    __Cr_source_location___impl_value_432ef, __Cr_source_location___impl_value_4618a,
    __Cr_source_location___impl_value_4d4c1, __Cr_source_location___impl_value_4f937,
    __Cr_source_location___impl_value_551df, __Cr_source_location___impl_value_5b0e2,
    __Cr_source_location___impl_value_6136f, __Cr_source_location___impl_value_8774b,
    __Cr_source_location___impl_value_93ec7, __Cr_source_location___impl_value_95439,
    __Cr_source_location___impl_value_a86cb, __Cr_source_location___impl_value_b00d3,
    __Cr_source_location___impl_value_ec0d4, __Cr_source_location___impl_value_f82cf,
};
use crate::src::builtins::copies::src::codegen::tnode::PhiMachineRepresentationOf_Smi;
use crate::src::codegen::code_stub_assembler::{CodeStubAssembler, code_stub_assembler_big_int_handling};
use crate::src::codegen::interface_descriptors::{
    SingleParameterOnStackDescriptor, SingleParameterOnStackDescriptor_ParameterIndices, TypeConversionDescriptor,
    TypeConversionDescriptor_ParameterIndices, TypeConversionNoContextDescriptor,
    TypeConversionNoContextDescriptor_ParameterIndices, TypeConversion_BaselineDescriptor,
    TypeConversion_BaselineDescriptor_ParameterIndices, TypeofDescriptor, TypeofDescriptor_ParameterIndices,
    UnaryOp_BaselineDescriptor, UnaryOp_BaselineDescriptor_ParameterIndices,
};
use crate::src::codegen::tnode::{TNode, TNode_Number, UintPtrT};
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerLabel, CodeAssemblerState, CodeAssembler_CheckedNode_Numeric_1,
    TypedCodeAssemblerVariable,
};
use crate::src::objects::bigint::BigInt;
use crate::src::objects::contexts::Context;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::{Object, object_conversion};
use crate::src::objects::oddball::{False, True};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::ReadOnly;
use crate::src::objects::union::{Numeric, internal_Union_e13b5};

impl Generate {
    /// ES6 section 7.1.3 ToNumber ( argument )
    pub unsafe fn ToNumber(state: *mut CodeAssemblerState) {
        // ES6 section 7.1.3 ToNumber ( argument )
        rt::local!(assembler, ToNumberAssembler);
        ToNumberAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ToNumber".as_ptr(),
            c"../../src/builtins/builtins-conversion-gen.cc".as_ptr(),
            18,
        );
        CodeStubAssembler::EmitBuiltinProlog(assembler as *mut CodeStubAssembler, builtin::ToNumber);
        ToNumberAssembler::GenerateToNumberImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToNumberAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for ToNumberAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ToNumberAssembler) { ToNumberAssembler::dtor(this) }
}

impl ToNumberAssembler {
    pub unsafe fn GenerateToNumberImpl(this: *mut Self) {
        let context = Self::Parameter_Context(
            this,
            TypeConversionDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_4618a.p() }),
        );
        let input = Self::Parameter_Object(
            this,
            TypeConversionDescriptor::kArgument,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_20115.p() }),
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(CodeStubAssembler::ToNumber(
                this as *mut CodeStubAssembler,
                context,
                input,
                code_stub_assembler_big_int_handling::kThrow,
            )),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: TypeConversionDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // ES6 section 7.1.3 ToNumber ( argument )
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: TypeConversionDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        // ES6 section 7.1.3 ToNumber ( argument )
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
        // ES6 section 7.1.3 ToNumber ( argument )
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn ToBigInt(state: *mut CodeAssemblerState) {
        rt::local!(assembler, ToBigIntAssembler);
        ToBigIntAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ToBigInt".as_ptr(),
            c"../../src/builtins/builtins-conversion-gen.cc".as_ptr(),
            25,
        );
        CodeStubAssembler::EmitBuiltinProlog(assembler as *mut CodeStubAssembler, builtin::ToBigInt);
        ToBigIntAssembler::GenerateToBigIntImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToBigIntAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for ToBigIntAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ToBigIntAssembler) { ToBigIntAssembler::dtor(this) }
}

impl ToBigIntAssembler {
    pub unsafe fn GenerateToBigIntImpl(this: *mut Self) {
        let context = Self::Parameter_Context(
            this,
            TypeConversionDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b00d3.p() }),
        );
        let input = Self::Parameter_Object(
            this,
            TypeConversionDescriptor::kArgument,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8774b.p() }),
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<Object>::new_T::<BigInt>(CodeStubAssembler::ToBigInt(
                this as *mut CodeStubAssembler,
                context,
                input,
            )),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: TypeConversionDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: TypeConversionDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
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
    pub unsafe fn ToNumber_Baseline(state: *mut CodeAssemblerState) {
        rt::local!(assembler, ToNumber_BaselineAssembler);
        ToNumber_BaselineAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ToNumber_Baseline".as_ptr(),
            c"../../src/builtins/builtins-conversion-gen.cc".as_ptr(),
            32,
        );
        CodeStubAssembler::EmitBuiltinProlog(assembler as *mut CodeStubAssembler, builtin::ToNumber_Baseline);
        ToNumber_BaselineAssembler::GenerateToNumber_BaselineImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToNumber_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for ToNumber_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ToNumber_BaselineAssembler) { ToNumber_BaselineAssembler::dtor(this) }
}

impl ToNumber_BaselineAssembler {
    pub unsafe fn GenerateToNumber_BaselineImpl(this: *mut Self) {
        let input = Self::Parameter_Object(
            this,
            TypeConversion_BaselineDescriptor::kArgument,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ec0d4.p() }),
        );
        let slot = Self::UncheckedParameter_UintPtrT(this, TypeConversion_BaselineDescriptor::kSlot);
        let context = ToNumber_BaselineAssembler_GenerateToNumber_BaselineImpl_Lambda { this_: this };
        rt::local!(var_type_feedback, TypedCodeAssemblerVariable<Smi>);
        TypedCodeAssemblerVariable::<Smi>::ctor::<{ PhiMachineRepresentationOf_Smi }>(
            var_type_feedback,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_type_feedback = rt::guard(var_type_feedback);
        let result: TNode_Number = {
            rt::temp!(t_1, __Cr_function_7c2b3<TNode<Context>>);
            __Cr_function_7c2b3::<TNode<Context>>::__Cr_ctor_Lambda_void_Lambda_647_ab2b6(t_1.p(), context);
            CodeAssembler_CheckedNode_Numeric_1::to_TNode_Number(&mut CodeAssembler::Cast_T::<Numeric>(
                &raw mut (*this).base.base_CodeAssembler,
                CodeStubAssembler::ToNumberOrNumeric(
                    this as *mut CodeStubAssembler,
                    t_1.live(),
                    input,
                    var_type_feedback,
                    object_conversion::kToNumber,
                    code_stub_assembler_big_int_handling::kThrow,
                ),
                rt::EMPTY.as_ptr(),
            ))
        };
        let feedback_vector = CodeStubAssembler::LoadFeedbackVectorFromBaseline(this as *mut CodeStubAssembler);
        CodeStubAssembler::UpdateFeedback(
            this as *mut CodeStubAssembler,
            TypedCodeAssemblerVariable::<Smi>::value(var_type_feedback),
            feedback_vector,
            slot,
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(result),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: TypeConversion_BaselineDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: TypeConversion_BaselineDescriptor_ParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::UncheckedParameter::<UintPtrT>(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToNumber_BaselineAssembler_GenerateToNumber_BaselineImpl_Lambda {
    pub this_: *mut ToNumber_BaselineAssembler,
}

impl ToNumber_BaselineAssembler_GenerateToNumber_BaselineImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Context> {
        CodeStubAssembler::LoadContextFromBaseline((*this).this_ as *mut CodeStubAssembler)
    }
}

impl Generate {
    pub unsafe fn ToNumeric_Baseline(state: *mut CodeAssemblerState) {
        rt::local!(assembler, ToNumeric_BaselineAssembler);
        ToNumeric_BaselineAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ToNumeric_Baseline".as_ptr(),
            c"../../src/builtins/builtins-conversion-gen.cc".as_ptr(),
            46,
        );
        CodeStubAssembler::EmitBuiltinProlog(assembler as *mut CodeStubAssembler, builtin::ToNumeric_Baseline);
        ToNumeric_BaselineAssembler::GenerateToNumeric_BaselineImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToNumeric_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for ToNumeric_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ToNumeric_BaselineAssembler) { ToNumeric_BaselineAssembler::dtor(this) }
}

impl ToNumeric_BaselineAssembler {
    pub unsafe fn GenerateToNumeric_BaselineImpl(this: *mut Self) {
        let input = Self::Parameter_Object(
            this,
            TypeConversion_BaselineDescriptor::kArgument,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_4f937.p() }),
        );
        let slot = Self::UncheckedParameter_UintPtrT(this, TypeConversion_BaselineDescriptor::kSlot);
        let context = ToNumeric_BaselineAssembler_GenerateToNumeric_BaselineImpl_Lambda { this_: this };
        rt::local!(var_type_feedback, TypedCodeAssemblerVariable<Smi>);
        TypedCodeAssemblerVariable::<Smi>::ctor::<{ PhiMachineRepresentationOf_Smi }>(
            var_type_feedback,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_type_feedback = rt::guard(var_type_feedback);
        let result: TNode<Numeric> = {
            rt::temp!(t_1, __Cr_function_7c2b3<TNode<Context>>);
            __Cr_function_7c2b3::<TNode<Context>>::__Cr_ctor_Lambda_void_Lambda_647_5bd83(t_1.p(), context);
            CodeStubAssembler::ToNumberOrNumeric(
                this as *mut CodeStubAssembler,
                t_1.live(),
                input,
                var_type_feedback,
                object_conversion::kToNumeric,
                code_stub_assembler_big_int_handling::kThrow,
            )
        };
        let feedback_vector = CodeStubAssembler::LoadFeedbackVectorFromBaseline(this as *mut CodeStubAssembler);
        CodeStubAssembler::UpdateFeedback(
            this as *mut CodeStubAssembler,
            TypedCodeAssemblerVariable::<Smi>::value(var_type_feedback),
            feedback_vector,
            slot,
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<Object>::new_T::<Numeric>(result),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: TypeConversion_BaselineDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: TypeConversion_BaselineDescriptor_ParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::UncheckedParameter::<UintPtrT>(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToNumeric_BaselineAssembler_GenerateToNumeric_BaselineImpl_Lambda {
    pub this_: *mut ToNumeric_BaselineAssembler,
}

impl ToNumeric_BaselineAssembler_GenerateToNumeric_BaselineImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Context> {
        CodeStubAssembler::LoadContextFromBaseline((*this).this_ as *mut CodeStubAssembler)
    }
}

impl Generate {
    pub unsafe fn PlainPrimitiveToNumber(state: *mut CodeAssemblerState) {
        rt::local!(assembler, PlainPrimitiveToNumberAssembler);
        PlainPrimitiveToNumberAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"PlainPrimitiveToNumber".as_ptr(),
            c"../../src/builtins/builtins-conversion-gen.cc".as_ptr(),
            60,
        );
        CodeStubAssembler::EmitBuiltinProlog(assembler as *mut CodeStubAssembler, builtin::PlainPrimitiveToNumber);
        PlainPrimitiveToNumberAssembler::GeneratePlainPrimitiveToNumberImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlainPrimitiveToNumberAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for PlainPrimitiveToNumberAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut PlainPrimitiveToNumberAssembler) { PlainPrimitiveToNumberAssembler::dtor(this) }
}

impl PlainPrimitiveToNumberAssembler {
    pub unsafe fn GeneratePlainPrimitiveToNumberImpl(this: *mut Self) {
        let input = Self::Parameter_Object(
            this,
            TypeConversionNoContextDescriptor::kArgument,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_551df.p() }),
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(CodeStubAssembler::PlainPrimitiveToNumber(
                this as *mut CodeStubAssembler,
                input,
            )),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: TypeConversionNoContextDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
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
    /// Like ToNumber, but also converts BigInts.
    pub unsafe fn ToNumberConvertBigInt(state: *mut CodeAssemblerState) {
        // Like ToNumber, but also converts BigInts.
        rt::local!(assembler, ToNumberConvertBigIntAssembler);
        ToNumberConvertBigIntAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ToNumberConvertBigInt".as_ptr(),
            c"../../src/builtins/builtins-conversion-gen.cc".as_ptr(),
            67,
        );
        CodeStubAssembler::EmitBuiltinProlog(assembler as *mut CodeStubAssembler, builtin::ToNumberConvertBigInt);
        ToNumberConvertBigIntAssembler::GenerateToNumberConvertBigIntImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToNumberConvertBigIntAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for ToNumberConvertBigIntAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ToNumberConvertBigIntAssembler) { ToNumberConvertBigIntAssembler::dtor(this) }
}

impl ToNumberConvertBigIntAssembler {
    pub unsafe fn GenerateToNumberConvertBigIntImpl(this: *mut Self) {
        let context = Self::Parameter_Context(
            this,
            TypeConversionDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1968a.p() }),
        );
        let input = Self::Parameter_Object(
            this,
            TypeConversionDescriptor::kArgument,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_2a1aa.p() }),
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(CodeStubAssembler::ToNumber(
                this as *mut CodeStubAssembler,
                context,
                input,
                code_stub_assembler_big_int_handling::kConvertToNumber,
            )),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: TypeConversionDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // Like ToNumber, but also converts BigInts.
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: TypeConversionDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        // Like ToNumber, but also converts BigInts.
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
        // Like ToNumber, but also converts BigInts.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn ToBigIntConvertNumber(state: *mut CodeAssemblerState) {
        rt::local!(assembler, ToBigIntConvertNumberAssembler);
        ToBigIntConvertNumberAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ToBigIntConvertNumber".as_ptr(),
            c"../../src/builtins/builtins-conversion-gen.cc".as_ptr(),
            74,
        );
        CodeStubAssembler::EmitBuiltinProlog(assembler as *mut CodeStubAssembler, builtin::ToBigIntConvertNumber);
        ToBigIntConvertNumberAssembler::GenerateToBigIntConvertNumberImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToBigIntConvertNumberAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for ToBigIntConvertNumberAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ToBigIntConvertNumberAssembler) { ToBigIntConvertNumberAssembler::dtor(this) }
}

impl ToBigIntConvertNumberAssembler {
    pub unsafe fn GenerateToBigIntConvertNumberImpl(this: *mut Self) {
        let context = Self::Parameter_Context(
            this,
            TypeConversionDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_6136f.p() }),
        );
        let input = Self::Parameter_Object(
            this,
            TypeConversionDescriptor::kArgument,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_432ef.p() }),
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<Object>::new_T::<BigInt>(CodeStubAssembler::ToBigIntConvertNumber(
                this as *mut CodeStubAssembler,
                context,
                input,
            )),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: TypeConversionDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: TypeConversionDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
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
    /// ES6 section 7.1.2 ToBoolean ( argument )
    /// Requires parameter on stack so that it can be used as a continuation from a
    /// LAZY deopt.
    pub unsafe fn ToBooleanLazyDeoptContinuation(state: *mut CodeAssemblerState) {
        // ES6 section 7.1.2 ToBoolean ( argument )
        // Requires parameter on stack so that it can be used as a continuation from a
        // LAZY deopt.
        rt::local!(assembler, ToBooleanLazyDeoptContinuationAssembler);
        ToBooleanLazyDeoptContinuationAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ToBooleanLazyDeoptContinuation".as_ptr(),
            c"../../src/builtins/builtins-conversion-gen.cc".as_ptr(),
            84,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            assembler as *mut CodeStubAssembler,
            builtin::ToBooleanLazyDeoptContinuation,
        );
        ToBooleanLazyDeoptContinuationAssembler::GenerateToBooleanLazyDeoptContinuationImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToBooleanLazyDeoptContinuationAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for ToBooleanLazyDeoptContinuationAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ToBooleanLazyDeoptContinuationAssembler) {
        ToBooleanLazyDeoptContinuationAssembler::dtor(this)
    }
}

impl ToBooleanLazyDeoptContinuationAssembler {
    pub unsafe fn GenerateToBooleanLazyDeoptContinuationImpl(this: *mut Self) {
        let value = Self::Parameter_Object(
            this,
            SingleParameterOnStackDescriptor::kArgument,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a86cb.p() }),
        );
        rt::local!(return_true, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            return_true,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _return_true = rt::guard(return_true);
        rt::local!(return_false, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            return_false,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _return_false = rt::guard(return_false);
        CodeStubAssembler::BranchIfToBooleanIsTrue(this as *mut CodeStubAssembler, value, return_true, return_false);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, return_true);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<Object>::new_T::<ReadOnly<True>>(CodeStubAssembler::TrueConstant(this as *mut CodeStubAssembler)),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, return_false);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<Object>::new_T::<ReadOnly<False>>(CodeStubAssembler::FalseConstant(this as *mut CodeStubAssembler)),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: SingleParameterOnStackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        // ES6 section 7.1.2 ToBoolean ( argument )
        // Requires parameter on stack so that it can be used as a continuation from a
        // LAZY deopt.
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
        // ES6 section 7.1.2 ToBoolean ( argument )
        // Requires parameter on stack so that it can be used as a continuation from a
        // LAZY deopt.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn MathClz32Continuation(state: *mut CodeAssemblerState) {
        rt::local!(assembler, MathClz32ContinuationAssembler);
        MathClz32ContinuationAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"MathClz32Continuation".as_ptr(),
            c"../../src/builtins/builtins-conversion-gen.cc".as_ptr(),
            97,
        );
        CodeStubAssembler::EmitBuiltinProlog(assembler as *mut CodeStubAssembler, builtin::MathClz32Continuation);
        MathClz32ContinuationAssembler::GenerateMathClz32ContinuationImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MathClz32ContinuationAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for MathClz32ContinuationAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut MathClz32ContinuationAssembler) { MathClz32ContinuationAssembler::dtor(this) }
}

impl MathClz32ContinuationAssembler {
    pub unsafe fn GenerateMathClz32ContinuationImpl(this: *mut Self) {
        let input = Self::Parameter_Number(
            this,
            SingleParameterOnStackDescriptor::kArgument,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5b0e2.p() }),
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(
                CodeStubAssembler::ChangeInt32ToTaggedNoOverflow(
                    this as *mut CodeStubAssembler,
                    CodeStubAssembler::NumberToMathClz32(this as *mut CodeStubAssembler, input),
                ),
            ),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_Number(
        this: *mut Self,
        index: SingleParameterOnStackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Number {
        CodeAssembler::Parameter_Number(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    /// Requires parameter on stack so that it can be used as a continuation from a
    /// LAZY deopt.
    pub unsafe fn MathRoundContinuation(state: *mut CodeAssemblerState) {
        // Requires parameter on stack so that it can be used as a continuation from a
        // LAZY deopt.
        rt::local!(assembler, MathRoundContinuationAssembler);
        MathRoundContinuationAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"MathRoundContinuation".as_ptr(),
            c"../../src/builtins/builtins-conversion-gen.cc".as_ptr(),
            104,
        );
        CodeStubAssembler::EmitBuiltinProlog(assembler as *mut CodeStubAssembler, builtin::MathRoundContinuation);
        MathRoundContinuationAssembler::GenerateMathRoundContinuationImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MathRoundContinuationAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for MathRoundContinuationAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut MathRoundContinuationAssembler) { MathRoundContinuationAssembler::dtor(this) }
}

impl MathRoundContinuationAssembler {
    pub unsafe fn GenerateMathRoundContinuationImpl(this: *mut Self) {
        let value = Self::Parameter_Number(
            this,
            SingleParameterOnStackDescriptor::kArgument,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_4d4c1.p() }),
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(CodeStubAssembler::ChangeFloat64ToTagged(
                this as *mut CodeStubAssembler,
                CodeStubAssembler::Float64Round(
                    this as *mut CodeStubAssembler,
                    CodeStubAssembler::ChangeNumberToFloat64(this as *mut CodeStubAssembler, value),
                ),
            )),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
        // Requires parameter on stack so that it can be used as a continuation from a
        // LAZY deopt.
    }

    #[inline]
    pub unsafe fn Parameter_Number(
        this: *mut Self,
        index: SingleParameterOnStackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Number {
        // Requires parameter on stack so that it can be used as a continuation from a
        // LAZY deopt.
        CodeAssembler::Parameter_Number(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    /// Requires parameter on stack so that it can be used as a continuation from a
    /// LAZY deopt.
    pub unsafe fn MathFloorContinuation(state: *mut CodeAssemblerState) {
        // Requires parameter on stack so that it can be used as a continuation from a
        // LAZY deopt.
        rt::local!(assembler, MathFloorContinuationAssembler);
        MathFloorContinuationAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"MathFloorContinuation".as_ptr(),
            c"../../src/builtins/builtins-conversion-gen.cc".as_ptr(),
            111,
        );
        CodeStubAssembler::EmitBuiltinProlog(assembler as *mut CodeStubAssembler, builtin::MathFloorContinuation);
        MathFloorContinuationAssembler::GenerateMathFloorContinuationImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MathFloorContinuationAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for MathFloorContinuationAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut MathFloorContinuationAssembler) { MathFloorContinuationAssembler::dtor(this) }
}

impl MathFloorContinuationAssembler {
    pub unsafe fn GenerateMathFloorContinuationImpl(this: *mut Self) {
        let value = Self::Parameter_Number(
            this,
            SingleParameterOnStackDescriptor::kArgument,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_95439.p() }),
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(CodeStubAssembler::ChangeFloat64ToTagged(
                this as *mut CodeStubAssembler,
                CodeStubAssembler::Float64Floor(
                    this as *mut CodeStubAssembler,
                    CodeStubAssembler::ChangeNumberToFloat64(this as *mut CodeStubAssembler, value),
                ),
            )),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
        // Requires parameter on stack so that it can be used as a continuation from a
        // LAZY deopt.
    }

    #[inline]
    pub unsafe fn Parameter_Number(
        this: *mut Self,
        index: SingleParameterOnStackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Number {
        // Requires parameter on stack so that it can be used as a continuation from a
        // LAZY deopt.
        CodeAssembler::Parameter_Number(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    /// Requires parameter on stack so that it can be used as a continuation from a
    /// LAZY deopt.
    pub unsafe fn MathCeilContinuation(state: *mut CodeAssemblerState) {
        // Requires parameter on stack so that it can be used as a continuation from a
        // LAZY deopt.
        rt::local!(assembler, MathCeilContinuationAssembler);
        MathCeilContinuationAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"MathCeilContinuation".as_ptr(),
            c"../../src/builtins/builtins-conversion-gen.cc".as_ptr(),
            118,
        );
        CodeStubAssembler::EmitBuiltinProlog(assembler as *mut CodeStubAssembler, builtin::MathCeilContinuation);
        MathCeilContinuationAssembler::GenerateMathCeilContinuationImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MathCeilContinuationAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for MathCeilContinuationAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut MathCeilContinuationAssembler) { MathCeilContinuationAssembler::dtor(this) }
}

impl MathCeilContinuationAssembler {
    pub unsafe fn GenerateMathCeilContinuationImpl(this: *mut Self) {
        let value = Self::Parameter_Number(
            this,
            SingleParameterOnStackDescriptor::kArgument,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_93ec7.p() }),
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(CodeStubAssembler::ChangeFloat64ToTagged(
                this as *mut CodeStubAssembler,
                CodeStubAssembler::Float64Ceil(
                    this as *mut CodeStubAssembler,
                    CodeStubAssembler::ChangeNumberToFloat64(this as *mut CodeStubAssembler, value),
                ),
            )),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
        // Requires parameter on stack so that it can be used as a continuation from a
        // LAZY deopt.
    }

    #[inline]
    pub unsafe fn Parameter_Number(
        this: *mut Self,
        index: SingleParameterOnStackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Number {
        // Requires parameter on stack so that it can be used as a continuation from a
        // LAZY deopt.
        CodeAssembler::Parameter_Number(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    /// ES6 section 12.5.5 typeof operator
    pub unsafe fn Typeof(state: *mut CodeAssemblerState) {
        // ES6 section 12.5.5 typeof operator
        rt::local!(assembler, TypeofAssembler);
        TypeofAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Typeof".as_ptr(),
            c"../../src/builtins/builtins-conversion-gen.cc".as_ptr(),
            124,
        );
        CodeStubAssembler::EmitBuiltinProlog(assembler as *mut CodeStubAssembler, builtin::Typeof);
        TypeofAssembler::GenerateTypeofImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeofAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for TypeofAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TypeofAssembler) { TypeofAssembler::dtor(this) }
}

impl TypeofAssembler {
    pub unsafe fn GenerateTypeofImpl(this: *mut Self) {
        let object = Self::Parameter_Object(
            this,
            TypeofDescriptor::kObject,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_00248.p() }),
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<Object>::new_T::<String_>(CodeStubAssembler::Typeof(
                this as *mut CodeStubAssembler,
                object,
                __Cr_optional_15d95::<TNode<UintPtrT>>::__Cr_new_0c043(),
                __Cr_optional_15d95::<TNode<HeapObject>>::__Cr_new_0c043(),
            )),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: TypeofDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        // ES6 section 12.5.5 typeof operator
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
        // ES6 section 12.5.5 typeof operator
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn Typeof_Baseline(state: *mut CodeAssemblerState) {
        rt::local!(assembler, Typeof_BaselineAssembler);
        Typeof_BaselineAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Typeof_Baseline".as_ptr(),
            c"../../src/builtins/builtins-conversion-gen.cc".as_ptr(),
            130,
        );
        CodeStubAssembler::EmitBuiltinProlog(assembler as *mut CodeStubAssembler, builtin::Typeof_Baseline);
        Typeof_BaselineAssembler::GenerateTypeof_BaselineImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Typeof_BaselineAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for Typeof_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Typeof_BaselineAssembler) { Typeof_BaselineAssembler::dtor(this) }
}

impl Typeof_BaselineAssembler {
    pub unsafe fn GenerateTypeof_BaselineImpl(this: *mut Self) {
        let object = Self::Parameter_Object(
            this,
            UnaryOp_BaselineDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f82cf.p() }),
        );
        let slot = Self::UncheckedParameter_UintPtrT(this, UnaryOp_BaselineDescriptor::kSlot);
        let feedback_vector = CodeStubAssembler::LoadFeedbackVectorFromBaseline(this as *mut CodeStubAssembler);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<Object>::new_T::<String_>(CodeStubAssembler::Typeof(
                this as *mut CodeStubAssembler,
                object,
                __Cr_optional_15d95::<TNode<UintPtrT>>::__Cr_new_T_389_124fd(slot),
                __Cr_optional_15d95::<TNode<HeapObject>>::__Cr_new_T_389_224b1::<FeedbackVector>(feedback_vector),
            )),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: UnaryOp_BaselineDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: UnaryOp_BaselineDescriptor_ParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::UncheckedParameter::<UintPtrT>(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}
