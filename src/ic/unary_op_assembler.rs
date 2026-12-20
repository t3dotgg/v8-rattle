// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/ic/unary-op-assembler.cc, src/ic/unary-op-assembler.h

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::gen_::torque_generated::exported_macros_assembler::TorqueGeneratedExportedMacrosAssembler;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__functional::function::{
    __Cr_function_7c2b3, __Cr_function_fn_056cc, __Cr_function_fn_441e5, __Cr_function_fn_964f8, __Cr_function_fn_f7a36,
};
use crate::lib::initializer_list::initializer_list;
use crate::lib::source_location::source_location;
use crate::src::builtins::copies::lib::source_location::__Cr_source_location___impl_value_debfd;
use crate::src::builtins::copies::src::codegen::tnode::{
    PhiMachineRepresentationOf_BigInt, PhiMachineRepresentationOf_Float64T, PhiMachineRepresentationOf_Smi,
};
use crate::src::codegen::code_stub_assembler::{CodeStubAssembler, CodeStubAssembler_FeedbackValues};
use crate::src::codegen::tnode::{
    BoolT, Float64T, Int32T, IntPtrT, IntegralT, PhiMachineRepresentationOf, PhiMachineRepresentationOf_Number,
    PhiMachineRepresentationOf_Object, TNode, TNode_Number, Uint16T, UintPtrT, Word32T,
};
use crate::src::common::globals::{BinaryOperationFeedback, branch_hint, goto_hint};
use crate::src::common::operation::operation;
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerLabel, CodeAssemblerState, CodeAssemblerVariable,
    CodeAssembler_CheckedNode_HeapObject_1, CodeAssembler_CheckedNode_Object_1, ScopedExceptionHandler,
    TypedCodeAssemblerVariable, TypedCodeAssemblerVariable_Number,
};
use crate::src::objects::bigint::BigInt;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::contexts::Context;
use crate::src::objects::feedback_vector::update_feedback_mode;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::ReadOnly;
use crate::src::objects::union::{MaybeObject, internal_Union_e13b5};
use crate::src::runtime::runtime::Runtime;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnaryOpAssemblerImpl {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for UnaryOpAssemblerImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnaryOpAssemblerImpl) { UnaryOpAssemblerImpl::dtor(this) }
}

