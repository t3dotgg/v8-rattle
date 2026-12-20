// Copyright 2016 the V8 project authors. All rights reserved.
// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/ic/binary-op-assembler.cc, src/ic/binary-op-assembler.h

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::gen_::torque_generated::exported_macros_assembler::TorqueGeneratedExportedMacrosAssembler;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::source_location::source_location;
use crate::src::base::logging::V8_Fatal;
use crate::src::builtins::copies::lib::__functional::function::{
    __Cr_function_fn_36242, __Cr_function_fn_73995, __Cr_function_fn_964f8, __Cr_function_fn_9a605,
    __Cr_function_fn_a44ef, __Cr_function_fn_baa93,
};
use crate::src::builtins::copies::lib::initializer_list::initializer_list_CodeAssemblerVariable_ptr;
use crate::src::builtins::copies::lib::source_location::{
    __Cr_source_location___impl_value_0f920, __Cr_source_location___impl_value_11de4,
    __Cr_source_location___impl_value_2e4c7, __Cr_source_location___impl_value_41cb4,
    __Cr_source_location___impl_value_49220, __Cr_source_location___impl_value_66598,
    __Cr_source_location___impl_value_66656, __Cr_source_location___impl_value_7f3bf,
    __Cr_source_location___impl_value_8d703, __Cr_source_location___impl_value_a0cb5,
    __Cr_source_location___impl_value_bb65b,
};
use crate::src::builtins::copies::src::codegen::tnode::{TNode_Name, TNode_SimpleNameDictionary};
use crate::src::builtins::copies::src::compiler::code_assembler::{
    CodeAssembler_CheckedNode_HeapObject_1, CodeAssembler_CheckedNode_MaybeObject_1,
    CodeAssembler_CheckedNode_Object_1, TypedCodeAssemblerVariable_BigInt, TypedCodeAssemblerVariable_Float64T,
    TypedCodeAssemblerVariable_IntPtrT, TypedCodeAssemblerVariable_Number, TypedCodeAssemblerVariable_Smi,
    TypedCodeAssemblerVariable_UintPtrT, TypedCodeAssemblerVariable_Word32T,
};
use crate::src::codegen::code_stub_assembler::{CodeStubAssembler, CodeStubAssembler_FeedbackValues};
use crate::src::codegen::tnode::{
    TNode_0ae0, TNode_BoolT, TNode_BytecodeArray, TNode_Context, TNode_Float64T, TNode_HeapNumber, TNode_HeapObject,
    TNode_Int32T, TNode_IntPtrT, TNode_IntegralT, TNode_MaybeObject, TNode_Number, TNode_Object, TNode_Smi,
    TNode_UintPtrT, TNode_Word32T, TNode_WordT,
};
use crate::src::common::globals::{
    AddStringConstantAndInternalizeVariant, BinaryOperationFeedback, add_string_constant_and_internalize_variant,
    branch_hint, goto_hint, kAdd_StringConstant_Internalize_CacheSlotOffset,
};
use crate::src::common::message_template::message_template;
use crate::src::common::operation::{Operation, operation};
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerLabel, CodeAssemblerState, CodeAssemblerVariable,
    CodeAssembler_MessageWithSourceLocation, TypedCodeAssemblerVariable_Object,
};
use crate::src::copies::lib::__optional::optional::optional_TNode_Object;
use crate::src::execution::protectors::Protectors;
use crate::src::objects::feedback_vector::{UpdateFeedbackMode, update_feedback_mode};
use crate::src::objects::property_cell::PropertyCell;
use crate::src::runtime::runtime::{Runtime, Runtime_FunctionId};
use rt::offset_of;

#[inline]
pub unsafe fn IsBigInt64OpSupported(assembler: *mut BinaryOpAssembler, op: Operation) -> bool {
    CodeAssembler::Is64(&raw const (*assembler).base.base_CodeAssembler)
        && op != operation::kExponentiate
        && op != operation::kShiftLeft
        && op != operation::kShiftRight
        && op != operation::kShiftRightLogical
}

