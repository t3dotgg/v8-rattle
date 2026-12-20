// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/ic/unary-op-assembler.cc, src/ic/unary-op-assembler.h

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::gen_::torque_generated::exported_macros_assembler::TorqueGeneratedExportedMacrosAssembler;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::algorithm::CallWithContext;
use crate::lib::functional::{
    ConstructAddClosure, ConstructAvailableNumberingSystemsClosure, ConstructTestBodyClosure_3, __policy_func_86,
    __policy_func_88, __policy_func_96, __policy_storage, function, function_2, function_20, function_27, function_3,
};
use crate::lib::initializer_list::initializer_list;
use crate::lib::source_location::source_location;
use crate::lib::type_traits::{CallWithArgs, CallWithSeed, CallWithSmiValue};
use crate::src::builtins::copies::lib::source_location::SOURCE_LOCATION_IMPL_1686_VALUE;
use crate::src::builtins::copies::src::codegen::tnode::{
    PHI_MACHINE_REPRESENTATION_OF_BIGINT, PHI_MACHINE_REPRESENTATION_OF_FLOAT64_T, PHI_MACHINE_REPRESENTATION_OF_SMI,
};
use crate::src::codegen::code_stub_assembler::{
    CodeStubAssembler, EmbeddedFeedbackTraitsBinaryOperationFeedback, FeedbackValues,
};
use crate::src::codegen::define_code_stub_assembler_macros::{bind, bind_4};
use crate::src::codegen::tnode::{
    Float64T, Int32T, IntPtrT, IntegralT, PHI_MACHINE_REPRESENTATION_OF, PHI_MACHINE_REPRESENTATION_OF_NUMBER,
    PHI_MACHINE_REPRESENTATION_OF_OBJECT, TNode, UintPtrT, Word32T,
};
use crate::src::common::globals::{BinaryOperationFeedbackType, BranchHint, GotoHint};
use crate::src::common::operation::Operation;
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerCheckedNode, CodeAssemblerLabel, CodeAssemblerLabelType, CodeAssemblerState,
    CodeAssemblerVariable, ScopedExceptionHandler, TypedCodeAssemblerVariable, cast_2,
};
use crate::src::objects::bigint::BigInt;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::contexts::Context;
use crate::src::objects::feedback_vector::UpdateFeedbackMode;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::union::{MaybeObject, Number};
use crate::src::runtime::runtime::FunctionId;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnaryOpAssembler {
    pub base: CodeStubAssembler,
}

impl UnaryOpAssembler {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn make_embedded_feedback_updater(
        ret: *mut function<*const __policy_storage, *mut TNode<Smi>>,
        this: *mut Self,
        bytecode_array: TNode<BytecodeArray>,
        feedback_offset: TNode<IntPtrT>,
    ) {
        function::<*const __policy_storage, *mut TNode<Smi>>::construct::<
            UnaryOpAssemblerMakeEmbeddedFeedbackUpdaterClosure,
        >(
            ret, UnaryOpAssemblerMakeEmbeddedFeedbackUpdaterClosure { this_: this, bytecode_array, feedback_offset }
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnaryOpAssemblerMakeEmbeddedFeedbackUpdaterClosure {
    pub this_: *mut UnaryOpAssembler,
    pub bytecode_array: TNode<BytecodeArray>,
    pub feedback_offset: TNode<IntPtrT>,
}

impl UnaryOpAssemblerMakeEmbeddedFeedbackUpdaterClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, feedback: TNode<Smi>) {
        CodeStubAssembler::update_embedded_feedback::<EmbeddedFeedbackTraitsBinaryOperationFeedback, 4>(
            (*this).this_ as *mut CodeStubAssembler,
            feedback,
            (*this).bytecode_array,
            (*this).feedback_offset,
        );
    }
}

impl rt::Destroy for UnaryOpAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnaryOpAssembler) { UnaryOpAssembler::destroy(this) }
}

rt::forward!(UnaryOpAssemblerMakeEmbeddedFeedbackUpdaterClosure as CallWithArgs<TNode<Smi>, ()>: call(this: *const Self, feedback: TNode<Smi>) = Self::call);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnaryOpAssemblerImpl {
    pub base: CodeStubAssembler,
}

