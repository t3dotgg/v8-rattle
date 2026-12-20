// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/ic/unary-op-assembler.cc, src/ic/unary-op-assembler.h

use crate::builtin_definitions::builtin;
use crate::gen_::torque_generated::exported_macros_assembler::TorqueGeneratedExportedMacrosAssembler;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::source_location::source_location;
use crate::src::builtins::copies::lib::__functional::function::{
    __Cr_function_fn_056cc, __Cr_function_fn_441e5, __Cr_function_fn_73995, __Cr_function_fn_964f8,
    __Cr_function_fn_f7a36,
};
use crate::src::builtins::copies::lib::initializer_list::initializer_list_CodeAssemblerVariable_ptr;
use crate::src::builtins::copies::lib::source_location::__Cr_source_location___impl_value_debfd;
use crate::src::builtins::copies::src::compiler::code_assembler::{
    CodeAssembler_CheckedNode_HeapObject_1, CodeAssembler_CheckedNode_Object_1, TypedCodeAssemblerVariable_BigInt,
    TypedCodeAssemblerVariable_Float64T, TypedCodeAssemblerVariable_Number, TypedCodeAssemblerVariable_Smi,
    TypedCodeAssemblerVariable_Word32T,
};
use crate::src::codegen::code_stub_assembler::{CodeStubAssembler, CodeStubAssembler_FeedbackValues};
use crate::src::codegen::tnode::{
    TNode_BytecodeArray, TNode_Context, TNode_Float64T, TNode_HeapObject, TNode_Int32T, TNode_IntPtrT, TNode_IntegralT,
    TNode_MaybeObject, TNode_Number, TNode_Object, TNode_Smi, TNode_UintPtrT,
};
use crate::src::common::globals::{BinaryOperationFeedback, branch_hint, goto_hint};
use crate::src::common::operation::operation;
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerLabel, CodeAssemblerState, CodeAssemblerVariable, ScopedExceptionHandler,
    TypedCodeAssemblerVariable_Object,
};
use crate::src::objects::feedback_vector::update_feedback_mode;
use crate::src::objects::instance_type::ODDBALL_TYPE;
use crate::src::objects::smi::Smi;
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
        context: TNode_Context,
        value: TNode_Object,
        feedback_updater: *const __Cr_function_fn_964f8,
    ) -> TNode_Object {
        rt::local!(var_word32, TypedCodeAssemblerVariable_Word32T);
        TypedCodeAssemblerVariable_Word32T::ctor(var_word32, &raw mut (*this).base.base_CodeAssembler);
        let _var_word32 = rt::guard(var_word32);
        rt::local!(var_feedback, TypedCodeAssemblerVariable_Smi);
        TypedCodeAssemblerVariable_Smi::ctor(var_feedback, &raw mut (*this).base.base_CodeAssembler);
        let _var_feedback = rt::guard(var_feedback);
        rt::local!(var_bigint, TypedCodeAssemblerVariable_BigInt);
        TypedCodeAssemblerVariable_BigInt::ctor(var_bigint, &raw mut (*this).base.base_CodeAssembler);
        let _var_bigint = rt::guard(var_bigint);
        rt::local!(var_result, TypedCodeAssemblerVariable_Object);
        TypedCodeAssemblerVariable_Object::ctor(var_result, &raw mut (*this).base.base_CodeAssembler);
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
            maybe_feedback_vector: std::ptr::null::<__Cr_function_fn_73995>(),
            slot: std::ptr::null_mut::<TNode_UintPtrT>(),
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
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_number);
        TypedCodeAssemblerVariable_Object::op_assign(
            var_result,
            TNode_Object::new_Number(CodeStubAssembler::ChangeInt32ToTagged(
                this as *mut CodeStubAssembler,
                CodeAssembler::Signed_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssembler::Word32BitwiseNot_TNode_Word32T(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable_Word32T::value(var_word32),
                    ),
                ),
            )),
        );
        let result_type = CodeStubAssembler::SelectSmiConstant(
            this as *mut CodeStubAssembler,
            CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode_MaybeObject::new_Object(TypedCodeAssemblerVariable_Object::value(var_result)),
            ),
            BinaryOperationFeedback::kSignedSmall as i32,
            BinaryOperationFeedback::kNumber as i32,
        );
        __Cr_function_fn_964f8::call(
            feedback_updater,
            CodeStubAssembler::SmiOr(
                this as *mut CodeStubAssembler,
                result_type,
                TypedCodeAssemblerVariable_Smi::value(var_feedback),
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, out);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_bigint);
        __Cr_function_fn_964f8::call(
            feedback_updater,
            CodeAssembler::compiler_SmiConstant_Type_Type_667_1740d(
                &raw mut (*this).base.base_CodeAssembler,
                BinaryOperationFeedback::kBigInt,
            ),
        );
        TypedCodeAssemblerVariable_Object::op_assign(
            var_result,
            CodeAssembler::CallRuntime_Object_TNode_BigInt_TNode_Smi(
                &raw mut (*this).base.base_CodeAssembler,
                Runtime::kBigIntUnaryOp,
                TNode_Object::new_Context(context),
                TypedCodeAssemblerVariable_BigInt::value(var_bigint),
                CodeAssembler::SmiConstant_Operation(&raw mut (*this).base.base_CodeAssembler, operation::kBitwiseNot),
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, out);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, out);
        TypedCodeAssemblerVariable_Object::value(var_result)
    }

    #[inline]
    pub unsafe fn Decrement(
        this: *mut Self,
        context: TNode_Context,
        value: TNode_Object,
        feedback_updater: *const __Cr_function_fn_964f8,
    ) -> TNode_Object {
        Self::IncrementOrDecrement_15(this, context, value, feedback_updater)
    }

    #[inline]
    pub unsafe fn Increment(
        this: *mut Self,
        context: TNode_Context,
        value: TNode_Object,
        feedback_updater: *const __Cr_function_fn_964f8,
    ) -> TNode_Object {
        Self::IncrementOrDecrement_14(this, context, value, feedback_updater)
    }

    #[inline]
    pub unsafe fn Negate(
        this: *mut Self,
        context: TNode_Context,
        value: TNode_Object,
        feedback_updater: *const __Cr_function_fn_964f8,
    ) -> TNode_Object {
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
        smi_value: TNode_Smi,
        var_feedback: *mut TypedCodeAssemblerVariable_Smi,
        do_float_op: *mut CodeAssemblerLabel,
        var_float: *mut TypedCodeAssemblerVariable_Float64T,
    ) -> TNode_Number {
        rt::local!(var_result, TypedCodeAssemblerVariable_Number);
        TypedCodeAssemblerVariable_Number::ctor(var_result, &raw mut (*(*this).this_).base.base_CodeAssembler);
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
            TNode_IntegralT::new_BoolT(CodeStubAssembler::SmiEqual(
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
            TNode_IntegralT::new_BoolT(CodeStubAssembler::SmiEqual(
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
            TNode_Number::new_Smi(CodeStubAssembler::SmiSub(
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
            TNode_Number::new_ReadOnly_HeapNumber(CodeStubAssembler::MinusZeroConstant(
                (*this).this_ as *mut CodeStubAssembler,
            )),
        );
        CodeAssembler::Goto(&raw mut (*(*this).this_).base.base_CodeAssembler, end);
        CodeStubAssembler::Bind((*this).this_ as *mut CodeStubAssembler, if_min_smi);
        TypedCodeAssemblerVariable_Float64T::op_assign(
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
    pub unsafe fn call(this: *const Self, float_value: TNode_Float64T) -> TNode_Float64T {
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
        context: TNode_Context,
        bigint_value: TNode_HeapObject,
    ) -> CodeAssembler_CheckedNode_Object_1 {
        CodeAssembler::Cast_Object(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            CodeAssembler::CallRuntime_Object_e10c(
                &raw mut (*(*this).this_).base.base_CodeAssembler,
                Runtime::kBigIntUnaryOp,
                TNode_Object::new_Context(context),
                bigint_value,
                CodeAssembler::SmiConstant_Operation(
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
        context: TNode_Context,
        mut value: TNode_Object,
        smi_op: *const __Cr_function_fn_f7a36,
        float_op: *const __Cr_function_fn_056cc,
        bigint_op: *const __Cr_function_fn_441e5,
        feedback_updater: *const __Cr_function_fn_964f8,
    ) -> TNode_Object {
        rt::local!(var_value, TypedCodeAssemblerVariable_Object);
        TypedCodeAssemblerVariable_Object::ctor_TNode_Object(
            var_value,
            value,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_value = rt::guard(var_value);
        rt::local!(var_result, TypedCodeAssemblerVariable_Object);
        TypedCodeAssemblerVariable_Object::ctor(var_result, &raw mut (*this).base.base_CodeAssembler);
        let _var_result = rt::guard(var_result);
        rt::local!(var_float_value, TypedCodeAssemblerVariable_Float64T);
        TypedCodeAssemblerVariable_Float64T::ctor(var_float_value, &raw mut (*this).base.base_CodeAssembler);
        let _var_float_value = rt::guard(var_float_value);
        rt::local!(var_feedback, TypedCodeAssemblerVariable_Smi);
        TypedCodeAssemblerVariable_Smi::ctor_TNode_Smi(
            var_feedback,
            CodeAssembler::compiler_SmiConstant_Type_Type_667_1740d(
                &raw mut (*this).base.base_CodeAssembler,
                BinaryOperationFeedback::kNone,
            ),
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_feedback = rt::guard(var_feedback);
        rt::local!(var_exception, TypedCodeAssemblerVariable_Object);
        TypedCodeAssemblerVariable_Object::ctor(var_exception, &raw mut (*this).base.base_CodeAssembler);
        let _var_exception = rt::guard(var_exception);
        rt::local!(start, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_initializer_list_CodeAssemblerVariable_ptr(
            start,
            &raw mut (*this).base.base_CodeAssembler,
            initializer_list_CodeAssemblerVariable_ptr {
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
            value = TypedCodeAssemblerVariable_Object::value(var_value);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                    this as *mut CodeStubAssembler,
                    TNode_MaybeObject::new_Object(value),
                )),
                if_smi,
                goto_hint::kNone,
            );
            let value_heap_object = CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(
                &mut CodeAssembler::Cast_Object(&raw mut (*this).base.base_CodeAssembler, value, rt::EMPTY.as_ptr()),
            );
            let map = CodeStubAssembler::LoadMap(this as *mut CodeStubAssembler, value_heap_object);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsHeapNumberMap(
                    this as *mut CodeStubAssembler,
                    TNode_Object::new_Map(map),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_debfd.p() }),
                )),
                if_heapnumber,
                goto_hint::kNone,
            );
            let instance_type = CodeStubAssembler::LoadMapInstanceType(this as *mut CodeStubAssembler, map);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsBigIntInstanceType(
                    this as *mut CodeStubAssembler,
                    TNode_Int32T::new_Uint16T(instance_type),
                )),
                if_bigint,
                goto_hint::kNone,
            );
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::InstanceTypeEqual(
                    this as *mut CodeStubAssembler,
                    TNode_Int32T::new_Uint16T(instance_type),
                    ODDBALL_TYPE as i32,
                )),
                if_oddball,
                if_other,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_smi);
            TypedCodeAssemblerVariable_Object::op_assign(
                var_result,
                TNode_Object::new_Number(__Cr_function_fn_f7a36::call(
                    smi_op,
                    CodeAssembler_CheckedNode_Object_1::to_TNode_Smi_Smi(&mut CodeAssembler::Cast_Object(
                        &raw mut (*this).base.base_CodeAssembler,
                        value,
                        rt::EMPTY.as_ptr(),
                    )),
                    var_feedback,
                    do_float_op,
                    var_float_value,
                )),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, end);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_heapnumber);
            TypedCodeAssemblerVariable_Float64T::op_assign(
                var_float_value,
                CodeStubAssembler::LoadHeapNumberValue(this as *mut CodeStubAssembler, value_heap_object),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, do_float_op);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_bigint);
            TypedCodeAssemblerVariable_Object::op_assign(
                var_result,
                TNode_Object::new_HeapObject(__Cr_function_fn_441e5::call(bigint_op, context, value_heap_object)),
            );
            CodeStubAssembler::CombineFeedback(
                this as *mut CodeStubAssembler,
                var_feedback,
                BinaryOperationFeedback::kBigInt as i32,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, end);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_oddball);
            CodeStubAssembler::OverwriteFeedback(
                this as *mut CodeStubAssembler,
                var_feedback,
                BinaryOperationFeedback::kNumberOrOddball as i32,
            );
            TypedCodeAssemblerVariable_Object::op_assign(
                var_value,
                TNode_Object::new_Number(TorqueGeneratedExportedMacrosAssembler::LoadOddballToNumber(
                    &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                    CodeAssembler_CheckedNode_HeapObject_1::to_TNode_Oddball_Oddball(
                        &mut CodeAssembler::Cast_HeapObject(
                            &raw mut (*this).base.base_CodeAssembler,
                            value_heap_object,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                )),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, start);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_other);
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
                TypedCodeAssemblerVariable_Object::op_assign(
                    var_value,
                    CodeAssembler::CallBuiltin_Object_TNode_HeapObject(
                        &raw mut (*this).base.base_CodeAssembler,
                        builtin::NonNumberToNumeric,
                        TNode_Object::new_Context(context),
                        value_heap_object,
                    ),
                );
            }
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, start);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_exception);
        __Cr_function_fn_964f8::call(feedback_updater, TypedCodeAssemblerVariable_Smi::value(var_feedback));
        CodeAssembler::CallRuntime_Object_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kReThrow,
            TNode_Object::new_Context(context),
            TypedCodeAssemblerVariable_Object::value(var_exception),
        );
        CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, do_float_op);
        CodeStubAssembler::CombineFeedback(
            this as *mut CodeStubAssembler,
            var_feedback,
            BinaryOperationFeedback::kNumber as i32,
        );
        TypedCodeAssemblerVariable_Object::op_assign(
            var_result,
            TNode_Object::new_HeapNumber(CodeStubAssembler::AllocateHeapNumberWithValue(
                this as *mut CodeStubAssembler,
                __Cr_function_fn_056cc::call(float_op, TypedCodeAssemblerVariable_Float64T::value(var_float_value)),
            )),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, end);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, end);
        __Cr_function_fn_964f8::call(feedback_updater, TypedCodeAssemblerVariable_Smi::value(var_feedback));
        TypedCodeAssemblerVariable_Object::value(var_result)
    }

    #[inline]
    pub unsafe fn IncrementOrDecrement_15(
        this: *mut Self,
        context: TNode_Context,
        value: TNode_Object,
        feedback_updater: *const __Cr_function_fn_964f8,
    ) -> TNode_Object {
        rt::local!(smi_op, __Cr_function_fn_f7a36);
        __Cr_function_fn_f7a36::__Cr_ctor_Lambda_void_Lambda_647_c19e8(
            smi_op,
            UnaryOpAssemblerImpl_IncrementOrDecrement_15_Lambda_234 { this_: this },
        );
        let _smi_op = rt::guard(smi_op);
        rt::local!(float_op, __Cr_function_fn_056cc);
        __Cr_function_fn_056cc::__Cr_ctor_Lambda_void_Lambda_647_c169b(
            float_op,
            UnaryOpAssemblerImpl_IncrementOrDecrement_15_Lambda_251 { this_: this },
        );
        let _float_op = rt::guard(float_op);
        rt::local!(bigint_op, __Cr_function_fn_441e5);
        __Cr_function_fn_441e5::__Cr_ctor_Lambda_void_Lambda_647_bb07b(
            bigint_op,
            UnaryOpAssemblerImpl_IncrementOrDecrement_15_Lambda_254 { this_: this },
        );
        let _bigint_op = rt::guard(bigint_op);
        Self::UnaryOpWithFeedback(this, context, value, smi_op, float_op, bigint_op, feedback_updater)
    }

    #[inline]
    pub unsafe fn IncrementOrDecrement_14(
        this: *mut Self,
        context: TNode_Context,
        value: TNode_Object,
        feedback_updater: *const __Cr_function_fn_964f8,
    ) -> TNode_Object {
        rt::local!(smi_op, __Cr_function_fn_f7a36);
        __Cr_function_fn_f7a36::__Cr_ctor_Lambda_void_Lambda_647_ddb20(
            smi_op,
            UnaryOpAssemblerImpl_IncrementOrDecrement_14_Lambda_234 { this_: this },
        );
        let _smi_op = rt::guard(smi_op);
        rt::local!(float_op, __Cr_function_fn_056cc);
        __Cr_function_fn_056cc::__Cr_ctor_Lambda_void_Lambda_647_c08c0(
            float_op,
            UnaryOpAssemblerImpl_IncrementOrDecrement_14_Lambda_251 { this_: this },
        );
        let _float_op = rt::guard(float_op);
        rt::local!(bigint_op, __Cr_function_fn_441e5);
        __Cr_function_fn_441e5::__Cr_ctor_Lambda_void_Lambda_647_fff5a(
            bigint_op,
            UnaryOpAssemblerImpl_IncrementOrDecrement_14_Lambda_254 { this_: this },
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
pub struct UnaryOpAssemblerImpl_IncrementOrDecrement_15_Lambda_234 {
    pub this_: *mut UnaryOpAssemblerImpl,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnaryOpAssemblerImpl_IncrementOrDecrement_14_Lambda_234 {
    pub this_: *mut UnaryOpAssemblerImpl,
}

impl UnaryOpAssemblerImpl_IncrementOrDecrement_15_Lambda_234 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        smi_value: TNode_Smi,
        var_feedback: *mut TypedCodeAssemblerVariable_Smi,
        do_float_op: *mut CodeAssemblerLabel,
        var_float: *mut TypedCodeAssemblerVariable_Float64T,
    ) -> TNode_Smi {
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
            CodeAssembler::SmiConstant(
                &raw mut (*(*this).this_).base.base_CodeAssembler,
                UnaryOpAssemblerImpl_IncrementOrDecrement_15_kAddValue,
            ),
            if_overflow,
        );
        CodeStubAssembler::CombineFeedback(
            (*this).this_ as *mut CodeStubAssembler,
            var_feedback,
            BinaryOperationFeedback::kSignedSmall as i32,
        );
        CodeAssembler::Goto(&raw mut (*(*this).this_).base.base_CodeAssembler, out);
        CodeStubAssembler::Bind((*this).this_ as *mut CodeStubAssembler, if_overflow);
        TypedCodeAssemblerVariable_Float64T::op_assign(
            var_float,
            CodeStubAssembler::SmiToFloat64((*this).this_ as *mut CodeStubAssembler, smi_value),
        );
        CodeAssembler::Goto(&raw mut (*(*this).this_).base.base_CodeAssembler, do_float_op);
        CodeStubAssembler::Bind((*this).this_ as *mut CodeStubAssembler, out);
        result
    }
}