impl BinaryOpAssembler {
    pub unsafe fn Generate_AddWithFeedback(
        this: *mut Self,
        context: *const __Cr_function_fn_baa93,
        lhs: TNode_Object,
        rhs: TNode_Object,
        feedback_updater: *const __Cr_function_fn_964f8,
        rhs_known_smi: bool,
    ) -> TNode_Object {
        // Shared entry for floating point addition.
        rt::local!(do_fadd, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(do_fadd, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _do_fadd = rt::guard(do_fadd);
        rt::local!(if_lhsisnotnumber, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_lhsisnotnumber,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_lhsisnotnumber = rt::guard(if_lhsisnotnumber);
        rt::local!(check_rhsisoddball, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            check_rhsisoddball,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _check_rhsisoddball = rt::guard(check_rhsisoddball);
        rt::local!(call_with_oddball_feedback, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            call_with_oddball_feedback,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _call_with_oddball_feedback = rt::guard(call_with_oddball_feedback);
        rt::local!(call_with_any_feedback, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            call_with_any_feedback,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _call_with_any_feedback = rt::guard(call_with_any_feedback);
        rt::local!(call_add_stub, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            call_add_stub,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _call_add_stub = rt::guard(call_add_stub);
        rt::local!(end, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(end, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _end = rt::guard(end);
        rt::local!(bigint, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(bigint, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _bigint = rt::guard(bigint);
        rt::local!(bigint64, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(bigint64, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _bigint64 = rt::guard(bigint64);
        rt::local!(var_fadd_lhs, TypedCodeAssemblerVariable_Float64T);
        TypedCodeAssemblerVariable_Float64T::ctor(var_fadd_lhs, &raw mut (*this).base.base_CodeAssembler);
        let _var_fadd_lhs = rt::guard(var_fadd_lhs);
        rt::local!(var_fadd_rhs, TypedCodeAssemblerVariable_Float64T);
        TypedCodeAssemblerVariable_Float64T::ctor(var_fadd_rhs, &raw mut (*this).base.base_CodeAssembler);
        let _var_fadd_rhs = rt::guard(var_fadd_rhs);
        rt::local!(var_type_feedback, TypedCodeAssemblerVariable_Smi);
        TypedCodeAssemblerVariable_Smi::ctor(var_type_feedback, &raw mut (*this).base.base_CodeAssembler);
        let _var_type_feedback = rt::guard(var_type_feedback);
        rt::local!(var_result, TypedCodeAssemblerVariable_Object);
        TypedCodeAssemblerVariable_Object::ctor(var_result, &raw mut (*this).base.base_CodeAssembler);
        let _var_result = rt::guard(var_result);
        // Check if the {lhs} is a Smi or a HeapObject.
        rt::local!(if_lhsissmi, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_lhsissmi,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_lhsissmi = rt::guard(if_lhsissmi);
        // If rhs is known to be an Smi we want to fast path Smi operation. This is
        // for AddSmi operation. For the normal Add operation, we want to fast path
        // both Smi and Number operations, so this path should not be marked as
        // Deferred.
        rt::local!(if_lhsisnotsmi, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_lhsisnotsmi,
            &raw mut (*this).base.base_CodeAssembler,
            if rhs_known_smi { CodeAssemblerLabel::kDeferred } else { CodeAssemblerLabel::kNonDeferred },
        );
        let _if_lhsisnotsmi = rt::guard(if_lhsisnotsmi);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsNotSmi(
                this as *mut CodeStubAssembler,
                TNode_MaybeObject::new_Object(lhs),
            )),
            if_lhsisnotsmi,
            if_lhsissmi,
            branch_hint::kNone,
        );
        let IsAdditiveSafeIntegerFeedback = BinaryOpAssembler_Generate_AddWithFeedback_Lambda { this_: this };
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_lhsissmi);
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"lhs is Smi".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_11de4.p() }),
            ),
        );
        let lhs_smi = CodeAssembler_CheckedNode_Object_1::to_TNode_Smi_Smi(&mut CodeAssembler::Cast_Object(
            &raw mut (*this).base.base_CodeAssembler,
            lhs,
            rt::EMPTY.as_ptr(),
        ));
        if !rhs_known_smi {
            // Check if the {rhs} is also a Smi.
            rt::local!(if_rhsissmi, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_rhsissmi,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_rhsissmi = rt::guard(if_rhsissmi);
            rt::local!(if_rhsisnotsmi, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_rhsisnotsmi,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_rhsisnotsmi = rt::guard(if_rhsisnotsmi);
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                    this as *mut CodeStubAssembler,
                    TNode_MaybeObject::new_Object(rhs),
                )),
                if_rhsissmi,
                if_rhsisnotsmi,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_rhsisnotsmi);
            // Check if the {rhs} is a HeapNumber.
            let rhs_heap_object = CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(
                &mut CodeAssembler::Cast_Object(&raw mut (*this).base.base_CodeAssembler, rhs, rt::EMPTY.as_ptr()),
            );
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(TorqueGeneratedExportedMacrosAssembler::IsHeapNumber(
                    &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                    rhs_heap_object,
                )),
                check_rhsisoddball,
                goto_hint::kNone,
            );
            TypedCodeAssemblerVariable_Float64T::op_assign(
                var_fadd_lhs,
                CodeStubAssembler::SmiToFloat64(this as *mut CodeStubAssembler, lhs_smi),
            );
            TypedCodeAssemblerVariable_Float64T::op_assign(
                var_fadd_rhs,
                CodeStubAssembler::LoadHeapNumberValue(this as *mut CodeStubAssembler, rhs_heap_object),
            );
            TypedCodeAssemblerVariable_Smi::op_assign(
                var_type_feedback,
                CodeStubAssembler::SelectSmiConstant(
                    this as *mut CodeStubAssembler,
                    BinaryOpAssembler_Generate_AddWithFeedback_Lambda::call(
                        &raw const IsAdditiveSafeIntegerFeedback,
                        TypedCodeAssemblerVariable_Float64T::value(var_fadd_rhs),
                    ),
                    BinaryOperationFeedback::kAdditiveSafeInteger as i32,
                    BinaryOperationFeedback::kNumber as i32,
                ),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, do_fadd);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_rhsissmi);
        }
        {
            CodeAssembler::Comment(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler_MessageWithSourceLocation::new(
                    c"perform smi operation".as_ptr(),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_bb65b.p() }),
                ),
            );
            // If rhs is known to be an Smi we want to fast path Smi operation. This
            // is for AddSmi operation. For the normal Add operation, we want to fast
            // path both Smi and Number operations, so this path should not be marked
            // as Deferred.
            let rhs_smi = CodeAssembler_CheckedNode_Object_1::to_TNode_Smi_Smi(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base_CodeAssembler,
                rhs,
                rt::EMPTY.as_ptr(),
            ));
            rt::local!(if_overflow, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_overflow,
                &raw mut (*this).base.base_CodeAssembler,
                if rhs_known_smi { CodeAssemblerLabel::kDeferred } else { CodeAssemblerLabel::kNonDeferred },
            );
            let _if_overflow = rt::guard(if_overflow);
            let smi_result =
                CodeStubAssembler::TrySmiAdd(this as *mut CodeStubAssembler, lhs_smi, rhs_smi, if_overflow);
            // Not overflowed.
            TypedCodeAssemblerVariable_Smi::op_assign(
                var_type_feedback,
                CodeAssembler::compiler_SmiConstant_Type_Type_667_1740d(
                    &raw mut (*this).base.base_CodeAssembler,
                    BinaryOperationFeedback::kSignedSmall,
                ),
            );
            __Cr_function_fn_964f8::call(feedback_updater, TypedCodeAssemblerVariable_Smi::value(var_type_feedback));
            TypedCodeAssemblerVariable_Object::op_assign(var_result, TNode_Object::new_Smi(smi_result));
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, end);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_overflow);
            TypedCodeAssemblerVariable_Float64T::op_assign(
                var_fadd_lhs,
                CodeStubAssembler::SmiToFloat64(this as *mut CodeStubAssembler, lhs_smi),
            );
            TypedCodeAssemblerVariable_Float64T::op_assign(
                var_fadd_rhs,
                CodeStubAssembler::SmiToFloat64(this as *mut CodeStubAssembler, rhs_smi),
            );
            TypedCodeAssemblerVariable_Smi::op_assign(
                var_type_feedback,
                CodeStubAssembler::SelectSmiConstant(
                    this as *mut CodeStubAssembler,
                    CodeStubAssembler::IsAdditiveSafeIntegerFeedbackEnabled(this as *mut CodeStubAssembler),
                    BinaryOperationFeedback::kAdditiveSafeInteger as i32,
                    BinaryOperationFeedback::kNumber as i32,
                ),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, do_fadd);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_lhsisnotsmi);
        // Check if {lhs} is a HeapNumber.
        let lhs_heap_object = CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(
            &mut CodeAssembler::Cast_Object(&raw mut (*this).base.base_CodeAssembler, lhs, rt::EMPTY.as_ptr()),
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(TorqueGeneratedExportedMacrosAssembler::IsHeapNumber(
                &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                lhs_heap_object,
            )),
            if_lhsisnotnumber,
            goto_hint::kNone,
        );
        if !rhs_known_smi {
            // Check if the {rhs} is Smi.
            rt::local!(if_rhsissmi, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_rhsissmi,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_rhsissmi_2 = rt::guard(if_rhsissmi);
            rt::local!(if_rhsisnotsmi, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_rhsisnotsmi,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_rhsisnotsmi_2 = rt::guard(if_rhsisnotsmi);
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                    this as *mut CodeStubAssembler,
                    TNode_MaybeObject::new_Object(rhs),
                )),
                if_rhsissmi,
                if_rhsisnotsmi,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_rhsisnotsmi);
            // Check if the {rhs} is a HeapNumber.
            let rhs_heap_object = CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(
                &mut CodeAssembler::Cast_Object(&raw mut (*this).base.base_CodeAssembler, rhs, rt::EMPTY.as_ptr()),
            );
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(TorqueGeneratedExportedMacrosAssembler::IsHeapNumber(
                    &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                    rhs_heap_object,
                )),
                check_rhsisoddball,
                goto_hint::kNone,
            );
            TypedCodeAssemblerVariable_Float64T::op_assign(
                var_fadd_lhs,
                CodeStubAssembler::LoadHeapNumberValue(this as *mut CodeStubAssembler, lhs_heap_object),
            );
            TypedCodeAssemblerVariable_Float64T::op_assign(
                var_fadd_rhs,
                CodeStubAssembler::LoadHeapNumberValue(this as *mut CodeStubAssembler, rhs_heap_object),
            );
            TypedCodeAssemblerVariable_Smi::op_assign(
                var_type_feedback,
                CodeAssembler::compiler_SmiConstant_Type_Type_667_1740d(
                    &raw mut (*this).base.base_CodeAssembler,
                    BinaryOperationFeedback::kNumber,
                ),
            );
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(BinaryOpAssembler_Generate_AddWithFeedback_Lambda::call(
                    &raw const IsAdditiveSafeIntegerFeedback,
                    TypedCodeAssemblerVariable_Float64T::value(var_fadd_lhs),
                )),
                do_fadd,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(BinaryOpAssembler_Generate_AddWithFeedback_Lambda::call(
                    &raw const IsAdditiveSafeIntegerFeedback,
                    TypedCodeAssemblerVariable_Float64T::value(var_fadd_rhs),
                )),
                do_fadd,
                goto_hint::kNone,
            );
            TypedCodeAssemblerVariable_Smi::op_assign(
                var_type_feedback,
                CodeAssembler::compiler_SmiConstant_Type_Type_667_1740d(
                    &raw mut (*this).base.base_CodeAssembler,
                    BinaryOperationFeedback::kAdditiveSafeInteger,
                ),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, do_fadd);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_rhsissmi);
        }
        TypedCodeAssemblerVariable_Float64T::op_assign(
            var_fadd_lhs,
            CodeStubAssembler::LoadHeapNumberValue(this as *mut CodeStubAssembler, lhs_heap_object),
        );
        TypedCodeAssemblerVariable_Float64T::op_assign(
            var_fadd_rhs,
            CodeStubAssembler::SmiToFloat64(
                this as *mut CodeStubAssembler,
                CodeAssembler_CheckedNode_Object_1::to_TNode_Smi_Smi(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    rhs,
                    rt::EMPTY.as_ptr(),
                )),
            ),
        );
        TypedCodeAssemblerVariable_Smi::op_assign(
            var_type_feedback,
            CodeStubAssembler::SelectSmiConstant(
                this as *mut CodeStubAssembler,
                BinaryOpAssembler_Generate_AddWithFeedback_Lambda::call(
                    &raw const IsAdditiveSafeIntegerFeedback,
                    TypedCodeAssemblerVariable_Float64T::value(var_fadd_lhs),
                ),
                BinaryOperationFeedback::kAdditiveSafeInteger as i32,
                BinaryOperationFeedback::kNumber as i32,
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, do_fadd);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, do_fadd);
        {
            let value = CodeAssembler::Float64Add(
                &raw mut (*this).base.base_CodeAssembler,
                TypedCodeAssemblerVariable_Float64T::value(var_fadd_lhs),
                TypedCodeAssemblerVariable_Float64T::value(var_fadd_rhs),
            );
            let result = CodeStubAssembler::AllocateHeapNumberWithValue(this as *mut CodeStubAssembler, value);
            TypedCodeAssemblerVariable_Object::op_assign(var_result, TNode_Object::new_HeapNumber(result));
            rt::local!(AdditiveSafeInteger_overflow_check_done, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                AdditiveSafeInteger_overflow_check_done,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _AdditiveSafeInteger_overflow_check_done = rt::guard(AdditiveSafeInteger_overflow_check_done);
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsAdditiveSafeIntegerFeedbackEnabled(
                    this as *mut CodeStubAssembler,
                )),
                AdditiveSafeInteger_overflow_check_done,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::SmiEqual(
                    this as *mut CodeStubAssembler,
                    TypedCodeAssemblerVariable_Smi::value(var_type_feedback),
                    CodeAssembler::compiler_SmiConstant_Type_Type_667_1740d(
                        &raw mut (*this).base.base_CodeAssembler,
                        BinaryOperationFeedback::kAdditiveSafeInteger,
                    ),
                )),
                AdditiveSafeInteger_overflow_check_done,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(BinaryOpAssembler_Generate_AddWithFeedback_Lambda::call(
                    &raw const IsAdditiveSafeIntegerFeedback,
                    value,
                )),
                AdditiveSafeInteger_overflow_check_done,
                goto_hint::kNone,
            );
            TypedCodeAssemblerVariable_Smi::op_assign(
                var_type_feedback,
                CodeAssembler::compiler_SmiConstant_Type_Type_667_1740d(
                    &raw mut (*this).base.base_CodeAssembler,
                    BinaryOperationFeedback::kNumber,
                ),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, AdditiveSafeInteger_overflow_check_done);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, AdditiveSafeInteger_overflow_check_done);
            __Cr_function_fn_964f8::call(feedback_updater, TypedCodeAssemblerVariable_Smi::value(var_type_feedback));
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, end);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_lhsisnotnumber);
        {
            // No checks on rhs are done yet. We just know lhs is not a number or Smi.
            rt::local!(if_lhsisoddball, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_lhsisoddball,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_lhsisoddball = rt::guard(if_lhsisoddball);
            rt::local!(if_lhsisnotoddball, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_lhsisnotoddball,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_lhsisnotoddball = rt::guard(if_lhsisnotoddball);
            let lhs_instance_type = CodeStubAssembler::LoadInstanceType(
                this as *mut CodeStubAssembler,
                CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    lhs,
                    rt::EMPTY.as_ptr(),
                )),
            );
            let lhs_is_oddball = CodeStubAssembler::InstanceTypeEqual(
                this as *mut CodeStubAssembler,
                TNode_Int32T::new_Uint16T(lhs_instance_type),
                instance_types::ODDBALL_TYPE as i32,
            );
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(lhs_is_oddball),
                if_lhsisoddball,
                if_lhsisnotoddball,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_lhsisoddball);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                    this as *mut CodeStubAssembler,
                    TNode_MaybeObject::new_Object(rhs),
                )),
                call_with_oddball_feedback,
                goto_hint::kNone,
            );
            // Check if {rhs} is a HeapNumber.
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(TorqueGeneratedExportedMacrosAssembler::IsHeapNumber(
                    &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                    CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(
                        &mut CodeAssembler::Cast_Object(
                            &raw mut (*this).base.base_CodeAssembler,
                            rhs,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                )),
                call_with_oddball_feedback,
                check_rhsisoddball,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_lhsisnotoddball);
            {
                // Check if the {rhs} is a smi, and exit the string and bigint check early
                // if it is.
                CodeAssembler::GotoIf(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                        this as *mut CodeStubAssembler,
                        TNode_MaybeObject::new_Object(rhs),
                    )),
                    call_with_any_feedback,
                    goto_hint::kNone,
                );
                let rhs_heap_object = CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(
                    &mut CodeAssembler::Cast_Object(&raw mut (*this).base.base_CodeAssembler, rhs, rt::EMPTY.as_ptr()),
                );
                rt::local!(lhs_is_string, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    lhs_is_string,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _lhs_is_string = rt::guard(lhs_is_string);
                rt::local!(lhs_is_bigint, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    lhs_is_bigint,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _lhs_is_bigint = rt::guard(lhs_is_bigint);
                CodeAssembler::GotoIf(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeStubAssembler::IsStringInstanceType(
                        this as *mut CodeStubAssembler,
                        TNode_Int32T::new_Uint16T(lhs_instance_type),
                    )),
                    lhs_is_string,
                    goto_hint::kNone,
                );
                CodeAssembler::GotoIf(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeStubAssembler::IsBigIntInstanceType(
                        this as *mut CodeStubAssembler,
                        TNode_Int32T::new_Uint16T(lhs_instance_type),
                    )),
                    lhs_is_bigint,
                    goto_hint::kNone,
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, call_with_any_feedback);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, lhs_is_bigint);
                CodeAssembler::GotoIfNot(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeStubAssembler::IsBigInt(
                        this as *mut CodeStubAssembler,
                        rhs_heap_object,
                    )),
                    call_with_any_feedback,
                    goto_hint::kNone,
                );
                if CodeAssembler::Is64(&raw const (*this).base.base_CodeAssembler) {
                    CodeStubAssembler::GotoIfLargeBigInt(
                        this as *mut CodeStubAssembler,
                        CodeAssembler_CheckedNode_Object_1::to_TNode_BigInt_BigInt(&mut CodeAssembler::Cast_Object(
                            &raw mut (*this).base.base_CodeAssembler,
                            lhs,
                            rt::EMPTY.as_ptr(),
                        )),
                        bigint,
                    );
                    CodeStubAssembler::GotoIfLargeBigInt(
                        this as *mut CodeStubAssembler,
                        CodeAssembler_CheckedNode_Object_1::to_TNode_BigInt_BigInt(&mut CodeAssembler::Cast_Object(
                            &raw mut (*this).base.base_CodeAssembler,
                            rhs,
                            rt::EMPTY.as_ptr(),
                        )),
                        bigint,
                    );
                    CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, bigint64);
                } else {
                    CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, bigint);
                }
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, lhs_is_string);
                {
                    rt::local!(lhs_is_string_rhs_is_not_string, CodeAssemblerLabel);
                    CodeAssemblerLabel::ctor(
                        lhs_is_string_rhs_is_not_string,
                        &raw mut (*this).base.base_CodeAssembler,
                        CodeAssemblerLabel::kNonDeferred,
                    );
                    let _lhs_is_string_rhs_is_not_string = rt::guard(lhs_is_string_rhs_is_not_string);
                    let rhs_instance_type =
                        CodeStubAssembler::LoadInstanceType(this as *mut CodeStubAssembler, rhs_heap_object);
                    // Fast path where both {lhs} and {rhs} are strings. Since {lhs} is a
                    // string we no longer need an Oddball check.
                    CodeAssembler::GotoIfNot(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode_IntegralT::new_BoolT(CodeStubAssembler::IsStringInstanceType(
                            this as *mut CodeStubAssembler,
                            TNode_Int32T::new_Uint16T(rhs_instance_type),
                        )),
                        lhs_is_string_rhs_is_not_string,
                        goto_hint::kNone,
                    );
                    TypedCodeAssemblerVariable_Smi::op_assign(
                        var_type_feedback,
                        CodeAssembler::compiler_SmiConstant_Type_Type_667_1740d(
                            &raw mut (*this).base.base_CodeAssembler,
                            BinaryOperationFeedback::kString,
                        ),
                    );
                    __Cr_function_fn_964f8::call(
                        feedback_updater,
                        TypedCodeAssemblerVariable_Smi::value(var_type_feedback),
                    );
                    TypedCodeAssemblerVariable_Object::op_assign(
                        var_result,
                        CodeAssembler::CallBuiltin_Object_TNode_Object_TNode_Object(
                            &raw mut (*this).base.base_CodeAssembler,
                            builtin::StringAdd_NoMapCheck,
                            TNode_Object::new_Context(__Cr_function_fn_baa93::call(context)),
                            lhs,
                            rhs,
                        ),
                    );
                    CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, end);
                    CodeStubAssembler::Bind(this as *mut CodeStubAssembler, lhs_is_string_rhs_is_not_string);
                    CodeAssembler::GotoIfNot(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode_IntegralT::new_Word32T(CodeStubAssembler::IsStringWrapper(
                            this as *mut CodeStubAssembler,
                            rhs_heap_object,
                        )),
                        call_with_any_feedback,
                        goto_hint::kNone,
                    );
                    let to_primitive_protector =
                        CodeStubAssembler::StringWrapperToPrimitiveProtectorConstant(this as *mut CodeStubAssembler);
                    CodeAssembler::GotoIf(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                            this as *mut CodeStubAssembler,
                            TNode_0ae0::new_Object(CodeStubAssembler::LoadObjectField(
                                this as *mut CodeStubAssembler,
                                TNode_HeapObject::new_PropertyCell(to_primitive_protector),
                                offset_of!(PropertyCell, value_) as i32,
                            )),
                            TNode_0ae0::new_Smi(CodeAssembler::SmiConstant(
                                &raw mut (*this).base.base_CodeAssembler,
                                Protectors::kProtectorInvalid,
                            )),
                            SourceLocation::Current(source_location {
                                __ptr_: __Cr_source_location___impl_value_66598.p(),
                            }),
                        )),
                        call_with_any_feedback,
                        goto_hint::kNone,
                    );
                    TypedCodeAssemblerVariable_Smi::op_assign(
                        var_type_feedback,
                        CodeAssembler::compiler_SmiConstant_Type_Type_667_1740d(
                            &raw mut (*this).base.base_CodeAssembler,
                            BinaryOperationFeedback::kStringOrStringWrapper,
                        ),
                    );
                    __Cr_function_fn_964f8::call(
                        feedback_updater,
                        TypedCodeAssemblerVariable_Smi::value(var_type_feedback),
                    );
                    let rhs_string =
                        CodeAssembler_CheckedNode_Object_1::to_TNode_String__String_(&mut CodeAssembler::Cast_Object(
                            &raw mut (*this).base.base_CodeAssembler,
                            CodeStubAssembler::LoadJSPrimitiveWrapperValue(
                                this as *mut CodeStubAssembler,
                                CodeAssembler_CheckedNode_HeapObject_1::to_TNode_JSPrimitiveWrapper_JSPrimitiveWrapper(
                                    &mut CodeAssembler::Cast_HeapObject(
                                        &raw mut (*this).base.base_CodeAssembler,
                                        rhs_heap_object,
                                        rt::EMPTY.as_ptr(),
                                    ),
                                ),
                            ),
                            rt::EMPTY.as_ptr(),
                        ));
                    TypedCodeAssemblerVariable_Object::op_assign(
                        var_result,
                        CodeAssembler::CallBuiltin_Object_830d(
                            &raw mut (*this).base.base_CodeAssembler,
                            builtin::StringAdd_NoMapCheck,
                            TNode_Object::new_Context(__Cr_function_fn_baa93::call(context)),
                            lhs,
                            rhs_string,
                        ),
                    );
                    CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, end);
                }
            }
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, check_rhsisoddball);
        // Check if rhs is an oddball. At this point we know lhs is either a
        // Smi or number or oddball and rhs is not a number or Smi.
        let rhs_instance_type = CodeStubAssembler::LoadInstanceType(
            this as *mut CodeStubAssembler,
            CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base_CodeAssembler,
                rhs,
                rt::EMPTY.as_ptr(),
            )),
        );
        let rhs_is_oddball = CodeStubAssembler::InstanceTypeEqual(
            this as *mut CodeStubAssembler,
            TNode_Int32T::new_Uint16T(rhs_instance_type),
            instance_types::ODDBALL_TYPE as i32,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(rhs_is_oddball),
            call_with_oddball_feedback,
            goto_hint::kNone,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, call_with_any_feedback);
        if CodeAssembler::Is64(&raw const (*this).base.base_CodeAssembler) {
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, bigint64);
            {
                // Both {lhs} and {rhs} are of BigInt type and can fit in 64-bit
                // registers.
                rt::local!(if_overflow, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    if_overflow,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _if_overflow_2 = rt::guard(if_overflow);
                rt::local!(lhs_raw, TypedCodeAssemblerVariable_UintPtrT);
                TypedCodeAssemblerVariable_UintPtrT::ctor(lhs_raw, &raw mut (*this).base.base_CodeAssembler);
                let _lhs_raw = rt::guard(lhs_raw);
                rt::local!(rhs_raw, TypedCodeAssemblerVariable_UintPtrT);
                TypedCodeAssemblerVariable_UintPtrT::ctor(rhs_raw, &raw mut (*this).base.base_CodeAssembler);
                let _rhs_raw = rt::guard(rhs_raw);
                CodeStubAssembler::BigIntToRawBytes_TypedCodeAssemblerVariable_UintPtrT_ptr(
                    this as *mut CodeStubAssembler,
                    CodeAssembler_CheckedNode_Object_1::to_TNode_BigInt_BigInt(&mut CodeAssembler::Cast_Object(
                        &raw mut (*this).base.base_CodeAssembler,
                        lhs,
                        rt::EMPTY.as_ptr(),
                    )),
                    lhs_raw,
                    lhs_raw,
                );
                CodeStubAssembler::BigIntToRawBytes_TypedCodeAssemblerVariable_UintPtrT_ptr(
                    this as *mut CodeStubAssembler,
                    CodeAssembler_CheckedNode_Object_1::to_TNode_BigInt_BigInt(&mut CodeAssembler::Cast_Object(
                        &raw mut (*this).base.base_CodeAssembler,
                        rhs,
                        rt::EMPTY.as_ptr(),
                    )),
                    rhs_raw,
                    rhs_raw,
                );
                TypedCodeAssemblerVariable_Object::op_assign(
                    var_result,
                    TNode_Object::new_BigInt(CodeStubAssembler::BigIntFromInt64(
                        this as *mut CodeStubAssembler,
                        CodeStubAssembler::TryIntPtrAdd(
                            this as *mut CodeStubAssembler,
                            CodeAssembler::UncheckedCast_IntPtrT_UintPtrT(
                                &raw mut (*this).base.base_CodeAssembler,
                                TypedCodeAssemblerVariable_UintPtrT::value(lhs_raw),
                            ),
                            CodeAssembler::UncheckedCast_IntPtrT_UintPtrT(
                                &raw mut (*this).base.base_CodeAssembler,
                                TypedCodeAssemblerVariable_UintPtrT::value(rhs_raw),
                            ),
                            if_overflow,
                        ),
                    )),
                );
                TypedCodeAssemblerVariable_Smi::op_assign(
                    var_type_feedback,
                    CodeAssembler::compiler_SmiConstant_Type_Type_667_1740d(
                        &raw mut (*this).base.base_CodeAssembler,
                        BinaryOperationFeedback::kBigInt64,
                    ),
                );
                __Cr_function_fn_964f8::call(
                    feedback_updater,
                    TypedCodeAssemblerVariable_Smi::value(var_type_feedback),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, end);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_overflow);
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, bigint);
            }
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, bigint);
        {
            // Both {lhs} and {rhs} are of BigInt type.
            rt::local!(bigint_too_big, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                bigint_too_big,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _bigint_too_big = rt::guard(bigint_too_big);
            TypedCodeAssemblerVariable_Object::op_assign(
                var_result,
                CodeAssembler::CallBuiltin_Object_TNode_Object_TNode_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    builtin::BigIntAddNoThrow,
                    TNode_Object::new_Context(__Cr_function_fn_baa93::call(context)),
                    lhs,
                    rhs,
                ),
            );
            // Check for sentinel that signals BigIntTooBig exception.
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                    this as *mut CodeStubAssembler,
                    TNode_MaybeObject::new_Object(TypedCodeAssemblerVariable_Object::value(var_result)),
                )),
                bigint_too_big,
                goto_hint::kNone,
            );
            TypedCodeAssemblerVariable_Smi::op_assign(
                var_type_feedback,
                CodeAssembler::compiler_SmiConstant_Type_Type_667_1740d(
                    &raw mut (*this).base.base_CodeAssembler,
                    BinaryOperationFeedback::kBigInt,
                ),
            );
            __Cr_function_fn_964f8::call(feedback_updater, TypedCodeAssemblerVariable_Smi::value(var_type_feedback));
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, end);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, bigint_too_big);
            // Update feedback to prevent deopt loop.
            __Cr_function_fn_964f8::call(
                feedback_updater,
                CodeAssembler::compiler_SmiConstant_Type_Type_667_1740d(
                    &raw mut (*this).base.base_CodeAssembler,
                    BinaryOperationFeedback::kAny,
                ),
            );
            CodeStubAssembler::ThrowRangeError(
                this as *mut CodeStubAssembler,
                __Cr_function_fn_baa93::call(context),
                message_template::kBigIntTooBig,
                optional_TNode_Object::new_nullopt_t(nullopt),
                optional_TNode_Object::new_nullopt_t(nullopt),
                optional_TNode_Object::new_nullopt_t(nullopt),
            );
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, call_with_oddball_feedback);
        TypedCodeAssemblerVariable_Smi::op_assign(
            var_type_feedback,
            CodeAssembler::compiler_SmiConstant_Type_Type_667_1740d(
                &raw mut (*this).base.base_CodeAssembler,
                BinaryOperationFeedback::kNumberOrOddball,
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, call_add_stub);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, call_with_any_feedback);
        TypedCodeAssemblerVariable_Smi::op_assign(
            var_type_feedback,
            CodeAssembler::compiler_SmiConstant_Type_Type_667_1740d(
                &raw mut (*this).base.base_CodeAssembler,
                BinaryOperationFeedback::kAny,
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, call_add_stub);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, call_add_stub);
        __Cr_function_fn_964f8::call(feedback_updater, TypedCodeAssemblerVariable_Smi::value(var_type_feedback));
        TypedCodeAssemblerVariable_Object::op_assign(
            var_result,
            CodeAssembler::CallBuiltin_Object_TNode_Object_TNode_Object(
                &raw mut (*this).base.base_CodeAssembler,
                builtin::Add,
                TNode_Object::new_Context(__Cr_function_fn_baa93::call(context)),
                lhs,
                rhs,
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, end);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, end);
        TypedCodeAssemblerVariable_Object::value(var_result)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryOpAssembler_Generate_AddWithFeedback_Lambda {
    pub this_: *mut BinaryOpAssembler,
}