impl UnaryOpAssemblerImpl {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn bitwise_not(
        this: *mut Self,
        context: TNode<Context>,
        value: TNode<Object>,
        feedback_updater: *const function<*const __policy_storage, *mut TNode<Smi>>,
    ) -> TNode<Object> {
        // TODO(jgruber): Make this implementation more consistent with other unary
        // ops (i.e. have them all use unary_op_with_feedback or some other common
        // mechanism).
        rt::object!(
            TypedCodeAssemblerVariable<Word32T>,
            var_word32 = TypedCodeAssemblerVariable::<Word32T>::construct::<{ PHI_MACHINE_REPRESENTATION_OF as u8 }>(
                &raw mut (*this).base.base_code_assembler
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<Smi>,
            var_feedback = TypedCodeAssemblerVariable::<Smi>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_SMI as u8 }>(
                &raw mut (*this).base.base_code_assembler
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<BigInt>,
            var_bigint = TypedCodeAssemblerVariable::<BigInt>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_BIGINT as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_result = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            if_number = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_bigint = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            out = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let feedback = FeedbackValues {
            var_feedback,
            maybe_feedback_vector: std::ptr::null::<function_2<TNode<HeapObject>>>(),
            slot: std::ptr::null_mut::<TNode<UintPtrT>>(),
            update_mode: UpdateFeedbackMode::NoFeedback,
            feedback_updater,
        };
        CodeStubAssembler::tagged_to_word32_or_bigint_with_feedback(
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
        bind!(this, if_number);
        TypedCodeAssemblerVariable::<Object>::assign(
            var_result,
            TNode::<Object>::from_t_node_number(CodeStubAssembler::change_int32_to_tagged(
                this as *mut CodeStubAssembler,
                CodeAssembler::signed(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssembler::word32_bitwise_not_word32_t(
                        &raw mut (*this).base.base_code_assembler,
                        TypedCodeAssemblerVariable::<Word32T>::value(var_word32),
                    ),
                ),
            )),
        );
        let result_type = CodeStubAssembler::select_smi_constant(
            this as *mut CodeStubAssembler,
            CodeStubAssembler::tagged_is_smi(
                this as *mut CodeStubAssembler,
                TNode::<MaybeObject>::from_t_node_object(TypedCodeAssemblerVariable::<Object>::value(var_result)),
            ),
            BinaryOperationFeedbackType::SignedSmall as i32,
            BinaryOperationFeedbackType::Number as i32,
        );
        function::<*const __policy_storage, *mut TNode<Smi>>::call(
            feedback_updater,
            CodeStubAssembler::smi_or(
                this as *mut CodeStubAssembler,
                result_type,
                TypedCodeAssemblerVariable::<Smi>::value(var_feedback),
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, out);
        // BigInt case.
        bind!(this, if_bigint);
        function::<*const __policy_storage, *mut TNode<Smi>>::call(
            feedback_updater,
            CodeAssembler::smi_constant_binary_operation_feedback_type(
                &raw mut (*this).base.base_code_assembler,
                BinaryOperationFeedbackType::BigInt,
            ),
        );
        TypedCodeAssemblerVariable::<Object>::assign(
            var_result,
            CodeAssembler::call_runtime_function_id::<BigInt, Smi, Object>(
                &raw mut (*this).base.base_code_assembler,
                FunctionId::BigIntUnaryOp,
                TNode::<Object>::from_t_node_context(context),
                TypedCodeAssemblerVariable::<BigInt>::value(var_bigint),
                CodeAssembler::smi_constant_operation(&raw mut (*this).base.base_code_assembler, Operation::BitwiseNot),
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, out);
        bind!(this, out);
        TypedCodeAssemblerVariable::<Object>::value(var_result)
    }

    #[inline]
    pub unsafe fn decrement(
        this: *mut Self,
        context: TNode<Context>,
        value: TNode<Object>,
        feedback_updater: *const function<*const __policy_storage, *mut TNode<Smi>>,
    ) -> TNode<Object> {
        Self::increment_or_decrement::<{ Operation::Decrement as u8 }>(this, context, value, feedback_updater)
    }

    #[inline]
    pub unsafe fn increment(
        this: *mut Self,
        context: TNode<Context>,
        value: TNode<Object>,
        feedback_updater: *const function<*const __policy_storage, *mut TNode<Smi>>,
    ) -> TNode<Object> {
        Self::increment_or_decrement::<{ Operation::Increment as u8 }>(this, context, value, feedback_updater)
    }

    #[inline]
    pub unsafe fn negate(
        this: *mut Self,
        context: TNode<Context>,
        value: TNode<Object>,
        feedback_updater: *const function<*const __policy_storage, *mut TNode<Smi>>,
    ) -> TNode<Object> {
        rt::object!(
            function_27,
            smi_op = function_27::construct::<UnaryOpAssemblerImplNegateClosure>(UnaryOpAssemblerImplNegateClosure {
                this_: this
            })
        );
        rt::object!(
            function_3<*mut TNode<Float64T>, TNode<Float64T>>,
            float_op = function_3::<*mut TNode<Float64T>, TNode<Float64T>>::construct_2::<
                UnaryOpAssemblerImplNegateClosure_2,
            >(UnaryOpAssemblerImplNegateClosure_2 { this_: this })
        );
        rt::object!(
            function_20,
            bigint_op =
                function_20::construct::<UnaryOpAssemblerImplNegateClosure_3>(UnaryOpAssemblerImplNegateClosure_3 {
                    this_: this
                })
        );
        Self::unary_op_with_feedback(this, context, value, smi_op, float_op, bigint_op, feedback_updater)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnaryOpAssemblerImplNegateClosure {
    pub this_: *mut UnaryOpAssemblerImpl,
}

impl UnaryOpAssemblerImplNegateClosure {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        smi_value: TNode<Smi>,
        var_feedback: *mut TypedCodeAssemblerVariable<Smi>,
        do_float_op: *mut CodeAssemblerLabel,
        var_float: *mut TypedCodeAssemblerVariable<Float64T>,
    ) -> TNode<Number> {
        rt::object!(
            TypedCodeAssemblerVariable<Number>,
            var_result = TypedCodeAssemblerVariable::<Number>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_NUMBER as u8 },
            >(&raw mut (*(*this).this_).base.base_code_assembler)
        );
        rt::object!(
            if_zero = CodeAssemblerLabel::construct(
                &raw mut (*(*this).this_).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_min_smi = CodeAssemblerLabel::construct(
                &raw mut (*(*this).this_).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            end = CodeAssemblerLabel::construct(
                &raw mut (*(*this).this_).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        // Return -0 if operand is 0.
        CodeAssembler::goto_if(
            &raw mut (*(*this).this_).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::smi_equal(
                (*this).this_ as *mut CodeStubAssembler,
                smi_value,
                CodeAssembler::smi_constant_i32(&raw mut (*(*this).this_).base.base_code_assembler, 0),
            )),
            if_zero,
            GotoHint::None,
        );
        // Special-case the minimum Smi to avoid overflow.
        CodeAssembler::goto_if(
            &raw mut (*(*this).this_).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::smi_equal(
                (*this).this_ as *mut CodeStubAssembler,
                smi_value,
                CodeAssembler::smi_constant_i32(&raw mut (*(*this).this_).base.base_code_assembler, Smi::MIN_VALUE),
            )),
            if_min_smi,
            GotoHint::None,
        );
        // Else simply subtract operand from 0.
        CodeStubAssembler::combine_feedback(
            (*this).this_ as *mut CodeStubAssembler,
            var_feedback,
            BinaryOperationFeedbackType::SignedSmall as i32,
        );
        TypedCodeAssemblerVariable::<Number>::assign(
            var_result,
            TNode::<Number>::from_t_node_smi(CodeStubAssembler::smi_sub(
                (*this).this_ as *mut CodeStubAssembler,
                CodeAssembler::smi_constant_i32(&raw mut (*(*this).this_).base.base_code_assembler, 0),
                smi_value,
            )),
        );
        CodeAssembler::goto(&raw mut (*(*this).this_).base.base_code_assembler, end);
        bind_4!(this, if_zero);
        CodeStubAssembler::combine_feedback(
            (*this).this_ as *mut CodeStubAssembler,
            var_feedback,
            BinaryOperationFeedbackType::Number as i32,
        );
        TypedCodeAssemblerVariable::<Number>::assign(
            var_result,
            TNode::<Number>::from_t_node_heap_number_read_only(CodeStubAssembler::minus_zero_constant(
                (*this).this_ as *mut CodeStubAssembler,
            )),
        );
        CodeAssembler::goto(&raw mut (*(*this).this_).base.base_code_assembler, end);
        bind_4!(this, if_min_smi);
        TypedCodeAssemblerVariable::<Float64T>::assign(
            var_float,
            CodeStubAssembler::smi_to_float64((*this).this_ as *mut CodeStubAssembler, smi_value),
        );
        CodeAssembler::goto(&raw mut (*(*this).this_).base.base_code_assembler, do_float_op);
        bind_4!(this, end);
        TypedCodeAssemblerVariable::<Number>::value(var_result)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnaryOpAssemblerImplNegateClosure_2 {
    pub this_: *mut UnaryOpAssemblerImpl,
}

impl UnaryOpAssemblerImplNegateClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, float_value: TNode<Float64T>) -> TNode<Float64T> {
        CodeAssembler::float64_neg(&raw mut (*(*this).this_).base.base_code_assembler, float_value)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnaryOpAssemblerImplNegateClosure_3 {
    pub this_: *mut UnaryOpAssemblerImpl,
}

impl UnaryOpAssemblerImplNegateClosure_3 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        context: TNode<Context>,
        bigint_value: TNode<HeapObject>,
    ) -> CodeAssemblerCheckedNode<Object, true> {
        CodeAssembler::cast_t_node::<Object>(
            &raw mut (*(*this).this_).base.base_code_assembler,
            CodeAssembler::call_runtime_function_id::<HeapObject, Smi, Object>(
                &raw mut (*(*this).this_).base.base_code_assembler,
                FunctionId::BigIntUnaryOp,
                TNode::<Object>::from_t_node_context(context),
                bigint_value,
                CodeAssembler::smi_constant_operation(
                    &raw mut (*(*this).this_).base.base_code_assembler,
                    Operation::Negate,
                ),
            ),
            rt::EMPTY.as_ptr(),
        )
    }
}

impl UnaryOpAssemblerImpl {
    #[inline]
    pub unsafe fn unary_op_with_feedback(
        this: *mut Self,
        context: TNode<Context>,
        mut value: TNode<Object>,
        smi_op: *const function_27,
        float_op: *const function_3<*mut TNode<Float64T>, TNode<Float64T>>,
        bigint_op: *const function_20,
        feedback_updater: *const function<*const __policy_storage, *mut TNode<Smi>>,
    ) -> TNode<Object> {
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_value = TypedCodeAssemblerVariable::<Object>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(value, &raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_result = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            TypedCodeAssemblerVariable<Float64T>,
            var_float_value = TypedCodeAssemblerVariable::<Float64T>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_FLOAT64_T as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            TypedCodeAssemblerVariable<Smi>,
            var_feedback = TypedCodeAssemblerVariable::<Smi>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_SMI as u8 },
            >(
                CodeAssembler::smi_constant_binary_operation_feedback_type(
                    &raw mut (*this).base.base_code_assembler,
                    BinaryOperationFeedbackType::None
                ),
                &raw mut (*this).base.base_code_assembler
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_exception = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            start = CodeAssemblerLabel::construct_with_vars(
                &raw mut (*this).base.base_code_assembler,
                initializer_list::of(&[
                    var_value as *mut CodeAssemblerVariable,
                    var_feedback as *mut CodeAssemblerVariable
                ]),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            end = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            do_float_op = CodeAssemblerLabel::construct_with_merged_variable(
                &raw mut (*this).base.base_code_assembler,
                var_float_value as *mut CodeAssemblerVariable,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_exception = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, start);
        // We might have to try again after ToNumeric conversion.
        bind!(this, start);
        {
            rt::object!(
                if_smi = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                if_heapnumber = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                if_oddball = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                if_bigint = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::Deferred
                )
            );
            rt::object!(
                if_other = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::Deferred
                )
            );
            value = TypedCodeAssemblerVariable::<Object>::value(var_value);
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                    this as *mut CodeStubAssembler,
                    TNode::<MaybeObject>::from_t_node_object(value),
                )),
                if_smi,
                GotoHint::None,
            );
            let value_heap_object = cast_2!(this, value);
            let map = CodeStubAssembler::load_map(this as *mut CodeStubAssembler, value_heap_object);
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_heap_number_map(
                    this as *mut CodeStubAssembler,
                    TNode::<Object>::from_t_node_map(map),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1686_VALUE.p() }),
                )),
                if_heapnumber,
                GotoHint::None,
            );
            let instance_type = CodeStubAssembler::load_map_instance_type(this as *mut CodeStubAssembler, map);
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_bigint_instance_type(
                    this as *mut CodeStubAssembler,
                    TNode::<Int32T>::from_t_node_uint16_t(instance_type),
                )),
                if_bigint,
                GotoHint::None,
            );
            CodeAssembler::branch_integral_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::instance_type_equal(
                    this as *mut CodeStubAssembler,
                    TNode::<Int32T>::from_t_node_uint16_t(instance_type),
                    instance_types::ODDBALL_TYPE as i32,
                )),
                if_oddball,
                if_other,
                BranchHint::None,
            );
            bind!(this, if_smi);
            TypedCodeAssemblerVariable::<Object>::assign(
                var_result,
                TNode::<Object>::from_t_node_number(function_27::call(
                    smi_op,
                    <CodeAssemblerCheckedNode<Object, true>>::to_smi_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                        &raw mut (*this).base.base_code_assembler,
                        value,
                        rt::EMPTY.as_ptr(),
                    )),
                    var_feedback,
                    do_float_op,
                    var_float_value,
                )),
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, end);
            bind!(this, if_heapnumber);
            TypedCodeAssemblerVariable::<Float64T>::assign(
                var_float_value,
                CodeStubAssembler::load_heap_number_value(this as *mut CodeStubAssembler, value_heap_object),
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, do_float_op);
            bind!(this, if_bigint);
            TypedCodeAssemblerVariable::<Object>::assign(
                var_result,
                TNode::<Object>::from_t_node_heap_object(function_20::call(bigint_op, context, value_heap_object)),
            );
            CodeStubAssembler::combine_feedback(
                this as *mut CodeStubAssembler,
                var_feedback,
                BinaryOperationFeedbackType::BigInt as i32,
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, end);
            bind!(this, if_oddball);
            // We do not require an Or with earlier feedback here because once we
            // convert the value to a number, we cannot reach this path. We can
            // only reach this path on the first pass when the feedback is None.
            CodeStubAssembler::overwrite_feedback(
                this as *mut CodeStubAssembler,
                var_feedback,
                BinaryOperationFeedbackType::NumberOrOddball as i32,
            );
            TypedCodeAssemblerVariable::<Object>::assign(
                var_value,
                TNode::<Object>::from_t_node_number(TorqueGeneratedExportedMacrosAssembler::LoadOddballToNumber(
                    &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                    <CodeAssemblerCheckedNode<HeapObject, true>>::to_oddball_t_node(&mut CodeAssembler::cast_t_node::<
                        HeapObject,
                    >(
                        &raw mut (*this).base.base_code_assembler,
                        value_heap_object,
                        rt::EMPTY.as_ptr(),
                    )),
                )),
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, start);
            bind!(this, if_other);
            // We do not require an Or with earlier feedback here because once we
            // convert the value to a number, we cannot reach this path. We can
            // only reach this path on the first pass when the feedback is None.
            CodeStubAssembler::overwrite_feedback(
                this as *mut CodeStubAssembler,
                var_feedback,
                BinaryOperationFeedbackType::Any as i32,
            );
            {
                rt::object!(
                    handler = ScopedExceptionHandler::construct_code_assembler_label(
                        &raw mut (*this).base.base_code_assembler,
                        if_exception,
                        var_exception
                    )
                );
                TypedCodeAssemblerVariable::<Object>::assign(
                    var_value,
                    CodeAssembler::call_builtin_object::<HeapObject>(
                        &raw mut (*this).base.base_code_assembler,
                        builtin::NonNumberToNumeric,
                        TNode::<Object>::from_t_node_context(context),
                        value_heap_object,
                    ),
                );
            }
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, start);
        }
        bind!(this, if_exception);
        function::<*const __policy_storage, *mut TNode<Smi>>::call(
            feedback_updater,
            TypedCodeAssemblerVariable::<Smi>::value(var_feedback),
        );
        CodeAssembler::call_runtime_object_function_id_2::<Object>(
            &raw mut (*this).base.base_code_assembler,
            FunctionId::ReThrow,
            TNode::<Object>::from_t_node_context(context),
            TypedCodeAssemblerVariable::<Object>::value(var_exception),
        );
        CodeAssembler::unreachable(&raw mut (*this).base.base_code_assembler);
        bind!(this, do_float_op);
        CodeStubAssembler::combine_feedback(
            this as *mut CodeStubAssembler,
            var_feedback,
            BinaryOperationFeedbackType::Number as i32,
        );
        TypedCodeAssemblerVariable::<Object>::assign(
            var_result,
            TNode::<Object>::from_t_node_heap_number(CodeStubAssembler::allocate_heap_number_with_value(
                this as *mut CodeStubAssembler,
                function_3::<*mut TNode<Float64T>, TNode<Float64T>>::call_2(
                    float_op,
                    TypedCodeAssemblerVariable::<Float64T>::value(var_float_value),
                ),
            )),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, end);
        bind!(this, end);
        function::<*const __policy_storage, *mut TNode<Smi>>::call(
            feedback_updater,
            TypedCodeAssemblerVariable::<Smi>::value(var_feedback),
        );
        TypedCodeAssemblerVariable::<Object>::value(var_result)
    }

    #[inline]
    pub unsafe fn increment_or_decrement<const OPERATION: u8>(
        this: *mut Self,
        context: TNode<Context>,
        value: TNode<Object>,
        feedback_updater: *const function<*const __policy_storage, *mut TNode<Smi>>,
    ) -> TNode<Object>
    where
        __policy_func_96: ConstructTestBodyClosure_3<UnaryOpAssemblerImplIncrementOrDecrementClosure<OPERATION>>,
        __policy_func_86:
            ConstructAvailableNumberingSystemsClosure<UnaryOpAssemblerImplIncrementOrDecrementClosure_2<OPERATION>>,
        __policy_func_88: ConstructAddClosure<UnaryOpAssemblerImplIncrementOrDecrementClosure_3<OPERATION>>,
    {
        rt::object!(
            function_27,
            smi_op = function_27::construct::<UnaryOpAssemblerImplIncrementOrDecrementClosure<OPERATION>>(
                UnaryOpAssemblerImplIncrementOrDecrementClosure::<OPERATION> { this_: this }
            )
        );
        rt::object!(
            function_3<*mut TNode<Float64T>, TNode<Float64T>>,
            float_op = function_3::<*mut TNode<Float64T>, TNode<Float64T>>::construct_2::<
                UnaryOpAssemblerImplIncrementOrDecrementClosure_2<OPERATION>,
            >(UnaryOpAssemblerImplIncrementOrDecrementClosure_2::<OPERATION> { this_: this })
        );
        rt::object!(
            function_20,
            bigint_op = function_20::construct::<UnaryOpAssemblerImplIncrementOrDecrementClosure_3<OPERATION>>(
                UnaryOpAssemblerImplIncrementOrDecrementClosure_3::<OPERATION> { this_: this }
            )
        );
        Self::unary_op_with_feedback(this, context, value, smi_op, float_op, bigint_op, feedback_updater)
    }
}