impl UnaryOpAssemblerImpl_IncrementOrDecrement_14_Lambda_234 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        smi_value: TNode_Smi,
        var_feedback: *mut TypedCodeAssemblerVariable_Smi,
        do_float_op: *mut CodeAssemblerLabel,
        var_float: *mut TypedCodeAssemblerVariable_Float64T,
    ) -> TNode_Smi {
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
            CodeAssembler::SmiConstant(
                &raw mut (*(*this).this_).base.base_CodeAssembler,
                UnaryOpAssemblerImpl_IncrementOrDecrement_14_kAddValue,
            ),
            if_overflow,
        );
        CodeStubAssembler::CombineFeedback(
            (*this).this_ as *mut CodeStubAssembler,
            var_feedback,
            BinaryOperationFeedback::kSignedSmall as i32,
        );
        CodeAssembler::Goto(&raw mut (*(*this).this_).base.base_CodeAssembler, out);
        CodeStubAssembler::Bind((*this).this_ as *mut CodeStubAssembler, if_overflow);
        TypedCodeAssemblerVariable_Float64T::op_assign(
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
pub struct UnaryOpAssemblerImpl_IncrementOrDecrement_14_Lambda_251 {
    pub this_: *mut UnaryOpAssemblerImpl,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnaryOpAssemblerImpl_IncrementOrDecrement_15_Lambda_251 {
    pub this_: *mut UnaryOpAssemblerImpl,
}

impl UnaryOpAssemblerImpl_IncrementOrDecrement_14_Lambda_251 {
    #[inline]
    pub unsafe fn call(this: *const Self, float_value: TNode_Float64T) -> TNode_Float64T {
        CodeAssembler::Float64Add(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            float_value,
            CodeAssembler::Float64Constant(
                &raw mut (*(*this).this_).base.base_CodeAssembler,
                UnaryOpAssemblerImpl_IncrementOrDecrement_14_kAddValue as f64,
            ),
        )
    }
}

impl UnaryOpAssemblerImpl_IncrementOrDecrement_15_Lambda_251 {
    #[inline]
    pub unsafe fn call(this: *const Self, float_value: TNode_Float64T) -> TNode_Float64T {
        CodeAssembler::Float64Add(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            float_value,
            CodeAssembler::Float64Constant(
                &raw mut (*(*this).this_).base.base_CodeAssembler,
                UnaryOpAssemblerImpl_IncrementOrDecrement_15_kAddValue as f64,
            ),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnaryOpAssemblerImpl_IncrementOrDecrement_14_Lambda_254 {
    pub this_: *mut UnaryOpAssemblerImpl,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnaryOpAssemblerImpl_IncrementOrDecrement_15_Lambda_254 {
    pub this_: *mut UnaryOpAssemblerImpl,
}

impl UnaryOpAssemblerImpl_IncrementOrDecrement_14_Lambda_254 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        context: TNode_Context,
        bigint_value: TNode_HeapObject,
    ) -> CodeAssembler_CheckedNode_Object_1 {
        CodeAssembler::Cast_Object(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            CodeAssembler::CallRuntime_Object_e10c(
                &raw mut (*(*this).this_).base.base_CodeAssembler,
                Runtime::kBigIntUnaryOp,
                TNode_Object::new_Context(context),
                bigint_value,
                CodeAssembler::SmiConstant_Operation(&raw mut (*(*this).this_).base.base_CodeAssembler, 14),
            ),
            rt::EMPTY.as_ptr(),
        )
    }
}

impl UnaryOpAssemblerImpl_IncrementOrDecrement_15_Lambda_254 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        context: TNode_Context,
        bigint_value: TNode_HeapObject,
    ) -> CodeAssembler_CheckedNode_Object_1 {
        CodeAssembler::Cast_Object(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            CodeAssembler::CallRuntime_Object_e10c(
                &raw mut (*(*this).this_).base.base_CodeAssembler,
                Runtime::kBigIntUnaryOp,
                TNode_Object::new_Context(context),
                bigint_value,
                CodeAssembler::SmiConstant_Operation(&raw mut (*(*this).this_).base.base_CodeAssembler, 15),
            ),
            rt::EMPTY.as_ptr(),
        )
    }
}

impl UnaryOpAssembler {
    pub unsafe fn Generate_BitwiseNotWithFeedback(
        this: *mut Self,
        context: TNode_Context,
        value: TNode_Object,
        feedback_updater: *const __Cr_function_fn_964f8,
    ) -> TNode_Object {
        rt::local!(a, UnaryOpAssemblerImpl);
        UnaryOpAssemblerImpl::ctor(a, CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler));
        let _a = rt::guard(a);
        UnaryOpAssemblerImpl::BitwiseNot(a, context, value, feedback_updater)
    }

    pub unsafe fn Generate_DecrementWithFeedback(
        this: *mut Self,
        context: TNode_Context,
        value: TNode_Object,
        feedback_updater: *const __Cr_function_fn_964f8,
    ) -> TNode_Object {
        rt::local!(a, UnaryOpAssemblerImpl);
        UnaryOpAssemblerImpl::ctor(a, CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler));
        let _a = rt::guard(a);
        UnaryOpAssemblerImpl::Decrement(a, context, value, feedback_updater)
    }

    pub unsafe fn Generate_IncrementWithFeedback(
        this: *mut Self,
        context: TNode_Context,
        value: TNode_Object,
        feedback_updater: *const __Cr_function_fn_964f8,
    ) -> TNode_Object {
        rt::local!(a, UnaryOpAssemblerImpl);
        UnaryOpAssemblerImpl::ctor(a, CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler));
        let _a = rt::guard(a);
        UnaryOpAssemblerImpl::Increment(a, context, value, feedback_updater)
    }

    pub unsafe fn Generate_NegateWithFeedback(
        this: *mut Self,
        context: TNode_Context,
        value: TNode_Object,
        feedback_updater: *const __Cr_function_fn_964f8,
    ) -> TNode_Object {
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
        bytecode_array: TNode_BytecodeArray,
        feedback_offset: TNode_IntPtrT,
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
    pub bytecode_array: TNode_BytecodeArray,
    pub feedback_offset: TNode_IntPtrT,
}

impl UnaryOpAssembler_MakeEmbeddedFeedbackUpdater_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, feedback: TNode_Smi) {
        CodeStubAssembler::UpdateEmbeddedFeedback_BinaryOperationFeedback(
            (*this).this_ as *mut CodeStubAssembler,
            feedback,
            (*this).bytecode_array,
            (*this).feedback_offset,
        );
    }
}
