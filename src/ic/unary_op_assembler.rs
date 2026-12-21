// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/ic/unary-op-assembler.cc, src/ic/unary-op-assembler.h

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::functional::{
    ConstructAddClosure, ConstructIncrementOrDecrementClosure, ConstructPickRelatedClosure, __policy_func_86,
    __policy_func_88, __policy_func_96, __policy_storage, function, function_2, function_20, function_27,
};
use crate::lib::initializer_list::initializer_list;
use crate::lib::source_location::source_location;
use crate::src::base::bit_field::{BIT_FIELD_MASK_8, BIT_FIELD_SHIFT_8, BitField};
use crate::src::builtins::copies::lib::source_location::SOURCE_LOCATION_IMPL_70_VALUE;
use crate::src::builtins::copies::src::codegen::tnode::{
    PHI_MACHINE_REPRESENTATION_OF_BIGINT, PHI_MACHINE_REPRESENTATION_OF_FLOAT64_T,
    PHI_MACHINE_REPRESENTATION_OF_HEAP_OBJECT, PHI_MACHINE_REPRESENTATION_OF_SMI,
};
use crate::src::codegen::code_stub_assembler::{
    CodeStubAssembler, EmbeddedFeedbackTraitsBinaryOperationFeedback, FeedbackValues,
};
use crate::src::codegen::tnode::{
    Float64T, IntPtrT, PHI_MACHINE_REPRESENTATION_OF, PHI_MACHINE_REPRESENTATION_OF_NUMBER,
    PHI_MACHINE_REPRESENTATION_OF_OBJECT, TNode, Word32T,
};
use crate::src::common::globals::{BinaryOperationFeedbackType, BranchHint, GotoHint};
use crate::src::common::operation::Operation;
use crate::src::compiler::code_assembler::{
    CodeAssemblerLabel, CodeAssemblerLabelType, CodeAssemblerState, ScopedExceptionHandler, TypedCodeAssemblerVariable,
    cast, cast_2,
};
use crate::src::objects::bigint::BigInt;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::contexts::Context;
use crate::src::objects::feedback_vector::UpdateFeedbackMode;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Oddball;
use crate::src::objects::smi::Smi;
use crate::src::objects::union::Number;
use crate::src::runtime::runtime::FunctionId;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnaryOpAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(UnaryOpAssembler, base: CodeStubAssembler);

impl UnaryOpAssembler {
    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn make_embedded_feedback_updater(
        &self,
        ret: Ptr<function<*const __policy_storage, *mut TNode<Smi>>>,
        bytecode_array: TNode<BytecodeArray>,
        feedback_offset: TNode<IntPtrT>,
    ) {
        *ret.m() = rt::function!(move |feedback: *mut TNode<Smi>| {
            let feedback = *feedback;
            self.update_embedded_feedback::<EmbeddedFeedbackTraitsBinaryOperationFeedback, 4>(
                feedback,
                bytecode_array,
                feedback_offset,
            );
        });
    }
}

