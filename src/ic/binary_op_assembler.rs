// Copyright 2016 the V8 project authors. All rights reserved.
// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/ic/binary-op-assembler.cc, src/ic/binary-op-assembler.h

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::include::v8_maybe::NewWithZone;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::functional::{__policy_storage, function, function_19, function_22, function_3};
use crate::lib::initializer_list::initializer_list;
use crate::lib::optional::{NULLOPT, optional_3};
use crate::lib::source_location::source_location;
use crate::src::base::logging::unreachable;
use crate::src::builtins::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_101_VALUE, SOURCE_LOCATION_IMPL_1107_VALUE, SOURCE_LOCATION_IMPL_1440_VALUE,
    SOURCE_LOCATION_IMPL_1460_VALUE, SOURCE_LOCATION_IMPL_1530_VALUE, SOURCE_LOCATION_IMPL_1882_VALUE,
    SOURCE_LOCATION_IMPL_444_VALUE, SOURCE_LOCATION_IMPL_477_VALUE, SOURCE_LOCATION_IMPL_615_VALUE,
    SOURCE_LOCATION_IMPL_679_VALUE, SOURCE_LOCATION_IMPL_6_VALUE,
};
use crate::src::builtins::copies::src::codegen::tnode::{
    PHI_MACHINE_REPRESENTATION_OF_BIGINT, PHI_MACHINE_REPRESENTATION_OF_FLOAT64_T,
    PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T, PHI_MACHINE_REPRESENTATION_OF_SMI,
};
use crate::src::codegen::code_stub_assembler::{
    CodeStubAssembler, EmbeddedFeedbackTraitsBinaryOperationFeedback, FeedbackValues, LookupMode,
};
use crate::src::codegen::tnode::{
    BoolT, Float64T, IntPtrT, IntegralT, PHI_MACHINE_REPRESENTATION_OF, PHI_MACHINE_REPRESENTATION_OF_NUMBER,
    PHI_MACHINE_REPRESENTATION_OF_OBJECT, PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T, TNode, UintPtrT, Word32T, WordT,
};
use crate::src::common::globals::{
    ADD_STRING_CONSTANT_INTERNALIZE_CACHE_SLOT_OFFSET, AddStringConstantAndInternalizeVariant,
    BinaryOperationFeedbackType, BranchHint, GotoHint,
};
use crate::src::common::message_template::MessageTemplate;
use crate::src::common::operation::Operation;
use crate::src::compiler::code_assembler::{
    CodeAssemblerLabel, CodeAssemblerLabelType, CodeAssemblerState, MessageWithSourceLocation,
    TypedCodeAssemblerVariable, cast,
};
use crate::src::execution::protectors::Protectors;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::contexts::Context;
use crate::src::objects::dictionary::{SimpleNameDictionary, SimpleNameDictionaryShape};
use crate::src::objects::feedback_vector::{FeedbackVector, UpdateFeedbackMode};
use crate::src::objects::hash_table::HashTable;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_objects::JSPrimitiveWrapper;
use crate::src::objects::objects::Object;
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged_index::TaggedIndex;
use crate::src::objects::union::{MaybeObject, Number};
use crate::src::runtime::runtime::FunctionId;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryOpAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(BinaryOpAssembler, base: CodeStubAssembler);

impl BinaryOpAssembler {
    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn make_vector_slot_feedback_updater(
        &self,
        ret: Ptr<function<*const __policy_storage, *mut TNode<Smi>>>,
        slot: TNode<UintPtrT>,
        maybe_feedback_vector: Ptr<function_3<TNode<HeapObject>>>,
        update_feedback_mode: UpdateFeedbackMode,
    ) {
        ret.construct_2::<MakeVectorSlotFeedbackUpdaterClosure, Ptr<MakeVectorSlotFeedbackUpdaterClosure>>(Ptr::to(
            &mut rt::scoped(MakeVectorSlotFeedbackUpdaterClosure {
                this_: self.p(),
                maybe_feedback_vector: function_3::new_copy(maybe_feedback_vector),
                slot,
                update_feedback_mode,
            })
            .0,
        ));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeVectorSlotFeedbackUpdaterClosure {
    pub this_: Ptr<BinaryOpAssembler>,
    pub maybe_feedback_vector: function_3<TNode<HeapObject>>,
    pub slot: TNode<UintPtrT>,
    pub update_feedback_mode: UpdateFeedbackMode,
}

impl MakeVectorSlotFeedbackUpdaterClosure {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self {
            this_: other.this_,
            maybe_feedback_vector: function_3::new_copy(other.maybe_feedback_vector.p()),
            slot: other.slot,
            update_feedback_mode: other.update_feedback_mode,
        }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            this_: other.this_,
            maybe_feedback_vector: function_3::new_copy(other.maybe_feedback_vector.p()),
            slot: other.slot,
            update_feedback_mode: other.update_feedback_mode,
        }
    }

    #[inline]
    pub unsafe fn call(&self, feedback: TNode<Smi>) {
        self.this_.update_feedback_heap_object(
            feedback,
            self.maybe_feedback_vector.call(),
            self.slot,
            self.update_feedback_mode,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.maybe_feedback_vector.destroy(); }
}

impl rt::Destroy for MakeVectorSlotFeedbackUpdaterClosure {
    #[inline(always)]
    unsafe fn destroy(this: *mut MakeVectorSlotFeedbackUpdaterClosure) {
        MakeVectorSlotFeedbackUpdaterClosure::destroy(&*this)
    }
}

impl BinaryOpAssembler {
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

    #[inline]
    pub unsafe fn generate_add_with_feedback_uint_ptr_t(
        &self,
        context: Ptr<function_3<TNode<Context>>>,
        left: TNode<Object>,
        right: TNode<Object>,
        slot: TNode<UintPtrT>,
        maybe_feedback_vector: Ptr<function_3<TNode<HeapObject>>>,
        update_feedback_mode: UpdateFeedbackMode,
        rhs_known_smi: bool,
    ) -> TNode<Object> {
        rt::object!(
            function<*const __policy_storage, *mut TNode<Smi>>,
            t = self.make_vector_slot_feedback_updater(slot, maybe_feedback_vector, update_feedback_mode)
        );
        self.generate_add_with_feedback(context, left, right, t, rhs_known_smi)
    }

    pub unsafe fn generate_add_with_feedback_plain(
        p0: *mut Self,
        p1: *const function_3<TNode<Context>>,
        p2: usize,
        p3: usize,
        p4: *const function<*const __policy_storage, *mut TNode<Smi>>,
        p5: bool,
    ) -> TNode<Object> {
        (*p0).generate_add_with_feedback(Ptr::new(p1), rt::same_bytes(p2), rt::same_bytes(p3), Ptr::new(p4), p5)
    }

    pub unsafe fn generate_add_lhs_is_string_constant_internalize_with_feedback_plain(
        p0: *mut Self,
        p1: *const function_3<TNode<Context>>,
        p2: usize,
        p3: usize,
        p4: usize,
        p5: *const function_3<TNode<HeapObject>>,
        p6: i32,
        p7: bool,
    ) -> TNode<Object> {
        (*p0).generate_add_lhs_is_string_constant_internalize_with_feedback(
            Ptr::new(p1),
            rt::same_bytes(p2),
            rt::same_bytes(p3),
            rt::same_bytes(p4),
            Ptr::new(p5),
            UpdateFeedbackMode::from_raw(p6),
            p7,
        )
    }

    pub unsafe fn generate_add_rhs_is_string_constant_internalize_with_feedback_plain(
        p0: *mut Self,
        p1: *const function_3<TNode<Context>>,
        p2: usize,
        p3: usize,
        p4: usize,
        p5: *const function_3<TNode<HeapObject>>,
        p6: i32,
        p7: bool,
    ) -> TNode<Object> {
        (*p0).generate_add_rhs_is_string_constant_internalize_with_feedback(
            Ptr::new(p1),
            rt::same_bytes(p2),
            rt::same_bytes(p3),
            rt::same_bytes(p4),
            Ptr::new(p5),
            UpdateFeedbackMode::from_raw(p6),
            p7,
        )
    }

    pub unsafe fn generate_subtract_with_feedback_plain(
        p0: *mut Self,
        p1: *const function_3<TNode<Context>>,
        p2: usize,
        p3: usize,
        p4: *const function<*const __policy_storage, *mut TNode<Smi>>,
        p5: bool,
    ) -> TNode<Object> {
        (*p0).generate_subtract_with_feedback(Ptr::new(p1), rt::same_bytes(p2), rt::same_bytes(p3), Ptr::new(p4), p5)
    }

    pub unsafe fn generate_multiply_with_feedback_plain(
        p0: *mut Self,
        p1: *const function_3<TNode<Context>>,
        p2: usize,
        p3: usize,
        p4: *const function<*const __policy_storage, *mut TNode<Smi>>,
        p5: bool,
    ) -> TNode<Object> {
        (*p0).generate_multiply_with_feedback(Ptr::new(p1), rt::same_bytes(p2), rt::same_bytes(p3), Ptr::new(p4), p5)
    }

    pub unsafe fn generate_divide_with_feedback_plain(
        p0: *mut Self,
        p1: *const function_3<TNode<Context>>,
        p2: usize,
        p3: usize,
        p4: *const function<*const __policy_storage, *mut TNode<Smi>>,
        p5: bool,
    ) -> TNode<Object> {
        (*p0).generate_divide_with_feedback(Ptr::new(p1), rt::same_bytes(p2), rt::same_bytes(p3), Ptr::new(p4), p5)
    }

    pub unsafe fn generate_modulus_with_feedback_plain(
        p0: *mut Self,
        p1: *const function_3<TNode<Context>>,
        p2: usize,
        p3: usize,
        p4: *const function<*const __policy_storage, *mut TNode<Smi>>,
        p5: bool,
    ) -> TNode<Object> {
        (*p0).generate_modulus_with_feedback(Ptr::new(p1), rt::same_bytes(p2), rt::same_bytes(p3), Ptr::new(p4), p5)
    }

    pub unsafe fn generate_exponentiate_with_feedback_plain(
        p0: *mut Self,
        p1: *const function_3<TNode<Context>>,
        p2: usize,
        p3: usize,
        p4: *const function<*const __policy_storage, *mut TNode<Smi>>,
        p5: bool,
    ) -> TNode<Object> {
        (*p0).generate_exponentiate_with_feedback(
            Ptr::new(p1),
            rt::same_bytes(p2),
            rt::same_bytes(p3),
            Ptr::new(p4),
            p5,
        )
    }

    #[inline]
    pub unsafe fn generate_bitwise_or_with_feedback(
        &self,
        context: Ptr<function_3<TNode<Context>>>,
        left: TNode<Object>,
        right: TNode<Object>,
        feedback_updater: Ptr<function<*const __policy_storage, *mut TNode<Smi>>>,
        rhs_known_smi: bool,
    ) -> TNode<Object> {
        self.generate_bitwise_binary_op_with_feedback(
            Operation::BitwiseOr,
            left,
            right,
            context,
            feedback_updater,
            rhs_known_smi,
        )
    }

    #[inline]
    pub unsafe fn generate_bitwise_xor_with_feedback(
        &self,
        context: Ptr<function_3<TNode<Context>>>,
        left: TNode<Object>,
        right: TNode<Object>,
        feedback_updater: Ptr<function<*const __policy_storage, *mut TNode<Smi>>>,
        rhs_known_smi: bool,
    ) -> TNode<Object> {
        self.generate_bitwise_binary_op_with_feedback(
            Operation::BitwiseXor,
            left,
            right,
            context,
            feedback_updater,
            rhs_known_smi,
        )
    }

    #[inline]
    pub unsafe fn generate_bitwise_and_with_feedback(
        &self,
        context: Ptr<function_3<TNode<Context>>>,
        left: TNode<Object>,
        right: TNode<Object>,
        feedback_updater: Ptr<function<*const __policy_storage, *mut TNode<Smi>>>,
        rhs_known_smi: bool,
    ) -> TNode<Object> {
        self.generate_bitwise_binary_op_with_feedback(
            Operation::BitwiseAnd,
            left,
            right,
            context,
            feedback_updater,
            rhs_known_smi,
        )
    }