pub const ADD_VALUE_DECREMENT: i32 = if Operation::Decrement as u8 == Operation::Increment as u8 { 1 } else { -1 };

pub const ADD_VALUE_INCREMENT: i32 = if Operation::Increment as u8 == Operation::Increment as u8 { 1 } else { -1 };

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnaryOpAssemblerImplIncrementOrDecrementClosure<const OPERATION: u8> {
    pub this_: *mut UnaryOpAssemblerImpl,
}

impl<const OPERATION: u8> UnaryOpAssemblerImplIncrementOrDecrementClosure<OPERATION> {
    #[inline]
    pub unsafe fn call<const N: i32>(
        this: *const Self,
        smi_value: TNode<Smi>,
        var_feedback: *mut TypedCodeAssemblerVariable<Smi>,
        do_float_op: *mut CodeAssemblerLabel,
        var_float: *mut TypedCodeAssemblerVariable<Float64T>,
    ) -> TNode<Smi> {
        rt::object!(
            if_overflow = CodeAssemblerLabel::construct(
                &raw mut (*(*this).this_).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            out = CodeAssemblerLabel::construct(
                &raw mut (*(*this).this_).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let result = CodeStubAssembler::try_smi_add(
            (*this).this_ as *mut CodeStubAssembler,
            smi_value,
            CodeAssembler::smi_constant_i32(&raw mut (*(*this).this_).base.base_code_assembler, N),
            if_overflow,
        );
        CodeStubAssembler::combine_feedback(
            (*this).this_ as *mut CodeStubAssembler,
            var_feedback,
            BinaryOperationFeedbackType::SignedSmall as i32,
        );
        CodeAssembler::goto(&raw mut (*(*this).this_).base.base_code_assembler, out);
        bind_4!(this, if_overflow);
        TypedCodeAssemblerVariable::<Float64T>::assign(
            var_float,
            CodeStubAssembler::smi_to_float64((*this).this_ as *mut CodeStubAssembler, smi_value),
        );
        CodeAssembler::goto(&raw mut (*(*this).this_).base.base_code_assembler, do_float_op);
        bind_4!(this, out);
        result
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnaryOpAssemblerImplIncrementOrDecrementClosure_2<const OPERATION: u8> {
    pub this_: *mut UnaryOpAssemblerImpl,
}

impl<const OPERATION: u8> UnaryOpAssemblerImplIncrementOrDecrementClosure_2<OPERATION> {
    #[inline]
    pub unsafe fn call<const N: i32>(this: *const Self, float_value: TNode<Float64T>) -> TNode<Float64T> {
        CodeAssembler::float64_add(
            &raw mut (*(*this).this_).base.base_code_assembler,
            float_value,
            CodeAssembler::float64_constant(&raw mut (*(*this).this_).base.base_code_assembler, N as f64),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnaryOpAssemblerImplIncrementOrDecrementClosure_3<const OPERATION: u8> {
    pub this_: *mut UnaryOpAssemblerImpl,
}

impl<const OPERATION: u8> UnaryOpAssemblerImplIncrementOrDecrementClosure_3<OPERATION> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        context: TNode<Context>,
        bigint_value: TNode<HeapObject>,
    ) -> CodeAssemblerCheckedNode<Object, true> {
        CodeAssembler::cast_t_node::<Object>(
            &raw mut (*(*this).this_).base.base_code_assembler,
            CodeAssembler::call_runtime_function_id::<HeapObject, Smi, Object>(
                &raw mut (*(*this).this_).base.base_code_assembler,
                FunctionId::BigIntUnaryOp,
                TNode::<Object>::from_t_node_context(context),
                bigint_value,
                CodeAssembler::smi_constant_operation(
                    &raw mut (*(*this).this_).base.base_code_assembler,
                    Operation::from_raw(OPERATION),
                ),
            ),
            rt::EMPTY.as_ptr(),
        )
    }
}

impl rt::Destroy for UnaryOpAssemblerImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnaryOpAssemblerImpl) { UnaryOpAssemblerImpl::destroy(this) }
}

rt::forward!(UnaryOpAssemblerImplNegateClosure as CallWithSmiValue<TNode<Smi>, *mut TypedCodeAssemblerVariable<Smi>, *mut CodeAssemblerLabel, *mut TypedCodeAssemblerVariable<Float64T>, TNode<Number>, 0>: call(this: *const Self, smi_value: TNode<Smi>, var_feedback: *mut TypedCodeAssemblerVariable<Smi>, do_float_op: *mut CodeAssemblerLabel, var_float: *mut TypedCodeAssemblerVariable<Float64T>) -> TNode<Number> = Self::call);
rt::forward!(UnaryOpAssemblerImplNegateClosure_2 as CallWithSeed<TNode<Float64T>, TNode<Float64T>, 0, 0>: call(this: *const Self, float_value: TNode<Float64T>) -> TNode<Float64T> = Self::call);
rt::forward!(UnaryOpAssemblerImplNegateClosure_3 as CallWithContext<TNode<Context>, TNode<HeapObject>, CodeAssemblerCheckedNode<Object, true>>: call(this: *const Self, context: TNode<Context>, bigint_value: TNode<HeapObject>) -> CodeAssemblerCheckedNode<Object, true> = Self::call);

impl<const OPERATION: u8, const N: i32>
    CallWithSmiValue<
        TNode<Smi>,
        *mut TypedCodeAssemblerVariable<Smi>,
        *mut CodeAssemblerLabel,
        *mut TypedCodeAssemblerVariable<Float64T>,
        TNode<Smi>,
        N,
    > for UnaryOpAssemblerImplIncrementOrDecrementClosure<OPERATION>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        smi_value: TNode<Smi>,
        var_feedback: *mut TypedCodeAssemblerVariable<Smi>,
        do_float_op: *mut CodeAssemblerLabel,
        var_float: *mut TypedCodeAssemblerVariable<Float64T>,
    ) -> TNode<Smi> {
        UnaryOpAssemblerImplIncrementOrDecrementClosure::<OPERATION>::call::<N>(
            this,
            smi_value,
            var_feedback,
            do_float_op,
            var_float,
        )
    }
}

impl<const OPERATION: u8, const N: i32> CallWithSeed<TNode<Float64T>, TNode<Float64T>, 0, N>
    for UnaryOpAssemblerImplIncrementOrDecrementClosure_2<OPERATION>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, float_value: TNode<Float64T>) -> TNode<Float64T> {
        UnaryOpAssemblerImplIncrementOrDecrementClosure_2::<OPERATION>::call::<N>(this, float_value)
    }
}