impl rt::Destroy for UnaryOpAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnaryOpAssembler) { UnaryOpAssembler::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnaryOpAssemblerImpl {
    pub base: CodeStubAssembler,
}

rt::derives!(UnaryOpAssemblerImpl, base: CodeStubAssembler);

impl UnaryOpAssemblerImpl {
    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn bitwise_not(
        &self,
        context: TNode<Context>,
        value: TNode<Object>,
        feedback_updater: Ptr<function<*const __policy_storage, *mut TNode<Smi>>>,
    ) -> TNode<Object> {
        // TODO(jgruber): Make this implementation more consistent with other unary
        // ops (i.e. have them all use unary_op_with_feedback or some other common
        // mechanism).
        rt::object!(
            TypedCodeAssemblerVariable<Word32T>,
            var_word32 = TypedCodeAssemblerVariable::<Word32T>::construct::<{ PHI_MACHINE_REPRESENTATION_OF as u8 }>(
                self.base_code_assembler.p()
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<Smi>,
            var_feedback = TypedCodeAssemblerVariable::<Smi>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_SMI as u8 }>(
                self.base_code_assembler.p()
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<BigInt>,
            var_bigint = TypedCodeAssemblerVariable::<BigInt>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_BIGINT as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_result = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            if_number =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_bigint = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            out = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        let feedback = FeedbackValues {
            var_feedback,
            maybe_feedback_vector: Ptr::null(),
            slot: Ptr::null(),
            update_mode: UpdateFeedbackMode::NoFeedback,
            feedback_updater,
        };
        self.tagged_to_word32_or_bigint_with_feedback(
            context,
            value,
            if_number,
            var_word32,
            if_bigint,
            Ptr::null(),
            var_bigint,
            feedback.p(),
        );
        // Number case.
        self.bind(if_number);
        var_result.assign(TNode::<Object>::from_t_node_number(
            self.change_int32_to_tagged(self.signed(self.word32_bitwise_not_word32_t(var_word32.value()))),
        ));
        let result_type = self.select_smi_constant(
            self.tagged_is_smi(TNode::from_t_node_object(var_result.value())),
            BinaryOperationFeedbackType::SignedSmall as i32,
            BinaryOperationFeedbackType::Number as i32,
        );
        feedback_updater.call_2(self.smi_or(result_type, var_feedback.value()));
        self.goto(out);
        // BigInt case.
        self.bind(if_bigint);
        feedback_updater.call_2(self.smi_constant_binary_operation_feedback_type(BinaryOperationFeedbackType::BigInt));
        var_result.assign(self.call_runtime_with_2_args_2::<Object, BigInt, Smi>(
            FunctionId::BigIntUnaryOp,
            TNode::from_t_node_context(context),
            var_bigint.value(),
            self.smi_constant_operation(Operation::BitwiseNot),
        ));
        self.goto(out);
        self.bind(out);
        var_result.value()
    }

    #[inline]
    pub unsafe fn decrement(
        &self,
        context: TNode<Context>,
        value: TNode<Object>,
        feedback_updater: Ptr<function<*const __policy_storage, *mut TNode<Smi>>>,
    ) -> TNode<Object> {
        self.increment_or_decrement::<{ Operation::Decrement as u8 }>(context, value, feedback_updater)
    }

    #[inline]
    pub unsafe fn increment(
        &self,
        context: TNode<Context>,
        value: TNode<Object>,
        feedback_updater: Ptr<function<*const __policy_storage, *mut TNode<Smi>>>,
    ) -> TNode<Object> {
        self.increment_or_decrement::<{ Operation::Increment as u8 }>(context, value, feedback_updater)
    }

    #[inline]
    pub unsafe fn negate(
        &self,
        context: TNode<Context>,
        value: TNode<Object>,
        feedback_updater: Ptr<function<*const __policy_storage, *mut TNode<Smi>>>,
    ) -> TNode<Object> {
        rt::scoped!(
            function_27,
            smi_op = rt::function!(move |smi_value: *mut TNode<Smi>,
                                         var_feedback: Ptr<TypedCodeAssemblerVariable<Smi>>,
                                         do_float_op: Ptr<CodeAssemblerLabel>,
                                         var_float: Ptr<TypedCodeAssemblerVariable<Float64T>>|
                  -> TNode<Number> {
                let smi_value = *smi_value;
                rt::object!(
                    TypedCodeAssemblerVariable<Number>,
                    var_result = TypedCodeAssemblerVariable::<Number>::construct::<
                        { PHI_MACHINE_REPRESENTATION_OF_NUMBER as u8 },
                    >(self.base_code_assembler.p())
                );
                rt::object!(
                    if_zero = CodeAssemblerLabel::construct(
                        self.base_code_assembler.p(),
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                rt::object!(
                    if_min_smi = CodeAssemblerLabel::construct(
                        self.base_code_assembler.p(),
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                rt::object!(
                    end = CodeAssemblerLabel::construct(
                        self.base_code_assembler.p(),
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                // Return -0 if operand is 0.
                self.goto_if(
                    TNode::from_t_node(self.smi_equal(smi_value, self.smi_constant_i32(0))),
                    if_zero,
                    GotoHint::None,
                );
                // Special-case the minimum Smi to avoid overflow.
                self.goto_if(
                    TNode::from_t_node(self.smi_equal(smi_value, self.smi_constant_i32(Smi::MIN_VALUE))),
                    if_min_smi,
                    GotoHint::None,
                );
                // Else simply subtract operand from 0.
                self.combine_feedback(var_feedback, BinaryOperationFeedbackType::SignedSmall as i32);
                var_result.assign(TNode::<Number>::from_t_node_smi(self.smi_sub(self.smi_constant_i32(0), smi_value)));
                self.goto(end);
                self.bind(if_zero);
                self.combine_feedback(var_feedback, BinaryOperationFeedbackType::Number as i32);
                var_result.assign(TNode::<Number>::from_t_node_heap_number_read_only(self.minus_zero_constant()));
                self.goto(end);
                self.bind(if_min_smi);
                var_float.assign(self.smi_to_float64(smi_value));
                self.goto(do_float_op);
                self.bind(end);
                var_result.value()
            })
        );
        rt::scoped!(
            function_2<*mut TNode<Float64T>, TNode<Float64T>>,
            float_op = rt::function!(move |float_value: *mut TNode<Float64T>| -> TNode<Float64T> {
                let float_value = *float_value;
                self.float64_neg(float_value)
            })
        );
        rt::object!(
            function_20,
            bigint_op = function_20::construct::<NegateClosure>(NegateClosure { this_: self.p() })
        );
        self.unary_op_with_feedback(context, value, smi_op.p(), float_op.p(), bigint_op, feedback_updater)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NegateClosure {
    pub this_: Ptr<UnaryOpAssemblerImpl>,
}

impl NegateClosure {
    #[inline]
    pub unsafe fn call(&self, context: TNode<Context>, bigint_value: TNode<HeapObject>) -> TNode<BigInt> {
        self.this_.call_builtin_with_arg::<BigInt, HeapObject>(
            builtin::BigIntUnaryMinus,
            TNode::from_t_node_context(context),
            bigint_value,
        )
    }
}

impl UnaryOpAssemblerImpl {
    #[inline]
    pub unsafe fn unary_op_with_feedback(
        &self,
        context: TNode<Context>,
        mut value: TNode<Object>,
        smi_op: Ptr<function_27>,
        float_op: Ptr<function_2<*mut TNode<Float64T>, TNode<Float64T>>>,
        bigint_op: Ptr<function_20>,
        feedback_updater: Ptr<function<*const __policy_storage, *mut TNode<Smi>>>,
    ) -> TNode<Object> {
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_value = TypedCodeAssemblerVariable::<Object>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(value, self.base_code_assembler.p())
        );
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_result = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            TypedCodeAssemblerVariable<Float64T>,
            var_float_value = TypedCodeAssemblerVariable::<Float64T>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_FLOAT64_T as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            TypedCodeAssemblerVariable<Smi>,
            var_feedback = TypedCodeAssemblerVariable::<Smi>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_SMI as u8 },
            >(
                self.smi_constant_binary_operation_feedback_type(BinaryOperationFeedbackType::None),
                self.base_code_assembler.p()
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_exception = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            start = CodeAssemblerLabel::construct_with_vars(
                self.base_code_assembler.p(),
                initializer_list::of(&[var_value.cast(), var_feedback.cast()]),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            end = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            do_float_op = CodeAssemblerLabel::construct_with_merged_variable(
                self.base_code_assembler.p(),
                var_float_value.cast(),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_exception =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        self.goto(start);
        // We might have to try again after ToNumeric conversion.
        self.bind(start);
        {
            rt::object!(
                if_smi =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                if_heapnumber =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                if_oddball =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                if_bigint =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
            );
            rt::object!(
                if_other =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
            );
            value = var_value.value();
            self.goto_if(
                TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(value))),
                if_smi,
                GotoHint::None,
            );
            let value_heap_object = cast!(self, value, Object, HeapObject);
            let map = self.load_map(value_heap_object);
            self.goto_if(
                TNode::from_t_node(self.is_heap_number_map(
                    TNode::from_t_node_map(map),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_70_VALUE.p() }),
                )),
                if_heapnumber,
                GotoHint::None,
            );
            let instance_type = self.load_map_instance_type(map);
            self.goto_if(
                TNode::from_t_node(self.is_bigint_instance_type(TNode::from_t_node_uint16_t(instance_type))),
                if_bigint,
                GotoHint::None,
            );
            self.branch_integral_t(
                TNode::from_t_node(self.instance_type_equal(
                    TNode::from_t_node_uint16_t(instance_type),
                    instance_types::ODDBALL_TYPE as i32,
                )),
                if_oddball,
                if_other,
                BranchHint::None,
            );
            self.bind(if_smi);
            var_result.assign(TNode::<Object>::from_t_node_number(smi_op.call(
                cast!(self, value, Object, Smi),
                var_feedback,
                do_float_op,
                var_float_value,
            )));
            self.goto(end);
            self.bind(if_heapnumber);
            var_float_value.assign(self.load_heap_number_value(value_heap_object));
            self.goto(do_float_op);
            self.bind(if_bigint);
            var_result.assign(TNode::<Object>::from_t_node_heap_object(bigint_op.call(context, value_heap_object)));
            self.combine_feedback(var_feedback, BinaryOperationFeedbackType::BigInt as i32);
            self.goto(end);
            self.bind(if_oddball);
            // We do not require an Or with earlier feedback here because once we
            // convert the value to a number, we cannot reach this path. We can
            // only reach this path on the first pass when the feedback is None.
            self.overwrite_feedback(var_feedback, BinaryOperationFeedbackType::NumberOrOddball as i32);
            var_value.assign(TNode::<Object>::from_t_node_number(
                self.base_torque_generated_exported_macros_assembler.LoadOddballToNumber(cast!(
                    self,
                    value_heap_object,
                    HeapObject,
                    Oddball
                )),
            ));
            self.goto(start);
            self.bind(if_other);
            // We do not require an Or with earlier feedback here because once we
            // convert the value to a number, we cannot reach this path. We can
            // only reach this path on the first pass when the feedback is None.
            self.overwrite_feedback(var_feedback, BinaryOperationFeedbackType::Any as i32);
            {
                rt::object!(
                    handler = ScopedExceptionHandler::construct_code_assembler_label(
                        self.base_code_assembler.p(),
                        if_exception,
                        var_exception
                    )
                );
                var_value.assign(self.call_builtin_with_arg::<Object, HeapObject>(
                    builtin::NonNumberToNumeric,
                    TNode::from_t_node_context(context),
                    value_heap_object,
                ));
            }
            self.goto(start);
        }
        self.bind(if_exception);
        feedback_updater.call_2(var_feedback.value());
        self.call_runtime_with_arg::<Object>(
            FunctionId::ReThrow,
            TNode::from_t_node_context(context),
            var_exception.value(),
        );
        self.unreachable();
        self.bind(do_float_op);
        self.combine_feedback(var_feedback, BinaryOperationFeedbackType::Number as i32);
        var_result.assign(TNode::<Object>::from_t_node_heap_number(
            self.allocate_heap_number_with_value(float_op.call(var_float_value.value())),
        ));
        self.goto(end);
        self.bind(end);
        feedback_updater.call_2(var_feedback.value());
        var_result.value()
    }

    #[inline]
    pub unsafe fn increment_or_decrement<const OPERATION: u8>(
        &self,
        context: TNode<Context>,
        value: TNode<Object>,
        feedback_updater: Ptr<function<*const __policy_storage, *mut TNode<Smi>>>,
    ) -> TNode<Object>
    where
        __policy_func_96:
            ConstructIncrementOrDecrementClosure<OPERATION, UnaryOpAssemblerImplIncrementOrDecrementClosure<OPERATION>>,
        __policy_func_86: ConstructPickRelatedClosure<UnaryOpAssemblerImplIncrementOrDecrementClosure_2<OPERATION>>,
        __policy_func_88: ConstructAddClosure<UnaryOpAssemblerImplIncrementOrDecrementClosure_3<OPERATION>>,
    {
        rt::object!(
            function_27,
            smi_op =
                function_27::construct::<OPERATION>(UnaryOpAssemblerImplIncrementOrDecrementClosure::<OPERATION> {
                    this_: self.p()
                })
        );
        rt::object!(
            function_2<*mut TNode<Float64T>, TNode<Float64T>>,
            float_op =
                function_2::<*mut TNode<Float64T>, TNode<Float64T>>::construct_2::<
                    UnaryOpAssemblerImplIncrementOrDecrementClosure_2<OPERATION>,
                >(UnaryOpAssemblerImplIncrementOrDecrementClosure_2::<OPERATION> { this_: self.p() })
        );
        rt::object!(
            function_20,
            bigint_op = function_20::construct::<UnaryOpAssemblerImplIncrementOrDecrementClosure_3<OPERATION>>(
                UnaryOpAssemblerImplIncrementOrDecrementClosure_3::<OPERATION> { this_: self.p() }
            )
        );
        self.unary_op_with_feedback(context, value, smi_op, float_op, bigint_op, feedback_updater)
    }
}

pub const ADD_VALUE_DECREMENT: i32 = if Operation::Decrement as u8 == Operation::Increment as u8 { 1 } else { -1 };

pub const ADD_VALUE_INCREMENT: i32 = if Operation::Increment as u8 == Operation::Increment as u8 { 1 } else { -1 };

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnaryOpAssemblerImplIncrementOrDecrementClosure<const OPERATION: u8> {
    pub this_: Ptr<UnaryOpAssemblerImpl>,
}

impl<const OPERATION: u8> UnaryOpAssemblerImplIncrementOrDecrementClosure<OPERATION> {
    #[inline]
    pub unsafe fn call<const N: i32>(
        &self,
        smi_value: TNode<Smi>,
        var_feedback: Ptr<TypedCodeAssemblerVariable<Smi>>,
        do_float_op: Ptr<CodeAssemblerLabel>,
        var_float: Ptr<TypedCodeAssemblerVariable<Float64T>>,
    ) -> TNode<Smi> {
        rt::object!(
            if_overflow =
                CodeAssemblerLabel::construct(self.this_.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            out =
                CodeAssemblerLabel::construct(self.this_.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        let result = self.this_.try_smi_add(smi_value, self.this_.smi_constant_i32(N), if_overflow);
        self.this_.combine_feedback(var_feedback, BinaryOperationFeedbackType::SignedSmall as i32);
        self.this_.goto(out);
        self.this_.bind(if_overflow);
        var_float.assign(self.this_.smi_to_float64(smi_value));
        self.this_.goto(do_float_op);
        self.this_.bind(out);
        result
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnaryOpAssemblerImplIncrementOrDecrementClosure_2<const OPERATION: u8> {
    pub this_: Ptr<UnaryOpAssemblerImpl>,
}

impl<const OPERATION: u8> UnaryOpAssemblerImplIncrementOrDecrementClosure_2<OPERATION> {
    #[inline]
    pub unsafe fn call<const N: i32>(&self, float_value: TNode<Float64T>) -> TNode<Float64T> {
        self.this_.float64_add(float_value, self.this_.float64_constant(N as f64))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnaryOpAssemblerImplIncrementOrDecrementClosure_3<const OPERATION: u8> {
    pub this_: Ptr<UnaryOpAssemblerImpl>,
}

impl<const OPERATION: u8> UnaryOpAssemblerImplIncrementOrDecrementClosure_3<OPERATION> {
    #[inline]
    pub unsafe fn call<const N: i32>(
        &self,
        context: TNode<Context>,
        bigint_value: TNode<HeapObject>,
    ) -> TNode<HeapObject> {
        rt::object!(
            TypedCodeAssemblerVariable<HeapObject>,
            var_result = TypedCodeAssemblerVariable::<HeapObject>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_HEAP_OBJECT as u8 },
            >(self.this_.base_code_assembler.p())
        );
        rt::object!(
            if_other =
                CodeAssemblerLabel::construct(self.this_.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            done =
                CodeAssemblerLabel::construct(self.this_.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        // A step of a counter: the value has one digit, and the result, too.
        let bigint = cast_2!(self, bigint_value, HeapObject, BigInt);
        let bitfield = self.this_.load_bigint_bitfield(bigint);
        self.this_.goto_if_not(
            TNode::from_t_node(self.this_.word32_equal_word32_t(
                self.this_.word32_and_2_word32_ts(
                    bitfield,
                    TNode::from_t_node_int32_t(self.this_.int32_constant(BIT_FIELD_MASK_8 as i32)),
                ),
                TNode::from_t_node_int32_t(self.this_.int32_constant(BitField::<u32, 8, 24, u32>::encode::<
                    { BitField::<u32, 8, 24, u32>::MAX },
                    { BIT_FIELD_SHIFT_8 },
                >(1) as i32)),
            )),
            if_other,
            GotoHint::None,
        );
        // Away from zero, or towards it?
        let step = self.this_.select_int_ptr_constant(
            self.this_.is_set_word32::<{ <BitField<bool, 0, 1>>::MASK_BOOL }>(bitfield),
            -if OPERATION as u8 == Operation::Increment as u8 { 1 } else { -1 },
            N,
        );
        let digit = self.this_.unsigned_word_t(TNode::from_t_node_int_ptr_t(self.this_.int_ptr_add(
            self.this_.signed_word_t(TNode::from_t_node_uint_ptr_t(self.this_.load_bigint_digit(bigint, 0))),
            step,
        )));
        // The value was 1 or -1, or the result needs another digit.
        self.this_.goto_if(
            TNode::from_t_node(self.this_.word_equal(
                TNode::from_t_node_uint_ptr_t(digit),
                TNode::from_t_node_uint_ptr_t(self.this_.uint_ptr_constant(0)),
            )),
            if_other,
            GotoHint::None,
        );
        let result = self.this_.allocate_raw_bigint(self.this_.int_ptr_constant(1));
        self.this_.store_bigint_bitfield(result, bitfield);
        self.this_.store_bigint_digit(result, 0, digit);
        var_result.assign(TNode::<HeapObject>::from_t_node_bigint(result));
        self.this_.goto(done);
        self.this_.bind(if_other);
        var_result.assign(cast_2!(
            self,
            self.this_.call_runtime_with_2_args_2::<Object, BigInt, Smi>(
                FunctionId::BigIntUnaryOp,
                TNode::from_t_node_context(context),
                bigint,
                self.this_.smi_constant_operation(Operation::from_raw(OPERATION))
            ),
            Object,
            HeapObject
        ));
        self.this_.goto(done);
        self.this_.bind(done);
        var_result.value()
    }
}

impl rt::Destroy for UnaryOpAssemblerImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnaryOpAssemblerImpl) { UnaryOpAssemblerImpl::destroy(&*this) }
}

impl UnaryOpAssembler {
    pub unsafe fn generate_bitwise_not_with_feedback(
        &self,
        context: TNode<Context>,
        value: TNode<Object>,
        feedback_updater: Ptr<function<*const __policy_storage, *mut TNode<Smi>>>,
    ) -> TNode<Object> {
        rt::object!(a = UnaryOpAssemblerImpl::construct(self.state()));
        a.bitwise_not(context, value, feedback_updater)
    }

    pub unsafe fn generate_decrement_with_feedback(
        &self,
        context: TNode<Context>,
        value: TNode<Object>,
        feedback_updater: Ptr<function<*const __policy_storage, *mut TNode<Smi>>>,
    ) -> TNode<Object> {
        rt::object!(a = UnaryOpAssemblerImpl::construct(self.state()));
        a.decrement(context, value, feedback_updater)
    }

    pub unsafe fn generate_increment_with_feedback(
        &self,
        context: TNode<Context>,
        value: TNode<Object>,
        feedback_updater: Ptr<function<*const __policy_storage, *mut TNode<Smi>>>,
    ) -> TNode<Object> {
        rt::object!(a = UnaryOpAssemblerImpl::construct(self.state()));
        a.increment(context, value, feedback_updater)
    }

    pub unsafe fn generate_negate_with_feedback(
        &self,
        context: TNode<Context>,
        value: TNode<Object>,
        feedback_updater: Ptr<function<*const __policy_storage, *mut TNode<Smi>>>,
    ) -> TNode<Object> {
        rt::object!(a = UnaryOpAssemblerImpl::construct(self.state()));
        a.negate(context, value, feedback_updater)
    }
}