    #[inline]
    pub unsafe fn generate_shift_left_with_feedback(
        &self,
        context: Ptr<function_3<TNode<Context>>>,
        left: TNode<Object>,
        right: TNode<Object>,
        feedback_updater: Ptr<function<*const __policy_storage, *mut TNode<Smi>>>,
        rhs_known_smi: bool,
    ) -> TNode<Object> {
        self.generate_bitwise_binary_op_with_feedback(
            Operation::ShiftLeft,
            left,
            right,
            context,
            feedback_updater,
            rhs_known_smi,
        )
    }

    #[inline]
    pub unsafe fn generate_shift_right_with_feedback(
        &self,
        context: Ptr<function_3<TNode<Context>>>,
        left: TNode<Object>,
        right: TNode<Object>,
        feedback_updater: Ptr<function<*const __policy_storage, *mut TNode<Smi>>>,
        rhs_known_smi: bool,
    ) -> TNode<Object> {
        self.generate_bitwise_binary_op_with_feedback(
            Operation::ShiftRight,
            left,
            right,
            context,
            feedback_updater,
            rhs_known_smi,
        )
    }

    #[inline]
    pub unsafe fn generate_shift_right_logical_with_feedback(
        &self,
        context: Ptr<function_3<TNode<Context>>>,
        left: TNode<Object>,
        right: TNode<Object>,
        feedback_updater: Ptr<function<*const __policy_storage, *mut TNode<Smi>>>,
        rhs_known_smi: bool,
    ) -> TNode<Object> {
        self.generate_bitwise_binary_op_with_feedback(
            Operation::ShiftRightLogical,
            left,
            right,
            context,
            feedback_updater,
            rhs_known_smi,
        )
    }

    #[inline]
    pub unsafe fn generate_bitwise_binary_op_with_feedback(
        &self,
        bitwise_op: Operation,
        left: TNode<Object>,
        right: TNode<Object>,
        context: Ptr<function_3<TNode<Context>>>,
        feedback_updater: Ptr<function<*const __policy_storage, *mut TNode<Smi>>>,
        rhs_known_smi: bool,
    ) -> TNode<Object> {
        if rhs_known_smi {
            self.generate_bitwise_binary_op_with_smi_operand_and_optional_feedback(
                bitwise_op,
                left,
                right,
                context,
                feedback_updater,
            )
        } else {
            self.generate_bitwise_binary_op_with_optional_feedback(bitwise_op, left, right, context, feedback_updater)
        }
    }

    #[inline]
    pub unsafe fn generate_bitwise_binary_op(
        &self,
        bitwise_op: Operation,
        left: TNode<Object>,
        right: TNode<Object>,
        context: TNode<Context>,
    ) -> TNode<Object> {
        self.generate_bitwise_binary_op_with_optional_feedback(
            bitwise_op,
            left,
            right,
            Ptr::to(&mut rt::scoped::<function_3<TNode<Context>>>(rt::function!(move || context)).0),
            Ptr::null(),
        )
    }

    /// Check if output is known to be Smi when both operands of bitwise operation
    /// are Smi.
    #[inline]
    pub unsafe fn is_bitwise_output_known_smi(&self, bitwise_op: Operation) -> bool {
        match bitwise_op {
            Operation::BitwiseAnd | Operation::BitwiseOr | Operation::BitwiseXor | Operation::ShiftRight => true,
            _ => false,
        }
    }
}

impl rt::Destroy for BinaryOpAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BinaryOpAssembler) { BinaryOpAssembler::destroy(&*this) }
}

rt::forward!(MakeVectorSlotFeedbackUpdaterClosure as NewWithZone<Ptr<MakeVectorSlotFeedbackUpdaterClosure>, false, (), (), (), false>: new(other: Ptr<MakeVectorSlotFeedbackUpdaterClosure>) -> Self = Self::new_copy);

#[inline]
pub unsafe fn is_bigint64_op_supported(assembler: Ptr<BinaryOpAssembler>, op: Operation) -> bool {
    assembler.is64()
        && !matches!(
            op,
            Operation::Exponentiate | Operation::ShiftLeft | Operation::ShiftRight | Operation::ShiftRightLogical
        )
}