impl BinaryOpAssembler_Generate_AddWithFeedback_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, mut value: TNode_Float64T) -> TNode_BoolT {
        rt::temp!(t_1, __Cr_function_fn_a44ef);
        rt::temp!(t_2, __Cr_function_fn_a44ef);
        CodeStubAssembler::Select_BoolT(
            (*this).this_ as *mut CodeStubAssembler,
            CodeStubAssembler::IsAdditiveSafeIntegerFeedbackEnabled((*this).this_ as *mut CodeStubAssembler),
            {
                __Cr_function_fn_a44ef::__Cr_ctor_Lambda_void_Lambda_647_b8db4(
                    t_1.p(),
                    BinaryOpAssembler_Generate_AddWithFeedback_Lambda_call_Lambda_54 {
                        this_: (*this).this_,
                        value: &raw mut value,
                    },
                );
                t_1.live()
            },
            {
                __Cr_function_fn_a44ef::__Cr_ctor_Lambda_void_Lambda_647_a971d(
                    t_2.p(),
                    BinaryOpAssembler_Generate_AddWithFeedback_Lambda_call_Lambda_55 { this_: (*this).this_ },
                );
                t_2.live()
            },
            branch_hint::kNone,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryOpAssembler_Generate_AddWithFeedback_Lambda_call_Lambda_54 {
    pub this_: *mut BinaryOpAssembler,
    pub value: *mut TNode_Float64T,
}

impl BinaryOpAssembler_Generate_AddWithFeedback_Lambda_call_Lambda_54 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_BoolT {
        CodeStubAssembler::IsAdditiveSafeInteger((*this).this_ as *mut CodeStubAssembler, *(*this).value)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryOpAssembler_Generate_AddWithFeedback_Lambda_call_Lambda_55 {
    pub this_: *mut BinaryOpAssembler,
}

impl BinaryOpAssembler_Generate_AddWithFeedback_Lambda_call_Lambda_55 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_BoolT {
        CodeAssembler::BoolConstant(&raw mut (*(*this).this_).base.base_CodeAssembler, false)
    }
}

impl BinaryOpAssembler {
    pub unsafe fn Generate_AddLhsIsStringConstantInternalizeWithFeedback(
        this: *mut Self,
        context: *const __Cr_function_fn_baa93,
        lhs: TNode_Object,
        rhs: TNode_Object,
        slot_id: TNode_UintPtrT,
        maybe_feedback_vector: *const __Cr_function_fn_73995,
        update_feedback_mode: UpdateFeedbackMode,
        rhs_known_smi: bool,
    ) -> TNode_Object {
        Self::Generate_AddStringConstantInternalizeWithFeedback(
            this,
            context,
            lhs,
            rhs,
            slot_id,
            maybe_feedback_vector,
            update_feedback_mode,
            rhs_known_smi,
            add_string_constant_and_internalize_variant::kLhsIsStringConstant,
        )
    }

    pub unsafe fn Generate_AddRhsIsStringConstantInternalizeWithFeedback(
        this: *mut Self,
        context: *const __Cr_function_fn_baa93,
        lhs: TNode_Object,
        rhs: TNode_Object,
        slot_id: TNode_UintPtrT,
        maybe_feedback_vector: *const __Cr_function_fn_73995,
        update_feedback_mode: UpdateFeedbackMode,
        rhs_known_smi: bool,
    ) -> TNode_Object {
        Self::Generate_AddStringConstantInternalizeWithFeedback(
            this,
            context,
            lhs,
            rhs,
            slot_id,
            maybe_feedback_vector,
            update_feedback_mode,
            rhs_known_smi,
            add_string_constant_and_internalize_variant::kRhsIsStringConstant,
        )
    }

    pub unsafe fn Generate_AddStringConstantInternalizeWithFeedback(
        this: *mut Self,
        context: *const __Cr_function_fn_baa93,
        mut lhs: TNode_Object,
        mut rhs: TNode_Object,
        slot_id: TNode_UintPtrT,
        maybe_feedback_vector: *const __Cr_function_fn_73995,
        update_feedback_mode: UpdateFeedbackMode,
        rhs_known_smi: bool,
        as_variant: AddStringConstantAndInternalizeVariant,
    ) -> TNode_Object {
        rt::local!(call_with_any_feedback, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            call_with_any_feedback,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _call_with_any_feedback = rt::guard(call_with_any_feedback);
        rt::local!(call_add_stub, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            call_add_stub,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _call_add_stub = rt::guard(call_add_stub);
        rt::local!(slow, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(slow, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _slow = rt::guard(slow);
        rt::local!(end, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(end, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _end = rt::guard(end);
        rt::local!(var_type_feedback, TypedCodeAssemblerVariable_Smi);
        TypedCodeAssemblerVariable_Smi::ctor_TNode_Smi(
            var_type_feedback,
            CodeAssembler::compiler_SmiConstant_Type_Type_667_1740d(
                &raw mut (*this).base.base_CodeAssembler,
                BinaryOperationFeedback::kAny,
            ),
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_type_feedback = rt::guard(var_type_feedback);
        rt::local!(var_result, TypedCodeAssemblerVariable_Object);
        TypedCodeAssemblerVariable_Object::ctor(var_result, &raw mut (*this).base.base_CodeAssembler);
        let _var_result = rt::guard(var_result);
        let const_str_operand = *if as_variant == add_string_constant_and_internalize_variant::kLhsIsStringConstant {
            &raw mut lhs
        } else {
            &raw mut rhs
        };
        let other_operand = *if as_variant == add_string_constant_and_internalize_variant::kLhsIsStringConstant {
            &raw mut rhs
        } else {
            &raw mut lhs
        };
        // We need the cache slot for our optimization. Without it, delegate to the
        // generic Add logic.
        {
            rt::local!(next, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(next, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
            let _next = rt::guard(next);
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsUndefined(
                    this as *mut CodeStubAssembler,
                    TNode_Object::new_HeapObject(__Cr_function_fn_73995::call(maybe_feedback_vector)),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_41cb4.p() }),
                )),
                next,
                goto_hint::kNone,
            );
            // TODO(jgruber): This could be a builtin call. Add a builtin that expects
            // a possibly-undefined feedback vector.
            TypedCodeAssemblerVariable_Object::op_assign(
                var_result,
                Self::Generate_AddWithFeedback_TNode_UintPtrT(
                    this,
                    context,
                    lhs,
                    rhs,
                    slot_id,
                    maybe_feedback_vector,
                    update_feedback_mode,
                    rhs_known_smi,
                ),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, end);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, next);
        }
        let fv = CodeAssembler_CheckedNode_HeapObject_1::to_TNode_FeedbackVector_FeedbackVector(
            &mut CodeAssembler::Cast_HeapObject(
                &raw mut (*this).base.base_CodeAssembler,
                __Cr_function_fn_73995::call(maybe_feedback_vector),
                rt::EMPTY.as_ptr(),
            ),
        );
        // Ensure other_operand is internalized so we can query the cache.
        // TODO(jgruber): We could TryInternalize in CSA.
        {
            rt::local!(set_feedback_to_any_then_slow, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                set_feedback_to_any_then_slow,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _set_feedback_to_any_then_slow = rt::guard(set_feedback_to_any_then_slow);
            rt::local!(next, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(next, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
            let _next_2 = rt::guard(next);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                    this as *mut CodeStubAssembler,
                    TNode_MaybeObject::new_Object(other_operand),
                )),
                set_feedback_to_any_then_slow,
                goto_hint::kNone,
            );
            let itype = CodeStubAssembler::LoadInstanceType(
                this as *mut CodeStubAssembler,
                CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    other_operand,
                    rt::EMPTY.as_ptr(),
                )),
            );
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsStringInstanceType(
                    this as *mut CodeStubAssembler,
                    TNode_Int32T::new_Uint16T(itype),
                )),
                set_feedback_to_any_then_slow,
                goto_hint::kNone,
            );
            TypedCodeAssemblerVariable_Smi::op_assign(
                var_type_feedback,
                CodeAssembler::compiler_SmiConstant_Type_Type_667_1740d(
                    &raw mut (*this).base.base_CodeAssembler,
                    BinaryOperationFeedback::kString,
                ),
            );
            CodeStubAssembler::UpdateFeedback_TNode_HeapObject(
                this as *mut CodeStubAssembler,
                TypedCodeAssemblerVariable_Smi::value(var_type_feedback),
                __Cr_function_fn_73995::call(maybe_feedback_vector),
                slot_id,
                update_feedback_mode,
            );
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsInternalizedStringInstanceType(
                    this as *mut CodeStubAssembler,
                    TNode_Int32T::new_Uint16T(itype),
                )),
                slow,
                goto_hint::kNone,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, set_feedback_to_any_then_slow);
            TypedCodeAssemblerVariable_Smi::op_assign(
                var_type_feedback,
                CodeAssembler::compiler_SmiConstant_Type_Type_667_1740d(
                    &raw mut (*this).base.base_CodeAssembler,
                    BinaryOperationFeedback::kAny,
                ),
            );
            CodeStubAssembler::UpdateFeedback_TNode_HeapObject(
                this as *mut CodeStubAssembler,
                TypedCodeAssemblerVariable_Smi::value(var_type_feedback),
                __Cr_function_fn_73995::call(maybe_feedback_vector),
                slot_id,
                update_feedback_mode,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, slow);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, next);
        }
        let other_operand_internalized =
            CodeAssembler_CheckedNode_Object_1::to_TNode_String__String_(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base_CodeAssembler,
                other_operand,
                rt::EMPTY.as_ptr(),
            ));
        // Get or create the cache object.
        let mut cache = TNode_SimpleNameDictionary::new();
        {
            rt::local!(next, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(next, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
            let _next_3 = rt::guard(next);
            rt::local!(var_maybe_cache, TypedCodeAssemblerVariable_Object);
            TypedCodeAssemblerVariable_Object::ctor(var_maybe_cache, &raw mut (*this).base.base_CodeAssembler);
            let _var_maybe_cache = rt::guard(var_maybe_cache);
            TypedCodeAssemblerVariable_Object::op_assign(
                var_maybe_cache,
                CodeAssembler_CheckedNode_MaybeObject_1::to_TNode_Object_Object(&mut CodeAssembler::Cast_MaybeObject(
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeStubAssembler::LoadFeedbackVectorSlot_UintPtrT(
                        this as *mut CodeStubAssembler,
                        fv,
                        CodeAssembler::UintPtrAdd(
                            &raw mut (*this).base.base_CodeAssembler,
                            slot_id,
                            CodeAssembler::UintPtrConstant(
                                &raw mut (*this).base.base_CodeAssembler,
                                BinaryOpAssembler_Generate_AddStringConstantInternalizeWithFeedback_kSlotOffset
                                    as usize,
                            ),
                        ),
                        0,
                    ),
                    rt::EMPTY.as_ptr(),
                )),
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedNotEqual(
                    this as *mut CodeStubAssembler,
                    TNode_0ae0::new_Object(TypedCodeAssemblerVariable_Object::value(var_maybe_cache)),
                    TNode_0ae0::new_ReadOnly_Symbol(CodeStubAssembler::UninitializedSymbolConstant(
                        this as *mut CodeStubAssembler,
                    )),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8d703.p() }),
                )),
                next,
                goto_hint::kNone,
            );
            TypedCodeAssemblerVariable_Object::op_assign(
                var_maybe_cache,
                TNode_Object::new_SimpleNameDictionary(CodeStubAssembler::AllocateSimpleNameDictionary(
                    this as *mut CodeStubAssembler,
                    1,
                )),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, next);
            cache = CodeAssembler_CheckedNode_Object_1::to_TNode_SimpleNameDictionary_SimpleNameDictionary(
                &mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    TypedCodeAssemblerVariable_Object::value(var_maybe_cache),
                    rt::EMPTY.as_ptr(),
                ),
            );
        }
        {
            rt::local!(var_entry, TypedCodeAssemblerVariable_IntPtrT);
            TypedCodeAssemblerVariable_IntPtrT::ctor(var_entry, &raw mut (*this).base.base_CodeAssembler);
            let _var_entry = rt::guard(var_entry);
            rt::local!(index_found, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor_initializer_list_CodeAssemblerVariable_ptr(
                index_found,
                &raw mut (*this).base.base_CodeAssembler,
                initializer_list_CodeAssemblerVariable_ptr {
                    __begin_: &[var_entry as *mut CodeAssemblerVariable] as *const [*mut CodeAssemblerVariable; 1]
                        as *const *mut CodeAssemblerVariable,
                    __size_: 1,
                },
                CodeAssemblerLabel::kNonDeferred,
            );
            let _index_found = rt::guard(index_found);
            CodeStubAssembler::NameDictionaryLookup_SimpleNameDictionary(
                this as *mut CodeStubAssembler,
                cache,
                TNode_Name::new_String_(other_operand_internalized),
                index_found,
                var_entry,
                slow,
                CodeStubAssembler::kFindExisting,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, index_found);
            TypedCodeAssemblerVariable_Object::op_assign(
                var_result,
                CodeStubAssembler::LoadValueByKeyIndex_SimpleNameDictionary(
                    this as *mut CodeStubAssembler,
                    cache,
                    TypedCodeAssemblerVariable_IntPtrT::value(var_entry),
                ),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, end);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, slow);
        let target: Runtime_FunctionId =
            if as_variant == add_string_constant_and_internalize_variant::kLhsIsStringConstant {
                Runtime::kStringAdd_LhsIsStringConstant_Internalize
            } else {
                Runtime::kStringAdd_RhsIsStringConstant_Internalize
            };
        TypedCodeAssemblerVariable_Object::op_assign(
            var_result,
            CodeAssembler::CallRuntime_Object_30ba(
                &raw mut (*this).base.base_CodeAssembler,
                target,
                TNode_Object::new_Context(__Cr_function_fn_baa93::call(context)),
                lhs,
                rhs,
                __Cr_function_fn_73995::call(maybe_feedback_vector),
                CodeStubAssembler::IntPtrToTaggedIndex(
                    this as *mut CodeStubAssembler,
                    CodeAssembler::Signed(&raw mut (*this).base.base_CodeAssembler, TNode_WordT::new_UintPtrT(slot_id)),
                ),
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, end);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, end);
        TypedCodeAssemblerVariable_Object::value(var_result)
    }
}

pub const BinaryOpAssembler_Generate_AddStringConstantInternalizeWithFeedback_kSlotOffset: i32 =
    kAdd_StringConstant_Internalize_CacheSlotOffset;