impl UnaryOpAssemblerImpl {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn BitwiseNot(
        this: *mut Self,
        context: TNode<Context>,
        value: TNode<Object>,
        feedback_updater: *const __Cr_function_fn_964f8,
    ) -> TNode<Object> {
        // TODO(jgruber): Make this implementation more consistent with other unary
        // ops (i.e. have them all use UnaryOpWithFeedback or some other common
        // mechanism).
        rt::local!(var_word32, TypedCodeAssemblerVariable<Word32T>);
        TypedCodeAssemblerVariable::<Word32T>::ctor::<{ PhiMachineRepresentationOf }>(
            var_word32,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_word32 = rt::guard(var_word32);
        rt::local!(var_feedback, TypedCodeAssemblerVariable<Smi>);
        TypedCodeAssemblerVariable::<Smi>::ctor::<{ PhiMachineRepresentationOf_Smi }>(
            var_feedback,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_feedback = rt::guard(var_feedback);
        rt::local!(var_bigint, TypedCodeAssemblerVariable<BigInt>);
        TypedCodeAssemblerVariable::<BigInt>::ctor::<{ PhiMachineRepresentationOf_BigInt }>(
            var_bigint,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_bigint = rt::guard(var_bigint);
        rt::local!(var_result, TypedCodeAssemblerVariable<Object>);
        TypedCodeAssemblerVariable::<Object>::ctor::<{ PhiMachineRepresentationOf_Object }>(
            var_result,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_result = rt::guard(var_result);
        rt::local!(if_number, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_number, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_number = rt::guard(if_number);
        rt::local!(if_bigint, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_bigint, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _if_bigint = rt::guard(if_bigint);
        rt::local!(out, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(out, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _out = rt::guard(out);
        let feedback = CodeStubAssembler_FeedbackValues {
            var_feedback,
            maybe_feedback_vector: std::ptr::null::<__Cr_function_7c2b3<TNode<HeapObject>>>(),
            slot: std::ptr::null_mut::<TNode<UintPtrT>>(),
            update_mode: update_feedback_mode::kNoFeedback,
            feedback_updater,
        };
        CodeStubAssembler::TaggedToWord32OrBigIntWithFeedback(
            this as *mut CodeStubAssembler,
            context,
            value,
            if_number,
            var_word32,
            if_bigint,
            std::ptr::null_mut::<CodeAssemblerLabel>(),
            var_bigint,
            &raw const feedback,
        );
        // Number case.
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_number);
        TypedCodeAssemblerVariable::<Object>::op_assign(
            var_result,
            TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(CodeStubAssembler::ChangeInt32ToTagged(
                this as *mut CodeStubAssembler,
                CodeAssembler::Signed_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssembler::Word32BitwiseNot_TNode_Word32T(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable::<Word32T>::value(var_word32),
                    ),
                ),
            )),
        );
        let result_type = CodeStubAssembler::SelectSmiConstant(
            this as *mut CodeStubAssembler,
            CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode::<MaybeObject>::new_T::<Object>(TypedCodeAssemblerVariable::<Object>::value(var_result)),
            ),
            BinaryOperationFeedback::kSignedSmall as i32,
            BinaryOperationFeedback::kNumber as i32,
        );
        __Cr_function_fn_964f8::__Cr_call_T_const_031c3(
            feedback_updater,
            CodeStubAssembler::SmiOr(
                this as *mut CodeStubAssembler,
                result_type,
                TypedCodeAssemblerVariable::<Smi>::value(var_feedback),
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, out);
        // BigInt case.
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_bigint);
        __Cr_function_fn_964f8::__Cr_call_T_const_031c3(
            feedback_updater,
            CodeAssembler::compiler_SmiConstant_T_668_08d8b(
                &raw mut (*this).base.base_CodeAssembler,
                BinaryOperationFeedback::kBigInt,
            ),
        );
        TypedCodeAssemblerVariable::<Object>::op_assign(
            var_result,
            CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_T_1410::<BigInt, Smi, Object>(
                &raw mut (*this).base.base_CodeAssembler,
                Runtime::kBigIntUnaryOp,
                TNode::<Object>::new_T::<Context>(context),
                TypedCodeAssemblerVariable::<BigInt>::value(var_bigint),
                CodeAssembler::compiler_SmiConstant_T_668_e27d9(
                    &raw mut (*this).base.base_CodeAssembler,
                    operation::kBitwiseNot,
                ),
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, out);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, out);
        TypedCodeAssemblerVariable::<Object>::value(var_result)
    }

    #[inline]
    pub unsafe fn Decrement(
        this: *mut Self,
        context: TNode<Context>,
        value: TNode<Object>,
        feedback_updater: *const __Cr_function_fn_964f8,
    ) -> TNode<Object> {
        Self::IncrementOrDecrement_15(this, context, value, feedback_updater)
    }

    #[inline]
    pub unsafe fn Increment(
        this: *mut Self,
        context: TNode<Context>,
        value: TNode<Object>,
        feedback_updater: *const __Cr_function_fn_964f8,
    ) -> TNode<Object> {
        Self::IncrementOrDecrement_14(this, context, value, feedback_updater)
    }

    #[inline]
    pub unsafe fn Negate(
        this: *mut Self,
        context: TNode<Context>,
        value: TNode<Object>,
        feedback_updater: *const __Cr_function_fn_964f8,
    ) -> TNode<Object> {
        rt::local!(smi_op, __Cr_function_fn_f7a36);
        __Cr_function_fn_f7a36::__Cr_ctor_Lambda_void_Lambda_647_cc08c(
            smi_op,
            UnaryOpAssemblerImpl_Negate_Lambda_76 { this_: this },
        );
        let _smi_op = rt::guard(smi_op);
        rt::local!(float_op, __Cr_function_fn_056cc);
        __Cr_function_fn_056cc::__Cr_ctor_Lambda_void_Lambda_647_ed09e(
            float_op,
            UnaryOpAssemblerImpl_Negate_Lambda_103 { this_: this },
        );
        let _float_op = rt::guard(float_op);
        rt::local!(bigint_op, __Cr_function_fn_441e5);
        __Cr_function_fn_441e5::__Cr_ctor_Lambda_void_Lambda_647_73e07(
            bigint_op,
            UnaryOpAssemblerImpl_Negate_Lambda_106 { this_: this },
        );
        let _bigint_op = rt::guard(bigint_op);
        Self::UnaryOpWithFeedback(this, context, value, smi_op, float_op, bigint_op, feedback_updater)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnaryOpAssemblerImpl_Negate_Lambda_76 {
    pub this_: *mut UnaryOpAssemblerImpl,
}

impl UnaryOpAssemblerImpl_Negate_Lambda_76 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        smi_value: TNode<Smi>,
        var_feedback: *mut TypedCodeAssemblerVariable<Smi>,
        do_float_op: *mut CodeAssemblerLabel,
        var_float: *mut TypedCodeAssemblerVariable<Float64T>,
    ) -> TNode_Number {
        rt::local!(var_result, TypedCodeAssemblerVariable_Number);
        TypedCodeAssemblerVariable_Number::ctor::<{ PhiMachineRepresentationOf_Number }>(
            var_result,
            &raw mut (*(*this).this_).base.base_CodeAssembler,
        );
        let _var_result = rt::guard(var_result);
        rt::local!(if_zero, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_zero,
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_zero = rt::guard(if_zero);
        rt::local!(if_min_smi, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_min_smi,
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_min_smi = rt::guard(if_min_smi);
        rt::local!(end, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            end,
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _end = rt::guard(end);
        // Return -0 if operand is 0.
        CodeAssembler::GotoIf(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::SmiEqual(
                (*this).this_ as *mut CodeStubAssembler,
                smi_value,
                CodeAssembler::SmiConstant(&raw mut (*(*this).this_).base.base_CodeAssembler, 0),
            )),
            if_zero,
            goto_hint::kNone,
        );
        // Special-case the minimum Smi to avoid overflow.
        CodeAssembler::GotoIf(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::SmiEqual(
                (*this).this_ as *mut CodeStubAssembler,
                smi_value,
                CodeAssembler::SmiConstant(&raw mut (*(*this).this_).base.base_CodeAssembler, Smi::kMinValue),
            )),
            if_min_smi,
            goto_hint::kNone,
        );
        // Else simply subtract operand from 0.
        CodeStubAssembler::CombineFeedback(
            (*this).this_ as *mut CodeStubAssembler,
            var_feedback,
            BinaryOperationFeedback::kSignedSmall as i32,
        );
        TypedCodeAssemblerVariable_Number::op_assign(
            var_result,
            TNode_Number::new_T::<Smi>(CodeStubAssembler::SmiSub(
                (*this).this_ as *mut CodeStubAssembler,
                CodeAssembler::SmiConstant(&raw mut (*(*this).this_).base.base_CodeAssembler, 0),
                smi_value,
            )),
        );
        CodeAssembler::Goto(&raw mut (*(*this).this_).base.base_CodeAssembler, end);
        CodeStubAssembler::Bind((*this).this_ as *mut CodeStubAssembler, if_zero);
        CodeStubAssembler::CombineFeedback(
            (*this).this_ as *mut CodeStubAssembler,
            var_feedback,
            BinaryOperationFeedback::kNumber as i32,
        );
        TypedCodeAssemblerVariable_Number::op_assign(
            var_result,
            TNode_Number::new_T::<ReadOnly<HeapNumber>>(CodeStubAssembler::MinusZeroConstant(
                (*this).this_ as *mut CodeStubAssembler,
            )),
        );
        CodeAssembler::Goto(&raw mut (*(*this).this_).base.base_CodeAssembler, end);
        CodeStubAssembler::Bind((*this).this_ as *mut CodeStubAssembler, if_min_smi);
        TypedCodeAssemblerVariable::<Float64T>::op_assign(
            var_float,
            CodeStubAssembler::SmiToFloat64((*this).this_ as *mut CodeStubAssembler, smi_value),
        );
        CodeAssembler::Goto(&raw mut (*(*this).this_).base.base_CodeAssembler, do_float_op);
        CodeStubAssembler::Bind((*this).this_ as *mut CodeStubAssembler, end);
        TypedCodeAssemblerVariable_Number::value(var_result)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnaryOpAssemblerImpl_Negate_Lambda_103 {
    pub this_: *mut UnaryOpAssemblerImpl,
}

impl UnaryOpAssemblerImpl_Negate_Lambda_103 {
    #[inline]
    pub unsafe fn call(this: *const Self, float_value: TNode<Float64T>) -> TNode<Float64T> {
        CodeAssembler::Float64Neg(&raw mut (*(*this).this_).base.base_CodeAssembler, float_value)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnaryOpAssemblerImpl_Negate_Lambda_106 {
    pub this_: *mut UnaryOpAssemblerImpl,
}

impl UnaryOpAssemblerImpl_Negate_Lambda_106 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        context: TNode<Context>,
        bigint_value: TNode<HeapObject>,
    ) -> CodeAssembler_CheckedNode_Object_1 {
        CodeAssembler::Cast_T::<Object>(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_T_1410::<HeapObject, Smi, Object>(
                &raw mut (*(*this).this_).base.base_CodeAssembler,
                Runtime::kBigIntUnaryOp,
                TNode::<Object>::new_T::<Context>(context),
                bigint_value,
                CodeAssembler::compiler_SmiConstant_T_668_e27d9(
                    &raw mut (*(*this).this_).base.base_CodeAssembler,
                    operation::kNegate,
                ),
            ),
            rt::EMPTY.as_ptr(),
        )
    }
}

impl UnaryOpAssemblerImpl {
    #[inline]
    pub unsafe fn UnaryOpWithFeedback(
        this: *mut Self,
        context: TNode<Context>,
        mut value: TNode<Object>,
        smi_op: *const __Cr_function_fn_f7a36,
        float_op: *const __Cr_function_fn_056cc,
        bigint_op: *const __Cr_function_fn_441e5,
        feedback_updater: *const __Cr_function_fn_964f8,
    ) -> TNode<Object> {
        rt::local!(var_value, TypedCodeAssemblerVariable<Object>);
        TypedCodeAssemblerVariable::<Object>::ctor_T::<{ PhiMachineRepresentationOf_Object }>(
            var_value,
            value,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_value = rt::guard(var_value);
        rt::local!(var_result, TypedCodeAssemblerVariable<Object>);
        TypedCodeAssemblerVariable::<Object>::ctor::<{ PhiMachineRepresentationOf_Object }>(
            var_result,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_result = rt::guard(var_result);
        rt::local!(var_float_value, TypedCodeAssemblerVariable<Float64T>);
        TypedCodeAssemblerVariable::<Float64T>::ctor::<{ PhiMachineRepresentationOf_Float64T }>(
            var_float_value,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_float_value = rt::guard(var_float_value);
        rt::local!(var_feedback, TypedCodeAssemblerVariable<Smi>);
        TypedCodeAssemblerVariable::<Smi>::ctor_T::<{ PhiMachineRepresentationOf_Smi }>(
            var_feedback,
            CodeAssembler::compiler_SmiConstant_T_668_08d8b(
                &raw mut (*this).base.base_CodeAssembler,
                BinaryOperationFeedback::kNone,
            ),
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_feedback = rt::guard(var_feedback);
        rt::local!(var_exception, TypedCodeAssemblerVariable<Object>);
        TypedCodeAssemblerVariable::<Object>::ctor::<{ PhiMachineRepresentationOf_Object }>(
            var_exception,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_exception = rt::guard(var_exception);
        rt::local!(start, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_initializer_list_CodeAssemblerVariable_ptr(
            start,
            &raw mut (*this).base.base_CodeAssembler,
            initializer_list::<*mut CodeAssemblerVariable> {
                __begin_: &[var_value as *mut CodeAssemblerVariable, var_feedback as *mut CodeAssemblerVariable]
                    as *const [*mut CodeAssemblerVariable; 2]
                    as *const *mut CodeAssemblerVariable,
                __size_: 2,
            },
            CodeAssemblerLabel::kNonDeferred,
        );
        let _start = rt::guard(start);
        rt::local!(end, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(end, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _end = rt::guard(end);
        rt::local!(do_float_op, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            do_float_op,
            &raw mut (*this).base.base_CodeAssembler,
            var_float_value as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _do_float_op = rt::guard(do_float_op);
        rt::local!(if_exception, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_exception, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _if_exception = rt::guard(if_exception);
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, start);
        // We might have to try again after ToNumeric conversion.
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, start);
        {
            rt::local!(if_smi, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_smi,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_smi = rt::guard(if_smi);
            rt::local!(if_heapnumber, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_heapnumber,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_heapnumber = rt::guard(if_heapnumber);
            rt::local!(if_oddball, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_oddball,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_oddball = rt::guard(if_oddball);
            rt::local!(if_bigint, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_bigint,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _if_bigint = rt::guard(if_bigint);
            rt::local!(if_other, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(if_other, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kDeferred);
            let _if_other = rt::guard(if_other);
            value = TypedCodeAssemblerVariable::<Object>::value(var_value);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                    this as *mut CodeStubAssembler,
                    TNode::<MaybeObject>::new_T::<Object>(value),
                )),
                if_smi,
                goto_hint::kNone,
            );
            let value_heap_object =
                CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
                    &raw mut (*this).base.base_CodeAssembler,
                    value,
                    rt::EMPTY.as_ptr(),
                ));
            let map = CodeStubAssembler::LoadMap(this as *mut CodeStubAssembler, value_heap_object);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsHeapNumberMap(
                    this as *mut CodeStubAssembler,
                    TNode::<Object>::new_T::<Map>(map),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_debfd.p() }),
                )),
                if_heapnumber,
                goto_hint::kNone,
            );
            let instance_type = CodeStubAssembler::LoadMapInstanceType(this as *mut CodeStubAssembler, map);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsBigIntInstanceType(
                    this as *mut CodeStubAssembler,
                    TNode::<Int32T>::new_T::<Uint16T>(instance_type),
                )),
                if_bigint,
                goto_hint::kNone,
            );
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::InstanceTypeEqual(
                    this as *mut CodeStubAssembler,
                    TNode::<Int32T>::new_T::<Uint16T>(instance_type),
                    instance_types::ODDBALL_TYPE as i32,
                )),
                if_oddball,
                if_other,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_smi);
            TypedCodeAssemblerVariable::<Object>::op_assign(
                var_result,
                TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(
                    __Cr_function_fn_f7a36::call_TNode_Smi(
                        smi_op,
                        CodeAssembler_CheckedNode_Object_1::to_TNode_Smi(&mut CodeAssembler::Cast_T::<Object>(
                            &raw mut (*this).base.base_CodeAssembler,
                            value,
                            rt::EMPTY.as_ptr(),
                        )),
                        var_feedback,
                        do_float_op,
                        var_float_value,
                    ),
                ),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, end);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_heapnumber);
            TypedCodeAssemblerVariable::<Float64T>::op_assign(
                var_float_value,
                CodeStubAssembler::LoadHeapNumberValue(this as *mut CodeStubAssembler, value_heap_object),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, do_float_op);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_bigint);
            TypedCodeAssemblerVariable::<Object>::op_assign(
                var_result,
                TNode::<Object>::new_T::<HeapObject>(__Cr_function_fn_441e5::__Cr_call_T_T_const_9d2b7(
                    bigint_op,
                    context,
                    value_heap_object,
                )),
            );
            CodeStubAssembler::CombineFeedback(
                this as *mut CodeStubAssembler,
                var_feedback,
                BinaryOperationFeedback::kBigInt as i32,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, end);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_oddball);
            // We do not require an Or with earlier feedback here because once we
            // convert the value to a number, we cannot reach this path. We can
            // only reach this path on the first pass when the feedback is kNone.
            CodeStubAssembler::OverwriteFeedback(
                this as *mut CodeStubAssembler,
                var_feedback,
                BinaryOperationFeedback::kNumberOrOddball as i32,
            );
            TypedCodeAssemblerVariable::<Object>::op_assign(
                var_value,
                TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(
                    TorqueGeneratedExportedMacrosAssembler::LoadOddballToNumber(
                        &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                        CodeAssembler_CheckedNode_HeapObject_1::to_TNode_Oddball_Oddball(&mut CodeAssembler::Cast_T::<
                            HeapObject,
                        >(
                            &raw mut (*this).base.base_CodeAssembler,
                            value_heap_object,
                            rt::EMPTY.as_ptr(),
                        )),
                    ),
                ),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, start);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_other);
            // We do not require an Or with earlier feedback here because once we
            // convert the value to a number, we cannot reach this path. We can
            // only reach this path on the first pass when the feedback is kNone.
            CodeStubAssembler::OverwriteFeedback(
                this as *mut CodeStubAssembler,
                var_feedback,
                BinaryOperationFeedback::kAny as i32,
            );
            {
                rt::local!(handler, ScopedExceptionHandler);
                ScopedExceptionHandler::ctor_CodeAssemblerLabel_ptr(
                    handler,
                    &raw mut (*this).base.base_CodeAssembler,
                    if_exception,
                    var_exception,
                );
                let _handler = rt::guard(handler);
                TypedCodeAssemblerVariable::<Object>::op_assign(
                    var_value,
                    CodeAssembler::CallBuiltin::<HeapObject>(
                        &raw mut (*this).base.base_CodeAssembler,
                        builtin::NonNumberToNumeric,
                        TNode::<Object>::new_T::<Context>(context),
                        value_heap_object,
                    ),
                );
            }
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, start);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_exception);
        __Cr_function_fn_964f8::__Cr_call_T_const_031c3(
            feedback_updater,
            TypedCodeAssemblerVariable::<Smi>::value(var_feedback),
        );
        CodeAssembler::CallRuntime_FunctionId_TNode_Object_TNode_Object_1410::<Object>(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kReThrow,
            TNode::<Object>::new_T::<Context>(context),
            TypedCodeAssemblerVariable::<Object>::value(var_exception),
        );
        CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, do_float_op);
        CodeStubAssembler::CombineFeedback(
            this as *mut CodeStubAssembler,
            var_feedback,
            BinaryOperationFeedback::kNumber as i32,
        );
        TypedCodeAssemblerVariable::<Object>::op_assign(
            var_result,
            TNode::<Object>::new_T::<HeapNumber>(CodeStubAssembler::AllocateHeapNumberWithValue(
                this as *mut CodeStubAssembler,
                __Cr_function_fn_056cc::__Cr_call_T_const_bc355(
                    float_op,
                    TypedCodeAssemblerVariable::<Float64T>::value(var_float_value),
                ),
            )),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, end);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, end);
        __Cr_function_fn_964f8::__Cr_call_T_const_031c3(
            feedback_updater,
            TypedCodeAssemblerVariable::<Smi>::value(var_feedback),
        );
        TypedCodeAssemblerVariable::<Object>::value(var_result)
    }

    #[inline]
    pub unsafe fn IncrementOrDecrement_15(
        this: *mut Self,
        context: TNode<Context>,
        value: TNode<Object>,
        feedback_updater: *const __Cr_function_fn_964f8,
    ) -> TNode<Object> {
        rt::local!(smi_op, __Cr_function_fn_f7a36);
        __Cr_function_fn_f7a36::__Cr_ctor_Lambda_void_Lambda_647_c19e8(
            smi_op,
            UnaryOpAssemblerImpl_IncrementOrDecrement_Lambda_234::<15> { this_: this },
        );
        let _smi_op = rt::guard(smi_op);
        rt::local!(float_op, __Cr_function_fn_056cc);
        __Cr_function_fn_056cc::__Cr_ctor_Lambda_void_Lambda_647_c169b(
            float_op,
            UnaryOpAssemblerImpl_IncrementOrDecrement_Lambda_251::<15> { this_: this },
        );
        let _float_op = rt::guard(float_op);
        rt::local!(bigint_op, __Cr_function_fn_441e5);
        __Cr_function_fn_441e5::__Cr_ctor_Lambda_void_Lambda_647_bb07b(
            bigint_op,
            UnaryOpAssemblerImpl_IncrementOrDecrement_Lambda_254::<15> { this_: this },
        );
        let _bigint_op = rt::guard(bigint_op);
        Self::UnaryOpWithFeedback(this, context, value, smi_op, float_op, bigint_op, feedback_updater)
    }

    #[inline]
    pub unsafe fn IncrementOrDecrement_14(
        this: *mut Self,
        context: TNode<Context>,
        value: TNode<Object>,
        feedback_updater: *const __Cr_function_fn_964f8,
    ) -> TNode<Object> {
        rt::local!(smi_op, __Cr_function_fn_f7a36);
        __Cr_function_fn_f7a36::__Cr_ctor_Lambda_void_Lambda_647_ddb20(
            smi_op,
            UnaryOpAssemblerImpl_IncrementOrDecrement_Lambda_234::<14> { this_: this },
        );
        let _smi_op = rt::guard(smi_op);
        rt::local!(float_op, __Cr_function_fn_056cc);
        __Cr_function_fn_056cc::__Cr_ctor_Lambda_void_Lambda_647_c08c0(
            float_op,
            UnaryOpAssemblerImpl_IncrementOrDecrement_Lambda_251::<14> { this_: this },
        );
        let _float_op = rt::guard(float_op);
        rt::local!(bigint_op, __Cr_function_fn_441e5);
        __Cr_function_fn_441e5::__Cr_ctor_Lambda_void_Lambda_647_fff5a(
            bigint_op,
            UnaryOpAssemblerImpl_IncrementOrDecrement_Lambda_254::<14> { this_: this },
        );
        let _bigint_op = rt::guard(bigint_op);
        Self::UnaryOpWithFeedback(this, context, value, smi_op, float_op, bigint_op, feedback_updater)
    }
}

pub const UnaryOpAssemblerImpl_IncrementOrDecrement_14_kAddValue: i32 =
    if 14 == operation::kIncrement { 1 } else { -1 };

pub const UnaryOpAssemblerImpl_IncrementOrDecrement_15_kAddValue: i32 =
    if 15 == operation::kIncrement { 1 } else { -1 };

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnaryOpAssemblerImpl_IncrementOrDecrement_Lambda_234<const kOperation: u8> {
    pub this_: *mut UnaryOpAssemblerImpl,
}

impl<const kOperation: u8> UnaryOpAssemblerImpl_IncrementOrDecrement_Lambda_234<kOperation> {
    #[inline]
    pub unsafe fn call<const N: i32>(
        this: *const Self,
        smi_value: TNode<Smi>,
        var_feedback: *mut TypedCodeAssemblerVariable<Smi>,
        do_float_op: *mut CodeAssemblerLabel,
        var_float: *mut TypedCodeAssemblerVariable<Float64T>,
    ) -> TNode<Smi> {
        rt::local!(if_overflow, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_overflow,
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_overflow = rt::guard(if_overflow);
        rt::local!(out, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            out,
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _out = rt::guard(out);
        let result = CodeStubAssembler::TrySmiAdd(
            (*this).this_ as *mut CodeStubAssembler,
            smi_value,
            CodeAssembler::SmiConstant(&raw mut (*(*this).this_).base.base_CodeAssembler, N),
            if_overflow,
        );
        CodeStubAssembler::CombineFeedback(
            (*this).this_ as *mut CodeStubAssembler,
            var_feedback,
            BinaryOperationFeedback::kSignedSmall as i32,
        );
        CodeAssembler::Goto(&raw mut (*(*this).this_).base.base_CodeAssembler, out);
        CodeStubAssembler::Bind((*this).this_ as *mut CodeStubAssembler, if_overflow);
        TypedCodeAssemblerVariable::<Float64T>::op_assign(
            var_float,
            CodeStubAssembler::SmiToFloat64((*this).this_ as *mut CodeStubAssembler, smi_value),
        );
        CodeAssembler::Goto(&raw mut (*(*this).this_).base.base_CodeAssembler, do_float_op);
        CodeStubAssembler::Bind((*this).this_ as *mut CodeStubAssembler, out);
        result
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnaryOpAssemblerImpl_IncrementOrDecrement_Lambda_251<const kOperation: u8> {
    pub this_: *mut UnaryOpAssemblerImpl,
}

impl<const kOperation: u8> UnaryOpAssemblerImpl_IncrementOrDecrement_Lambda_251<kOperation> {
    #[inline]
    pub unsafe fn call<const N: i32>(this: *const Self, float_value: TNode<Float64T>) -> TNode<Float64T> {
        CodeAssembler::Float64Add(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            float_value,
            CodeAssembler::Float64Constant(&raw mut (*(*this).this_).base.base_CodeAssembler, N as f64),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnaryOpAssemblerImpl_IncrementOrDecrement_Lambda_254<const kOperation: u8> {
    pub this_: *mut UnaryOpAssemblerImpl,
}

impl<const kOperation: u8> UnaryOpAssemblerImpl_IncrementOrDecrement_Lambda_254<kOperation> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        context: TNode<Context>,
        bigint_value: TNode<HeapObject>,
    ) -> CodeAssembler_CheckedNode_Object_1 {
        CodeAssembler::Cast_T::<Object>(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_T_1410::<HeapObject, Smi, Object>(
                &raw mut (*(*this).this_).base.base_CodeAssembler,
                Runtime::kBigIntUnaryOp,
                TNode::<Object>::new_T::<Context>(context),
                bigint_value,
                CodeAssembler::compiler_SmiConstant_T_668_e27d9(
                    &raw mut (*(*this).this_).base.base_CodeAssembler,
                    kOperation,
                ),
            ),
            rt::EMPTY.as_ptr(),
        )
    }
}

impl UnaryOpAssembler {
    pub unsafe fn Generate_BitwiseNotWithFeedback(
        this: *mut Self,
        context: TNode<Context>,
        value: TNode<Object>,
        feedback_updater: *const __Cr_function_fn_964f8,
    ) -> TNode<Object> {
        rt::local!(a, UnaryOpAssemblerImpl);
        UnaryOpAssemblerImpl::ctor(a, CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler));
        let _a = rt::guard(a);
        UnaryOpAssemblerImpl::BitwiseNot(a, context, value, feedback_updater)
    }

    pub unsafe fn Generate_DecrementWithFeedback(
        this: *mut Self,
        context: TNode<Context>,
        value: TNode<Object>,
        feedback_updater: *const __Cr_function_fn_964f8,
    ) -> TNode<Object> {
        rt::local!(a, UnaryOpAssemblerImpl);
        UnaryOpAssemblerImpl::ctor(a, CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler));
        let _a = rt::guard(a);
        UnaryOpAssemblerImpl::Decrement(a, context, value, feedback_updater)
    }

    pub unsafe fn Generate_IncrementWithFeedback(
        this: *mut Self,
        context: TNode<Context>,
        value: TNode<Object>,
        feedback_updater: *const __Cr_function_fn_964f8,
    ) -> TNode<Object> {
        rt::local!(a, UnaryOpAssemblerImpl);
        UnaryOpAssemblerImpl::ctor(a, CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler));
        let _a = rt::guard(a);
        UnaryOpAssemblerImpl::Increment(a, context, value, feedback_updater)
    }

    pub unsafe fn Generate_NegateWithFeedback(
        this: *mut Self,
        context: TNode<Context>,
        value: TNode<Object>,
        feedback_updater: *const __Cr_function_fn_964f8,
    ) -> TNode<Object> {
        rt::local!(a, UnaryOpAssemblerImpl);
        UnaryOpAssemblerImpl::ctor(a, CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler));
        let _a = rt::guard(a);
        UnaryOpAssemblerImpl::Negate(a, context, value, feedback_updater)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnaryOpAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for UnaryOpAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnaryOpAssembler) { UnaryOpAssembler::dtor(this) }
}

impl UnaryOpAssembler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn MakeEmbeddedFeedbackUpdater(
        ret: *mut __Cr_function_fn_964f8,
        this: *mut Self,
        bytecode_array: TNode<BytecodeArray>,
        feedback_offset: TNode<IntPtrT>,
    ) {
        __Cr_function_fn_964f8::__Cr_ctor_Lambda_void_Lambda_647_2559c(
            ret,
            UnaryOpAssembler_MakeEmbeddedFeedbackUpdater_Lambda { this_: this, bytecode_array, feedback_offset },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnaryOpAssembler_MakeEmbeddedFeedbackUpdater_Lambda {
    pub this_: *mut UnaryOpAssembler,
    pub bytecode_array: TNode<BytecodeArray>,
    pub feedback_offset: TNode<IntPtrT>,
}

impl UnaryOpAssembler_MakeEmbeddedFeedbackUpdater_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, feedback: TNode<Smi>) {
        CodeStubAssembler::UpdateEmbeddedFeedback_BinaryOperationFeedback(
            (*this).this_ as *mut CodeStubAssembler,
            feedback,
            (*this).bytecode_array,
            (*this).feedback_offset,
        );
    }
}