impl BinaryOpAssembler {
    pub unsafe fn generate_add_with_feedback(
        &self,
        context: Ptr<function_3<TNode<Context>>>,
        lhs: TNode<Object>,
        rhs: TNode<Object>,
        feedback_updater: Ptr<function<*const __policy_storage, *mut TNode<Smi>>>,
        rhs_known_smi: bool,
    ) -> TNode<Object> {
        // Shared entry for floating point addition.
        rt::object!(
            do_fadd = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_lhsisnotnumber =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            check_rhsisoddball =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            call_with_oddball_feedback =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            call_with_any_feedback =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            call_add_stub =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            end = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            bigint = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            bigint64 = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            TypedCodeAssemblerVariable<Float64T>,
            var_fadd_lhs = TypedCodeAssemblerVariable::<Float64T>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_FLOAT64_T as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            TypedCodeAssemblerVariable<Float64T>,
            var_fadd_rhs = TypedCodeAssemblerVariable::<Float64T>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_FLOAT64_T as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            TypedCodeAssemblerVariable<Smi>,
            var_type_feedback = TypedCodeAssemblerVariable::<Smi>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_SMI as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_result = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(self.base_code_assembler.p())
        );
        // Check if the {lhs} is a Smi or a HeapObject.
        rt::object!(
            if_lhsissmi =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        // If rhs is known to be an Smi we want to fast path Smi operation. This is
        // for AddSmi operation. For the normal Add operation, we want to fast path
        // both Smi and Number operations, so this path should not be marked as
        // Deferred.
        rt::object!(
            if_lhsisnotsmi = CodeAssemblerLabel::construct(
                self.base_code_assembler.p(),
                if rhs_known_smi { CodeAssemblerLabelType::Deferred } else { CodeAssemblerLabelType::NonDeferred }
            )
        );
        self.branch_integral_t(
            TNode::from_t_node(self.tagged_is_not_smi(TNode::from_t_node_object(lhs))),
            if_lhsisnotsmi,
            if_lhsissmi,
            BranchHint::None,
        );
        let is_additive_safe_integer_feedback = move |value: TNode<Float64T>| {
            self.select::<BoolT, { PHI_MACHINE_REPRESENTATION_OF as u8 }>(
                self.is_additive_safe_integer_feedback_enabled(),
                Ptr::to(
                    &mut rt::scoped::<function_3<TNode<BoolT>>>(rt::function!(
                        move || self.is_additive_safe_integer(value)
                    ))
                    .0,
                ),
                Ptr::to(
                    &mut rt::scoped::<function_3<TNode<BoolT>>>(rt::function!(move || self.bool_constant(false))).0,
                ),
                BranchHint::None,
            )
        };
        self.bind(if_lhsissmi);
        {
            self.comment_message_with_source_location(MessageWithSourceLocation::new(
                c"lhs is Smi".p(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1107_VALUE.p() }),
            ));
            let lhs_smi = cast!(self, lhs, Object, Smi);
            if !rhs_known_smi {
                // Check if the {rhs} is also a Smi.
                rt::object!(
                    if_rhsissmi = CodeAssemblerLabel::construct(
                        self.base_code_assembler.p(),
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                rt::object!(
                    if_rhsisnotsmi = CodeAssemblerLabel::construct(
                        self.base_code_assembler.p(),
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                self.branch_integral_t(
                    TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(rhs))),
                    if_rhsissmi,
                    if_rhsisnotsmi,
                    BranchHint::None,
                );
                self.bind(if_rhsisnotsmi);
                // Check if the {rhs} is a HeapNumber.
                let rhs_heap_object = cast!(self, rhs, Object, HeapObject);
                self.goto_if_not(
                    TNode::from_t_node(
                        self.base_torque_generated_exported_macros_assembler.IsHeapNumber(rhs_heap_object),
                    ),
                    check_rhsisoddball,
                    GotoHint::None,
                );
                var_fadd_lhs.assign(self.smi_to_float64(lhs_smi));
                var_fadd_rhs.assign(self.load_heap_number_value(rhs_heap_object));
                var_type_feedback.assign(self.select_smi_constant(
                    is_additive_safe_integer_feedback(var_fadd_rhs.value()),
                    BinaryOperationFeedbackType::AdditiveSafeInteger as i32,
                    BinaryOperationFeedbackType::Number as i32,
                ));
                self.goto(do_fadd);
                self.bind(if_rhsissmi);
            }
            self.comment_message_with_source_location(MessageWithSourceLocation::new(
                c"perform smi operation".p(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1440_VALUE.p() }),
            ));
            // If rhs is known to be an Smi we want to fast path Smi operation. This
            // is for AddSmi operation. For the normal Add operation, we want to fast
            // path both Smi and Number operations, so this path should not be marked
            // as Deferred.
            let rhs_smi = cast!(self, rhs, Object, Smi);
            rt::object!(
                if_overflow = CodeAssemblerLabel::construct(
                    self.base_code_assembler.p(),
                    if rhs_known_smi { CodeAssemblerLabelType::Deferred } else { CodeAssemblerLabelType::NonDeferred }
                )
            );
            let smi_result = self.try_smi_add(lhs_smi, rhs_smi, if_overflow);
            // Not overflowed.
            var_type_feedback
                .assign(self.smi_constant_binary_operation_feedback_type(BinaryOperationFeedbackType::SignedSmall));
            feedback_updater.call_2(var_type_feedback.value());
            var_result.assign(TNode::<Object>::from_t_node_smi(smi_result));
            self.goto(end);
            self.bind(if_overflow);
            var_fadd_lhs.assign(self.smi_to_float64(lhs_smi));
            var_fadd_rhs.assign(self.smi_to_float64(rhs_smi));
            var_type_feedback.assign(self.select_smi_constant(
                self.is_additive_safe_integer_feedback_enabled(),
                BinaryOperationFeedbackType::AdditiveSafeInteger as i32,
                BinaryOperationFeedbackType::Number as i32,
            ));
            self.goto(do_fadd);
        }
        self.bind(if_lhsisnotsmi);
        // Check if {lhs} is a HeapNumber.
        let lhs_heap_object = cast!(self, lhs, Object, HeapObject);
        self.goto_if_not(
            TNode::from_t_node(self.base_torque_generated_exported_macros_assembler.IsHeapNumber(lhs_heap_object)),
            if_lhsisnotnumber,
            GotoHint::None,
        );
        if !rhs_known_smi {
            // Check if the {rhs} is Smi.
            rt::object!(
                if_rhsissmi =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                if_rhsisnotsmi =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.branch_integral_t(
                TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(rhs))),
                if_rhsissmi,
                if_rhsisnotsmi,
                BranchHint::None,
            );
            self.bind(if_rhsisnotsmi);
            // Check if the {rhs} is a HeapNumber.
            let rhs_heap_object = cast!(self, rhs, Object, HeapObject);
            self.goto_if_not(
                TNode::from_t_node(self.base_torque_generated_exported_macros_assembler.IsHeapNumber(rhs_heap_object)),
                check_rhsisoddball,
                GotoHint::None,
            );
            var_fadd_lhs.assign(self.load_heap_number_value(lhs_heap_object));
            var_fadd_rhs.assign(self.load_heap_number_value(rhs_heap_object));
            var_type_feedback
                .assign(self.smi_constant_binary_operation_feedback_type(BinaryOperationFeedbackType::Number));
            self.goto_if_not(
                TNode::from_t_node(is_additive_safe_integer_feedback(var_fadd_lhs.value())),
                do_fadd,
                GotoHint::None,
            );
            self.goto_if_not(
                TNode::from_t_node(is_additive_safe_integer_feedback(var_fadd_rhs.value())),
                do_fadd,
                GotoHint::None,
            );
            var_type_feedback.assign(
                self.smi_constant_binary_operation_feedback_type(BinaryOperationFeedbackType::AdditiveSafeInteger),
            );
            self.goto(do_fadd);
            self.bind(if_rhsissmi);
        }
        var_fadd_lhs.assign(self.load_heap_number_value(lhs_heap_object));
        var_fadd_rhs.assign(self.smi_to_float64(cast!(self, rhs, Object, Smi)));
        var_type_feedback.assign(self.select_smi_constant(
            is_additive_safe_integer_feedback(var_fadd_lhs.value()),
            BinaryOperationFeedbackType::AdditiveSafeInteger as i32,
            BinaryOperationFeedbackType::Number as i32,
        ));
        self.goto(do_fadd);
        self.bind(do_fadd);
        {
            let value = self.float64_add(var_fadd_lhs.value(), var_fadd_rhs.value());
            let result = self.allocate_heap_number_with_value(value);
            var_result.assign(TNode::<Object>::from_t_node_heap_number(result));
            rt::object!(
                additive_safe_integer_overflow_check_done =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.goto_if_not(
                TNode::from_t_node(self.is_additive_safe_integer_feedback_enabled()),
                additive_safe_integer_overflow_check_done,
                GotoHint::None,
            );
            self.goto_if_not(
                TNode::from_t_node(self.smi_equal(
                    var_type_feedback.value(),
                    self.smi_constant_binary_operation_feedback_type(BinaryOperationFeedbackType::AdditiveSafeInteger),
                )),
                additive_safe_integer_overflow_check_done,
                GotoHint::None,
            );
            self.goto_if(
                TNode::from_t_node(is_additive_safe_integer_feedback(value)),
                additive_safe_integer_overflow_check_done,
                GotoHint::None,
            );
            var_type_feedback
                .assign(self.smi_constant_binary_operation_feedback_type(BinaryOperationFeedbackType::Number));
            self.goto(additive_safe_integer_overflow_check_done);
            self.bind(additive_safe_integer_overflow_check_done);
            feedback_updater.call_2(var_type_feedback.value());
            self.goto(end);
        }
        self.bind(if_lhsisnotnumber);
        {
            // No checks on rhs are done yet. We just know lhs is not a number or Smi.
            rt::object!(
                if_lhsisoddball =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                if_lhsisnotoddball =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            let lhs_instance_type = self.load_instance_type(cast!(self, lhs, Object, HeapObject));
            let lhs_is_oddball = self.instance_type_equal(
                TNode::from_t_node_uint16_t(lhs_instance_type),
                instance_types::ODDBALL_TYPE as i32,
            );
            self.branch_integral_t(
                TNode::from_t_node(lhs_is_oddball),
                if_lhsisoddball,
                if_lhsisnotoddball,
                BranchHint::None,
            );
            self.bind(if_lhsisoddball);
            self.goto_if(
                TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(rhs))),
                call_with_oddball_feedback,
                GotoHint::None,
            );
            // Check if {rhs} is a HeapNumber.
            self.branch_integral_t(
                TNode::from_t_node(
                    self.base_torque_generated_exported_macros_assembler
                        .IsHeapNumber(cast!(self, rhs, Object, HeapObject)),
                ),
                call_with_oddball_feedback,
                check_rhsisoddball,
                BranchHint::None,
            );
            self.bind(if_lhsisnotoddball);
            // Check if the {rhs} is a smi, and exit the string and bigint check early
            // if it is.
            self.goto_if(
                TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(rhs))),
                call_with_any_feedback,
                GotoHint::None,
            );
            let rhs_heap_object = cast!(self, rhs, Object, HeapObject);
            rt::object!(
                lhs_is_string =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                lhs_is_bigint =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.goto_if(
                TNode::from_t_node(self.is_string_instance_type(TNode::from_t_node_uint16_t(lhs_instance_type))),
                lhs_is_string,
                GotoHint::None,
            );
            self.goto_if(
                TNode::from_t_node(self.is_bigint_instance_type(TNode::from_t_node_uint16_t(lhs_instance_type))),
                lhs_is_bigint,
                GotoHint::None,
            );
            self.goto(call_with_any_feedback);
            self.bind(lhs_is_bigint);
            self.goto_if_not(
                TNode::from_t_node(self.is_bigint(rhs_heap_object)),
                call_with_any_feedback,
                GotoHint::None,
            );
            if self.is64() {
                self.goto_if_large_bigint(cast!(self, lhs, Object, BigInt), bigint);
                self.goto_if_large_bigint(cast!(self, rhs, Object, BigInt), bigint);
                self.goto(bigint64);
            } else {
                self.goto(bigint);
            }
            self.bind(lhs_is_string);
            rt::object!(
                lhs_is_string_rhs_is_not_string =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            let rhs_instance_type = self.load_instance_type(rhs_heap_object);
            // Fast path where both {lhs} and {rhs} are strings. Since {lhs} is a
            // string we no longer need an Oddball check.
            self.goto_if_not(
                TNode::from_t_node(self.is_string_instance_type(TNode::from_t_node_uint16_t(rhs_instance_type))),
                lhs_is_string_rhs_is_not_string,
                GotoHint::None,
            );
            var_type_feedback
                .assign(self.smi_constant_binary_operation_feedback_type(BinaryOperationFeedbackType::String));
            feedback_updater.call_2(var_type_feedback.value());
            var_result.assign(self.call_builtin_with_2_args::<Object, Object, Object>(
                builtin::StringAdd_NoMapCheck,
                TNode::from_t_node_context(context.call()),
                lhs,
                rhs,
            ));
            self.goto(end);
            self.bind(lhs_is_string_rhs_is_not_string);
            self.goto_if_not(
                TNode::<IntegralT>::from_t_node_word32_t(self.is_string_wrapper(rhs_heap_object)),
                call_with_any_feedback,
                GotoHint::None,
            );
            // lhs is a string and rhs is a string wrapper.

            let to_primitive_protector = self.string_wrapper_to_primitive_protector_constant();
            self.goto_if(
                TNode::from_t_node(self.tagged_equal(
                    TNode::from_t_node_object(self.load_object_field(
                        TNode::from_t_node_property_cell(to_primitive_protector),
                        offset_of!(PropertyCell, value) as i32,
                    )),
                    TNode::from_t_node_smi(self.smi_constant_i32(Protectors::PROTECTOR_INVALID)),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_101_VALUE.p() }),
                )),
                call_with_any_feedback,
                GotoHint::None,
            );
            var_type_feedback.assign(
                self.smi_constant_binary_operation_feedback_type(BinaryOperationFeedbackType::StringOrStringWrapper),
            );
            feedback_updater.call_2(var_type_feedback.value());
            let rhs_string = cast!(
                self,
                self.load_js_primitive_wrapper_value(cast!(self, rhs_heap_object, HeapObject, JSPrimitiveWrapper)),
                Object,
                String
            );
            var_result.assign(self.call_builtin_with_2_args::<Object, Object, String>(
                builtin::StringAdd_NoMapCheck,
                TNode::from_t_node_context(context.call()),
                lhs,
                rhs_string,
            ));
            self.goto(end);
        }
        // TODO(v8:12199): Support "string wrapper + string" concatenation too.

        self.bind(check_rhsisoddball);
        // Check if rhs is an oddball. At this point we know lhs is either a
        // Smi or number or oddball and rhs is not a number or Smi.
        let rhs_instance_type = self.load_instance_type(cast!(self, rhs, Object, HeapObject));
        let rhs_is_oddball = self
            .instance_type_equal(TNode::from_t_node_uint16_t(rhs_instance_type), instance_types::ODDBALL_TYPE as i32);
        self.goto_if(TNode::from_t_node(rhs_is_oddball), call_with_oddball_feedback, GotoHint::None);
        self.goto(call_with_any_feedback);
        if self.is64() {
            self.bind(bigint64);
            // Both {lhs} and {rhs} are of BigInt type and can fit in 64-bit
            // registers.
            rt::object!(
                if_overflow =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                TypedCodeAssemblerVariable<UintPtrT>,
                lhs_raw = TypedCodeAssemblerVariable::<UintPtrT>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 },
                >(self.base_code_assembler.p())
            );
            rt::object!(
                TypedCodeAssemblerVariable<UintPtrT>,
                rhs_raw = TypedCodeAssemblerVariable::<UintPtrT>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 },
                >(self.base_code_assembler.p())
            );
            self.bigint_to_raw_bytes_with_var_low(cast!(self, lhs, Object, BigInt), lhs_raw, lhs_raw);
            self.bigint_to_raw_bytes_with_var_low(cast!(self, rhs, Object, BigInt), rhs_raw, rhs_raw);
            var_result.assign(TNode::<Object>::from_t_node_bigint(self.bigint_from_int64(self.try_int_ptr_add(
                self.unchecked_cast_t_node::<IntPtrT, UintPtrT>(lhs_raw.value()),
                self.unchecked_cast_t_node::<IntPtrT, UintPtrT>(rhs_raw.value()),
                if_overflow,
            ))));
            var_type_feedback
                .assign(self.smi_constant_binary_operation_feedback_type(BinaryOperationFeedbackType::BigInt64));
            feedback_updater.call_2(var_type_feedback.value());
            self.goto(end);
            self.bind(if_overflow);
            self.goto(bigint);
        }
        self.bind(bigint);
        {
            // Both {lhs} and {rhs} are of BigInt type.
            rt::object!(
                bigint_too_big =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            var_result.assign(self.call_builtin_with_2_args::<Object, Object, Object>(
                builtin::BigIntAddNoThrow,
                TNode::from_t_node_context(context.call()),
                lhs,
                rhs,
            ));
            // Check for sentinel that signals BigIntTooBig exception.
            self.goto_if(
                TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(var_result.value()))),
                bigint_too_big,
                GotoHint::None,
            );
            var_type_feedback
                .assign(self.smi_constant_binary_operation_feedback_type(BinaryOperationFeedbackType::BigInt));
            feedback_updater.call_2(var_type_feedback.value());
            self.goto(end);
            self.bind(bigint_too_big);
            // Update feedback to prevent deopt loop.
            feedback_updater.call_2(self.smi_constant_binary_operation_feedback_type(BinaryOperationFeedbackType::Any));
            self.throw_range_error(
                context.call(),
                MessageTemplate::BigIntTooBig,
                optional_3::from_nullopt_t(NULLOPT),
                optional_3::from_nullopt_t(NULLOPT),
                optional_3::from_nullopt_t(NULLOPT),
            );
        }
        self.bind(call_with_oddball_feedback);
        var_type_feedback
            .assign(self.smi_constant_binary_operation_feedback_type(BinaryOperationFeedbackType::NumberOrOddball));
        self.goto(call_add_stub);
        self.bind(call_with_any_feedback);
        var_type_feedback.assign(self.smi_constant_binary_operation_feedback_type(BinaryOperationFeedbackType::Any));
        self.goto(call_add_stub);
        self.bind(call_add_stub);
        feedback_updater.call_2(var_type_feedback.value());
        var_result.assign(self.call_builtin_with_2_args::<Object, Object, Object>(
            builtin::Add,
            TNode::from_t_node_context(context.call()),
            lhs,
            rhs,
        ));
        self.goto(end);
        self.bind(end);
        var_result.value()
    }

    pub unsafe fn generate_add_lhs_is_string_constant_internalize_with_feedback(
        &self,
        context: Ptr<function_3<TNode<Context>>>,
        lhs: TNode<Object>,
        rhs: TNode<Object>,
        slot_id: TNode<UintPtrT>,
        maybe_feedback_vector: Ptr<function_3<TNode<HeapObject>>>,
        update_feedback_mode: UpdateFeedbackMode,
        rhs_known_smi: bool,
    ) -> TNode<Object> {
        self.generate_add_string_constant_internalize_with_feedback(
            context,
            lhs,
            rhs,
            slot_id,
            maybe_feedback_vector,
            update_feedback_mode,
            rhs_known_smi,
            AddStringConstantAndInternalizeVariant::LhsIsStringConstant,
        )
    }

    pub unsafe fn generate_add_rhs_is_string_constant_internalize_with_feedback(
        &self,
        context: Ptr<function_3<TNode<Context>>>,
        lhs: TNode<Object>,
        rhs: TNode<Object>,
        slot_id: TNode<UintPtrT>,
        maybe_feedback_vector: Ptr<function_3<TNode<HeapObject>>>,
        update_feedback_mode: UpdateFeedbackMode,
        rhs_known_smi: bool,
    ) -> TNode<Object> {
        self.generate_add_string_constant_internalize_with_feedback(
            context,
            lhs,
            rhs,
            slot_id,
            maybe_feedback_vector,
            update_feedback_mode,
            rhs_known_smi,
            AddStringConstantAndInternalizeVariant::RhsIsStringConstant,
        )
    }

    pub unsafe fn generate_add_string_constant_internalize_with_feedback(
        &self,
        context: Ptr<function_3<TNode<Context>>>,
        mut lhs: TNode<Object>,
        mut rhs: TNode<Object>,
        slot_id: TNode<UintPtrT>,
        maybe_feedback_vector: Ptr<function_3<TNode<HeapObject>>>,
        update_feedback_mode: UpdateFeedbackMode,
        rhs_known_smi: bool,
        as_variant: AddStringConstantAndInternalizeVariant,
    ) -> TNode<Object> {
        rt::object!(
            call_with_any_feedback =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            call_add_stub =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            slow = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            end = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            TypedCodeAssemblerVariable<Smi>,
            var_type_feedback = TypedCodeAssemblerVariable::<Smi>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_SMI as u8 },
            >(
                self.smi_constant_binary_operation_feedback_type(BinaryOperationFeedbackType::Any),
                self.base_code_assembler.p()
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_result = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(self.base_code_assembler.p())
        );
        let other_operand = *if matches!(as_variant, AddStringConstantAndInternalizeVariant::LhsIsStringConstant) {
            rhs.p()
        } else {
            lhs.p()
        };
        // Either lhs or rhs is an internalized string constant. Since our cache is
        // stored in the feedback vector and is thus specific to a particular
        // bytecode, we can ignore the constant and use the other parameter as the
        // cache key instead. This is our optimization:
        //
        //   Instead of: return Internalize(lhs + rhs)
        //   .. we do:   return cache[rhs]  // .. (or lhs) if possible.
        // We need the cache slot for our optimization. Without it, delegate to the
        // generic Add logic.
        {
            rt::object!(
                next = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.goto_if_not(
                TNode::from_t_node(self.is_undefined(
                    TNode::from_t_node_heap_object(maybe_feedback_vector.call()),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_679_VALUE.p() }),
                )),
                next,
                GotoHint::None,
            );
            // TODO(jgruber): This could be a builtin call. Add a builtin that expects
            // a possibly-undefined feedback vector.
            var_result.assign(self.generate_add_with_feedback_uint_ptr_t(
                context,
                lhs,
                rhs,
                slot_id,
                maybe_feedback_vector,
                update_feedback_mode,
                rhs_known_smi,
            ));
            self.goto(end);
            self.bind(next);
        }
        let fv = cast!(self, maybe_feedback_vector.call(), HeapObject, FeedbackVector);
        // Ensure other_operand is internalized so we can query the cache.
        // TODO(jgruber): We could TryInternalize in CSA.
        {
            rt::object!(
                set_feedback_to_any_then_slow =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                next = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.goto_if(
                TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(other_operand))),
                set_feedback_to_any_then_slow,
                GotoHint::None,
            );
            let itype = self.load_instance_type(cast!(self, other_operand, Object, HeapObject));
            self.goto_if_not(
                TNode::from_t_node(self.is_string_instance_type(TNode::from_t_node_uint16_t(itype))),
                set_feedback_to_any_then_slow,
                GotoHint::None,
            );
            var_type_feedback
                .assign(self.smi_constant_binary_operation_feedback_type(BinaryOperationFeedbackType::String));
            self.update_feedback_heap_object(
                var_type_feedback.value(),
                maybe_feedback_vector.call(),
                slot_id,
                update_feedback_mode,
            );
            self.goto_if_not(
                TNode::from_t_node(self.is_internalized_string_instance_type(TNode::from_t_node_uint16_t(itype))),
                slow,
                GotoHint::None,
            );
            self.goto(next);
            self.bind(set_feedback_to_any_then_slow);
            var_type_feedback
                .assign(self.smi_constant_binary_operation_feedback_type(BinaryOperationFeedbackType::Any));
            self.update_feedback_heap_object(
                var_type_feedback.value(),
                maybe_feedback_vector.call(),
                slot_id,
                update_feedback_mode,
            );
            self.goto(slow);
            self.bind(next);
        }
        let other_operand_internalized = cast!(self, other_operand, Object, String);
        // Get or create the cache object.
        let cache: TNode<SimpleNameDictionary> = {
            rt::object!(
                next = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                TypedCodeAssemblerVariable<Object>,
                var_maybe_cache = TypedCodeAssemblerVariable::<Object>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
                >(self.base_code_assembler.p())
            );
            var_maybe_cache.assign(cast!(
                self,
                self.load_feedback_vector_slot::<UintPtrT>(
                    fv,
                    self.uint_ptr_add(slot_id, self.uint_ptr_constant(SLOT_OFFSET as usize)),
                    0
                ),
                MaybeObject,
                Object
            ));
            self.goto_if(
                TNode::from_t_node(self.tagged_not_equal(
                    TNode::from_t_node_object(var_maybe_cache.value()),
                    TNode::from_t_node_symbol_read_only(self.uninitialized_symbol_constant()),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_444_VALUE.p() }),
                )),
                next,
                GotoHint::None,
            );
            var_maybe_cache
                .assign(TNode::<Object>::from_t_node_simple_name_dictionary(self.allocate_simple_name_dictionary(1)));
            self.goto(next);
            self.bind(next);
            cast!(self, var_maybe_cache.value(), Object, SimpleNameDictionary)
        };
        {
            // TODO(jgruber): Fill the cache in CSA.
            rt::object!(
                TypedCodeAssemblerVariable<IntPtrT>,
                var_entry = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                >(self.base_code_assembler.p())
            );
            rt::object!(
                index_found = CodeAssemblerLabel::construct_with_vars(
                    self.base_code_assembler.p(),
                    initializer_list::of(&[var_entry.cast()]),
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            self.name_dictionary_lookup::<SimpleNameDictionary, { HashTable::<SimpleNameDictionary, SimpleNameDictionaryShape>::ENTRY_SIZE }, { HashTable::<SimpleNameDictionary, SimpleNameDictionaryShape>::ELEMENTS_START_INDEX }, { SimpleNameDictionaryShape::MATCH_NEEDS_HOLE_CHECK }>(cache, TNode::from_t_node_string(other_operand_internalized), index_found, var_entry, slow, LookupMode::FindExisting);
            self.bind(index_found);
            var_result.assign(self.load_value_by_key_index_container::<SimpleNameDictionary, { SimpleNameDictionary::ENTRY_VALUE_INDEX }>(cache, var_entry.value()));
            self.goto(end);
        }
        self.bind(slow);
        let target: FunctionId = if matches!(as_variant, AddStringConstantAndInternalizeVariant::LhsIsStringConstant) {
            FunctionId::StringAdd_LhsIsStringConstant_Internalize
        } else {
            FunctionId::StringAdd_RhsIsStringConstant_Internalize
        };
        var_result.assign(self.call_runtime_object_function_id_object::<HeapObject, TaggedIndex>(
            target,
            TNode::from_t_node_context(context.call()),
            lhs,
            rhs,
            maybe_feedback_vector.call(),
            self.int_ptr_to_tagged_index(self.signed_word_t(TNode::from_t_node_uint_ptr_t(slot_id))),
        ));
        self.goto(end);
        self.bind(end);
        var_result.value()
    }
}