impl BinaryOpAssembler {
    pub unsafe fn Generate_BinaryOperationWithFeedback(
        this: *mut Self,
        context: *const __Cr_function_fn_baa93,
        lhs: TNode_Object,
        rhs: TNode_Object,
        feedback_updater: *const __Cr_function_fn_964f8,
        smiOperation: *const __Cr_function_fn_9a605,
        floatOperation: *const __Cr_function_fn_36242,
        op: Operation,
        rhs_known_smi: bool,
    ) -> TNode_Object {
        rt::local!(do_float_operation, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            do_float_operation,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _do_float_operation = rt::guard(do_float_operation);
        rt::local!(end, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(end, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _end = rt::guard(end);
        rt::local!(call_stub, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(call_stub, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _call_stub = rt::guard(call_stub);
        rt::local!(check_rhsisoddball, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            check_rhsisoddball,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _check_rhsisoddball = rt::guard(check_rhsisoddball);
        rt::local!(call_with_any_feedback, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            call_with_any_feedback,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _call_with_any_feedback = rt::guard(call_with_any_feedback);
        rt::local!(if_lhsisnotnumber, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_lhsisnotnumber,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_lhsisnotnumber = rt::guard(if_lhsisnotnumber);
        rt::local!(if_both_bigint, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_both_bigint,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_both_bigint = rt::guard(if_both_bigint);
        rt::local!(if_both_bigint64, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_both_bigint64,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_both_bigint64 = rt::guard(if_both_bigint64);
        rt::local!(var_float_lhs, TypedCodeAssemblerVariable_Float64T);
        TypedCodeAssemblerVariable_Float64T::ctor(var_float_lhs, &raw mut (*this).base.base_CodeAssembler);
        let _var_float_lhs = rt::guard(var_float_lhs);
        rt::local!(var_float_rhs, TypedCodeAssemblerVariable_Float64T);
        TypedCodeAssemblerVariable_Float64T::ctor(var_float_rhs, &raw mut (*this).base.base_CodeAssembler);
        let _var_float_rhs = rt::guard(var_float_rhs);
        rt::local!(var_type_feedback, TypedCodeAssemblerVariable_Smi);
        TypedCodeAssemblerVariable_Smi::ctor(var_type_feedback, &raw mut (*this).base.base_CodeAssembler);
        let _var_type_feedback = rt::guard(var_type_feedback);
        rt::local!(var_result, TypedCodeAssemblerVariable_Object);
        TypedCodeAssemblerVariable_Object::ctor(var_result, &raw mut (*this).base.base_CodeAssembler);
        let _var_result = rt::guard(var_result);
        rt::local!(if_lhsissmi, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_lhsissmi,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_lhsissmi = rt::guard(if_lhsissmi);
        // If rhs is known to be an Smi (in the SubSmi, MulSmi, DivSmi, ModSmi
        // bytecode handlers) we want to fast path Smi operation. For the normal
        // operation, we want to fast path both Smi and Number operations, so this
        // path should not be marked as Deferred.
        rt::local!(if_lhsisnotsmi, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_lhsisnotsmi,
            &raw mut (*this).base.base_CodeAssembler,
            if rhs_known_smi { CodeAssemblerLabel::kDeferred } else { CodeAssemblerLabel::kNonDeferred },
        );
        let _if_lhsisnotsmi = rt::guard(if_lhsisnotsmi);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsNotSmi(
                this as *mut CodeStubAssembler,
                TNode_MaybeObject::new_Object(lhs),
            )),
            if_lhsisnotsmi,
            if_lhsissmi,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_lhsissmi);
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"lhs is Smi".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_49220.p() }),
            ),
        );
        let lhs_smi = CodeAssembler_CheckedNode_Object_1::to_TNode_Smi_Smi(&mut CodeAssembler::Cast_Object(
            &raw mut (*this).base.base_CodeAssembler,
            lhs,
            rt::EMPTY.as_ptr(),
        ));
        if !rhs_known_smi {
            // Check if the {rhs} is also a Smi.
            rt::local!(if_rhsissmi, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_rhsissmi,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_rhsissmi = rt::guard(if_rhsissmi);
            rt::local!(if_rhsisnotsmi, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_rhsisnotsmi,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_rhsisnotsmi = rt::guard(if_rhsisnotsmi);
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                    this as *mut CodeStubAssembler,
                    TNode_MaybeObject::new_Object(rhs),
                )),
                if_rhsissmi,
                if_rhsisnotsmi,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_rhsisnotsmi);
            // Check if {rhs} is a HeapNumber.
            let rhs_heap_object = CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(
                &mut CodeAssembler::Cast_Object(&raw mut (*this).base.base_CodeAssembler, rhs, rt::EMPTY.as_ptr()),
            );
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(TorqueGeneratedExportedMacrosAssembler::IsHeapNumber(
                    &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                    rhs_heap_object,
                )),
                check_rhsisoddball,
                goto_hint::kNone,
            );
            // Perform a floating point operation.
            TypedCodeAssemblerVariable_Float64T::op_assign(
                var_float_lhs,
                CodeStubAssembler::SmiToFloat64(this as *mut CodeStubAssembler, lhs_smi),
            );
            TypedCodeAssemblerVariable_Float64T::op_assign(
                var_float_rhs,
                CodeStubAssembler::LoadHeapNumberValue(this as *mut CodeStubAssembler, rhs_heap_object),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, do_float_operation);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_rhsissmi);
        }
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"perform smi operation".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_66656.p() }),
            ),
        );
        TypedCodeAssemblerVariable_Object::op_assign(
            var_result,
            __Cr_function_fn_9a605::call(
                smiOperation,
                lhs_smi,
                CodeAssembler_CheckedNode_Object_1::to_TNode_Smi_Smi(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    rhs,
                    rt::EMPTY.as_ptr(),
                )),
                var_type_feedback,
            ),
        );
        __Cr_function_fn_964f8::call(feedback_updater, TypedCodeAssemblerVariable_Smi::value(var_type_feedback));
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, end);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_lhsisnotsmi);
        CodeAssembler::Comment(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"lhs is not Smi".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_2e4c7.p() }),
            ),
        );
        // Check if the {lhs} is a HeapNumber.
        let lhs_heap_object = CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(
            &mut CodeAssembler::Cast_Object(&raw mut (*this).base.base_CodeAssembler, lhs, rt::EMPTY.as_ptr()),
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(TorqueGeneratedExportedMacrosAssembler::IsHeapNumber(
                &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                lhs_heap_object,
            )),
            if_lhsisnotnumber,
            goto_hint::kNone,
        );
        if !rhs_known_smi {
            // Check if the {rhs} is a Smi.
            rt::local!(if_rhsissmi, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_rhsissmi,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_rhsissmi_2 = rt::guard(if_rhsissmi);
            rt::local!(if_rhsisnotsmi, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_rhsisnotsmi,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_rhsisnotsmi_2 = rt::guard(if_rhsisnotsmi);
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                    this as *mut CodeStubAssembler,
                    TNode_MaybeObject::new_Object(rhs),
                )),
                if_rhsissmi,
                if_rhsisnotsmi,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_rhsisnotsmi);
            // Check if the {rhs} is a HeapNumber.
            let rhs_heap_object = CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(
                &mut CodeAssembler::Cast_Object(&raw mut (*this).base.base_CodeAssembler, rhs, rt::EMPTY.as_ptr()),
            );
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(TorqueGeneratedExportedMacrosAssembler::IsHeapNumber(
                    &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                    rhs_heap_object,
                )),
                check_rhsisoddball,
                goto_hint::kNone,
            );
            // Perform a floating point operation.
            TypedCodeAssemblerVariable_Float64T::op_assign(
                var_float_lhs,
                CodeStubAssembler::LoadHeapNumberValue(this as *mut CodeStubAssembler, lhs_heap_object),
            );
            TypedCodeAssemblerVariable_Float64T::op_assign(
                var_float_rhs,
                CodeStubAssembler::LoadHeapNumberValue(this as *mut CodeStubAssembler, rhs_heap_object),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, do_float_operation);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_rhsissmi);
        }
        // Perform floating point operation.
        TypedCodeAssemblerVariable_Float64T::op_assign(
            var_float_lhs,
            CodeStubAssembler::LoadHeapNumberValue(this as *mut CodeStubAssembler, lhs_heap_object),
        );
        TypedCodeAssemblerVariable_Float64T::op_assign(
            var_float_rhs,
            CodeStubAssembler::SmiToFloat64(
                this as *mut CodeStubAssembler,
                CodeAssembler_CheckedNode_Object_1::to_TNode_Smi_Smi(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    rhs,
                    rt::EMPTY.as_ptr(),
                )),
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, do_float_operation);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, do_float_operation);
        TypedCodeAssemblerVariable_Smi::op_assign(
            var_type_feedback,
            CodeAssembler::compiler_SmiConstant_Type_Type_667_1740d(
                &raw mut (*this).base.base_CodeAssembler,
                BinaryOperationFeedback::kNumber,
            ),
        );
        __Cr_function_fn_964f8::call(feedback_updater, TypedCodeAssemblerVariable_Smi::value(var_type_feedback));
        let lhs_value = TypedCodeAssemblerVariable_Float64T::value(var_float_lhs);
        let rhs_value = TypedCodeAssemblerVariable_Float64T::value(var_float_rhs);
        let value = __Cr_function_fn_36242::call(floatOperation, lhs_value, rhs_value);
        TypedCodeAssemblerVariable_Object::op_assign(
            var_result,
            TNode_Object::new_HeapNumber(CodeStubAssembler::AllocateHeapNumberWithValue(
                this as *mut CodeStubAssembler,
                value,
            )),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, end);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_lhsisnotnumber);
        {
            // No checks on rhs are done yet. We just know lhs is not a number or Smi.
            rt::local!(if_left_bigint, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_left_bigint,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_left_bigint = rt::guard(if_left_bigint);
            rt::local!(if_left_oddball, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_left_oddball,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_left_oddball = rt::guard(if_left_oddball);
            let lhs_instance_type = CodeStubAssembler::LoadInstanceType(
                this as *mut CodeStubAssembler,
                CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    lhs,
                    rt::EMPTY.as_ptr(),
                )),
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsBigIntInstanceType(
                    this as *mut CodeStubAssembler,
                    TNode_Int32T::new_Uint16T(lhs_instance_type),
                )),
                if_left_bigint,
                goto_hint::kNone,
            );
            let lhs_is_oddball = CodeStubAssembler::InstanceTypeEqual(
                this as *mut CodeStubAssembler,
                TNode_Int32T::new_Uint16T(lhs_instance_type),
                instance_types::ODDBALL_TYPE as i32,
            );
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(lhs_is_oddball),
                if_left_oddball,
                call_with_any_feedback,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_left_oddball);
            {
                rt::local!(if_rhsissmi, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    if_rhsissmi,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _if_rhsissmi_3 = rt::guard(if_rhsissmi);
                rt::local!(if_rhsisnotsmi, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    if_rhsisnotsmi,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _if_rhsisnotsmi_3 = rt::guard(if_rhsisnotsmi);
                CodeAssembler::Branch_TNode_IntegralT(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                        this as *mut CodeStubAssembler,
                        TNode_MaybeObject::new_Object(rhs),
                    )),
                    if_rhsissmi,
                    if_rhsisnotsmi,
                    branch_hint::kNone,
                );
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_rhsissmi);
                TypedCodeAssemblerVariable_Smi::op_assign(
                    var_type_feedback,
                    CodeAssembler::compiler_SmiConstant_Type_Type_667_1740d(
                        &raw mut (*this).base.base_CodeAssembler,
                        BinaryOperationFeedback::kNumberOrOddball,
                    ),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, call_stub);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_rhsisnotsmi);
                // Check if {rhs} is a HeapNumber.
                CodeAssembler::GotoIfNot(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(TorqueGeneratedExportedMacrosAssembler::IsHeapNumber(
                        &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                        CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(
                            &mut CodeAssembler::Cast_Object(
                                &raw mut (*this).base.base_CodeAssembler,
                                rhs,
                                rt::EMPTY.as_ptr(),
                            ),
                        ),
                    )),
                    check_rhsisoddball,
                    goto_hint::kNone,
                );
                TypedCodeAssemblerVariable_Smi::op_assign(
                    var_type_feedback,
                    CodeAssembler::compiler_SmiConstant_Type_Type_667_1740d(
                        &raw mut (*this).base.base_CodeAssembler,
                        BinaryOperationFeedback::kNumberOrOddball,
                    ),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, call_stub);
            }
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_left_bigint);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                    this as *mut CodeStubAssembler,
                    TNode_MaybeObject::new_Object(rhs),
                )),
                call_with_any_feedback,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsBigInt(
                    this as *mut CodeStubAssembler,
                    CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(
                        &mut CodeAssembler::Cast_Object(
                            &raw mut (*this).base.base_CodeAssembler,
                            rhs,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                )),
                call_with_any_feedback,
                goto_hint::kNone,
            );
            if IsBigInt64OpSupported(this, op) {
                CodeStubAssembler::GotoIfLargeBigInt(
                    this as *mut CodeStubAssembler,
                    CodeAssembler_CheckedNode_Object_1::to_TNode_BigInt_BigInt(&mut CodeAssembler::Cast_Object(
                        &raw mut (*this).base.base_CodeAssembler,
                        lhs,
                        rt::EMPTY.as_ptr(),
                    )),
                    if_both_bigint,
                );
                CodeStubAssembler::GotoIfLargeBigInt(
                    this as *mut CodeStubAssembler,
                    CodeAssembler_CheckedNode_Object_1::to_TNode_BigInt_BigInt(&mut CodeAssembler::Cast_Object(
                        &raw mut (*this).base.base_CodeAssembler,
                        rhs,
                        rt::EMPTY.as_ptr(),
                    )),
                    if_both_bigint,
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, if_both_bigint64);
            } else {
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, if_both_bigint);
            }
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, check_rhsisoddball);
        // Check if rhs is an oddball. At this point we know lhs is either a
        // Smi or number or oddball and rhs is not a number or Smi.
        let rhs_instance_type = CodeStubAssembler::LoadInstanceType(
            this as *mut CodeStubAssembler,
            CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base_CodeAssembler,
                rhs,
                rt::EMPTY.as_ptr(),
            )),
        );
        let rhs_is_oddball = CodeStubAssembler::InstanceTypeEqual(
            this as *mut CodeStubAssembler,
            TNode_Int32T::new_Uint16T(rhs_instance_type),
            instance_types::ODDBALL_TYPE as i32,
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(rhs_is_oddball),
            call_with_any_feedback,
            goto_hint::kNone,
        );
        TypedCodeAssemblerVariable_Smi::op_assign(
            var_type_feedback,
            CodeAssembler::compiler_SmiConstant_Type_Type_667_1740d(
                &raw mut (*this).base.base_CodeAssembler,
                BinaryOperationFeedback::kNumberOrOddball,
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, call_stub);
        if IsBigInt64OpSupported(this, op) {
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_both_bigint64);
            TypedCodeAssemblerVariable_Smi::op_assign(
                var_type_feedback,
                CodeAssembler::compiler_SmiConstant_Type_Type_667_1740d(
                    &raw mut (*this).base.base_CodeAssembler,
                    BinaryOperationFeedback::kBigInt64,
                ),
            );
            __Cr_function_fn_964f8::call(feedback_updater, TypedCodeAssemblerVariable_Smi::value(var_type_feedback));
            rt::local!(lhs_raw, TypedCodeAssemblerVariable_UintPtrT);
            TypedCodeAssemblerVariable_UintPtrT::ctor(lhs_raw, &raw mut (*this).base.base_CodeAssembler);
            let _lhs_raw = rt::guard(lhs_raw);
            rt::local!(rhs_raw, TypedCodeAssemblerVariable_UintPtrT);
            TypedCodeAssemblerVariable_UintPtrT::ctor(rhs_raw, &raw mut (*this).base.base_CodeAssembler);
            let _rhs_raw = rt::guard(rhs_raw);
            CodeStubAssembler::BigIntToRawBytes_TypedCodeAssemblerVariable_UintPtrT_ptr(
                this as *mut CodeStubAssembler,
                CodeAssembler_CheckedNode_Object_1::to_TNode_BigInt_BigInt(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    lhs,
                    rt::EMPTY.as_ptr(),
                )),
                lhs_raw,
                lhs_raw,
            );
            CodeStubAssembler::BigIntToRawBytes_TypedCodeAssemblerVariable_UintPtrT_ptr(
                this as *mut CodeStubAssembler,
                CodeAssembler_CheckedNode_Object_1::to_TNode_BigInt_BigInt(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    rhs,
                    rt::EMPTY.as_ptr(),
                )),
                rhs_raw,
                rhs_raw,
            );
            match op {
                operation::kSubtract => {
                    TypedCodeAssemblerVariable_Object::op_assign(
                        var_result,
                        TNode_Object::new_BigInt(CodeStubAssembler::BigIntFromInt64(
                            this as *mut CodeStubAssembler,
                            CodeStubAssembler::TryIntPtrSub(
                                this as *mut CodeStubAssembler,
                                CodeAssembler::UncheckedCast_IntPtrT_UintPtrT(
                                    &raw mut (*this).base.base_CodeAssembler,
                                    TypedCodeAssemblerVariable_UintPtrT::value(lhs_raw),
                                ),
                                CodeAssembler::UncheckedCast_IntPtrT_UintPtrT(
                                    &raw mut (*this).base.base_CodeAssembler,
                                    TypedCodeAssemblerVariable_UintPtrT::value(rhs_raw),
                                ),
                                if_both_bigint,
                            ),
                        )),
                    );
                    CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, end);
                }
                operation::kMultiply => {
                    TypedCodeAssemblerVariable_Object::op_assign(
                        var_result,
                        TNode_Object::new_BigInt(CodeStubAssembler::BigIntFromInt64(
                            this as *mut CodeStubAssembler,
                            CodeStubAssembler::TryIntPtrMul(
                                this as *mut CodeStubAssembler,
                                CodeAssembler::UncheckedCast_IntPtrT_UintPtrT(
                                    &raw mut (*this).base.base_CodeAssembler,
                                    TypedCodeAssemblerVariable_UintPtrT::value(lhs_raw),
                                ),
                                CodeAssembler::UncheckedCast_IntPtrT_UintPtrT(
                                    &raw mut (*this).base.base_CodeAssembler,
                                    TypedCodeAssemblerVariable_UintPtrT::value(rhs_raw),
                                ),
                                if_both_bigint,
                            ),
                        )),
                    );
                    CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, end);
                }
                operation::kDivide => {
                    // No need to check overflow because INT_MIN is excluded
                    // from the range of small BigInts.
                    rt::local!(if_div_zero, CodeAssemblerLabel);
                    CodeAssemblerLabel::ctor(
                        if_div_zero,
                        &raw mut (*this).base.base_CodeAssembler,
                        CodeAssemblerLabel::kNonDeferred,
                    );
                    let _if_div_zero = rt::guard(if_div_zero);
                    TypedCodeAssemblerVariable_Object::op_assign(
                        var_result,
                        TNode_Object::new_BigInt(CodeStubAssembler::BigIntFromInt64(
                            this as *mut CodeStubAssembler,
                            CodeStubAssembler::TryIntPtrDiv(
                                this as *mut CodeStubAssembler,
                                CodeAssembler::UncheckedCast_IntPtrT_UintPtrT(
                                    &raw mut (*this).base.base_CodeAssembler,
                                    TypedCodeAssemblerVariable_UintPtrT::value(lhs_raw),
                                ),
                                CodeAssembler::UncheckedCast_IntPtrT_UintPtrT(
                                    &raw mut (*this).base.base_CodeAssembler,
                                    TypedCodeAssemblerVariable_UintPtrT::value(rhs_raw),
                                ),
                                if_div_zero,
                            ),
                        )),
                    );
                    CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, end);
                    CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_div_zero);
                    // Update feedback to prevent deopt loop.
                    __Cr_function_fn_964f8::call(
                        feedback_updater,
                        CodeAssembler::compiler_SmiConstant_Type_Type_667_1740d(
                            &raw mut (*this).base.base_CodeAssembler,
                            BinaryOperationFeedback::kAny,
                        ),
                    );
                    CodeStubAssembler::ThrowRangeError(
                        this as *mut CodeStubAssembler,
                        __Cr_function_fn_baa93::call(context),
                        message_template::kBigIntDivZero,
                        optional_TNode_Object::new_nullopt_t(nullopt),
                        optional_TNode_Object::new_nullopt_t(nullopt),
                        optional_TNode_Object::new_nullopt_t(nullopt),
                    );
                }
                operation::kModulus => {
                    rt::local!(if_div_zero, CodeAssemblerLabel);
                    CodeAssemblerLabel::ctor(
                        if_div_zero,
                        &raw mut (*this).base.base_CodeAssembler,
                        CodeAssemblerLabel::kNonDeferred,
                    );
                    let _if_div_zero_2 = rt::guard(if_div_zero);
                    TypedCodeAssemblerVariable_Object::op_assign(
                        var_result,
                        TNode_Object::new_BigInt(CodeStubAssembler::BigIntFromInt64(
                            this as *mut CodeStubAssembler,
                            CodeStubAssembler::TryIntPtrMod(
                                this as *mut CodeStubAssembler,
                                CodeAssembler::UncheckedCast_IntPtrT_UintPtrT(
                                    &raw mut (*this).base.base_CodeAssembler,
                                    TypedCodeAssemblerVariable_UintPtrT::value(lhs_raw),
                                ),
                                CodeAssembler::UncheckedCast_IntPtrT_UintPtrT(
                                    &raw mut (*this).base.base_CodeAssembler,
                                    TypedCodeAssemblerVariable_UintPtrT::value(rhs_raw),
                                ),
                                if_div_zero,
                            ),
                        )),
                    );
                    CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, end);
                    CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_div_zero);
                    // Update feedback to prevent deopt loop.
                    __Cr_function_fn_964f8::call(
                        feedback_updater,
                        CodeAssembler::compiler_SmiConstant_Type_Type_667_1740d(
                            &raw mut (*this).base.base_CodeAssembler,
                            BinaryOperationFeedback::kAny,
                        ),
                    );
                    CodeStubAssembler::ThrowRangeError(
                        this as *mut CodeStubAssembler,
                        __Cr_function_fn_baa93::call(context),
                        message_template::kBigIntDivZero,
                        optional_TNode_Object::new_nullopt_t(nullopt),
                        optional_TNode_Object::new_nullopt_t(nullopt),
                        optional_TNode_Object::new_nullopt_t(nullopt),
                    );
                }
                _ => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
            }
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_both_bigint);
        TypedCodeAssemblerVariable_Smi::op_assign(
            var_type_feedback,
            CodeAssembler::compiler_SmiConstant_Type_Type_667_1740d(
                &raw mut (*this).base.base_CodeAssembler,
                BinaryOperationFeedback::kBigInt,
            ),
        );
        __Cr_function_fn_964f8::call(feedback_updater, TypedCodeAssemblerVariable_Smi::value(var_type_feedback));
        match op {
            operation::kSubtract => {
                TypedCodeAssemblerVariable_Object::op_assign(
                    var_result,
                    CodeAssembler::CallBuiltin_Object_TNode_Object_TNode_Object(
                        &raw mut (*this).base.base_CodeAssembler,
                        builtin::BigIntSubtractNoThrow,
                        TNode_Object::new_Context(__Cr_function_fn_baa93::call(context)),
                        lhs,
                        rhs,
                    ),
                );
                // Check for sentinel that signals BigIntTooBig exception.
                CodeAssembler::GotoIfNot(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                        this as *mut CodeStubAssembler,
                        TNode_MaybeObject::new_Object(TypedCodeAssemblerVariable_Object::value(var_result)),
                    )),
                    end,
                    goto_hint::kNone,
                );
                // Update feedback to prevent deopt loop.
                __Cr_function_fn_964f8::call(
                    feedback_updater,
                    CodeAssembler::compiler_SmiConstant_Type_Type_667_1740d(
                        &raw mut (*this).base.base_CodeAssembler,
                        BinaryOperationFeedback::kAny,
                    ),
                );
                CodeStubAssembler::ThrowRangeError(
                    this as *mut CodeStubAssembler,
                    __Cr_function_fn_baa93::call(context),
                    message_template::kBigIntTooBig,
                    optional_TNode_Object::new_nullopt_t(nullopt),
                    optional_TNode_Object::new_nullopt_t(nullopt),
                    optional_TNode_Object::new_nullopt_t(nullopt),
                );
            }
            operation::kMultiply => {
                rt::local!(termination_requested, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    termination_requested,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kDeferred,
                );
                let _termination_requested = rt::guard(termination_requested);
                TypedCodeAssemblerVariable_Object::op_assign(
                    var_result,
                    CodeAssembler::CallBuiltin_Object_TNode_Object_TNode_Object(
                        &raw mut (*this).base.base_CodeAssembler,
                        builtin::BigIntMultiplyNoThrow,
                        TNode_Object::new_Context(__Cr_function_fn_baa93::call(context)),
                        lhs,
                        rhs,
                    ),
                );
                CodeAssembler::GotoIfNot(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                        this as *mut CodeStubAssembler,
                        TNode_MaybeObject::new_Object(TypedCodeAssemblerVariable_Object::value(var_result)),
                    )),
                    end,
                    goto_hint::kNone,
                );
                // Check for sentinel that signals TerminationRequested exception.
                CodeAssembler::GotoIf(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                        this as *mut CodeStubAssembler,
                        TNode_0ae0::new_Object(TypedCodeAssemblerVariable_Object::value(var_result)),
                        TNode_0ae0::new_Smi(CodeAssembler::SmiConstant(&raw mut (*this).base.base_CodeAssembler, 1)),
                        SourceLocation::Current(source_location {
                            __ptr_: __Cr_source_location___impl_value_a0cb5.p(),
                        }),
                    )),
                    termination_requested,
                    goto_hint::kNone,
                );
                // Handles BigIntTooBig exception.
                // Update feedback to prevent deopt loop.
                __Cr_function_fn_964f8::call(
                    feedback_updater,
                    CodeAssembler::compiler_SmiConstant_Type_Type_667_1740d(
                        &raw mut (*this).base.base_CodeAssembler,
                        BinaryOperationFeedback::kAny,
                    ),
                );
                CodeStubAssembler::ThrowRangeError(
                    this as *mut CodeStubAssembler,
                    __Cr_function_fn_baa93::call(context),
                    message_template::kBigIntTooBig,
                    optional_TNode_Object::new_nullopt_t(nullopt),
                    optional_TNode_Object::new_nullopt_t(nullopt),
                    optional_TNode_Object::new_nullopt_t(nullopt),
                );
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, termination_requested);
                CodeStubAssembler::TerminateExecution(
                    this as *mut CodeStubAssembler,
                    __Cr_function_fn_baa93::call(context),
                );
            }
            operation::kDivide => {
                rt::local!(termination_requested, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    termination_requested,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kDeferred,
                );
                let _termination_requested_2 = rt::guard(termination_requested);
                TypedCodeAssemblerVariable_Object::op_assign(
                    var_result,
                    CodeAssembler::CallBuiltin_Object_TNode_Object_TNode_Object(
                        &raw mut (*this).base.base_CodeAssembler,
                        builtin::BigIntDivideNoThrow,
                        TNode_Object::new_Context(__Cr_function_fn_baa93::call(context)),
                        lhs,
                        rhs,
                    ),
                );
                CodeAssembler::GotoIfNot(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                        this as *mut CodeStubAssembler,
                        TNode_MaybeObject::new_Object(TypedCodeAssemblerVariable_Object::value(var_result)),
                    )),
                    end,
                    goto_hint::kNone,
                );
                // Check for sentinel that signals TerminationRequested exception.
                CodeAssembler::GotoIf(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                        this as *mut CodeStubAssembler,
                        TNode_0ae0::new_Object(TypedCodeAssemblerVariable_Object::value(var_result)),
                        TNode_0ae0::new_Smi(CodeAssembler::SmiConstant(&raw mut (*this).base.base_CodeAssembler, 1)),
                        SourceLocation::Current(source_location {
                            __ptr_: __Cr_source_location___impl_value_0f920.p(),
                        }),
                    )),
                    termination_requested,
                    goto_hint::kNone,
                );
                // Handles BigIntDivZero exception.
                // Update feedback to prevent deopt loop.
                __Cr_function_fn_964f8::call(
                    feedback_updater,
                    CodeAssembler::compiler_SmiConstant_Type_Type_667_1740d(
                        &raw mut (*this).base.base_CodeAssembler,
                        BinaryOperationFeedback::kAny,
                    ),
                );
                CodeStubAssembler::ThrowRangeError(
                    this as *mut CodeStubAssembler,
                    __Cr_function_fn_baa93::call(context),
                    message_template::kBigIntDivZero,
                    optional_TNode_Object::new_nullopt_t(nullopt),
                    optional_TNode_Object::new_nullopt_t(nullopt),
                    optional_TNode_Object::new_nullopt_t(nullopt),
                );
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, termination_requested);
                CodeStubAssembler::TerminateExecution(
                    this as *mut CodeStubAssembler,
                    __Cr_function_fn_baa93::call(context),
                );
            }
            operation::kModulus => {
                rt::local!(termination_requested, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    termination_requested,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kDeferred,
                );
                let _termination_requested_3 = rt::guard(termination_requested);
                TypedCodeAssemblerVariable_Object::op_assign(
                    var_result,
                    CodeAssembler::CallBuiltin_Object_TNode_Object_TNode_Object(
                        &raw mut (*this).base.base_CodeAssembler,
                        builtin::BigIntModulusNoThrow,
                        TNode_Object::new_Context(__Cr_function_fn_baa93::call(context)),
                        lhs,
                        rhs,
                    ),
                );
                CodeAssembler::GotoIfNot(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                        this as *mut CodeStubAssembler,
                        TNode_MaybeObject::new_Object(TypedCodeAssemblerVariable_Object::value(var_result)),
                    )),
                    end,
                    goto_hint::kNone,
                );
                // Check for sentinel that signals TerminationRequested exception.
                CodeAssembler::GotoIf(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                        this as *mut CodeStubAssembler,
                        TNode_0ae0::new_Object(TypedCodeAssemblerVariable_Object::value(var_result)),
                        TNode_0ae0::new_Smi(CodeAssembler::SmiConstant(&raw mut (*this).base.base_CodeAssembler, 1)),
                        SourceLocation::Current(source_location {
                            __ptr_: __Cr_source_location___impl_value_7f3bf.p(),
                        }),
                    )),
                    termination_requested,
                    goto_hint::kNone,
                );
                // Handles BigIntDivZero exception.
                // Update feedback to prevent deopt loop.
                __Cr_function_fn_964f8::call(
                    feedback_updater,
                    CodeAssembler::compiler_SmiConstant_Type_Type_667_1740d(
                        &raw mut (*this).base.base_CodeAssembler,
                        BinaryOperationFeedback::kAny,
                    ),
                );
                CodeStubAssembler::ThrowRangeError(
                    this as *mut CodeStubAssembler,
                    __Cr_function_fn_baa93::call(context),
                    message_template::kBigIntDivZero,
                    optional_TNode_Object::new_nullopt_t(nullopt),
                    optional_TNode_Object::new_nullopt_t(nullopt),
                    optional_TNode_Object::new_nullopt_t(nullopt),
                );
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, termination_requested);
                CodeStubAssembler::TerminateExecution(
                    this as *mut CodeStubAssembler,
                    __Cr_function_fn_baa93::call(context),
                );
            }
            operation::kExponentiate => {
                // TODO(panq): replace the runtime with builtin once it is implemented.
                TypedCodeAssemblerVariable_Object::op_assign(
                    var_result,
                    CodeAssembler::CallRuntime_Object_TNode_Object_TNode_Object(
                        &raw mut (*this).base.base_CodeAssembler,
                        Runtime::kBigIntExponentiate,
                        TNode_Object::new_Context(__Cr_function_fn_baa93::call(context)),
                        lhs,
                        rhs,
                    ),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, end);
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, call_with_any_feedback);
        TypedCodeAssemblerVariable_Smi::op_assign(
            var_type_feedback,
            CodeAssembler::compiler_SmiConstant_Type_Type_667_1740d(
                &raw mut (*this).base.base_CodeAssembler,
                BinaryOperationFeedback::kAny,
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, call_stub);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, call_stub);
        __Cr_function_fn_964f8::call(feedback_updater, TypedCodeAssemblerVariable_Smi::value(var_type_feedback));
        let mut result = TNode_Object::new();
        match op {
            operation::kSubtract => {
                result = CodeAssembler::CallBuiltin_Object_TNode_Object_TNode_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    builtin::Subtract,
                    TNode_Object::new_Context(__Cr_function_fn_baa93::call(context)),
                    lhs,
                    rhs,
                );
            }
            operation::kMultiply => {
                result = CodeAssembler::CallBuiltin_Object_TNode_Object_TNode_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    builtin::Multiply,
                    TNode_Object::new_Context(__Cr_function_fn_baa93::call(context)),
                    lhs,
                    rhs,
                );
            }
            operation::kDivide => {
                result = CodeAssembler::CallBuiltin_Object_TNode_Object_TNode_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    builtin::Divide,
                    TNode_Object::new_Context(__Cr_function_fn_baa93::call(context)),
                    lhs,
                    rhs,
                );
            }
            operation::kModulus => {
                result = CodeAssembler::CallBuiltin_Object_TNode_Object_TNode_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    builtin::Modulus,
                    TNode_Object::new_Context(__Cr_function_fn_baa93::call(context)),
                    lhs,
                    rhs,
                );
            }
            operation::kExponentiate => {
                result = CodeAssembler::CallBuiltin_Object_TNode_Object_TNode_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    builtin::Exponentiate,
                    TNode_Object::new_Context(__Cr_function_fn_baa93::call(context)),
                    lhs,
                    rhs,
                );
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
        TypedCodeAssemblerVariable_Object::op_assign(var_result, result);
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, end);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, end);
        TypedCodeAssemblerVariable_Object::value(var_result)
    }

    pub unsafe fn Generate_SubtractWithFeedback(
        this: *mut Self,
        context: *const __Cr_function_fn_baa93,
        lhs: TNode_Object,
        rhs: TNode_Object,
        feedback_updater: *const __Cr_function_fn_964f8,
        rhs_known_smi: bool,
    ) -> TNode_Object {
        let smiFunction = BinaryOpAssembler_Generate_SubtractWithFeedback_Lambda_834 { this_: this, rhs_known_smi };
        let floatFunction = BinaryOpAssembler_Generate_SubtractWithFeedback_Lambda_858 { this_: this };
        {
            rt::temp!(t_1, __Cr_function_fn_9a605);
            rt::temp!(t_2, __Cr_function_fn_36242);
            __Cr_function_fn_9a605::__Cr_ctor_Lambda_void_Lambda_647_aceb1(t_1.p(), smiFunction);
            Self::Generate_BinaryOperationWithFeedback(
                this,
                context,
                lhs,
                rhs,
                feedback_updater,
                t_1.live(),
                {
                    __Cr_function_fn_36242::__Cr_ctor_Lambda_void_Lambda_647_de31f(t_2.p(), floatFunction);
                    t_2.live()
                },
                operation::kSubtract,
                rhs_known_smi,
            )
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryOpAssembler_Generate_SubtractWithFeedback_Lambda_834 {
    pub this_: *mut BinaryOpAssembler,
    pub rhs_known_smi: bool,
}

impl BinaryOpAssembler_Generate_SubtractWithFeedback_Lambda_834 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        lhs: TNode_Smi,
        rhs: TNode_Smi,
        var_type_feedback: *mut TypedCodeAssemblerVariable_Smi,
    ) -> TNode_Number {
        rt::local!(end, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            end,
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _end = rt::guard(end);
        rt::local!(var_result, TypedCodeAssemblerVariable_Number);
        TypedCodeAssemblerVariable_Number::ctor(var_result, &raw mut (*(*this).this_).base.base_CodeAssembler);
        let _var_result = rt::guard(var_result);
        // If rhs is known to be an Smi (for SubSmi) we want to fast path Smi
        // operation. For the normal Sub operation, we want to fast path both
        // Smi and Number operations, so this path should not be marked as Deferred.
        rt::local!(if_overflow, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_overflow,
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            if (*this).rhs_known_smi { CodeAssemblerLabel::kDeferred } else { CodeAssemblerLabel::kNonDeferred },
        );
        let _if_overflow = rt::guard(if_overflow);
        TypedCodeAssemblerVariable_Number::op_assign(
            var_result,
            TNode_Number::new_Smi(CodeStubAssembler::TrySmiSub(
                (*this).this_ as *mut CodeStubAssembler,
                lhs,
                rhs,
                if_overflow,
            )),
        );
        TypedCodeAssemblerVariable_Smi::op_assign(
            var_type_feedback,
            CodeAssembler::compiler_SmiConstant_Type_Type_667_1740d(
                &raw mut (*(*this).this_).base.base_CodeAssembler,
                BinaryOperationFeedback::kSignedSmall,
            ),
        );
        CodeAssembler::Goto(&raw mut (*(*this).this_).base.base_CodeAssembler, end);
        CodeStubAssembler::Bind((*this).this_ as *mut CodeStubAssembler, if_overflow);
        TypedCodeAssemblerVariable_Smi::op_assign(
            var_type_feedback,
            CodeAssembler::compiler_SmiConstant_Type_Type_667_1740d(
                &raw mut (*(*this).this_).base.base_CodeAssembler,
                BinaryOperationFeedback::kNumber,
            ),
        );
        let value = CodeAssembler::Float64Sub(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            CodeStubAssembler::SmiToFloat64((*this).this_ as *mut CodeStubAssembler, lhs),
            CodeStubAssembler::SmiToFloat64((*this).this_ as *mut CodeStubAssembler, rhs),
        );
        TypedCodeAssemblerVariable_Number::op_assign(
            var_result,
            TNode_Number::new_HeapNumber(CodeStubAssembler::AllocateHeapNumberWithValue(
                (*this).this_ as *mut CodeStubAssembler,
                value,
            )),
        );
        CodeAssembler::Goto(&raw mut (*(*this).this_).base.base_CodeAssembler, end);
        CodeStubAssembler::Bind((*this).this_ as *mut CodeStubAssembler, end);
        TypedCodeAssemblerVariable_Number::value(var_result)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryOpAssembler_Generate_SubtractWithFeedback_Lambda_858 {
    pub this_: *mut BinaryOpAssembler,
}

impl BinaryOpAssembler_Generate_SubtractWithFeedback_Lambda_858 {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs: TNode_Float64T, rhs: TNode_Float64T) -> TNode_Float64T {
        CodeAssembler::Float64Sub(&raw mut (*(*this).this_).base.base_CodeAssembler, lhs, rhs)
    }
}

impl BinaryOpAssembler {
    pub unsafe fn Generate_MultiplyWithFeedback(
        this: *mut Self,
        context: *const __Cr_function_fn_baa93,
        lhs: TNode_Object,
        rhs: TNode_Object,
        feedback_updater: *const __Cr_function_fn_964f8,
        rhs_known_smi: bool,
    ) -> TNode_Object {
        let smiFunction = BinaryOpAssembler_Generate_MultiplyWithFeedback_Lambda_869 { this_: this };
        let floatFunction = BinaryOpAssembler_Generate_MultiplyWithFeedback_Lambda_877 { this_: this };
        {
            rt::temp!(t_1, __Cr_function_fn_9a605);
            rt::temp!(t_2, __Cr_function_fn_36242);
            __Cr_function_fn_9a605::__Cr_ctor_Lambda_void_Lambda_647_3d7fb(t_1.p(), smiFunction);
            Self::Generate_BinaryOperationWithFeedback(
                this,
                context,
                lhs,
                rhs,
                feedback_updater,
                t_1.live(),
                {
                    __Cr_function_fn_36242::__Cr_ctor_Lambda_void_Lambda_647_e5501(t_2.p(), floatFunction);
                    t_2.live()
                },
                operation::kMultiply,
                rhs_known_smi,
            )
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryOpAssembler_Generate_MultiplyWithFeedback_Lambda_869 {
    pub this_: *mut BinaryOpAssembler,
}

impl BinaryOpAssembler_Generate_MultiplyWithFeedback_Lambda_869 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        lhs: TNode_Smi,
        rhs: TNode_Smi,
        var_type_feedback: *mut TypedCodeAssemblerVariable_Smi,
    ) -> TNode_Number {
        let result = CodeStubAssembler::SmiMul((*this).this_ as *mut CodeStubAssembler, lhs, rhs);
        TypedCodeAssemblerVariable_Smi::op_assign(
            var_type_feedback,
            CodeStubAssembler::SelectSmiConstant(
                (*this).this_ as *mut CodeStubAssembler,
                CodeStubAssembler::TaggedIsSmi(
                    (*this).this_ as *mut CodeStubAssembler,
                    TNode_MaybeObject::new_Number(result),
                ),
                BinaryOperationFeedback::kSignedSmall as i32,
                BinaryOperationFeedback::kNumber as i32,
            ),
        );
        result
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryOpAssembler_Generate_MultiplyWithFeedback_Lambda_877 {
    pub this_: *mut BinaryOpAssembler,
}

impl BinaryOpAssembler_Generate_MultiplyWithFeedback_Lambda_877 {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs: TNode_Float64T, rhs: TNode_Float64T) -> TNode_Float64T {
        CodeAssembler::Float64Mul(&raw mut (*(*this).this_).base.base_CodeAssembler, lhs, rhs)
    }
}

impl BinaryOpAssembler {
    pub unsafe fn Generate_DivideWithFeedback(
        this: *mut Self,
        context: *const __Cr_function_fn_baa93,
        dividend: TNode_Object,
        divisor: TNode_Object,
        feedback_updater: *const __Cr_function_fn_964f8,
        rhs_known_smi: bool,
    ) -> TNode_Object {
        let smiFunction = BinaryOpAssembler_Generate_DivideWithFeedback_Lambda_889 { this_: this, rhs_known_smi };
        let floatFunction = BinaryOpAssembler_Generate_DivideWithFeedback_Lambda_913 { this_: this };
        {
            rt::temp!(t_1, __Cr_function_fn_9a605);
            rt::temp!(t_2, __Cr_function_fn_36242);
            __Cr_function_fn_9a605::__Cr_ctor_Lambda_void_Lambda_647_ec6bf(t_1.p(), smiFunction);
            Self::Generate_BinaryOperationWithFeedback(
                this,
                context,
                dividend,
                divisor,
                feedback_updater,
                t_1.live(),
                {
                    __Cr_function_fn_36242::__Cr_ctor_Lambda_void_Lambda_647_dabdc(t_2.p(), floatFunction);
                    t_2.live()
                },
                operation::kDivide,
                rhs_known_smi,
            )
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryOpAssembler_Generate_DivideWithFeedback_Lambda_889 {
    pub this_: *mut BinaryOpAssembler,
    pub rhs_known_smi: bool,
}

impl BinaryOpAssembler_Generate_DivideWithFeedback_Lambda_889 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        lhs: TNode_Smi,
        rhs: TNode_Smi,
        var_type_feedback: *mut TypedCodeAssemblerVariable_Smi,
    ) -> TNode_Object {
        rt::local!(var_result, TypedCodeAssemblerVariable_Object);
        TypedCodeAssemblerVariable_Object::ctor(var_result, &raw mut (*(*this).this_).base.base_CodeAssembler);
        let _var_result = rt::guard(var_result);
        // If rhs is known to be an Smi (for DivSmi) we want to fast path Smi
        // operation. For the normal Div operation, we want to fast path both
        // Smi and Number operations, so this path should not be marked as Deferred.
        rt::local!(bailout, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            bailout,
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            if (*this).rhs_known_smi { CodeAssemblerLabel::kDeferred } else { CodeAssemblerLabel::kNonDeferred },
        );
        let _bailout = rt::guard(bailout);
        rt::local!(end, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            end,
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _end = rt::guard(end);
        TypedCodeAssemblerVariable_Object::op_assign(
            var_result,
            TNode_Object::new_Smi(CodeStubAssembler::TrySmiDiv(
                (*this).this_ as *mut CodeStubAssembler,
                lhs,
                rhs,
                bailout,
            )),
        );
        TypedCodeAssemblerVariable_Smi::op_assign(
            var_type_feedback,
            CodeAssembler::compiler_SmiConstant_Type_Type_667_1740d(
                &raw mut (*(*this).this_).base.base_CodeAssembler,
                BinaryOperationFeedback::kSignedSmall,
            ),
        );
        CodeAssembler::Goto(&raw mut (*(*this).this_).base.base_CodeAssembler, end);
        CodeStubAssembler::Bind((*this).this_ as *mut CodeStubAssembler, bailout);
        TypedCodeAssemblerVariable_Smi::op_assign(
            var_type_feedback,
            CodeAssembler::compiler_SmiConstant_Type_Type_667_1740d(
                &raw mut (*(*this).this_).base.base_CodeAssembler,
                BinaryOperationFeedback::kSignedSmallInputs,
            ),
        );
        let value = CodeAssembler::Float64Div(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            CodeStubAssembler::SmiToFloat64((*this).this_ as *mut CodeStubAssembler, lhs),
            CodeStubAssembler::SmiToFloat64((*this).this_ as *mut CodeStubAssembler, rhs),
        );
        TypedCodeAssemblerVariable_Object::op_assign(
            var_result,
            TNode_Object::new_HeapNumber(CodeStubAssembler::AllocateHeapNumberWithValue(
                (*this).this_ as *mut CodeStubAssembler,
                value,
            )),
        );
        CodeAssembler::Goto(&raw mut (*(*this).this_).base.base_CodeAssembler, end);
        CodeStubAssembler::Bind((*this).this_ as *mut CodeStubAssembler, end);
        TypedCodeAssemblerVariable_Object::value(var_result)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryOpAssembler_Generate_DivideWithFeedback_Lambda_913 {
    pub this_: *mut BinaryOpAssembler,
}

impl BinaryOpAssembler_Generate_DivideWithFeedback_Lambda_913 {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs: TNode_Float64T, rhs: TNode_Float64T) -> TNode_Float64T {
        CodeAssembler::Float64Div(&raw mut (*(*this).this_).base.base_CodeAssembler, lhs, rhs)
    }
}

impl BinaryOpAssembler {
    pub unsafe fn Generate_ModulusWithFeedback(
        this: *mut Self,
        context: *const __Cr_function_fn_baa93,
        dividend: TNode_Object,
        divisor: TNode_Object,
        feedback_updater: *const __Cr_function_fn_964f8,
        rhs_known_smi: bool,
    ) -> TNode_Object {
        let smiFunction = BinaryOpAssembler_Generate_ModulusWithFeedback_Lambda_925 { this_: this };
        let floatFunction = BinaryOpAssembler_Generate_ModulusWithFeedback_Lambda_933 { this_: this };
        {
            rt::temp!(t_1, __Cr_function_fn_9a605);
            rt::temp!(t_2, __Cr_function_fn_36242);
            __Cr_function_fn_9a605::__Cr_ctor_Lambda_void_Lambda_647_9ef44(t_1.p(), smiFunction);
            Self::Generate_BinaryOperationWithFeedback(
                this,
                context,
                dividend,
                divisor,
                feedback_updater,
                t_1.live(),
                {
                    __Cr_function_fn_36242::__Cr_ctor_Lambda_void_Lambda_647_f8a69(t_2.p(), floatFunction);
                    t_2.live()
                },
                operation::kModulus,
                rhs_known_smi,
            )
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryOpAssembler_Generate_ModulusWithFeedback_Lambda_925 {
    pub this_: *mut BinaryOpAssembler,
}

impl BinaryOpAssembler_Generate_ModulusWithFeedback_Lambda_925 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        lhs: TNode_Smi,
        rhs: TNode_Smi,
        var_type_feedback: *mut TypedCodeAssemblerVariable_Smi,
    ) -> TNode_Number {
        let result = CodeStubAssembler::SmiMod((*this).this_ as *mut CodeStubAssembler, lhs, rhs);
        TypedCodeAssemblerVariable_Smi::op_assign(
            var_type_feedback,
            CodeStubAssembler::SelectSmiConstant(
                (*this).this_ as *mut CodeStubAssembler,
                CodeStubAssembler::TaggedIsSmi(
                    (*this).this_ as *mut CodeStubAssembler,
                    TNode_MaybeObject::new_Number(result),
                ),
                BinaryOperationFeedback::kSignedSmall as i32,
                BinaryOperationFeedback::kNumber as i32,
            ),
        );
        result
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryOpAssembler_Generate_ModulusWithFeedback_Lambda_933 {
    pub this_: *mut BinaryOpAssembler,
}

impl BinaryOpAssembler_Generate_ModulusWithFeedback_Lambda_933 {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs: TNode_Float64T, rhs: TNode_Float64T) -> TNode_Float64T {
        CodeAssembler::Float64Mod(&raw mut (*(*this).this_).base.base_CodeAssembler, lhs, rhs)
    }
}

impl BinaryOpAssembler {
    pub unsafe fn Generate_ExponentiateWithFeedback(
        this: *mut Self,
        context: *const __Cr_function_fn_baa93,
        base: TNode_Object,
        exponent: TNode_Object,
        feedback_updater: *const __Cr_function_fn_964f8,
        rhs_known_smi: bool,
    ) -> TNode_Object {
        let smiFunction = BinaryOpAssembler_Generate_ExponentiateWithFeedback_Lambda_945 { this_: this };
        let floatFunction = BinaryOpAssembler_Generate_ExponentiateWithFeedback_Lambda_951 { this_: this };
        {
            rt::temp!(t_1, __Cr_function_fn_9a605);
            rt::temp!(t_2, __Cr_function_fn_36242);
            __Cr_function_fn_9a605::__Cr_ctor_Lambda_void_Lambda_647_5c4f9(t_1.p(), smiFunction);
            Self::Generate_BinaryOperationWithFeedback(
                this,
                context,
                base,
                exponent,
                feedback_updater,
                t_1.live(),
                {
                    __Cr_function_fn_36242::__Cr_ctor_Lambda_void_Lambda_647_43862(t_2.p(), floatFunction);
                    t_2.live()
                },
                operation::kExponentiate,
                rhs_known_smi,
            )
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryOpAssembler_Generate_ExponentiateWithFeedback_Lambda_945 {
    pub this_: *mut BinaryOpAssembler,
}

impl BinaryOpAssembler_Generate_ExponentiateWithFeedback_Lambda_945 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        base: TNode_Smi,
        exponent: TNode_Smi,
        var_type_feedback: *mut TypedCodeAssemblerVariable_Smi,
    ) -> TNode_HeapNumber {
        TypedCodeAssemblerVariable_Smi::op_assign(
            var_type_feedback,
            CodeAssembler::compiler_SmiConstant_Type_Type_667_1740d(
                &raw mut (*(*this).this_).base.base_CodeAssembler,
                BinaryOperationFeedback::kNumber,
            ),
        );
        CodeStubAssembler::AllocateHeapNumberWithValue(
            (*this).this_ as *mut CodeStubAssembler,
            CodeAssembler::Float64Pow(
                &raw mut (*(*this).this_).base.base_CodeAssembler,
                CodeStubAssembler::SmiToFloat64((*this).this_ as *mut CodeStubAssembler, base),
                CodeStubAssembler::SmiToFloat64((*this).this_ as *mut CodeStubAssembler, exponent),
            ),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryOpAssembler_Generate_ExponentiateWithFeedback_Lambda_951 {
    pub this_: *mut BinaryOpAssembler,
}

impl BinaryOpAssembler_Generate_ExponentiateWithFeedback_Lambda_951 {
    #[inline]
    pub unsafe fn call(this: *const Self, base: TNode_Float64T, exponent: TNode_Float64T) -> TNode_Float64T {
        CodeAssembler::Float64Pow(&raw mut (*(*this).this_).base.base_CodeAssembler, base, exponent)
    }
}

impl BinaryOpAssembler {
    pub unsafe fn Generate_BitwiseBinaryOpWithOptionalFeedback(
        this: *mut Self,
        bitwise_op: Operation,
        left: TNode_Object,
        right: TNode_Object,
        context: *const __Cr_function_fn_baa93,
        feedback_updater: *const __Cr_function_fn_964f8,
    ) -> TNode_Object {
        rt::local!(result, TypedCodeAssemblerVariable_Object);
        TypedCodeAssemblerVariable_Object::ctor(result, &raw mut (*this).base.base_CodeAssembler);
        let _result = rt::guard(result);
        rt::local!(var_left_feedback, TypedCodeAssemblerVariable_Smi);
        TypedCodeAssemblerVariable_Smi::ctor(var_left_feedback, &raw mut (*this).base.base_CodeAssembler);
        let _var_left_feedback = rt::guard(var_left_feedback);
        rt::local!(var_right_feedback, TypedCodeAssemblerVariable_Smi);
        TypedCodeAssemblerVariable_Smi::ctor(var_right_feedback, &raw mut (*this).base.base_CodeAssembler);
        let _var_right_feedback = rt::guard(var_right_feedback);
        rt::local!(var_left_word32, TypedCodeAssemblerVariable_Word32T);
        TypedCodeAssemblerVariable_Word32T::ctor(var_left_word32, &raw mut (*this).base.base_CodeAssembler);
        let _var_left_word32 = rt::guard(var_left_word32);
        rt::local!(var_right_word32, TypedCodeAssemblerVariable_Word32T);
        TypedCodeAssemblerVariable_Word32T::ctor(var_right_word32, &raw mut (*this).base.base_CodeAssembler);
        let _var_right_word32 = rt::guard(var_right_word32);
        rt::local!(var_left_bigint, TypedCodeAssemblerVariable_BigInt);
        TypedCodeAssemblerVariable_BigInt::ctor(var_left_bigint, &raw mut (*this).base.base_CodeAssembler);
        let _var_left_bigint = rt::guard(var_left_bigint);
        rt::local!(done, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(done, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _done = rt::guard(done);
        rt::local!(if_left_number, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_left_number,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_left_number = rt::guard(if_left_number);
        rt::local!(do_number_op, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            do_number_op,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _do_number_op = rt::guard(do_number_op);
        rt::local!(if_left_bigint, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_left_bigint,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_left_bigint = rt::guard(if_left_bigint);
        rt::local!(if_left_bigint64, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_left_bigint64,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_left_bigint64 = rt::guard(if_left_bigint64);
        rt::local!(if_left_number_right_bigint, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_left_number_right_bigint,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_left_number_right_bigint = rt::guard(if_left_number_right_bigint);
        let mut feedback_values: CodeStubAssembler_FeedbackValues = if !feedback_updater.is_null() {
            CodeStubAssembler_FeedbackValues {
                var_feedback: var_left_feedback,
                maybe_feedback_vector: std::ptr::null::<__Cr_function_fn_73995>(),
                slot: std::ptr::null_mut::<TNode_UintPtrT>(),
                update_mode: update_feedback_mode::kNoFeedback,
                feedback_updater,
            }
        } else {
            CodeStubAssembler_FeedbackValues::new()
        };
        CodeStubAssembler::TaggedToWord32OrBigIntWithFeedback(
            this as *mut CodeStubAssembler,
            __Cr_function_fn_baa93::call(context),
            left,
            if_left_number,
            var_left_word32,
            if_left_bigint,
            if IsBigInt64OpSupported(this, bitwise_op) {
                if_left_bigint64
            } else {
                std::ptr::null_mut::<CodeAssemblerLabel>()
            },
            var_left_bigint,
            &raw const feedback_values,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_left_number);
        feedback_values.var_feedback = if !feedback_updater.is_null() {
            var_right_feedback
        } else {
            std::ptr::null_mut::<TypedCodeAssemblerVariable_Smi>()
        };
        CodeStubAssembler::TaggedToWord32OrBigIntWithFeedback(
            this as *mut CodeStubAssembler,
            __Cr_function_fn_baa93::call(context),
            right,
            do_number_op,
            var_right_word32,
            if_left_number_right_bigint,
            std::ptr::null_mut::<CodeAssemblerLabel>(),
            std::ptr::null_mut::<TypedCodeAssemblerVariable_BigInt>(),
            &raw const feedback_values,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_left_number_right_bigint);
        if !feedback_updater.is_null() {
            // Ensure that the feedback is updated before we throw.
            __Cr_function_fn_964f8::call(
                feedback_updater,
                CodeAssembler::compiler_SmiConstant_Type_Type_667_1740d(
                    &raw mut (*this).base.base_CodeAssembler,
                    BinaryOperationFeedback::kAny,
                ),
            );
        }
        CodeStubAssembler::ThrowTypeError(
            this as *mut CodeStubAssembler,
            __Cr_function_fn_baa93::call(context),
            message_template::kBigIntMixedTypes,
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, do_number_op);
        TypedCodeAssemblerVariable_Object::op_assign(
            result,
            TNode_Object::new_Number(CodeStubAssembler::BitwiseOp(
                this as *mut CodeStubAssembler,
                TypedCodeAssemblerVariable_Word32T::value(var_left_word32),
                TypedCodeAssemblerVariable_Word32T::value(var_right_word32),
                bitwise_op,
            )),
        );
        if !feedback_updater.is_null() {
            let result_type = CodeStubAssembler::SelectSmiConstant(
                this as *mut CodeStubAssembler,
                CodeStubAssembler::TaggedIsSmi(
                    this as *mut CodeStubAssembler,
                    TNode_MaybeObject::new_Object(TypedCodeAssemblerVariable_Object::value(result)),
                ),
                BinaryOperationFeedback::kSignedSmall as i32,
                BinaryOperationFeedback::kNumber as i32,
            );
            let input_feedback = CodeStubAssembler::SmiOr(
                this as *mut CodeStubAssembler,
                TypedCodeAssemblerVariable_Smi::value(var_left_feedback),
                TypedCodeAssemblerVariable_Smi::value(var_right_feedback),
            );
            let feedback = CodeStubAssembler::SmiOr(this as *mut CodeStubAssembler, result_type, input_feedback);
            __Cr_function_fn_964f8::call(feedback_updater, feedback);
        }
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, done);
        // BigInt cases.
        {
            rt::local!(var_right_bigint, TypedCodeAssemblerVariable_BigInt);
            TypedCodeAssemblerVariable_BigInt::ctor(var_right_bigint, &raw mut (*this).base.base_CodeAssembler);
            let _var_right_bigint = rt::guard(var_right_bigint);
            rt::local!(if_both_bigint, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_both_bigint,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_both_bigint = rt::guard(if_both_bigint);
            rt::local!(if_both_bigint64, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_both_bigint64,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_both_bigint64 = rt::guard(if_both_bigint64);
            rt::local!(if_bigint_mix, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_bigint_mix,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _if_bigint_mix = rt::guard(if_bigint_mix);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_left_bigint);
            CodeStubAssembler::TaggedToBigInt(
                this as *mut CodeStubAssembler,
                __Cr_function_fn_baa93::call(context),
                right,
                if_bigint_mix,
                if_both_bigint,
                std::ptr::null_mut::<CodeAssemblerLabel>(),
                var_right_bigint,
                if !feedback_updater.is_null() {
                    var_right_feedback
                } else {
                    std::ptr::null_mut::<TypedCodeAssemblerVariable_Smi>()
                },
            );
            if IsBigInt64OpSupported(this, bitwise_op) {
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_left_bigint64);
                CodeStubAssembler::TaggedToBigInt(
                    this as *mut CodeStubAssembler,
                    __Cr_function_fn_baa93::call(context),
                    right,
                    if_bigint_mix,
                    if_both_bigint,
                    if_both_bigint64,
                    var_right_bigint,
                    if !feedback_updater.is_null() {
                        var_right_feedback
                    } else {
                        std::ptr::null_mut::<TypedCodeAssemblerVariable_Smi>()
                    },
                );
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_both_bigint64);
                if !feedback_updater.is_null() {
                    // {feedback} is Any if {left} or {right} is non-number.
                    let feedback = CodeStubAssembler::SmiOr(
                        this as *mut CodeStubAssembler,
                        TypedCodeAssemblerVariable_Smi::value(var_left_feedback),
                        TypedCodeAssemblerVariable_Smi::value(var_right_feedback),
                    );
                    __Cr_function_fn_964f8::call(feedback_updater, feedback);
                }
                rt::local!(left_raw, TypedCodeAssemblerVariable_UintPtrT);
                TypedCodeAssemblerVariable_UintPtrT::ctor(left_raw, &raw mut (*this).base.base_CodeAssembler);
                let _left_raw = rt::guard(left_raw);
                rt::local!(right_raw, TypedCodeAssemblerVariable_UintPtrT);
                TypedCodeAssemblerVariable_UintPtrT::ctor(right_raw, &raw mut (*this).base.base_CodeAssembler);
                let _right_raw = rt::guard(right_raw);
                CodeStubAssembler::BigIntToRawBytes_TypedCodeAssemblerVariable_UintPtrT_ptr(
                    this as *mut CodeStubAssembler,
                    TypedCodeAssemblerVariable_BigInt::value(var_left_bigint),
                    left_raw,
                    left_raw,
                );
                CodeStubAssembler::BigIntToRawBytes_TypedCodeAssemblerVariable_UintPtrT_ptr(
                    this as *mut CodeStubAssembler,
                    TypedCodeAssemblerVariable_BigInt::value(var_right_bigint),
                    right_raw,
                    right_raw,
                );
                match bitwise_op {
                    operation::kBitwiseAnd => {
                        TypedCodeAssemblerVariable_Object::op_assign(
                            result,
                            TNode_Object::new_BigInt(CodeStubAssembler::BigIntFromInt64(
                                this as *mut CodeStubAssembler,
                                CodeAssembler::UncheckedCast_IntPtrT_UintPtrT(
                                    &raw mut (*this).base.base_CodeAssembler,
                                    CodeAssembler::WordAnd_TNode_UintPtrT(
                                        &raw mut (*this).base.base_CodeAssembler,
                                        TypedCodeAssemblerVariable_UintPtrT::value(left_raw),
                                        TypedCodeAssemblerVariable_UintPtrT::value(right_raw),
                                    ),
                                ),
                            )),
                        );
                        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, done);
                    }
                    operation::kBitwiseOr => {
                        TypedCodeAssemblerVariable_Object::op_assign(
                            result,
                            TNode_Object::new_BigInt(CodeStubAssembler::BigIntFromInt64(
                                this as *mut CodeStubAssembler,
                                CodeAssembler::UncheckedCast_IntPtrT_WordT(
                                    &raw mut (*this).base.base_CodeAssembler,
                                    CodeAssembler::WordOr(
                                        &raw mut (*this).base.base_CodeAssembler,
                                        TNode_WordT::new_UintPtrT(TypedCodeAssemblerVariable_UintPtrT::value(left_raw)),
                                        TNode_WordT::new_UintPtrT(TypedCodeAssemblerVariable_UintPtrT::value(
                                            right_raw,
                                        )),
                                    ),
                                ),
                            )),
                        );
                        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, done);
                    }
                    operation::kBitwiseXor => {
                        TypedCodeAssemblerVariable_Object::op_assign(
                            result,
                            TNode_Object::new_BigInt(CodeStubAssembler::BigIntFromInt64(
                                this as *mut CodeStubAssembler,
                                CodeAssembler::UncheckedCast_IntPtrT_WordT(
                                    &raw mut (*this).base.base_CodeAssembler,
                                    CodeAssembler::WordXor(
                                        &raw mut (*this).base.base_CodeAssembler,
                                        TNode_WordT::new_UintPtrT(TypedCodeAssemblerVariable_UintPtrT::value(left_raw)),
                                        TNode_WordT::new_UintPtrT(TypedCodeAssemblerVariable_UintPtrT::value(
                                            right_raw,
                                        )),
                                    ),
                                ),
                            )),
                        );
                        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, done);
                    }
                    _ => {
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                }
            }
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_both_bigint);
            if !feedback_updater.is_null() {
                // Ensure that the feedback is updated even if the runtime call below
                // would throw.
                let feedback = CodeStubAssembler::SmiOr(
                    this as *mut CodeStubAssembler,
                    TypedCodeAssemblerVariable_Smi::value(var_left_feedback),
                    TypedCodeAssemblerVariable_Smi::value(var_right_feedback),
                );
                __Cr_function_fn_964f8::call(feedback_updater, feedback);
            }
            match bitwise_op {
                operation::kBitwiseAnd => {
                    TypedCodeAssemblerVariable_Object::op_assign(
                        result,
                        CodeAssembler::CallBuiltin_Object_TNode_BigInt_TNode_BigInt(
                            &raw mut (*this).base.base_CodeAssembler,
                            builtin::BigIntBitwiseAndNoThrow,
                            TNode_Object::new_Context(__Cr_function_fn_baa93::call(context)),
                            TypedCodeAssemblerVariable_BigInt::value(var_left_bigint),
                            TypedCodeAssemblerVariable_BigInt::value(var_right_bigint),
                        ),
                    );
                    // Check for sentinel that signals BigIntTooBig exception.
                    CodeAssembler::GotoIfNot(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                            this as *mut CodeStubAssembler,
                            TNode_MaybeObject::new_Object(TypedCodeAssemblerVariable_Object::value(result)),
                        )),
                        done,
                        goto_hint::kNone,
                    );
                    if !feedback_updater.is_null() {
                        // Update feedback to prevent deopt loop.
                        __Cr_function_fn_964f8::call(
                            feedback_updater,
                            CodeAssembler::compiler_SmiConstant_Type_Type_667_1740d(
                                &raw mut (*this).base.base_CodeAssembler,
                                BinaryOperationFeedback::kAny,
                            ),
                        );
                    }
                    CodeStubAssembler::ThrowRangeError(
                        this as *mut CodeStubAssembler,
                        __Cr_function_fn_baa93::call(context),
                        message_template::kBigIntTooBig,
                        optional_TNode_Object::new_nullopt_t(nullopt),
                        optional_TNode_Object::new_nullopt_t(nullopt),
                        optional_TNode_Object::new_nullopt_t(nullopt),
                    );
                }
                operation::kBitwiseOr => {
                    TypedCodeAssemblerVariable_Object::op_assign(
                        result,
                        CodeAssembler::CallBuiltin_Object_TNode_BigInt_TNode_BigInt(
                            &raw mut (*this).base.base_CodeAssembler,
                            builtin::BigIntBitwiseOrNoThrow,
                            TNode_Object::new_Context(__Cr_function_fn_baa93::call(context)),
                            TypedCodeAssemblerVariable_BigInt::value(var_left_bigint),
                            TypedCodeAssemblerVariable_BigInt::value(var_right_bigint),
                        ),
                    );
                    // Check for sentinel that signals BigIntTooBig exception.
                    CodeAssembler::GotoIfNot(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                            this as *mut CodeStubAssembler,
                            TNode_MaybeObject::new_Object(TypedCodeAssemblerVariable_Object::value(result)),
                        )),
                        done,
                        goto_hint::kNone,
                    );
                    if !feedback_updater.is_null() {
                        // Update feedback to prevent deopt loop.
                        __Cr_function_fn_964f8::call(
                            feedback_updater,
                            CodeAssembler::compiler_SmiConstant_Type_Type_667_1740d(
                                &raw mut (*this).base.base_CodeAssembler,
                                BinaryOperationFeedback::kAny,
                            ),
                        );
                    }
                    CodeStubAssembler::ThrowRangeError(
                        this as *mut CodeStubAssembler,
                        __Cr_function_fn_baa93::call(context),
                        message_template::kBigIntTooBig,
                        optional_TNode_Object::new_nullopt_t(nullopt),
                        optional_TNode_Object::new_nullopt_t(nullopt),
                        optional_TNode_Object::new_nullopt_t(nullopt),
                    );
                }
                operation::kBitwiseXor => {
                    TypedCodeAssemblerVariable_Object::op_assign(
                        result,
                        CodeAssembler::CallBuiltin_Object_TNode_BigInt_TNode_BigInt(
                            &raw mut (*this).base.base_CodeAssembler,
                            builtin::BigIntBitwiseXorNoThrow,
                            TNode_Object::new_Context(__Cr_function_fn_baa93::call(context)),
                            TypedCodeAssemblerVariable_BigInt::value(var_left_bigint),
                            TypedCodeAssemblerVariable_BigInt::value(var_right_bigint),
                        ),
                    );
                    // Check for sentinel that signals BigIntTooBig exception.
                    CodeAssembler::GotoIfNot(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                            this as *mut CodeStubAssembler,
                            TNode_MaybeObject::new_Object(TypedCodeAssemblerVariable_Object::value(result)),
                        )),
                        done,
                        goto_hint::kNone,
                    );
                    if !feedback_updater.is_null() {
                        // Update feedback to prevent deopt loop.
                        __Cr_function_fn_964f8::call(
                            feedback_updater,
                            CodeAssembler::compiler_SmiConstant_Type_Type_667_1740d(
                                &raw mut (*this).base.base_CodeAssembler,
                                BinaryOperationFeedback::kAny,
                            ),
                        );
                    }
                    CodeStubAssembler::ThrowRangeError(
                        this as *mut CodeStubAssembler,
                        __Cr_function_fn_baa93::call(context),
                        message_template::kBigIntTooBig,
                        optional_TNode_Object::new_nullopt_t(nullopt),
                        optional_TNode_Object::new_nullopt_t(nullopt),
                        optional_TNode_Object::new_nullopt_t(nullopt),
                    );
                }
                operation::kShiftLeft => {
                    TypedCodeAssemblerVariable_Object::op_assign(
                        result,
                        CodeAssembler::CallBuiltin_Object_TNode_BigInt_TNode_BigInt(
                            &raw mut (*this).base.base_CodeAssembler,
                            builtin::BigIntShiftLeftNoThrow,
                            TNode_Object::new_Context(__Cr_function_fn_baa93::call(context)),
                            TypedCodeAssemblerVariable_BigInt::value(var_left_bigint),
                            TypedCodeAssemblerVariable_BigInt::value(var_right_bigint),
                        ),
                    );
                    // Check for sentinel that signals BigIntTooBig exception.
                    CodeAssembler::GotoIfNot(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                            this as *mut CodeStubAssembler,
                            TNode_MaybeObject::new_Object(TypedCodeAssemblerVariable_Object::value(result)),
                        )),
                        done,
                        goto_hint::kNone,
                    );
                    if !feedback_updater.is_null() {
                        // Update feedback to prevent deopt loop.
                        __Cr_function_fn_964f8::call(
                            feedback_updater,
                            CodeAssembler::compiler_SmiConstant_Type_Type_667_1740d(
                                &raw mut (*this).base.base_CodeAssembler,
                                BinaryOperationFeedback::kAny,
                            ),
                        );
                    }
                    CodeStubAssembler::ThrowRangeError(
                        this as *mut CodeStubAssembler,
                        __Cr_function_fn_baa93::call(context),
                        message_template::kBigIntTooBig,
                        optional_TNode_Object::new_nullopt_t(nullopt),
                        optional_TNode_Object::new_nullopt_t(nullopt),
                        optional_TNode_Object::new_nullopt_t(nullopt),
                    );
                }
                operation::kShiftRight => {
                    TypedCodeAssemblerVariable_Object::op_assign(
                        result,
                        CodeAssembler::CallBuiltin_Object_TNode_BigInt_TNode_BigInt(
                            &raw mut (*this).base.base_CodeAssembler,
                            builtin::BigIntShiftRightNoThrow,
                            TNode_Object::new_Context(__Cr_function_fn_baa93::call(context)),
                            TypedCodeAssemblerVariable_BigInt::value(var_left_bigint),
                            TypedCodeAssemblerVariable_BigInt::value(var_right_bigint),
                        ),
                    );
                    // Check for sentinel that signals BigIntTooBig exception.
                    CodeAssembler::GotoIfNot(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                            this as *mut CodeStubAssembler,
                            TNode_MaybeObject::new_Object(TypedCodeAssemblerVariable_Object::value(result)),
                        )),
                        done,
                        goto_hint::kNone,
                    );
                    if !feedback_updater.is_null() {
                        // Update feedback to prevent deopt loop.
                        __Cr_function_fn_964f8::call(
                            feedback_updater,
                            CodeAssembler::compiler_SmiConstant_Type_Type_667_1740d(
                                &raw mut (*this).base.base_CodeAssembler,
                                BinaryOperationFeedback::kAny,
                            ),
                        );
                    }
                    CodeStubAssembler::ThrowRangeError(
                        this as *mut CodeStubAssembler,
                        __Cr_function_fn_baa93::call(context),
                        message_template::kBigIntTooBig,
                        optional_TNode_Object::new_nullopt_t(nullopt),
                        optional_TNode_Object::new_nullopt_t(nullopt),
                        optional_TNode_Object::new_nullopt_t(nullopt),
                    );
                }
                operation::kShiftRightLogical => {
                    if !feedback_updater.is_null() {
                        // Ensure that the feedback is updated before we throw.
                        __Cr_function_fn_964f8::call(
                            feedback_updater,
                            CodeAssembler::compiler_SmiConstant_Type_Type_667_1740d(
                                &raw mut (*this).base.base_CodeAssembler,
                                BinaryOperationFeedback::kAny,
                            ),
                        );
                    }
                    // BigInt does not support logical right shift.
                    CodeStubAssembler::ThrowTypeError(
                        this as *mut CodeStubAssembler,
                        __Cr_function_fn_baa93::call(context),
                        message_template::kBigIntShr,
                        std::ptr::null::<i8>(),
                        std::ptr::null::<i8>(),
                    );
                }
                _ => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
            }
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_bigint_mix);
            if !feedback_updater.is_null() {
                // Ensure that the feedback is updated before we throw.
                __Cr_function_fn_964f8::call(
                    feedback_updater,
                    CodeAssembler::compiler_SmiConstant_Type_Type_667_1740d(
                        &raw mut (*this).base.base_CodeAssembler,
                        BinaryOperationFeedback::kAny,
                    ),
                );
            }
            CodeStubAssembler::ThrowTypeError(
                this as *mut CodeStubAssembler,
                __Cr_function_fn_baa93::call(context),
                message_template::kBigIntMixedTypes,
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
            );
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, done);
        TypedCodeAssemblerVariable_Object::value(result)
    }

    pub unsafe fn Generate_BitwiseBinaryOpWithSmiOperandAndOptionalFeedback(
        this: *mut Self,
        bitwise_op: Operation,
        left: TNode_Object,
        right: TNode_Object,
        context: *const __Cr_function_fn_baa93,
        feedback_updater: *const __Cr_function_fn_964f8,
    ) -> TNode_Object {
        let right_smi = CodeAssembler_CheckedNode_Object_1::to_TNode_Smi_Smi(&mut CodeAssembler::Cast_Object(
            &raw mut (*this).base.base_CodeAssembler,
            right,
            rt::EMPTY.as_ptr(),
        ));
        rt::local!(result, TypedCodeAssemblerVariable_Object);
        TypedCodeAssemblerVariable_Object::ctor(result, &raw mut (*this).base.base_CodeAssembler);
        let _result = rt::guard(result);
        rt::local!(var_left_feedback, TypedCodeAssemblerVariable_Smi);
        TypedCodeAssemblerVariable_Smi::ctor(var_left_feedback, &raw mut (*this).base.base_CodeAssembler);
        let _var_left_feedback = rt::guard(var_left_feedback);
        rt::local!(var_left_word32, TypedCodeAssemblerVariable_Word32T);
        TypedCodeAssemblerVariable_Word32T::ctor(var_left_word32, &raw mut (*this).base.base_CodeAssembler);
        let _var_left_word32 = rt::guard(var_left_word32);
        rt::local!(var_left_bigint, TypedCodeAssemblerVariable_BigInt);
        TypedCodeAssemblerVariable_BigInt::ctor(var_left_bigint, &raw mut (*this).base.base_CodeAssembler);
        let _var_left_bigint = rt::guard(var_left_bigint);
        rt::local!(feedback, TypedCodeAssemblerVariable_Smi);
        TypedCodeAssemblerVariable_Smi::ctor(feedback, &raw mut (*this).base.base_CodeAssembler);
        let _feedback = rt::guard(feedback);
        // Check if the {lhs} is a Smi or a HeapObject.
        rt::local!(if_lhsissmi, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_lhsissmi,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_lhsissmi = rt::guard(if_lhsissmi);
        rt::local!(if_lhsisnotsmi, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_lhsisnotsmi,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_lhsisnotsmi = rt::guard(if_lhsisnotsmi);
        rt::local!(do_number_op, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            do_number_op,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _do_number_op = rt::guard(do_number_op);
        rt::local!(if_bigint_mix, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_bigint_mix,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_bigint_mix = rt::guard(if_bigint_mix);
        rt::local!(done, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(done, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _done = rt::guard(done);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode_MaybeObject::new_Object(left),
            )),
            if_lhsissmi,
            if_lhsisnotsmi,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_lhsissmi);
        let left_smi = CodeAssembler_CheckedNode_Object_1::to_TNode_Smi_Smi(&mut CodeAssembler::Cast_Object(
            &raw mut (*this).base.base_CodeAssembler,
            left,
            rt::EMPTY.as_ptr(),
        ));
        TypedCodeAssemblerVariable_Object::op_assign(
            result,
            TNode_Object::new_Number(CodeStubAssembler::BitwiseSmiOp(
                this as *mut CodeStubAssembler,
                left_smi,
                right_smi,
                bitwise_op,
            )),
        );
        if !feedback_updater.is_null() {
            if Self::IsBitwiseOutputKnownSmi(this, bitwise_op) {
                TypedCodeAssemblerVariable_Smi::op_assign(
                    feedback,
                    CodeAssembler::compiler_SmiConstant_Type_Type_667_1740d(
                        &raw mut (*this).base.base_CodeAssembler,
                        BinaryOperationFeedback::kSignedSmall,
                    ),
                );
            } else {
                TypedCodeAssemblerVariable_Smi::op_assign(
                    feedback,
                    CodeStubAssembler::SelectSmiConstant(
                        this as *mut CodeStubAssembler,
                        CodeStubAssembler::TaggedIsSmi(
                            this as *mut CodeStubAssembler,
                            TNode_MaybeObject::new_Object(TypedCodeAssemblerVariable_Object::value(result)),
                        ),
                        BinaryOperationFeedback::kSignedSmall as i32,
                        BinaryOperationFeedback::kNumber as i32,
                    ),
                );
            }
        }
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, done);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_lhsisnotsmi);
        let left_pointer = CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(
            &mut CodeAssembler::Cast_Object(&raw mut (*this).base.base_CodeAssembler, left, rt::EMPTY.as_ptr()),
        );
        let feedback_values = CodeStubAssembler_FeedbackValues {
            var_feedback: var_left_feedback,
            maybe_feedback_vector: std::ptr::null::<__Cr_function_fn_73995>(),
            slot: std::ptr::null_mut::<TNode_UintPtrT>(),
            update_mode: update_feedback_mode::kNoFeedback,
            feedback_updater,
        };
        CodeStubAssembler::TaggedPointerToWord32OrBigIntWithFeedback(
            this as *mut CodeStubAssembler,
            __Cr_function_fn_baa93::call(context),
            left_pointer,
            do_number_op,
            var_left_word32,
            if_bigint_mix,
            std::ptr::null_mut::<CodeAssemblerLabel>(),
            var_left_bigint,
            &raw const feedback_values,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, do_number_op);
        TypedCodeAssemblerVariable_Object::op_assign(
            result,
            TNode_Object::new_Number(CodeStubAssembler::BitwiseOp(
                this as *mut CodeStubAssembler,
                TypedCodeAssemblerVariable_Word32T::value(var_left_word32),
                TNode_Word32T::new_Int32T(CodeStubAssembler::SmiToInt32(this as *mut CodeStubAssembler, right_smi)),
                bitwise_op,
            )),
        );
        if !feedback_updater.is_null() {
            let result_type = CodeStubAssembler::SelectSmiConstant(
                this as *mut CodeStubAssembler,
                CodeStubAssembler::TaggedIsSmi(
                    this as *mut CodeStubAssembler,
                    TNode_MaybeObject::new_Object(TypedCodeAssemblerVariable_Object::value(result)),
                ),
                BinaryOperationFeedback::kSignedSmall as i32,
                BinaryOperationFeedback::kNumber as i32,
            );
            TypedCodeAssemblerVariable_Smi::op_assign(
                feedback,
                CodeStubAssembler::SmiOr(
                    this as *mut CodeStubAssembler,
                    result_type,
                    TypedCodeAssemblerVariable_Smi::value(var_left_feedback),
                ),
            );
        }
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, done);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_bigint_mix);
        if !feedback_updater.is_null() {
            // Ensure that the feedback is updated before we throw.
            __Cr_function_fn_964f8::call(
                feedback_updater,
                CodeAssembler::compiler_SmiConstant_Type_Type_667_1740d(
                    &raw mut (*this).base.base_CodeAssembler,
                    BinaryOperationFeedback::kAny,
                ),
            );
        }
        CodeStubAssembler::ThrowTypeError(
            this as *mut CodeStubAssembler,
            __Cr_function_fn_baa93::call(context),
            message_template::kBigIntMixedTypes,
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, done);
        if !feedback_updater.is_null() {
            __Cr_function_fn_964f8::call(feedback_updater, TypedCodeAssemblerVariable_Smi::value(feedback));
        }
        TypedCodeAssemblerVariable_Object::value(result)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryOpAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for BinaryOpAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BinaryOpAssembler) { BinaryOpAssembler::dtor(this) }
}

impl BinaryOpAssembler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn MakeVectorSlotFeedbackUpdater(
        ret: *mut __Cr_function_fn_964f8,
        this: *mut Self,
        slot: TNode_UintPtrT,
        maybe_feedback_vector: *const __Cr_function_fn_73995,
        update_feedback_mode: UpdateFeedbackMode,
    ) {
        __Cr_function_fn_964f8::__Cr_ctor_Lambda_void_Lambda_647_8b0ca(
            ret,
            &mut rt::scoped(BinaryOpAssembler_MakeVectorSlotFeedbackUpdater_Lambda {
                this_: this,
                maybe_feedback_vector: __Cr_function_fn_73995::new(maybe_feedback_vector),
                slot,
                update_feedback_mode,
            })
            .0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryOpAssembler_MakeVectorSlotFeedbackUpdater_Lambda {
    pub this_: *mut BinaryOpAssembler,
    pub maybe_feedback_vector: __Cr_function_fn_73995,
    pub slot: TNode_UintPtrT,
    pub update_feedback_mode: UpdateFeedbackMode,
}

impl rt::Destroy for BinaryOpAssembler_MakeVectorSlotFeedbackUpdater_Lambda {
    #[inline(always)]
    unsafe fn destroy(this: *mut BinaryOpAssembler_MakeVectorSlotFeedbackUpdater_Lambda) {
        BinaryOpAssembler_MakeVectorSlotFeedbackUpdater_Lambda::dtor(this)
    }
}

impl BinaryOpAssembler_MakeVectorSlotFeedbackUpdater_Lambda {
    #[inline]
    pub unsafe fn internal_new_Lambda_ref_77ccd(p1: *const Self) -> Self {
        Self {
            this_: (*p1).this_,
            maybe_feedback_vector: __Cr_function_fn_73995::new(&raw const (*p1).maybe_feedback_vector),
            slot: (*p1).slot,
            update_feedback_mode: (*p1).update_feedback_mode,
        }
    }

    #[inline]
    pub unsafe fn internal_new_Lambda_ref_e6e13(p1: *mut Self) -> Self {
        Self {
            this_: (*p1).this_,
            maybe_feedback_vector: __Cr_function_fn_73995::new(&raw const (*p1).maybe_feedback_vector),
            slot: (*p1).slot,
            update_feedback_mode: (*p1).update_feedback_mode,
        }
    }

    #[inline]
    pub unsafe fn call(this: *const Self, feedback: TNode_Smi) {
        CodeStubAssembler::UpdateFeedback_TNode_HeapObject(
            (*this).this_ as *mut CodeStubAssembler,
            feedback,
            __Cr_function_fn_73995::call(&raw const (*this).maybe_feedback_vector),
            (*this).slot,
            (*this).update_feedback_mode,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_function_fn_73995::dtor(&raw mut (*this).maybe_feedback_vector); }
}

impl BinaryOpAssembler {
    #[inline]
    pub unsafe fn MakeEmbeddedFeedbackUpdater(
        ret: *mut __Cr_function_fn_964f8,
        this: *mut Self,
        bytecode_array: TNode_BytecodeArray,
        feedback_offset: TNode_IntPtrT,
    ) {
        __Cr_function_fn_964f8::__Cr_ctor_Lambda_void_Lambda_647_dd0d4(
            ret,
            BinaryOpAssembler_MakeEmbeddedFeedbackUpdater_Lambda { this_: this, bytecode_array, feedback_offset },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryOpAssembler_MakeEmbeddedFeedbackUpdater_Lambda {
    pub this_: *mut BinaryOpAssembler,
    pub bytecode_array: TNode_BytecodeArray,
    pub feedback_offset: TNode_IntPtrT,
}

impl BinaryOpAssembler_MakeEmbeddedFeedbackUpdater_Lambda {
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

impl BinaryOpAssembler {
    #[inline]
    pub unsafe fn Generate_AddWithFeedback_TNode_UintPtrT(
        this: *mut Self,
        context: *const __Cr_function_fn_baa93,
        left: TNode_Object,
        right: TNode_Object,
        slot: TNode_UintPtrT,
        maybe_feedback_vector: *const __Cr_function_fn_73995,
        update_feedback_mode: UpdateFeedbackMode,
        rhs_known_smi: bool,
    ) -> TNode_Object {
        rt::temp!(t_1, __Cr_function_fn_964f8);
        Self::MakeVectorSlotFeedbackUpdater(t_1.p(), this, slot, maybe_feedback_vector, update_feedback_mode);
        Self::Generate_AddWithFeedback(this, context, left, right, t_1.live(), rhs_known_smi)
    }

    pub unsafe fn Generate_AddWithFeedback_plain(
        p0: *mut Self,
        p1: *const __Cr_function_fn_baa93,
        p2: usize,
        p3: usize,
        p4: *const __Cr_function_fn_964f8,
        p5: bool,
    ) -> TNode_Object {
        Self::Generate_AddWithFeedback(p0, p1, rt::same_bytes(p2), rt::same_bytes(p3), p4, p5)
    }

    pub unsafe fn Generate_AddLhsIsStringConstantInternalizeWithFeedback_plain(
        p0: *mut Self,
        p1: *const __Cr_function_fn_baa93,
        p2: usize,
        p3: usize,
        p4: usize,
        p5: *const __Cr_function_fn_73995,
        p6: UpdateFeedbackMode,
        p7: bool,
    ) -> TNode_Object {
        Self::Generate_AddLhsIsStringConstantInternalizeWithFeedback(
            p0,
            p1,
            rt::same_bytes(p2),
            rt::same_bytes(p3),
            rt::same_bytes(p4),
            p5,
            p6,
            p7,
        )
    }

    pub unsafe fn Generate_AddRhsIsStringConstantInternalizeWithFeedback_plain(
        p0: *mut Self,
        p1: *const __Cr_function_fn_baa93,
        p2: usize,
        p3: usize,
        p4: usize,
        p5: *const __Cr_function_fn_73995,
        p6: UpdateFeedbackMode,
        p7: bool,
    ) -> TNode_Object {
        Self::Generate_AddRhsIsStringConstantInternalizeWithFeedback(
            p0,
            p1,
            rt::same_bytes(p2),
            rt::same_bytes(p3),
            rt::same_bytes(p4),
            p5,
            p6,
            p7,
        )
    }

    pub unsafe fn Generate_SubtractWithFeedback_plain(
        p0: *mut Self,
        p1: *const __Cr_function_fn_baa93,
        p2: usize,
        p3: usize,
        p4: *const __Cr_function_fn_964f8,
        p5: bool,
    ) -> TNode_Object {
        Self::Generate_SubtractWithFeedback(p0, p1, rt::same_bytes(p2), rt::same_bytes(p3), p4, p5)
    }

    pub unsafe fn Generate_MultiplyWithFeedback_plain(
        p0: *mut Self,
        p1: *const __Cr_function_fn_baa93,
        p2: usize,
        p3: usize,
        p4: *const __Cr_function_fn_964f8,
        p5: bool,
    ) -> TNode_Object {
        Self::Generate_MultiplyWithFeedback(p0, p1, rt::same_bytes(p2), rt::same_bytes(p3), p4, p5)
    }

    pub unsafe fn Generate_DivideWithFeedback_plain(
        p0: *mut Self,
        p1: *const __Cr_function_fn_baa93,
        p2: usize,
        p3: usize,
        p4: *const __Cr_function_fn_964f8,
        p5: bool,
    ) -> TNode_Object {
        Self::Generate_DivideWithFeedback(p0, p1, rt::same_bytes(p2), rt::same_bytes(p3), p4, p5)
    }

    pub unsafe fn Generate_ModulusWithFeedback_plain(
        p0: *mut Self,
        p1: *const __Cr_function_fn_baa93,
        p2: usize,
        p3: usize,
        p4: *const __Cr_function_fn_964f8,
        p5: bool,
    ) -> TNode_Object {
        Self::Generate_ModulusWithFeedback(p0, p1, rt::same_bytes(p2), rt::same_bytes(p3), p4, p5)
    }

    pub unsafe fn Generate_ExponentiateWithFeedback_plain(
        p0: *mut Self,
        p1: *const __Cr_function_fn_baa93,
        p2: usize,
        p3: usize,
        p4: *const __Cr_function_fn_964f8,
        p5: bool,
    ) -> TNode_Object {
        Self::Generate_ExponentiateWithFeedback(p0, p1, rt::same_bytes(p2), rt::same_bytes(p3), p4, p5)
    }

    #[inline]
    pub unsafe fn Generate_BitwiseOrWithFeedback(
        this: *mut Self,
        context: *const __Cr_function_fn_baa93,
        left: TNode_Object,
        right: TNode_Object,
        feedback_updater: *const __Cr_function_fn_964f8,
        rhs_known_smi: bool,
    ) -> TNode_Object {
        Self::Generate_BitwiseBinaryOpWithFeedback(
            this,
            operation::kBitwiseOr,
            left,
            right,
            context,
            feedback_updater,
            rhs_known_smi,
        )
    }

    #[inline]
    pub unsafe fn Generate_BitwiseXorWithFeedback(
        this: *mut Self,
        context: *const __Cr_function_fn_baa93,
        left: TNode_Object,
        right: TNode_Object,
        feedback_updater: *const __Cr_function_fn_964f8,
        rhs_known_smi: bool,
    ) -> TNode_Object {
        Self::Generate_BitwiseBinaryOpWithFeedback(
            this,
            operation::kBitwiseXor,
            left,
            right,
            context,
            feedback_updater,
            rhs_known_smi,
        )
    }

    #[inline]
    pub unsafe fn Generate_BitwiseAndWithFeedback(
        this: *mut Self,
        context: *const __Cr_function_fn_baa93,
        left: TNode_Object,
        right: TNode_Object,
        feedback_updater: *const __Cr_function_fn_964f8,
        rhs_known_smi: bool,
    ) -> TNode_Object {
        Self::Generate_BitwiseBinaryOpWithFeedback(
            this,
            operation::kBitwiseAnd,
            left,
            right,
            context,
            feedback_updater,
            rhs_known_smi,
        )
    }

    #[inline]
    pub unsafe fn Generate_ShiftLeftWithFeedback(
        this: *mut Self,
        context: *const __Cr_function_fn_baa93,
        left: TNode_Object,
        right: TNode_Object,
        feedback_updater: *const __Cr_function_fn_964f8,
        rhs_known_smi: bool,
    ) -> TNode_Object {
        Self::Generate_BitwiseBinaryOpWithFeedback(
            this,
            operation::kShiftLeft,
            left,
            right,
            context,
            feedback_updater,
            rhs_known_smi,
        )
    }

    #[inline]
    pub unsafe fn Generate_ShiftRightWithFeedback(
        this: *mut Self,
        context: *const __Cr_function_fn_baa93,
        left: TNode_Object,
        right: TNode_Object,
        feedback_updater: *const __Cr_function_fn_964f8,
        rhs_known_smi: bool,
    ) -> TNode_Object {
        Self::Generate_BitwiseBinaryOpWithFeedback(
            this,
            operation::kShiftRight,
            left,
            right,
            context,
            feedback_updater,
            rhs_known_smi,
        )
    }

    #[inline]
    pub unsafe fn Generate_ShiftRightLogicalWithFeedback(
        this: *mut Self,
        context: *const __Cr_function_fn_baa93,
        left: TNode_Object,
        right: TNode_Object,
        feedback_updater: *const __Cr_function_fn_964f8,
        rhs_known_smi: bool,
    ) -> TNode_Object {
        Self::Generate_BitwiseBinaryOpWithFeedback(
            this,
            operation::kShiftRightLogical,
            left,
            right,
            context,
            feedback_updater,
            rhs_known_smi,
        )
    }

    #[inline]
    pub unsafe fn Generate_BitwiseBinaryOpWithFeedback(
        this: *mut Self,
        bitwise_op: Operation,
        left: TNode_Object,
        right: TNode_Object,
        context: *const __Cr_function_fn_baa93,
        feedback_updater: *const __Cr_function_fn_964f8,
        rhs_known_smi: bool,
    ) -> TNode_Object {
        if rhs_known_smi {
            Self::Generate_BitwiseBinaryOpWithSmiOperandAndOptionalFeedback(
                this,
                bitwise_op,
                left,
                right,
                context,
                feedback_updater,
            )
        } else {
            Self::Generate_BitwiseBinaryOpWithOptionalFeedback(this, bitwise_op, left, right, context, feedback_updater)
        }
    }

    #[inline]
    pub unsafe fn Generate_BitwiseBinaryOp(
        this: *mut Self,
        bitwise_op: Operation,
        left: TNode_Object,
        right: TNode_Object,
        mut context: TNode_Context,
    ) -> TNode_Object {
        rt::temp!(t_1, __Cr_function_fn_baa93);
        __Cr_function_fn_baa93::__Cr_ctor_Lambda_void_Lambda_647_18b77(
            t_1.p(),
            BinaryOpAssembler_Generate_BitwiseBinaryOp_Lambda { context: &raw mut context },
        );
        Self::Generate_BitwiseBinaryOpWithOptionalFeedback(
            this,
            bitwise_op,
            left,
            right,
            t_1.live(),
            std::ptr::null::<__Cr_function_fn_964f8>(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryOpAssembler_Generate_BitwiseBinaryOp_Lambda {
    pub context: *mut TNode_Context,
}

impl BinaryOpAssembler_Generate_BitwiseBinaryOp_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Context { *(*this).context }
}

impl BinaryOpAssembler {
    // Check if output is known to be Smi when both operands of bitwise operation
    // are Smi.
    #[inline]
    pub unsafe fn IsBitwiseOutputKnownSmi(this: *mut Self, bitwise_op: Operation) -> bool {
        match bitwise_op {
            operation::kBitwiseAnd | operation::kBitwiseOr | operation::kBitwiseXor | operation::kShiftRight => true,
            _ => false,
        }
    }
}