impl<const OPERATION: u8> CallWithContext<TNode<Context>, TNode<HeapObject>, CodeAssemblerCheckedNode<Object, true>>
    for UnaryOpAssemblerImplIncrementOrDecrementClosure_3<OPERATION>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        context: TNode<Context>,
        bigint_value: TNode<HeapObject>,
    ) -> CodeAssemblerCheckedNode<Object, true> {
        UnaryOpAssemblerImplIncrementOrDecrementClosure_3::<OPERATION>::call(this, context, bigint_value)
    }
}

impl UnaryOpAssembler {
    pub unsafe fn generate_bitwise_not_with_feedback(
        this: *mut Self,
        context: TNode<Context>,
        value: TNode<Object>,
        feedback_updater: *const function<*const __policy_storage, *mut TNode<Smi>>,
    ) -> TNode<Object> {
        rt::object!(
            a = UnaryOpAssemblerImpl::construct(CodeAssembler::state(&raw mut (*this).base.base_code_assembler))
        );
        UnaryOpAssemblerImpl::bitwise_not(a, context, value, feedback_updater)
    }

    pub unsafe fn generate_decrement_with_feedback(
        this: *mut Self,
        context: TNode<Context>,
        value: TNode<Object>,
        feedback_updater: *const function<*const __policy_storage, *mut TNode<Smi>>,
    ) -> TNode<Object> {
        rt::object!(
            a = UnaryOpAssemblerImpl::construct(CodeAssembler::state(&raw mut (*this).base.base_code_assembler))
        );
        UnaryOpAssemblerImpl::decrement(a, context, value, feedback_updater)
    }

    pub unsafe fn generate_increment_with_feedback(
        this: *mut Self,
        context: TNode<Context>,
        value: TNode<Object>,
        feedback_updater: *const function<*const __policy_storage, *mut TNode<Smi>>,
    ) -> TNode<Object> {
        rt::object!(
            a = UnaryOpAssemblerImpl::construct(CodeAssembler::state(&raw mut (*this).base.base_code_assembler))
        );
        UnaryOpAssemblerImpl::increment(a, context, value, feedback_updater)
    }

    pub unsafe fn generate_negate_with_feedback(
        this: *mut Self,
        context: TNode<Context>,
        value: TNode<Object>,
        feedback_updater: *const function<*const __policy_storage, *mut TNode<Smi>>,
    ) -> TNode<Object> {
        rt::object!(
            a = UnaryOpAssemblerImpl::construct(CodeAssembler::state(&raw mut (*this).base.base_code_assembler))
        );
        UnaryOpAssemblerImpl::negate(a, context, value, feedback_updater)
    }
}