pub const SLOT_OFFSET: i32 = ADD_STRING_CONSTANT_INTERNALIZE_CACHE_SLOT_OFFSET;

impl BinaryOpAssembler {
    pub unsafe fn generate_binary_operation_with_feedback(
        &self,
        context: Ptr<function_3<TNode<Context>>>,
        lhs: TNode<Object>,
        rhs: TNode<Object>,
        feedback_updater: Ptr<function<*const __policy_storage, *mut TNode<Smi>>>,
        smi_operation: Ptr<function_22>,
        float_operation: Ptr<function_19>,
        op: Operation,
        rhs_known_smi: bool,
    ) -> TNode<Object> {
        rt::object!(
            do_float_operation =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            end = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            call_stub =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            check_rhsisoddball =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            call_with_any_feedback =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_lhsisnotnumber =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            if_both_bigint =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            if_both_bigint64 =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            TypedCodeAssemblerVariable<Float64T>,
            var_float_lhs = TypedCodeAssemblerVariable::<Float64T>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_FLOAT64_T as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            TypedCodeAssemblerVariable<Float64T>,
            var_float_rhs = TypedCodeAssemblerVariable::<Float64T>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_FLOAT64_T as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            TypedCodeAssemblerVariable<Smi>,
            var_type_feedback = TypedCodeAssemblerVariable::<Smi>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_SMI as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_result = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            if_lhsissmi =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        // If rhs is known to be an Smi (in the SubSmi, MulSmi, DivSmi, ModSmi
        // bytecode handlers) we want to fast path Smi operation. For the normal
        // operation, we want to fast path both Smi and Number operations, so this
        // path should not be marked as Deferred.
        rt::object!(
            if_lhsisnotsmi = CodeAssemblerLabel::construct(
                self.base_code_assembler.p(),
                if rhs_known_smi { CodeAssemblerLabelType::Deferred } else { CodeAssemblerLabelType::NonDeferred }
            )
        );
        self.branch_integral_t(
            TNode::from_t_node(self.tagged_is_not_smi(TNode::from_t_node_object(lhs))),
            if_lhsisnotsmi,
            if_lhsissmi,
            BranchHint::None,
        );
        // Check if the {lhs} is a Smi or a HeapObject.
        self.bind(if_lhsissmi);
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"lhs is Smi".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1530_VALUE.p() }),
        ));
        let lhs_smi = cast!(self, lhs, Object, Smi);
        if !rhs_known_smi {
            // Check if the {rhs} is also a Smi.
            rt::object!(
                if_rhsissmi =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                if_rhsisnotsmi =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.branch_integral_t(
                TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(rhs))),
                if_rhsissmi,
                if_rhsisnotsmi,
                BranchHint::None,
            );
            self.bind(if_rhsisnotsmi);
            // Check if {rhs} is a HeapNumber.
            let rhs_heap_object = cast!(self, rhs, Object, HeapObject);
            self.goto_if_not(
                TNode::from_t_node(self.base_torque_generated_exported_macros_assembler.IsHeapNumber(rhs_heap_object)),
                check_rhsisoddball,
                GotoHint::None,
            );
            // Perform a floating point operation.
            var_float_lhs.assign(self.smi_to_float64(lhs_smi));
            var_float_rhs.assign(self.load_heap_number_value(rhs_heap_object));
            self.goto(do_float_operation);
            self.bind(if_rhsissmi);
        }
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"perform smi operation".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_6_VALUE.p() }),
        ));
        var_result.assign(smi_operation.call(lhs_smi, cast!(self, rhs, Object, Smi), var_type_feedback));
        feedback_updater.call_2(var_type_feedback.value());
        self.goto(end);
        self.bind(if_lhsisnotsmi);
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"lhs is not Smi".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1460_VALUE.p() }),
        ));
        // Check if the {lhs} is a HeapNumber.
        let lhs_heap_object = cast!(self, lhs, Object, HeapObject);
        self.goto_if_not(
            TNode::from_t_node(self.base_torque_generated_exported_macros_assembler.IsHeapNumber(lhs_heap_object)),
            if_lhsisnotnumber,
            GotoHint::None,
        );
        if !rhs_known_smi {
            // Check if the {rhs} is a Smi.
            rt::object!(
                if_rhsissmi =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                if_rhsisnotsmi =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.branch_integral_t(
                TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(rhs))),
                if_rhsissmi,
                if_rhsisnotsmi,
                BranchHint::None,
            );
            self.bind(if_rhsisnotsmi);
            // Check if the {rhs} is a HeapNumber.
            let rhs_heap_object = cast!(self, rhs, Object, HeapObject);
            self.goto_if_not(
                TNode::from_t_node(self.base_torque_generated_exported_macros_assembler.IsHeapNumber(rhs_heap_object)),
                check_rhsisoddball,
                GotoHint::None,
            );
            // Perform a floating point operation.
            var_float_lhs.assign(self.load_heap_number_value(lhs_heap_object));
            var_float_rhs.assign(self.load_heap_number_value(rhs_heap_object));
            self.goto(do_float_operation);
            self.bind(if_rhsissmi);
        }
        // Perform floating point operation.
        var_float_lhs.assign(self.load_heap_number_value(lhs_heap_object));
        var_float_rhs.assign(self.smi_to_float64(cast!(self, rhs, Object, Smi)));
        self.goto(do_float_operation);
        self.bind(do_float_operation);
        var_type_feedback.assign(self.smi_constant_binary_operation_feedback_type(BinaryOperationFeedbackType::Number));
        feedback_updater.call_2(var_type_feedback.value());
        let lhs_value = var_float_lhs.value();
        let rhs_value = var_float_rhs.value();
        let value = float_operation.call(lhs_value, rhs_value);
        var_result.assign(TNode::<Object>::from_t_node_heap_number(self.allocate_heap_number_with_value(value)));
        self.goto(end);
        self.bind(if_lhsisnotnumber);
        {
            // No checks on rhs are done yet. We just know lhs is not a number or Smi.
            rt::object!(
                if_left_bigint =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                if_left_oddball =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            let lhs_instance_type = self.load_instance_type(cast!(self, lhs, Object, HeapObject));
            self.goto_if(
                TNode::from_t_node(self.is_bigint_instance_type(TNode::from_t_node_uint16_t(lhs_instance_type))),
                if_left_bigint,
                GotoHint::None,
            );
            let lhs_is_oddball = self.instance_type_equal(
                TNode::from_t_node_uint16_t(lhs_instance_type),
                instance_types::ODDBALL_TYPE as i32,
            );
            self.branch_integral_t(
                TNode::from_t_node(lhs_is_oddball),
                if_left_oddball,
                call_with_any_feedback,
                BranchHint::None,
            );
            self.bind(if_left_oddball);
            {
                rt::object!(
                    if_rhsissmi = CodeAssemblerLabel::construct(
                        self.base_code_assembler.p(),
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                rt::object!(
                    if_rhsisnotsmi = CodeAssemblerLabel::construct(
                        self.base_code_assembler.p(),
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                self.branch_integral_t(
                    TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(rhs))),
                    if_rhsissmi,
                    if_rhsisnotsmi,
                    BranchHint::None,
                );
                self.bind(if_rhsissmi);
                var_type_feedback.assign(
                    self.smi_constant_binary_operation_feedback_type(BinaryOperationFeedbackType::NumberOrOddball),
                );
                self.goto(call_stub);
                self.bind(if_rhsisnotsmi);
                // Check if {rhs} is a HeapNumber.
                self.goto_if_not(
                    TNode::from_t_node(
                        self.base_torque_generated_exported_macros_assembler
                            .IsHeapNumber(cast!(self, rhs, Object, HeapObject)),
                    ),
                    check_rhsisoddball,
                    GotoHint::None,
                );
                var_type_feedback.assign(
                    self.smi_constant_binary_operation_feedback_type(BinaryOperationFeedbackType::NumberOrOddball),
                );
                self.goto(call_stub);
            }
            self.bind(if_left_bigint);
            self.goto_if(
                TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(rhs))),
                call_with_any_feedback,
                GotoHint::None,
            );
            self.goto_if_not(
                TNode::from_t_node(self.is_bigint(cast!(self, rhs, Object, HeapObject))),
                call_with_any_feedback,
                GotoHint::None,
            );
            if is_bigint64_op_supported(self.p(), op) {
                self.goto_if_large_bigint(cast!(self, lhs, Object, BigInt), if_both_bigint);
                self.goto_if_large_bigint(cast!(self, rhs, Object, BigInt), if_both_bigint);
                self.goto(if_both_bigint64);
            } else {
                self.goto(if_both_bigint);
            }
        }
        self.bind(check_rhsisoddball);
        // Check if rhs is an oddball. At this point we know lhs is either a
        // Smi or number or oddball and rhs is not a number or Smi.
        let rhs_instance_type = self.load_instance_type(cast!(self, rhs, Object, HeapObject));
        let rhs_is_oddball = self
            .instance_type_equal(TNode::from_t_node_uint16_t(rhs_instance_type), instance_types::ODDBALL_TYPE as i32);
        self.goto_if_not(TNode::from_t_node(rhs_is_oddball), call_with_any_feedback, GotoHint::None);
        var_type_feedback
            .assign(self.smi_constant_binary_operation_feedback_type(BinaryOperationFeedbackType::NumberOrOddball));
        self.goto(call_stub);
        if is_bigint64_op_supported(self.p(), op) {
            self.bind(if_both_bigint64);
            var_type_feedback
                .assign(self.smi_constant_binary_operation_feedback_type(BinaryOperationFeedbackType::BigInt64));
            feedback_updater.call_2(var_type_feedback.value());
            rt::object!(
                TypedCodeAssemblerVariable<UintPtrT>,
                lhs_raw = TypedCodeAssemblerVariable::<UintPtrT>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 },
                >(self.base_code_assembler.p())
            );
            rt::object!(
                TypedCodeAssemblerVariable<UintPtrT>,
                rhs_raw = TypedCodeAssemblerVariable::<UintPtrT>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 },
                >(self.base_code_assembler.p())
            );
            self.bigint_to_raw_bytes_with_var_low(cast!(self, lhs, Object, BigInt), lhs_raw, lhs_raw);
            self.bigint_to_raw_bytes_with_var_low(cast!(self, rhs, Object, BigInt), rhs_raw, rhs_raw);
            match op {
                Operation::Subtract => {
                    var_result.assign(TNode::<Object>::from_t_node_bigint(self.bigint_from_int64(
                        self.try_int_ptr_sub(
                            self.unchecked_cast_t_node::<IntPtrT, UintPtrT>(lhs_raw.value()),
                            self.unchecked_cast_t_node::<IntPtrT, UintPtrT>(rhs_raw.value()),
                            if_both_bigint,
                        ),
                    )));
                    self.goto(end);
                }
                Operation::Multiply => {
                    var_result.assign(TNode::<Object>::from_t_node_bigint(self.bigint_from_int64(
                        self.try_int_ptr_mul(
                            self.unchecked_cast_t_node::<IntPtrT, UintPtrT>(lhs_raw.value()),
                            self.unchecked_cast_t_node::<IntPtrT, UintPtrT>(rhs_raw.value()),
                            if_both_bigint,
                        ),
                    )));
                    self.goto(end);
                }
                Operation::Divide => {
                    // No need to check overflow because INT_MIN is excluded
                    // from the range of small BigInts.
                    rt::object!(
                        if_div_zero = CodeAssemblerLabel::construct(
                            self.base_code_assembler.p(),
                            CodeAssemblerLabelType::NonDeferred
                        )
                    );
                    var_result.assign(TNode::<Object>::from_t_node_bigint(self.bigint_from_int64(
                        self.try_int_ptr_div(
                            self.unchecked_cast_t_node::<IntPtrT, UintPtrT>(lhs_raw.value()),
                            self.unchecked_cast_t_node::<IntPtrT, UintPtrT>(rhs_raw.value()),
                            if_div_zero,
                        ),
                    )));
                    self.goto(end);
                    self.bind(if_div_zero);
                    // Update feedback to prevent deopt loop.
                    feedback_updater
                        .call_2(self.smi_constant_binary_operation_feedback_type(BinaryOperationFeedbackType::Any));
                    self.throw_range_error(
                        context.call(),
                        MessageTemplate::BigIntDivZero,
                        optional_3::from_nullopt_t(NULLOPT),
                        optional_3::from_nullopt_t(NULLOPT),
                        optional_3::from_nullopt_t(NULLOPT),
                    );
                }
                Operation::Modulus => {
                    rt::object!(
                        if_div_zero = CodeAssemblerLabel::construct(
                            self.base_code_assembler.p(),
                            CodeAssemblerLabelType::NonDeferred
                        )
                    );
                    var_result.assign(TNode::<Object>::from_t_node_bigint(self.bigint_from_int64(
                        self.try_int_ptr_mod(
                            self.unchecked_cast_t_node::<IntPtrT, UintPtrT>(lhs_raw.value()),
                            self.unchecked_cast_t_node::<IntPtrT, UintPtrT>(rhs_raw.value()),
                            if_div_zero,
                        ),
                    )));
                    self.goto(end);
                    self.bind(if_div_zero);
                    // Update feedback to prevent deopt loop.
                    feedback_updater
                        .call_2(self.smi_constant_binary_operation_feedback_type(BinaryOperationFeedbackType::Any));
                    self.throw_range_error(
                        context.call(),
                        MessageTemplate::BigIntDivZero,
                        optional_3::from_nullopt_t(NULLOPT),
                        optional_3::from_nullopt_t(NULLOPT),
                        optional_3::from_nullopt_t(NULLOPT),
                    );
                }
                _ => {
                    unreachable!();
                }
            }
        }
        self.bind(if_both_bigint);
        var_type_feedback.assign(self.smi_constant_binary_operation_feedback_type(BinaryOperationFeedbackType::BigInt));
        feedback_updater.call_2(var_type_feedback.value());
        match op {
            Operation::Subtract => {
                var_result.assign(self.call_builtin_with_2_args::<Object, Object, Object>(
                    builtin::BigIntSubtractNoThrow,
                    TNode::from_t_node_context(context.call()),
                    lhs,
                    rhs,
                ));
                // Check for sentinel that signals BigIntTooBig exception.
                self.goto_if_not(
                    TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(var_result.value()))),
                    end,
                    GotoHint::None,
                );
                // Update feedback to prevent deopt loop.
                feedback_updater
                    .call_2(self.smi_constant_binary_operation_feedback_type(BinaryOperationFeedbackType::Any));
                self.throw_range_error(
                    context.call(),
                    MessageTemplate::BigIntTooBig,
                    optional_3::from_nullopt_t(NULLOPT),
                    optional_3::from_nullopt_t(NULLOPT),
                    optional_3::from_nullopt_t(NULLOPT),
                );
            }
            Operation::Multiply => {
                rt::object!(
                    termination_requested =
                        CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
                );
                var_result.assign(self.call_builtin_with_2_args::<Object, Object, Object>(
                    builtin::BigIntMultiplyNoThrow,
                    TNode::from_t_node_context(context.call()),
                    lhs,
                    rhs,
                ));
                self.goto_if_not(
                    TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(var_result.value()))),
                    end,
                    GotoHint::None,
                );
                // Check for sentinel that signals TerminationRequested exception.
                self.goto_if(
                    TNode::from_t_node(self.tagged_equal(
                        TNode::from_t_node_object(var_result.value()),
                        TNode::from_t_node_smi(self.smi_constant_i32(1)),
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1882_VALUE.p() }),
                    )),
                    termination_requested,
                    GotoHint::None,
                );
                // Handles BigIntTooBig exception.
                // Update feedback to prevent deopt loop.
                feedback_updater
                    .call_2(self.smi_constant_binary_operation_feedback_type(BinaryOperationFeedbackType::Any));
                self.throw_range_error(
                    context.call(),
                    MessageTemplate::BigIntTooBig,
                    optional_3::from_nullopt_t(NULLOPT),
                    optional_3::from_nullopt_t(NULLOPT),
                    optional_3::from_nullopt_t(NULLOPT),
                );
                self.bind(termination_requested);
                self.terminate_execution(context.call());
            }
            Operation::Divide => {
                rt::object!(
                    termination_requested =
                        CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
                );
                var_result.assign(self.call_builtin_with_2_args::<Object, Object, Object>(
                    builtin::BigIntDivideNoThrow,
                    TNode::from_t_node_context(context.call()),
                    lhs,
                    rhs,
                ));
                self.goto_if_not(
                    TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(var_result.value()))),
                    end,
                    GotoHint::None,
                );
                // Check for sentinel that signals TerminationRequested exception.
                self.goto_if(
                    TNode::from_t_node(self.tagged_equal(
                        TNode::from_t_node_object(var_result.value()),
                        TNode::from_t_node_smi(self.smi_constant_i32(1)),
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_477_VALUE.p() }),
                    )),
                    termination_requested,
                    GotoHint::None,
                );
                // Handles BigIntDivZero exception.
                // Update feedback to prevent deopt loop.
                feedback_updater
                    .call_2(self.smi_constant_binary_operation_feedback_type(BinaryOperationFeedbackType::Any));
                self.throw_range_error(
                    context.call(),
                    MessageTemplate::BigIntDivZero,
                    optional_3::from_nullopt_t(NULLOPT),
                    optional_3::from_nullopt_t(NULLOPT),
                    optional_3::from_nullopt_t(NULLOPT),
                );
                self.bind(termination_requested);
                self.terminate_execution(context.call());
            }
            Operation::Modulus => {
                rt::object!(
                    termination_requested =
                        CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
                );
                var_result.assign(self.call_builtin_with_2_args::<Object, Object, Object>(
                    builtin::BigIntModulusNoThrow,
                    TNode::from_t_node_context(context.call()),
                    lhs,
                    rhs,
                ));
                self.goto_if_not(
                    TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(var_result.value()))),
                    end,
                    GotoHint::None,
                );
                // Check for sentinel that signals TerminationRequested exception.
                self.goto_if(
                    TNode::from_t_node(self.tagged_equal(
                        TNode::from_t_node_object(var_result.value()),
                        TNode::from_t_node_smi(self.smi_constant_i32(1)),
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_615_VALUE.p() }),
                    )),
                    termination_requested,
                    GotoHint::None,
                );
                // Handles BigIntDivZero exception.
                // Update feedback to prevent deopt loop.
                feedback_updater
                    .call_2(self.smi_constant_binary_operation_feedback_type(BinaryOperationFeedbackType::Any));
                self.throw_range_error(
                    context.call(),
                    MessageTemplate::BigIntDivZero,
                    optional_3::from_nullopt_t(NULLOPT),
                    optional_3::from_nullopt_t(NULLOPT),
                    optional_3::from_nullopt_t(NULLOPT),
                );
                self.bind(termination_requested);
                self.terminate_execution(context.call());
            }
            Operation::Exponentiate => {
                // TODO(panq): replace the runtime with builtin once it is implemented.
                var_result.assign(self.call_runtime_with_2_args::<Object>(
                    FunctionId::BigIntExponentiate,
                    TNode::from_t_node_context(context.call()),
                    lhs,
                    rhs,
                ));
                self.goto(end);
            }
            _ => {
                unreachable!();
            }
        }
        self.bind(call_with_any_feedback);
        var_type_feedback.assign(self.smi_constant_binary_operation_feedback_type(BinaryOperationFeedbackType::Any));
        self.goto(call_stub);
        self.bind(call_stub);
        feedback_updater.call_2(var_type_feedback.value());
        let result: TNode<Object> = match op {
            Operation::Subtract => self.call_builtin_with_2_args::<Object, Object, Object>(
                builtin::Subtract,
                TNode::from_t_node_context(context.call()),
                lhs,
                rhs,
            ),
            Operation::Multiply => self.call_builtin_with_2_args::<Object, Object, Object>(
                builtin::Multiply,
                TNode::from_t_node_context(context.call()),
                lhs,
                rhs,
            ),
            Operation::Divide => self.call_builtin_with_2_args::<Object, Object, Object>(
                builtin::Divide,
                TNode::from_t_node_context(context.call()),
                lhs,
                rhs,
            ),
            Operation::Modulus => self.call_builtin_with_2_args::<Object, Object, Object>(
                builtin::Modulus,
                TNode::from_t_node_context(context.call()),
                lhs,
                rhs,
            ),
            Operation::Exponentiate => self.call_builtin_with_2_args::<Object, Object, Object>(
                builtin::Exponentiate,
                TNode::from_t_node_context(context.call()),
                lhs,
                rhs,
            ),
            _ => unreachable!(),
        };
        var_result.assign(result);
        self.goto(end);
        self.bind(end);
        var_result.value()
    }

    pub unsafe fn generate_subtract_with_feedback(
        &self,
        context: Ptr<function_3<TNode<Context>>>,
        lhs: TNode<Object>,
        rhs: TNode<Object>,
        feedback_updater: Ptr<function<*const __policy_storage, *mut TNode<Smi>>>,
        rhs_known_smi: bool,
    ) -> TNode<Object> {
        let smi_function = BinaryOpAssemblerGenerateSubtractWithFeedbackClosure { this_: self.p(), rhs_known_smi };
        let float_function = BinaryOpAssemblerGenerateSubtractWithFeedbackClosure_2 { this_: self.p() };
        rt::object!(
            function_22,
            t = function_22::construct::<BinaryOpAssemblerGenerateSubtractWithFeedbackClosure>(smi_function)
        );
        rt::object!(
            function_19,
            t_2 = function_19::construct::<BinaryOpAssemblerGenerateSubtractWithFeedbackClosure_2>(float_function)
        );
        self.generate_binary_operation_with_feedback(
            context,
            lhs,
            rhs,
            feedback_updater,
            t,
            t_2,
            Operation::Subtract,
            rhs_known_smi,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryOpAssemblerGenerateSubtractWithFeedbackClosure {
    pub this_: Ptr<BinaryOpAssembler>,
    pub rhs_known_smi: bool,
}

impl BinaryOpAssemblerGenerateSubtractWithFeedbackClosure {
    #[inline]
    pub unsafe fn call(
        &self,
        lhs: TNode<Smi>,
        rhs: TNode<Smi>,
        var_type_feedback: Ptr<TypedCodeAssemblerVariable<Smi>>,
    ) -> TNode<Number> {
        rt::object!(
            end =
                CodeAssemblerLabel::construct(self.this_.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            TypedCodeAssemblerVariable<Number>,
            var_result = TypedCodeAssemblerVariable::<Number>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_NUMBER as u8 },
            >(self.this_.base_code_assembler.p())
        );
        // If rhs is known to be an Smi (for SubSmi) we want to fast path Smi
        // operation. For the normal Sub operation, we want to fast path both
        // Smi and Number operations, so this path should not be marked as Deferred.
        rt::object!(
            if_overflow = CodeAssemblerLabel::construct(
                self.this_.base_code_assembler.p(),
                if self.rhs_known_smi { CodeAssemblerLabelType::Deferred } else { CodeAssemblerLabelType::NonDeferred }
            )
        );
        var_result.assign(TNode::<Number>::from_t_node_smi(self.this_.try_smi_sub(lhs, rhs, if_overflow)));
        var_type_feedback
            .assign(self.this_.smi_constant_binary_operation_feedback_type(BinaryOperationFeedbackType::SignedSmall));
        self.this_.goto(end);
        self.this_.bind(if_overflow);
        var_type_feedback
            .assign(self.this_.smi_constant_binary_operation_feedback_type(BinaryOperationFeedbackType::Number));
        let value = self.this_.float64_sub(self.this_.smi_to_float64(lhs), self.this_.smi_to_float64(rhs));
        var_result.assign(TNode::<Number>::from_t_node_heap_number(self.this_.allocate_heap_number_with_value(value)));
        self.this_.goto(end);
        self.this_.bind(end);
        var_result.value()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryOpAssemblerGenerateSubtractWithFeedbackClosure_2 {
    pub this_: Ptr<BinaryOpAssembler>,
}

impl BinaryOpAssemblerGenerateSubtractWithFeedbackClosure_2 {
    #[inline]
    pub unsafe fn call(&self, lhs: TNode<Float64T>, rhs: TNode<Float64T>) -> TNode<Float64T> {
        self.this_.float64_sub(lhs, rhs)
    }
}

impl BinaryOpAssembler {
    pub unsafe fn generate_multiply_with_feedback(
        &self,
        context: Ptr<function_3<TNode<Context>>>,
        lhs: TNode<Object>,
        rhs: TNode<Object>,
        feedback_updater: Ptr<function<*const __policy_storage, *mut TNode<Smi>>>,
        rhs_known_smi: bool,
    ) -> TNode<Object> {
        let smi_function = BinaryOpAssemblerGenerateMultiplyWithFeedbackClosure { this_: self.p() };
        let float_function = BinaryOpAssemblerGenerateMultiplyWithFeedbackClosure_2 { this_: self.p() };
        rt::object!(
            function_22,
            t = function_22::construct::<BinaryOpAssemblerGenerateMultiplyWithFeedbackClosure>(smi_function)
        );
        rt::object!(
            function_19,
            t_2 = function_19::construct::<BinaryOpAssemblerGenerateMultiplyWithFeedbackClosure_2>(float_function)
        );
        self.generate_binary_operation_with_feedback(
            context,
            lhs,
            rhs,
            feedback_updater,
            t,
            t_2,
            Operation::Multiply,
            rhs_known_smi,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryOpAssemblerGenerateMultiplyWithFeedbackClosure {
    pub this_: Ptr<BinaryOpAssembler>,
}

impl BinaryOpAssemblerGenerateMultiplyWithFeedbackClosure {
    #[inline]
    pub unsafe fn call(
        &self,
        lhs: TNode<Smi>,
        rhs: TNode<Smi>,
        var_type_feedback: Ptr<TypedCodeAssemblerVariable<Smi>>,
    ) -> TNode<Number> {
        let result = self.this_.smi_mul(lhs, rhs);
        var_type_feedback.assign(self.this_.select_smi_constant(
            self.this_.tagged_is_smi(TNode::from_t_node_number(result)),
            BinaryOperationFeedbackType::SignedSmall as i32,
            BinaryOperationFeedbackType::Number as i32,
        ));
        result
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryOpAssemblerGenerateMultiplyWithFeedbackClosure_2 {
    pub this_: Ptr<BinaryOpAssembler>,
}

impl BinaryOpAssemblerGenerateMultiplyWithFeedbackClosure_2 {
    #[inline]
    pub unsafe fn call(&self, lhs: TNode<Float64T>, rhs: TNode<Float64T>) -> TNode<Float64T> {
        self.this_.float64_mul(lhs, rhs)
    }
}

impl BinaryOpAssembler {
    pub unsafe fn generate_divide_with_feedback(
        &self,
        context: Ptr<function_3<TNode<Context>>>,
        dividend: TNode<Object>,
        divisor: TNode<Object>,
        feedback_updater: Ptr<function<*const __policy_storage, *mut TNode<Smi>>>,
        rhs_known_smi: bool,
    ) -> TNode<Object> {
        let smi_function = BinaryOpAssemblerGenerateDivideWithFeedbackClosure { this_: self.p(), rhs_known_smi };
        let float_function = BinaryOpAssemblerGenerateDivideWithFeedbackClosure_2 { this_: self.p() };
        rt::object!(
            function_22,
            t = function_22::construct::<BinaryOpAssemblerGenerateDivideWithFeedbackClosure>(smi_function)
        );
        rt::object!(
            function_19,
            t_2 = function_19::construct::<BinaryOpAssemblerGenerateDivideWithFeedbackClosure_2>(float_function)
        );
        self.generate_binary_operation_with_feedback(
            context,
            dividend,
            divisor,
            feedback_updater,
            t,
            t_2,
            Operation::Divide,
            rhs_known_smi,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryOpAssemblerGenerateDivideWithFeedbackClosure {
    pub this_: Ptr<BinaryOpAssembler>,
    pub rhs_known_smi: bool,
}

impl BinaryOpAssemblerGenerateDivideWithFeedbackClosure {
    #[inline]
    pub unsafe fn call(
        &self,
        lhs: TNode<Smi>,
        rhs: TNode<Smi>,
        var_type_feedback: Ptr<TypedCodeAssemblerVariable<Smi>>,
    ) -> TNode<Object> {
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_result = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(self.this_.base_code_assembler.p())
        );
        // If rhs is known to be an Smi (for DivSmi) we want to fast path Smi
        // operation. For the normal Div operation, we want to fast path both
        // Smi and Number operations, so this path should not be marked as Deferred.
        rt::object!(
            bailout = CodeAssemblerLabel::construct(
                self.this_.base_code_assembler.p(),
                if self.rhs_known_smi { CodeAssemblerLabelType::Deferred } else { CodeAssemblerLabelType::NonDeferred }
            )
        );
        rt::object!(
            end =
                CodeAssemblerLabel::construct(self.this_.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        var_result.assign(TNode::<Object>::from_t_node_smi(self.this_.try_smi_div(lhs, rhs, bailout)));
        var_type_feedback
            .assign(self.this_.smi_constant_binary_operation_feedback_type(BinaryOperationFeedbackType::SignedSmall));
        self.this_.goto(end);
        self.this_.bind(bailout);
        var_type_feedback.assign(
            self.this_.smi_constant_binary_operation_feedback_type(BinaryOperationFeedbackType::SignedSmallInputs),
        );
        let value = self.this_.float64_div(self.this_.smi_to_float64(lhs), self.this_.smi_to_float64(rhs));
        var_result.assign(TNode::<Object>::from_t_node_heap_number(self.this_.allocate_heap_number_with_value(value)));
        self.this_.goto(end);
        self.this_.bind(end);
        var_result.value()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryOpAssemblerGenerateDivideWithFeedbackClosure_2 {
    pub this_: Ptr<BinaryOpAssembler>,
}

impl BinaryOpAssemblerGenerateDivideWithFeedbackClosure_2 {
    #[inline]
    pub unsafe fn call(&self, lhs: TNode<Float64T>, rhs: TNode<Float64T>) -> TNode<Float64T> {
        self.this_.float64_div(lhs, rhs)
    }
}

impl BinaryOpAssembler {
    pub unsafe fn generate_modulus_with_feedback(
        &self,
        context: Ptr<function_3<TNode<Context>>>,
        dividend: TNode<Object>,
        divisor: TNode<Object>,
        feedback_updater: Ptr<function<*const __policy_storage, *mut TNode<Smi>>>,
        rhs_known_smi: bool,
    ) -> TNode<Object> {
        let smi_function = BinaryOpAssemblerGenerateModulusWithFeedbackClosure { this_: self.p() };
        let float_function = BinaryOpAssemblerGenerateModulusWithFeedbackClosure_2 { this_: self.p() };
        rt::object!(
            function_22,
            t = function_22::construct::<BinaryOpAssemblerGenerateModulusWithFeedbackClosure>(smi_function)
        );
        rt::object!(
            function_19,
            t_2 = function_19::construct::<BinaryOpAssemblerGenerateModulusWithFeedbackClosure_2>(float_function)
        );
        self.generate_binary_operation_with_feedback(
            context,
            dividend,
            divisor,
            feedback_updater,
            t,
            t_2,
            Operation::Modulus,
            rhs_known_smi,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryOpAssemblerGenerateModulusWithFeedbackClosure {
    pub this_: Ptr<BinaryOpAssembler>,
}

impl BinaryOpAssemblerGenerateModulusWithFeedbackClosure {
    #[inline]
    pub unsafe fn call(
        &self,
        lhs: TNode<Smi>,
        rhs: TNode<Smi>,
        var_type_feedback: Ptr<TypedCodeAssemblerVariable<Smi>>,
    ) -> TNode<Number> {
        let result = self.this_.smi_mod(lhs, rhs);
        var_type_feedback.assign(self.this_.select_smi_constant(
            self.this_.tagged_is_smi(TNode::from_t_node_number(result)),
            BinaryOperationFeedbackType::SignedSmall as i32,
            BinaryOperationFeedbackType::Number as i32,
        ));
        result
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryOpAssemblerGenerateModulusWithFeedbackClosure_2 {
    pub this_: Ptr<BinaryOpAssembler>,
}

impl BinaryOpAssemblerGenerateModulusWithFeedbackClosure_2 {
    #[inline]
    pub unsafe fn call(&self, lhs: TNode<Float64T>, rhs: TNode<Float64T>) -> TNode<Float64T> {
        self.this_.float64_mod(lhs, rhs)
    }
}

impl BinaryOpAssembler {
    pub unsafe fn generate_exponentiate_with_feedback(
        &self,
        context: Ptr<function_3<TNode<Context>>>,
        base: TNode<Object>,
        exponent: TNode<Object>,
        feedback_updater: Ptr<function<*const __policy_storage, *mut TNode<Smi>>>,
        rhs_known_smi: bool,
    ) -> TNode<Object> {
        let smi_function = BinaryOpAssemblerGenerateExponentiateWithFeedbackClosure { this_: self.p() };
        let float_function = BinaryOpAssemblerGenerateExponentiateWithFeedbackClosure_2 { this_: self.p() };
        rt::object!(
            function_22,
            t = function_22::construct::<BinaryOpAssemblerGenerateExponentiateWithFeedbackClosure>(smi_function)
        );
        rt::object!(
            function_19,
            t_2 = function_19::construct::<BinaryOpAssemblerGenerateExponentiateWithFeedbackClosure_2>(float_function)
        );
        self.generate_binary_operation_with_feedback(
            context,
            base,
            exponent,
            feedback_updater,
            t,
            t_2,
            Operation::Exponentiate,
            rhs_known_smi,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryOpAssemblerGenerateExponentiateWithFeedbackClosure {
    pub this_: Ptr<BinaryOpAssembler>,
}

impl BinaryOpAssemblerGenerateExponentiateWithFeedbackClosure {
    #[inline]
    pub unsafe fn call(
        &self,
        base: TNode<Smi>,
        exponent: TNode<Smi>,
        var_type_feedback: Ptr<TypedCodeAssemblerVariable<Smi>>,
    ) -> TNode<HeapNumber> {
        var_type_feedback
            .assign(self.this_.smi_constant_binary_operation_feedback_type(BinaryOperationFeedbackType::Number));
        self.this_.allocate_heap_number_with_value(
            self.this_.float64_pow(self.this_.smi_to_float64(base), self.this_.smi_to_float64(exponent)),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryOpAssemblerGenerateExponentiateWithFeedbackClosure_2 {
    pub this_: Ptr<BinaryOpAssembler>,
}

impl BinaryOpAssemblerGenerateExponentiateWithFeedbackClosure_2 {
    #[inline]
    pub unsafe fn call(&self, base: TNode<Float64T>, exponent: TNode<Float64T>) -> TNode<Float64T> {
        self.this_.float64_pow(base, exponent)
    }
}

impl BinaryOpAssembler {
    pub unsafe fn generate_bitwise_binary_op_with_optional_feedback(
        &self,
        bitwise_op: Operation,
        left: TNode<Object>,
        right: TNode<Object>,
        context: Ptr<function_3<TNode<Context>>>,
        feedback_updater: Ptr<function<*const __policy_storage, *mut TNode<Smi>>>,
    ) -> TNode<Object> {
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            result = TypedCodeAssemblerVariable::<Object>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 }>(
                self.base_code_assembler.p()
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<Smi>,
            var_left_feedback = TypedCodeAssemblerVariable::<Smi>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_SMI as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            TypedCodeAssemblerVariable<Smi>,
            var_right_feedback = TypedCodeAssemblerVariable::<Smi>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_SMI as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            TypedCodeAssemblerVariable<Word32T>,
            var_left_word32 = TypedCodeAssemblerVariable::<Word32T>::construct::<{ PHI_MACHINE_REPRESENTATION_OF as u8 }>(
                self.base_code_assembler.p()
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<Word32T>,
            var_right_word32 = TypedCodeAssemblerVariable::<Word32T>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            TypedCodeAssemblerVariable<BigInt>,
            var_left_bigint = TypedCodeAssemblerVariable::<BigInt>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_BIGINT as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            done = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_left_number =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            do_number_op =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_left_bigint =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_left_bigint64 =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_left_number_right_bigint =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        let mut feedback_values: FeedbackValues = if !feedback_updater.is_null() {
            FeedbackValues {
                var_feedback: var_left_feedback,
                maybe_feedback_vector: Ptr::null(),
                slot: Ptr::null(),
                update_mode: UpdateFeedbackMode::NoFeedback,
                feedback_updater,
            }
        } else {
            FeedbackValues::new()
        };
        self.tagged_to_word32_or_bigint_with_feedback(
            context.call(),
            left,
            if_left_number,
            var_left_word32,
            if_left_bigint,
            if is_bigint64_op_supported(self.p(), bitwise_op) { if_left_bigint64 } else { Ptr::null() },
            var_left_bigint,
            feedback_values.p(),
        );
        self.bind(if_left_number);
        feedback_values.var_feedback = if !feedback_updater.is_null() { var_right_feedback } else { Ptr::null() };
        self.tagged_to_word32_or_bigint_with_feedback(
            context.call(),
            right,
            do_number_op,
            var_right_word32,
            if_left_number_right_bigint,
            Ptr::null(),
            Ptr::null(),
            feedback_values.p(),
        );
        self.bind(if_left_number_right_bigint);
        if !feedback_updater.is_null() {
            // Ensure that the feedback is updated before we throw.
            feedback_updater.call_2(self.smi_constant_binary_operation_feedback_type(BinaryOperationFeedbackType::Any));
        }
        self.throw_type_error(context.call(), MessageTemplate::BigIntMixedTypes, Ptr::null(), Ptr::null());
        self.bind(do_number_op);
        result.assign(TNode::<Object>::from_t_node_number(self.bitwise_op(
            var_left_word32.value(),
            var_right_word32.value(),
            bitwise_op,
        )));
        if !feedback_updater.is_null() {
            let result_type = self.select_smi_constant(
                self.tagged_is_smi(TNode::from_t_node_object(result.value())),
                BinaryOperationFeedbackType::SignedSmall as i32,
                BinaryOperationFeedbackType::Number as i32,
            );
            let input_feedback = self.smi_or(var_left_feedback.value(), var_right_feedback.value());
            let feedback = self.smi_or(result_type, input_feedback);
            feedback_updater.call_2(feedback);
        }
        self.goto(done);
        // BigInt cases.
        {
            rt::object!(
                TypedCodeAssemblerVariable<BigInt>,
                var_right_bigint = TypedCodeAssemblerVariable::<BigInt>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_BIGINT as u8 },
                >(self.base_code_assembler.p())
            );
            rt::object!(
                if_both_bigint =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                if_both_bigint64 =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                if_bigint_mix =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
            );
            self.bind(if_left_bigint);
            self.tagged_to_bigint(
                context.call(),
                right,
                if_bigint_mix,
                if_both_bigint,
                Ptr::null(),
                var_right_bigint,
                if !feedback_updater.is_null() { var_right_feedback } else { Ptr::null() },
            );
            if is_bigint64_op_supported(self.p(), bitwise_op) {
                self.bind(if_left_bigint64);
                self.tagged_to_bigint(
                    context.call(),
                    right,
                    if_bigint_mix,
                    if_both_bigint,
                    if_both_bigint64,
                    var_right_bigint,
                    if !feedback_updater.is_null() { var_right_feedback } else { Ptr::null() },
                );
                self.bind(if_both_bigint64);
                if !feedback_updater.is_null() {
                    // {feedback} is Any if {left} or {right} is non-number.
                    let feedback = self.smi_or(var_left_feedback.value(), var_right_feedback.value());
                    feedback_updater.call_2(feedback);
                }
                rt::object!(
                    TypedCodeAssemblerVariable<UintPtrT>,
                    left_raw = TypedCodeAssemblerVariable::<UintPtrT>::construct::<
                        { PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 },
                    >(self.base_code_assembler.p())
                );
                rt::object!(
                    TypedCodeAssemblerVariable<UintPtrT>,
                    right_raw = TypedCodeAssemblerVariable::<UintPtrT>::construct::<
                        { PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 },
                    >(self.base_code_assembler.p())
                );
                self.bigint_to_raw_bytes_with_var_low(var_left_bigint.value(), left_raw, left_raw);
                self.bigint_to_raw_bytes_with_var_low(var_right_bigint.value(), right_raw, right_raw);
                match bitwise_op {
                    Operation::BitwiseAnd => {
                        result.assign(TNode::<Object>::from_t_node_bigint(self.bigint_from_int64(
                            self.unchecked_cast_t_node::<IntPtrT, UintPtrT>(
                                self.word_and_uint_ptr_t(left_raw.value(), right_raw.value()),
                            ),
                        )));
                        self.goto(done);
                    }
                    Operation::BitwiseOr => {
                        result.assign(TNode::<Object>::from_t_node_bigint(self.bigint_from_int64(
                            self.unchecked_cast_t_node::<IntPtrT, WordT>(self.word_or_word_t(
                                TNode::from_t_node_uint_ptr_t(left_raw.value()),
                                TNode::from_t_node_uint_ptr_t(right_raw.value()),
                            )),
                        )));
                        self.goto(done);
                    }
                    Operation::BitwiseXor => {
                        result.assign(TNode::<Object>::from_t_node_bigint(self.bigint_from_int64(
                            self.unchecked_cast_t_node::<IntPtrT, WordT>(self.word_xor(
                                TNode::from_t_node_uint_ptr_t(left_raw.value()),
                                TNode::from_t_node_uint_ptr_t(right_raw.value()),
                            )),
                        )));
                        self.goto(done);
                    }
                    _ => {
                        unreachable!();
                    }
                }
            }
            self.bind(if_both_bigint);
            if !feedback_updater.is_null() {
                // Ensure that the feedback is updated even if the runtime call below
                // would throw.
                let feedback = self.smi_or(var_left_feedback.value(), var_right_feedback.value());
                feedback_updater.call_2(feedback);
            }
            match bitwise_op {
                Operation::BitwiseAnd => {
                    result.assign(self.call_builtin_with_2_args::<Object, BigInt, BigInt>(
                        builtin::BigIntBitwiseAndNoThrow,
                        TNode::from_t_node_context(context.call()),
                        var_left_bigint.value(),
                        var_right_bigint.value(),
                    ));
                    // Check for sentinel that signals BigIntTooBig exception.
                    self.goto_if_not(
                        TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(result.value()))),
                        done,
                        GotoHint::None,
                    );
                    if !feedback_updater.is_null() {
                        // Update feedback to prevent deopt loop.
                        feedback_updater
                            .call_2(self.smi_constant_binary_operation_feedback_type(BinaryOperationFeedbackType::Any));
                    }
                    self.throw_range_error(
                        context.call(),
                        MessageTemplate::BigIntTooBig,
                        optional_3::from_nullopt_t(NULLOPT),
                        optional_3::from_nullopt_t(NULLOPT),
                        optional_3::from_nullopt_t(NULLOPT),
                    );
                }
                Operation::BitwiseOr => {
                    result.assign(self.call_builtin_with_2_args::<Object, BigInt, BigInt>(
                        builtin::BigIntBitwiseOrNoThrow,
                        TNode::from_t_node_context(context.call()),
                        var_left_bigint.value(),
                        var_right_bigint.value(),
                    ));
                    // Check for sentinel that signals BigIntTooBig exception.
                    self.goto_if_not(
                        TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(result.value()))),
                        done,
                        GotoHint::None,
                    );
                    if !feedback_updater.is_null() {
                        // Update feedback to prevent deopt loop.
                        feedback_updater
                            .call_2(self.smi_constant_binary_operation_feedback_type(BinaryOperationFeedbackType::Any));
                    }
                    self.throw_range_error(
                        context.call(),
                        MessageTemplate::BigIntTooBig,
                        optional_3::from_nullopt_t(NULLOPT),
                        optional_3::from_nullopt_t(NULLOPT),
                        optional_3::from_nullopt_t(NULLOPT),
                    );
                }
                Operation::BitwiseXor => {
                    result.assign(self.call_builtin_with_2_args::<Object, BigInt, BigInt>(
                        builtin::BigIntBitwiseXorNoThrow,
                        TNode::from_t_node_context(context.call()),
                        var_left_bigint.value(),
                        var_right_bigint.value(),
                    ));
                    // Check for sentinel that signals BigIntTooBig exception.
                    self.goto_if_not(
                        TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(result.value()))),
                        done,
                        GotoHint::None,
                    );
                    if !feedback_updater.is_null() {
                        // Update feedback to prevent deopt loop.
                        feedback_updater
                            .call_2(self.smi_constant_binary_operation_feedback_type(BinaryOperationFeedbackType::Any));
                    }
                    self.throw_range_error(
                        context.call(),
                        MessageTemplate::BigIntTooBig,
                        optional_3::from_nullopt_t(NULLOPT),
                        optional_3::from_nullopt_t(NULLOPT),
                        optional_3::from_nullopt_t(NULLOPT),
                    );
                }
                Operation::ShiftLeft => {
                    result.assign(self.call_builtin_with_2_args::<Object, BigInt, BigInt>(
                        builtin::BigIntShiftLeftNoThrow,
                        TNode::from_t_node_context(context.call()),
                        var_left_bigint.value(),
                        var_right_bigint.value(),
                    ));
                    // Check for sentinel that signals BigIntTooBig exception.
                    self.goto_if_not(
                        TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(result.value()))),
                        done,
                        GotoHint::None,
                    );
                    if !feedback_updater.is_null() {
                        // Update feedback to prevent deopt loop.
                        feedback_updater
                            .call_2(self.smi_constant_binary_operation_feedback_type(BinaryOperationFeedbackType::Any));
                    }
                    self.throw_range_error(
                        context.call(),
                        MessageTemplate::BigIntTooBig,
                        optional_3::from_nullopt_t(NULLOPT),
                        optional_3::from_nullopt_t(NULLOPT),
                        optional_3::from_nullopt_t(NULLOPT),
                    );
                }
                Operation::ShiftRight => {
                    result.assign(self.call_builtin_with_2_args::<Object, BigInt, BigInt>(
                        builtin::BigIntShiftRightNoThrow,
                        TNode::from_t_node_context(context.call()),
                        var_left_bigint.value(),
                        var_right_bigint.value(),
                    ));
                    // Check for sentinel that signals BigIntTooBig exception.
                    self.goto_if_not(
                        TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(result.value()))),
                        done,
                        GotoHint::None,
                    );
                    if !feedback_updater.is_null() {
                        // Update feedback to prevent deopt loop.
                        feedback_updater
                            .call_2(self.smi_constant_binary_operation_feedback_type(BinaryOperationFeedbackType::Any));
                    }
                    self.throw_range_error(
                        context.call(),
                        MessageTemplate::BigIntTooBig,
                        optional_3::from_nullopt_t(NULLOPT),
                        optional_3::from_nullopt_t(NULLOPT),
                        optional_3::from_nullopt_t(NULLOPT),
                    );
                }
                Operation::ShiftRightLogical => {
                    if !feedback_updater.is_null() {
                        // Ensure that the feedback is updated before we throw.
                        feedback_updater
                            .call_2(self.smi_constant_binary_operation_feedback_type(BinaryOperationFeedbackType::Any));
                    }
                    // BigInt does not support logical right shift.
                    self.throw_type_error(context.call(), MessageTemplate::BigIntShr, Ptr::null(), Ptr::null());
                }
                _ => {
                    unreachable!();
                }
            }
            self.bind(if_bigint_mix);
            if !feedback_updater.is_null() {
                // Ensure that the feedback is updated before we throw.
                feedback_updater
                    .call_2(self.smi_constant_binary_operation_feedback_type(BinaryOperationFeedbackType::Any));
            }
            self.throw_type_error(context.call(), MessageTemplate::BigIntMixedTypes, Ptr::null(), Ptr::null());
        }
        self.bind(done);
        result.value()
    }

    pub unsafe fn generate_bitwise_binary_op_with_smi_operand_and_optional_feedback(
        &self,
        bitwise_op: Operation,
        left: TNode<Object>,
        right: TNode<Object>,
        context: Ptr<function_3<TNode<Context>>>,
        feedback_updater: Ptr<function<*const __policy_storage, *mut TNode<Smi>>>,
    ) -> TNode<Object> {
        let right_smi = cast!(self, right, Object, Smi);
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            result = TypedCodeAssemblerVariable::<Object>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 }>(
                self.base_code_assembler.p()
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<Smi>,
            var_left_feedback = TypedCodeAssemblerVariable::<Smi>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_SMI as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            TypedCodeAssemblerVariable<Word32T>,
            var_left_word32 = TypedCodeAssemblerVariable::<Word32T>::construct::<{ PHI_MACHINE_REPRESENTATION_OF as u8 }>(
                self.base_code_assembler.p()
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<BigInt>,
            var_left_bigint = TypedCodeAssemblerVariable::<BigInt>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_BIGINT as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            TypedCodeAssemblerVariable<Smi>,
            feedback = TypedCodeAssemblerVariable::<Smi>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_SMI as u8 }>(
                self.base_code_assembler.p()
            )
        );
        // Check if the {lhs} is a Smi or a HeapObject.
        rt::object!(
            if_lhsissmi =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_lhsisnotsmi =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            do_number_op =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_bigint_mix =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            done = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.branch_integral_t(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(left))),
            if_lhsissmi,
            if_lhsisnotsmi,
            BranchHint::None,
        );
        self.bind(if_lhsissmi);
        let left_smi = cast!(self, left, Object, Smi);
        result.assign(TNode::<Object>::from_t_node_number(self.bitwise_smi_op(left_smi, right_smi, bitwise_op)));
        if !feedback_updater.is_null() {
            if self.is_bitwise_output_known_smi(bitwise_op) {
                feedback
                    .assign(self.smi_constant_binary_operation_feedback_type(BinaryOperationFeedbackType::SignedSmall));
            } else {
                feedback.assign(self.select_smi_constant(
                    self.tagged_is_smi(TNode::from_t_node_object(result.value())),
                    BinaryOperationFeedbackType::SignedSmall as i32,
                    BinaryOperationFeedbackType::Number as i32,
                ));
            }
        }
        self.goto(done);
        self.bind(if_lhsisnotsmi);
        let left_pointer = cast!(self, left, Object, HeapObject);
        let feedback_values = FeedbackValues {
            var_feedback: var_left_feedback,
            maybe_feedback_vector: Ptr::null(),
            slot: Ptr::null(),
            update_mode: UpdateFeedbackMode::NoFeedback,
            feedback_updater,
        };
        self.tagged_pointer_to_word32_or_bigint_with_feedback(
            context.call(),
            left_pointer,
            do_number_op,
            var_left_word32,
            if_bigint_mix,
            Ptr::null(),
            var_left_bigint,
            feedback_values.p(),
        );
        self.bind(do_number_op);
        result.assign(TNode::<Object>::from_t_node_number(self.bitwise_op(
            var_left_word32.value(),
            TNode::from_t_node_int32_t(self.smi_to_int32(right_smi)),
            bitwise_op,
        )));
        if !feedback_updater.is_null() {
            let result_type = self.select_smi_constant(
                self.tagged_is_smi(TNode::from_t_node_object(result.value())),
                BinaryOperationFeedbackType::SignedSmall as i32,
                BinaryOperationFeedbackType::Number as i32,
            );
            feedback.assign(self.smi_or(result_type, var_left_feedback.value()));
        }
        self.goto(done);
        self.bind(if_bigint_mix);
        if !feedback_updater.is_null() {
            // Ensure that the feedback is updated before we throw.
            feedback_updater.call_2(self.smi_constant_binary_operation_feedback_type(BinaryOperationFeedbackType::Any));
        }
        self.throw_type_error(context.call(), MessageTemplate::BigIntMixedTypes, Ptr::null(), Ptr::null());
        self.bind(done);
        if !feedback_updater.is_null() {
            feedback_updater.call_2(feedback.value());
        }
        result.value()
    }
}
