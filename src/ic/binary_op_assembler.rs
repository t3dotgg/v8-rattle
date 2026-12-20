// Copyright 2016 the V8 project authors. All rights reserved.
// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/ic/binary-op-assembler.cc, src/ic/binary-op-assembler.h

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::experimental::fuzztests::modules_fuzztest::{Destroy, New};
use crate::experimental::redline::commands::selftest_selection;
use crate::experimental::redline::core_::tunable;
use crate::gen_::torque_generated::exported_macros_assembler::TorqueGeneratedExportedMacrosAssembler;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::functional::{function_102, function_2, function_55, function_59};
use crate::lib::initializer_list::initializer_list;
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::source_location::source_location;
use crate::src::base::logging::unreachable;
use crate::src::builtins::builtins_array_gen::Call;
use crate::src::builtins::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_1023_VALUE, SOURCE_LOCATION_IMPL_108_VALUE, SOURCE_LOCATION_IMPL_1133_VALUE,
    SOURCE_LOCATION_IMPL_1218_VALUE, SOURCE_LOCATION_IMPL_1494_VALUE, SOURCE_LOCATION_IMPL_1495_VALUE,
    SOURCE_LOCATION_IMPL_1796_VALUE, SOURCE_LOCATION_IMPL_1815_VALUE, SOURCE_LOCATION_IMPL_279_VALUE,
    SOURCE_LOCATION_IMPL_778_VALUE, SOURCE_LOCATION_IMPL_939_VALUE,
};
use crate::src::builtins::copies::src::codegen::tnode::{
    PHI_MACHINE_REPRESENTATION_OF_BIGINT, PHI_MACHINE_REPRESENTATION_OF_FLOAT64_T,
    PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T, PHI_MACHINE_REPRESENTATION_OF_SMI,
};
use crate::src::codegen::code_stub_assembler::{
    CodeStubAssembler, EmbeddedFeedbackTraitsBinaryOperationFeedback, FeedbackValues, LookupMode,
};
use crate::src::codegen::define_code_stub_assembler_macros::{bind, bind_4};
use crate::src::codegen::tnode::{
    BoolT, Float64T, Int32T, IntPtrT, IntegralT, PHI_MACHINE_REPRESENTATION_OF, PHI_MACHINE_REPRESENTATION_OF_NUMBER,
    PHI_MACHINE_REPRESENTATION_OF_OBJECT, PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T, TNode, TNodeNumber, UintPtrT,
    Word32T, WordT,
};
use crate::src::common::globals::{
    ADD_STRING_CONSTANT_INTERNALIZE_CACHE_SLOT_OFFSET, AddStringConstantAndInternalizeVariant,
    BinaryOperationFeedbackType, BranchHint, GotoHint,
};
use crate::src::common::message_template::MessageTemplate;
use crate::src::common::operation::Operation;
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerCheckedNode, CodeAssemblerLabel, CodeAssemblerLabelType, CodeAssemblerState,
    CodeAssemblerVariable, MessageWithSourceLocation, TypedCodeAssemblerVariable, TypedCodeAssemblerVariableHeapNumber,
    cast_2,
};
use crate::src::compiler::turboshaft::phase;
use crate::src::execution::protectors::Protectors;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::contexts::Context;
use crate::src::objects::dictionary::{SimpleNameDictionary, SimpleNameDictionaryShape};
use crate::src::objects::feedback_vector::UpdateFeedbackMode;
use crate::src::objects::hash_table::HashTable;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged_index::TaggedIndex;
use crate::src::objects::union::{UnionHeapObject, UnionObject};
use crate::src::runtime::runtime::FunctionId;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryOpAssembler {
    pub base: CodeStubAssembler,
}

impl BinaryOpAssembler {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn make_vector_slot_feedback_updater(
        ret: *mut function_102,
        this: *mut Self,
        slot: TNode<UintPtrT>,
        maybe_feedback_vector: *const function_2<TNode<HeapObject>>,
        update_feedback_mode: UpdateFeedbackMode,
    ) {
        function_102::construct_2::<*mut MakeVectorSlotFeedbackUpdaterClosure, MakeVectorSlotFeedbackUpdaterClosure>(
            ret,
            &mut rt::scoped(MakeVectorSlotFeedbackUpdaterClosure {
                this_: this,
                maybe_feedback_vector: function_2::<TNode<HeapObject>>::new_copy(maybe_feedback_vector),
                slot,
                update_feedback_mode,
            })
            .0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeVectorSlotFeedbackUpdaterClosure {
    pub this_: *mut BinaryOpAssembler,
    pub maybe_feedback_vector: function_2<TNode<HeapObject>>,
    pub slot: TNode<UintPtrT>,
    pub update_feedback_mode: UpdateFeedbackMode,
}

impl MakeVectorSlotFeedbackUpdaterClosure {
    #[inline]
    pub unsafe fn new_copy(p1: *const Self) -> Self {
        Self {
            this_: (*p1).this_,
            maybe_feedback_vector: function_2::<TNode<HeapObject>>::new_copy(&raw const (*p1).maybe_feedback_vector),
            slot: (*p1).slot,
            update_feedback_mode: (*p1).update_feedback_mode,
        }
    }

    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self {
            this_: (*p1).this_,
            maybe_feedback_vector: function_2::<TNode<HeapObject>>::new_copy(&raw const (*p1).maybe_feedback_vector),
            slot: (*p1).slot,
            update_feedback_mode: (*p1).update_feedback_mode,
        }
    }

    #[inline]
    pub unsafe fn call(this: *const Self, feedback: TNode<Smi>) {
        CodeStubAssembler::update_feedback_heap_object(
            (*this).this_ as *mut CodeStubAssembler,
            feedback,
            function_2::<TNode<HeapObject>>::call(&raw const (*this).maybe_feedback_vector),
            (*this).slot,
            (*this).update_feedback_mode,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        function_2::<TNode<HeapObject>>::destroy(&raw mut (*this).maybe_feedback_vector);
    }
}

impl rt::Destroy for MakeVectorSlotFeedbackUpdaterClosure {
    #[inline(always)]
    unsafe fn destroy(this: *mut MakeVectorSlotFeedbackUpdaterClosure) {
        MakeVectorSlotFeedbackUpdaterClosure::destroy(this)
    }
}

impl BinaryOpAssembler {
    #[inline]
    pub unsafe fn make_embedded_feedback_updater(
        ret: *mut function_102,
        this: *mut Self,
        bytecode_array: TNode<BytecodeArray>,
        feedback_offset: TNode<IntPtrT>,
    ) {
        function_102::construct::<BinaryOpAssemblerMakeEmbeddedFeedbackUpdaterClosure>(
            ret,
            BinaryOpAssemblerMakeEmbeddedFeedbackUpdaterClosure { this_: this, bytecode_array, feedback_offset },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryOpAssemblerMakeEmbeddedFeedbackUpdaterClosure {
    pub this_: *mut BinaryOpAssembler,
    pub bytecode_array: TNode<BytecodeArray>,
    pub feedback_offset: TNode<IntPtrT>,
}

impl BinaryOpAssemblerMakeEmbeddedFeedbackUpdaterClosure {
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

impl BinaryOpAssembler {
    #[inline]
    pub unsafe fn generate_add_with_feedback_uint_ptr_t(
        this: *mut Self,
        context: *const function_2<TNode<Context>>,
        left: TNode<Object>,
        right: TNode<Object>,
        slot: TNode<UintPtrT>,
        maybe_feedback_vector: *const function_2<TNode<HeapObject>>,
        update_feedback_mode: UpdateFeedbackMode,
        rhs_known_smi: bool,
    ) -> TNode<Object> {
        rt::temp!(t, function_102);
        Self::make_vector_slot_feedback_updater(t.p(), this, slot, maybe_feedback_vector, update_feedback_mode);
        Self::generate_add_with_feedback(this, context, left, right, t.live(), rhs_known_smi)
    }

    pub unsafe fn generate_add_with_feedback_plain(
        p0: *mut Self,
        p1: *const function_2<TNode<Context>>,
        p2: usize,
        p3: usize,
        p4: *const function_102,
        p5: bool,
    ) -> TNode<Object> {
        Self::generate_add_with_feedback(p0, p1, rt::same_bytes(p2), rt::same_bytes(p3), p4, p5)
    }

    pub unsafe fn generate_add_lhs_is_string_constant_internalize_with_feedback_plain(
        p0: *mut Self,
        p1: *const function_2<TNode<Context>>,
        p2: usize,
        p3: usize,
        p4: usize,
        p5: *const function_2<TNode<HeapObject>>,
        p6: i32,
        p7: bool,
    ) -> TNode<Object> {
        Self::generate_add_lhs_is_string_constant_internalize_with_feedback(
            p0,
            p1,
            rt::same_bytes(p2),
            rt::same_bytes(p3),
            rt::same_bytes(p4),
            p5,
            UpdateFeedbackMode::update_feedback_mode(p6),
            p7,
        )
    }

    pub unsafe fn generate_add_rhs_is_string_constant_internalize_with_feedback_plain(
        p0: *mut Self,
        p1: *const function_2<TNode<Context>>,
        p2: usize,
        p3: usize,
        p4: usize,
        p5: *const function_2<TNode<HeapObject>>,
        p6: i32,
        p7: bool,
    ) -> TNode<Object> {
        Self::generate_add_rhs_is_string_constant_internalize_with_feedback(
            p0,
            p1,
            rt::same_bytes(p2),
            rt::same_bytes(p3),
            rt::same_bytes(p4),
            p5,
            UpdateFeedbackMode::update_feedback_mode(p6),
            p7,
        )
    }

    pub unsafe fn generate_subtract_with_feedback_plain(
        p0: *mut Self,
        p1: *const function_2<TNode<Context>>,
        p2: usize,
        p3: usize,
        p4: *const function_102,
        p5: bool,
    ) -> TNode<Object> {
        Self::generate_subtract_with_feedback(p0, p1, rt::same_bytes(p2), rt::same_bytes(p3), p4, p5)
    }

    pub unsafe fn generate_multiply_with_feedback_plain(
        p0: *mut Self,
        p1: *const function_2<TNode<Context>>,
        p2: usize,
        p3: usize,
        p4: *const function_102,
        p5: bool,
    ) -> TNode<Object> {
        Self::generate_multiply_with_feedback(p0, p1, rt::same_bytes(p2), rt::same_bytes(p3), p4, p5)
    }

    pub unsafe fn generate_divide_with_feedback_plain(
        p0: *mut Self,
        p1: *const function_2<TNode<Context>>,
        p2: usize,
        p3: usize,
        p4: *const function_102,
        p5: bool,
    ) -> TNode<Object> {
        Self::generate_divide_with_feedback(p0, p1, rt::same_bytes(p2), rt::same_bytes(p3), p4, p5)
    }

    pub unsafe fn generate_modulus_with_feedback_plain(
        p0: *mut Self,
        p1: *const function_2<TNode<Context>>,
        p2: usize,
        p3: usize,
        p4: *const function_102,
        p5: bool,
    ) -> TNode<Object> {
        Self::generate_modulus_with_feedback(p0, p1, rt::same_bytes(p2), rt::same_bytes(p3), p4, p5)
    }

    pub unsafe fn generate_exponentiate_with_feedback_plain(
        p0: *mut Self,
        p1: *const function_2<TNode<Context>>,
        p2: usize,
        p3: usize,
        p4: *const function_102,
        p5: bool,
    ) -> TNode<Object> {
        Self::generate_exponentiate_with_feedback(p0, p1, rt::same_bytes(p2), rt::same_bytes(p3), p4, p5)
    }

    #[inline]
    pub unsafe fn generate_bitwise_or_with_feedback(
        this: *mut Self,
        context: *const function_2<TNode<Context>>,
        left: TNode<Object>,
        right: TNode<Object>,
        feedback_updater: *const function_102,
        rhs_known_smi: bool,
    ) -> TNode<Object> {
        Self::generate_bitwise_binary_op_with_feedback(
            this,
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
        this: *mut Self,
        context: *const function_2<TNode<Context>>,
        left: TNode<Object>,
        right: TNode<Object>,
        feedback_updater: *const function_102,
        rhs_known_smi: bool,
    ) -> TNode<Object> {
        Self::generate_bitwise_binary_op_with_feedback(
            this,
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
        this: *mut Self,
        context: *const function_2<TNode<Context>>,
        left: TNode<Object>,
        right: TNode<Object>,
        feedback_updater: *const function_102,
        rhs_known_smi: bool,
    ) -> TNode<Object> {
        Self::generate_bitwise_binary_op_with_feedback(
            this,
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
        this: *mut Self,
        context: *const function_2<TNode<Context>>,
        left: TNode<Object>,
        right: TNode<Object>,
        feedback_updater: *const function_102,
        rhs_known_smi: bool,
    ) -> TNode<Object> {
        Self::generate_bitwise_binary_op_with_feedback(
            this,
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
        this: *mut Self,
        context: *const function_2<TNode<Context>>,
        left: TNode<Object>,
        right: TNode<Object>,
        feedback_updater: *const function_102,
        rhs_known_smi: bool,
    ) -> TNode<Object> {
        Self::generate_bitwise_binary_op_with_feedback(
            this,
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
        this: *mut Self,
        context: *const function_2<TNode<Context>>,
        left: TNode<Object>,
        right: TNode<Object>,
        feedback_updater: *const function_102,
        rhs_known_smi: bool,
    ) -> TNode<Object> {
        Self::generate_bitwise_binary_op_with_feedback(
            this,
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
        this: *mut Self,
        bitwise_op: Operation,
        left: TNode<Object>,
        right: TNode<Object>,
        context: *const function_2<TNode<Context>>,
        feedback_updater: *const function_102,
        rhs_known_smi: bool,
    ) -> TNode<Object> {
        if rhs_known_smi {
            Self::generate_bitwise_binary_op_with_smi_operand_and_optional_feedback(
                this,
                bitwise_op,
                left,
                right,
                context,
                feedback_updater,
            )
        } else {
            Self::generate_bitwise_binary_op_with_optional_feedback(
                this,
                bitwise_op,
                left,
                right,
                context,
                feedback_updater,
            )
        }
    }

    #[inline]
    pub unsafe fn generate_bitwise_binary_op(
        this: *mut Self,
        bitwise_op: Operation,
        left: TNode<Object>,
        right: TNode<Object>,
        mut context: TNode<Context>,
    ) -> TNode<Object> {
        rt::temp!(t, function_2<TNode<Context>>);
        function_2::<TNode<Context>>::construct::<GenerateBitwiseBinaryOpClosure>(
            t.p(),
            GenerateBitwiseBinaryOpClosure { context: &raw mut context },
        );
        Self::generate_bitwise_binary_op_with_optional_feedback(
            this,
            bitwise_op,
            left,
            right,
            t.live(),
            std::ptr::null::<function_102>(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateBitwiseBinaryOpClosure {
    pub context: *mut TNode<Context>,
}

impl GenerateBitwiseBinaryOpClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Context> { *(*this).context }
}

impl BinaryOpAssembler {
    /// Check if output is known to be Smi when both operands of bitwise operation
    /// are Smi.
    #[inline]
    pub unsafe fn is_bitwise_output_known_smi(this: *mut Self, bitwise_op: Operation) -> bool {
        match bitwise_op {
            Operation::BitwiseAnd | Operation::BitwiseOr | Operation::BitwiseXor | Operation::ShiftRight => true,
            _ => false,
        }
    }
}

impl rt::Destroy for BinaryOpAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BinaryOpAssembler) { BinaryOpAssembler::destroy(this) }
}

impl New<*const MakeVectorSlotFeedbackUpdaterClosure, false, (), (), (), false>
    for MakeVectorSlotFeedbackUpdaterClosure
{
    #[inline(always)]
    unsafe fn new(p1: *const Self) -> Self { MakeVectorSlotFeedbackUpdaterClosure::new_copy(p1) }
}

impl Call<TNode<Smi>, ()> for MakeVectorSlotFeedbackUpdaterClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, feedback: TNode<Smi>) {
        MakeVectorSlotFeedbackUpdaterClosure::call(this, feedback)
    }
}

impl Destroy<(), (), (), 0, 0, 0> for MakeVectorSlotFeedbackUpdaterClosure {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { MakeVectorSlotFeedbackUpdaterClosure::destroy(this) }
}

impl Call<TNode<Smi>, ()> for BinaryOpAssemblerMakeEmbeddedFeedbackUpdaterClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, feedback: TNode<Smi>) {
        BinaryOpAssemblerMakeEmbeddedFeedbackUpdaterClosure::call(this, feedback)
    }
}

impl selftest_selection::Call<TNode<Context>, 0> for GenerateBitwiseBinaryOpClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Context> { GenerateBitwiseBinaryOpClosure::call(this) }
}

#[inline]
pub unsafe fn is_bigint64_op_supported(assembler: *mut BinaryOpAssembler, op: Operation) -> bool {
    CodeAssembler::is64(&raw const (*assembler).base.base_code_assembler)
        && !matches!(
            op,
            Operation::Exponentiate | Operation::ShiftLeft | Operation::ShiftRight | Operation::ShiftRightLogical
        )
}

impl BinaryOpAssembler {
    pub unsafe fn generate_add_with_feedback(
        this: *mut Self,
        context: *const function_2<TNode<Context>>,
        lhs: TNode<Object>,
        rhs: TNode<Object>,
        feedback_updater: *const function_102,
        rhs_known_smi: bool,
    ) -> TNode<Object> {
        // Shared entry for floating point addition.
        rt::object!(
            do_fadd = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_lhsisnotnumber = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            check_rhsisoddball = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            call_with_oddball_feedback = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            call_with_any_feedback = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            call_add_stub = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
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
            bigint = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            bigint64 = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<Float64T>,
            var_fadd_lhs = TypedCodeAssemblerVariable::<Float64T>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_FLOAT64_T as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            TypedCodeAssemblerVariable<Float64T>,
            var_fadd_rhs = TypedCodeAssemblerVariable::<Float64T>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_FLOAT64_T as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            TypedCodeAssemblerVariable<Smi>,
            var_type_feedback = TypedCodeAssemblerVariable::<Smi>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_SMI as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_result = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        // Check if the {lhs} is a Smi or a HeapObject.
        rt::object!(
            if_lhsissmi = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        // If rhs is known to be an Smi we want to fast path Smi operation. This is
        // for AddSmi operation. For the normal Add operation, we want to fast path
        // both Smi and Number operations, so this path should not be marked as
        // Deferred.
        rt::object!(
            if_lhsisnotsmi = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                if rhs_known_smi { CodeAssemblerLabelType::Deferred } else { CodeAssemblerLabelType::NonDeferred }
            )
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_not_smi(
                this as *mut CodeStubAssembler,
                TNode::<UnionHeapObject>::from_t_node_object(lhs),
            )),
            if_lhsisnotsmi,
            if_lhsissmi,
            BranchHint::None,
        );
        let is_additive_safe_integer_feedback = BinaryOpAssemblerGenerateAddWithFeedbackClosure_3 { this_: this };
        bind!(this, if_lhsissmi);
        CodeAssembler::comment_message_with_source_location(
            &raw mut (*this).base.base_code_assembler,
            MessageWithSourceLocation::new(
                c"lhs is Smi".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1495_VALUE.p() }),
            ),
        );
        let lhs_smi =
            <CodeAssemblerCheckedNode<Object, true>>::to_smi_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base_code_assembler,
                lhs,
                rt::EMPTY.as_ptr(),
            ));
        if !rhs_known_smi {
            // Check if the {rhs} is also a Smi.
            rt::object!(
                if_rhsissmi = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                if_rhsisnotsmi = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            CodeAssembler::branch_integral_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                    this as *mut CodeStubAssembler,
                    TNode::<UnionHeapObject>::from_t_node_object(rhs),
                )),
                if_rhsissmi,
                if_rhsisnotsmi,
                BranchHint::None,
            );
            bind!(this, if_rhsisnotsmi);
            // Check if the {rhs} is a HeapNumber.
            let rhs_heap_object = cast_2!(this, rhs);
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(TorqueGeneratedExportedMacrosAssembler::IsHeapNumber(
                    &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                    rhs_heap_object,
                )),
                check_rhsisoddball,
                GotoHint::None,
            );
            TypedCodeAssemblerVariable::<Float64T>::assign(
                var_fadd_lhs,
                CodeStubAssembler::smi_to_float64(this as *mut CodeStubAssembler, lhs_smi),
            );
            TypedCodeAssemblerVariable::<Float64T>::assign(
                var_fadd_rhs,
                CodeStubAssembler::load_heap_number_value(this as *mut CodeStubAssembler, rhs_heap_object),
            );
            TypedCodeAssemblerVariable::<Smi>::assign(
                var_type_feedback,
                CodeStubAssembler::select_smi_constant(
                    this as *mut CodeStubAssembler,
                    BinaryOpAssemblerGenerateAddWithFeedbackClosure_3::call(
                        &raw const is_additive_safe_integer_feedback,
                        TypedCodeAssemblerVariable::<Float64T>::value(var_fadd_rhs),
                    ),
                    BinaryOperationFeedbackType::AdditiveSafeInteger as i32,
                    BinaryOperationFeedbackType::Number as i32,
                ),
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, do_fadd);
            bind!(this, if_rhsissmi);
        }
        {
            CodeAssembler::comment_message_with_source_location(
                &raw mut (*this).base.base_code_assembler,
                MessageWithSourceLocation::new(
                    c"perform smi operation".as_ptr(),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1023_VALUE.p() }),
                ),
            );
            // If rhs is known to be an Smi we want to fast path Smi operation. This
            // is for AddSmi operation. For the normal Add operation, we want to fast
            // path both Smi and Number operations, so this path should not be marked
            // as Deferred.
            let rhs_smi =
                <CodeAssemblerCheckedNode<Object, true>>::to_smi_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                    &raw mut (*this).base.base_code_assembler,
                    rhs,
                    rt::EMPTY.as_ptr(),
                ));
            rt::object!(
                if_overflow = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    if rhs_known_smi { CodeAssemblerLabelType::Deferred } else { CodeAssemblerLabelType::NonDeferred }
                )
            );
            let smi_result =
                CodeStubAssembler::try_smi_add(this as *mut CodeStubAssembler, lhs_smi, rhs_smi, if_overflow);
            // Not overflowed.
            TypedCodeAssemblerVariable::<Smi>::assign(
                var_type_feedback,
                CodeAssembler::smi_constant_binary_operation_feedback_type(
                    &raw mut (*this).base.base_code_assembler,
                    BinaryOperationFeedbackType::SignedSmall,
                ),
            );
            function_102::call(feedback_updater, TypedCodeAssemblerVariable::<Smi>::value(var_type_feedback));
            TypedCodeAssemblerVariable::<Object>::assign(var_result, TNode::<Object>::from_t_node_smi(smi_result));
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, end);
            bind!(this, if_overflow);
            TypedCodeAssemblerVariable::<Float64T>::assign(
                var_fadd_lhs,
                CodeStubAssembler::smi_to_float64(this as *mut CodeStubAssembler, lhs_smi),
            );
            TypedCodeAssemblerVariable::<Float64T>::assign(
                var_fadd_rhs,
                CodeStubAssembler::smi_to_float64(this as *mut CodeStubAssembler, rhs_smi),
            );
            TypedCodeAssemblerVariable::<Smi>::assign(
                var_type_feedback,
                CodeStubAssembler::select_smi_constant(
                    this as *mut CodeStubAssembler,
                    CodeStubAssembler::is_additive_safe_integer_feedback_enabled(this as *mut CodeStubAssembler),
                    BinaryOperationFeedbackType::AdditiveSafeInteger as i32,
                    BinaryOperationFeedbackType::Number as i32,
                ),
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, do_fadd);
        }
        bind!(this, if_lhsisnotsmi);
        // Check if {lhs} is a HeapNumber.
        let lhs_heap_object = cast_2!(this, lhs);
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(TorqueGeneratedExportedMacrosAssembler::IsHeapNumber(
                &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                lhs_heap_object,
            )),
            if_lhsisnotnumber,
            GotoHint::None,
        );
        if !rhs_known_smi {
            // Check if the {rhs} is Smi.
            rt::object!(
                if_rhsissmi = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                if_rhsisnotsmi = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            CodeAssembler::branch_integral_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                    this as *mut CodeStubAssembler,
                    TNode::<UnionHeapObject>::from_t_node_object(rhs),
                )),
                if_rhsissmi,
                if_rhsisnotsmi,
                BranchHint::None,
            );
            bind!(this, if_rhsisnotsmi);
            // Check if the {rhs} is a HeapNumber.
            let rhs_heap_object = cast_2!(this, rhs);
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(TorqueGeneratedExportedMacrosAssembler::IsHeapNumber(
                    &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                    rhs_heap_object,
                )),
                check_rhsisoddball,
                GotoHint::None,
            );
            TypedCodeAssemblerVariable::<Float64T>::assign(
                var_fadd_lhs,
                CodeStubAssembler::load_heap_number_value(this as *mut CodeStubAssembler, lhs_heap_object),
            );
            TypedCodeAssemblerVariable::<Float64T>::assign(
                var_fadd_rhs,
                CodeStubAssembler::load_heap_number_value(this as *mut CodeStubAssembler, rhs_heap_object),
            );
            TypedCodeAssemblerVariable::<Smi>::assign(
                var_type_feedback,
                CodeAssembler::smi_constant_binary_operation_feedback_type(
                    &raw mut (*this).base.base_code_assembler,
                    BinaryOperationFeedbackType::Number,
                ),
            );
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(BinaryOpAssemblerGenerateAddWithFeedbackClosure_3::call(
                    &raw const is_additive_safe_integer_feedback,
                    TypedCodeAssemblerVariable::<Float64T>::value(var_fadd_lhs),
                )),
                do_fadd,
                GotoHint::None,
            );
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(BinaryOpAssemblerGenerateAddWithFeedbackClosure_3::call(
                    &raw const is_additive_safe_integer_feedback,
                    TypedCodeAssemblerVariable::<Float64T>::value(var_fadd_rhs),
                )),
                do_fadd,
                GotoHint::None,
            );
            TypedCodeAssemblerVariable::<Smi>::assign(
                var_type_feedback,
                CodeAssembler::smi_constant_binary_operation_feedback_type(
                    &raw mut (*this).base.base_code_assembler,
                    BinaryOperationFeedbackType::AdditiveSafeInteger,
                ),
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, do_fadd);
            bind!(this, if_rhsissmi);
        }
        TypedCodeAssemblerVariable::<Float64T>::assign(
            var_fadd_lhs,
            CodeStubAssembler::load_heap_number_value(this as *mut CodeStubAssembler, lhs_heap_object),
        );
        TypedCodeAssemblerVariable::<Float64T>::assign(
            var_fadd_rhs,
            CodeStubAssembler::smi_to_float64(
                this as *mut CodeStubAssembler,
                <CodeAssemblerCheckedNode<Object, true>>::to_smi_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                    &raw mut (*this).base.base_code_assembler,
                    rhs,
                    rt::EMPTY.as_ptr(),
                )),
            ),
        );
        TypedCodeAssemblerVariable::<Smi>::assign(
            var_type_feedback,
            CodeStubAssembler::select_smi_constant(
                this as *mut CodeStubAssembler,
                BinaryOpAssemblerGenerateAddWithFeedbackClosure_3::call(
                    &raw const is_additive_safe_integer_feedback,
                    TypedCodeAssemblerVariable::<Float64T>::value(var_fadd_lhs),
                ),
                BinaryOperationFeedbackType::AdditiveSafeInteger as i32,
                BinaryOperationFeedbackType::Number as i32,
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, do_fadd);
        bind!(this, do_fadd);
        {
            let value = CodeAssembler::float64_add(
                &raw mut (*this).base.base_code_assembler,
                TypedCodeAssemblerVariable::<Float64T>::value(var_fadd_lhs),
                TypedCodeAssemblerVariable::<Float64T>::value(var_fadd_rhs),
            );
            let result = CodeStubAssembler::allocate_heap_number_with_value(this as *mut CodeStubAssembler, value);
            TypedCodeAssemblerVariable::<Object>::assign(var_result, TNode::<Object>::from_t_node_heap_number(result));
            rt::object!(
                additive_safe_integer_overflow_check_done = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_additive_safe_integer_feedback_enabled(
                    this as *mut CodeStubAssembler,
                )),
                additive_safe_integer_overflow_check_done,
                GotoHint::None,
            );
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::smi_equal(
                    this as *mut CodeStubAssembler,
                    TypedCodeAssemblerVariable::<Smi>::value(var_type_feedback),
                    CodeAssembler::smi_constant_binary_operation_feedback_type(
                        &raw mut (*this).base.base_code_assembler,
                        BinaryOperationFeedbackType::AdditiveSafeInteger,
                    ),
                )),
                additive_safe_integer_overflow_check_done,
                GotoHint::None,
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(BinaryOpAssemblerGenerateAddWithFeedbackClosure_3::call(
                    &raw const is_additive_safe_integer_feedback,
                    value,
                )),
                additive_safe_integer_overflow_check_done,
                GotoHint::None,
            );
            TypedCodeAssemblerVariable::<Smi>::assign(
                var_type_feedback,
                CodeAssembler::smi_constant_binary_operation_feedback_type(
                    &raw mut (*this).base.base_code_assembler,
                    BinaryOperationFeedbackType::Number,
                ),
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, additive_safe_integer_overflow_check_done);
            bind!(this, additive_safe_integer_overflow_check_done);
            function_102::call(feedback_updater, TypedCodeAssemblerVariable::<Smi>::value(var_type_feedback));
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, end);
        }
        bind!(this, if_lhsisnotnumber);
        {
            // No checks on rhs are done yet. We just know lhs is not a number or Smi.
            rt::object!(
                if_lhsisoddball = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                if_lhsisnotoddball = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            let lhs_instance_type =
                CodeStubAssembler::load_instance_type(this as *mut CodeStubAssembler, cast_2!(this, lhs));
            let lhs_is_oddball = CodeStubAssembler::instance_type_equal(
                this as *mut CodeStubAssembler,
                TNode::<Int32T>::from_t_node_uint16_t(lhs_instance_type),
                instance_types::ODDBALL_TYPE as i32,
            );
            CodeAssembler::branch_integral_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(lhs_is_oddball),
                if_lhsisoddball,
                if_lhsisnotoddball,
                BranchHint::None,
            );
            bind!(this, if_lhsisoddball);
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                    this as *mut CodeStubAssembler,
                    TNode::<UnionHeapObject>::from_t_node_object(rhs),
                )),
                call_with_oddball_feedback,
                GotoHint::None,
            );
            // Check if {rhs} is a HeapNumber.
            CodeAssembler::branch_integral_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(TorqueGeneratedExportedMacrosAssembler::IsHeapNumber(
                    &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                    cast_2!(this, rhs),
                )),
                call_with_oddball_feedback,
                check_rhsisoddball,
                BranchHint::None,
            );
            bind!(this, if_lhsisnotoddball);
            {
                // Check if the {rhs} is a smi, and exit the string and bigint check early
                // if it is.
                CodeAssembler::goto_if(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                        this as *mut CodeStubAssembler,
                        TNode::<UnionHeapObject>::from_t_node_object(rhs),
                    )),
                    call_with_any_feedback,
                    GotoHint::None,
                );
                let rhs_heap_object = cast_2!(this, rhs);
                rt::object!(
                    lhs_is_string = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                rt::object!(
                    lhs_is_bigint = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                CodeAssembler::goto_if(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_string_instance_type(
                        this as *mut CodeStubAssembler,
                        TNode::<Int32T>::from_t_node_uint16_t(lhs_instance_type),
                    )),
                    lhs_is_string,
                    GotoHint::None,
                );
                CodeAssembler::goto_if(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_bigint_instance_type(
                        this as *mut CodeStubAssembler,
                        TNode::<Int32T>::from_t_node_uint16_t(lhs_instance_type),
                    )),
                    lhs_is_bigint,
                    GotoHint::None,
                );
                CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, call_with_any_feedback);
                bind!(this, lhs_is_bigint);
                CodeAssembler::goto_if_not(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_bigint(
                        this as *mut CodeStubAssembler,
                        rhs_heap_object,
                    )),
                    call_with_any_feedback,
                    GotoHint::None,
                );
                if CodeAssembler::is64(&raw const (*this).base.base_code_assembler) {
                    CodeStubAssembler::goto_if_large_bigint(
                        this as *mut CodeStubAssembler,
                        <CodeAssemblerCheckedNode<Object, true>>::to_bigint_t_node(&mut CodeAssembler::cast_t_node::<
                            Object,
                        >(
                            &raw mut (*this).base.base_code_assembler,
                            lhs,
                            rt::EMPTY.as_ptr(),
                        )),
                        bigint,
                    );
                    CodeStubAssembler::goto_if_large_bigint(
                        this as *mut CodeStubAssembler,
                        <CodeAssemblerCheckedNode<Object, true>>::to_bigint_t_node(&mut CodeAssembler::cast_t_node::<
                            Object,
                        >(
                            &raw mut (*this).base.base_code_assembler,
                            rhs,
                            rt::EMPTY.as_ptr(),
                        )),
                        bigint,
                    );
                    CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, bigint64);
                } else {
                    CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, bigint);
                }
                bind!(this, lhs_is_string);
                {
                    rt::object!(
                        lhs_is_string_rhs_is_not_string = CodeAssemblerLabel::construct(
                            &raw mut (*this).base.base_code_assembler,
                            CodeAssemblerLabelType::NonDeferred
                        )
                    );
                    let rhs_instance_type =
                        CodeStubAssembler::load_instance_type(this as *mut CodeStubAssembler, rhs_heap_object);
                    // Fast path where both {lhs} and {rhs} are strings. Since {lhs} is a
                    // string we no longer need an Oddball check.
                    CodeAssembler::goto_if_not(
                        &raw mut (*this).base.base_code_assembler,
                        TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_string_instance_type(
                            this as *mut CodeStubAssembler,
                            TNode::<Int32T>::from_t_node_uint16_t(rhs_instance_type),
                        )),
                        lhs_is_string_rhs_is_not_string,
                        GotoHint::None,
                    );
                    TypedCodeAssemblerVariable::<Smi>::assign(
                        var_type_feedback,
                        CodeAssembler::smi_constant_binary_operation_feedback_type(
                            &raw mut (*this).base.base_code_assembler,
                            BinaryOperationFeedbackType::String,
                        ),
                    );
                    function_102::call(feedback_updater, TypedCodeAssemblerVariable::<Smi>::value(var_type_feedback));
                    TypedCodeAssemblerVariable::<Object>::assign(
                        var_result,
                        CodeAssembler::call_builtin::<Object, Object, Object>(
                            &raw mut (*this).base.base_code_assembler,
                            builtin::StringAdd_NoMapCheck,
                            TNode::<Object>::from_t_node_context(function_2::<TNode<Context>>::call(context)),
                            lhs,
                            rhs,
                        ),
                    );
                    CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, end);
                    bind!(this, lhs_is_string_rhs_is_not_string);
                    CodeAssembler::goto_if_not(
                        &raw mut (*this).base.base_code_assembler,
                        TNode::<IntegralT>::from_t_node_word32_t(CodeStubAssembler::is_string_wrapper(
                            this as *mut CodeStubAssembler,
                            rhs_heap_object,
                        )),
                        call_with_any_feedback,
                        GotoHint::None,
                    );
                    // lhs is a string and rhs is a string wrapper.

                    let to_primitive_protector = CodeStubAssembler::string_wrapper_to_primitive_protector_constant(
                        this as *mut CodeStubAssembler,
                    );
                    CodeAssembler::goto_if(
                        &raw mut (*this).base.base_code_assembler,
                        TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                            this as *mut CodeStubAssembler,
                            TNode::<UnionObject>::from_t_node_object(CodeStubAssembler::load_object_field(
                                this as *mut CodeStubAssembler,
                                TNode::<HeapObject>::from_t_node_property_cell(to_primitive_protector),
                                offset_of!(PropertyCell, value) as i32,
                            )),
                            TNode::<UnionObject>::from_t_node_smi(CodeAssembler::smi_constant_i32(
                                &raw mut (*this).base.base_code_assembler,
                                Protectors::PROTECTOR_INVALID,
                            )),
                            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_939_VALUE.p() }),
                        )),
                        call_with_any_feedback,
                        GotoHint::None,
                    );
                    TypedCodeAssemblerVariable::<Smi>::assign(
                        var_type_feedback,
                        CodeAssembler::smi_constant_binary_operation_feedback_type(
                            &raw mut (*this).base.base_code_assembler,
                            BinaryOperationFeedbackType::StringOrStringWrapper,
                        ),
                    );
                    function_102::call(feedback_updater, TypedCodeAssemblerVariable::<Smi>::value(var_type_feedback));
                    let rhs_string =
                        <CodeAssemblerCheckedNode<Object, true>>::to_string_t_node(&mut CodeAssembler::cast_t_node::<
                            Object,
                        >(
                            &raw mut (*this).base.base_code_assembler,
                            CodeStubAssembler::load_js_primitive_wrapper_value(
                                this as *mut CodeStubAssembler,
                                <CodeAssemblerCheckedNode<HeapObject, true>>::to_js_primitive_wrapper_t_node(
                                    &mut CodeAssembler::cast_t_node::<HeapObject>(
                                        &raw mut (*this).base.base_code_assembler,
                                        rhs_heap_object,
                                        rt::EMPTY.as_ptr(),
                                    ),
                                ),
                            ),
                            rt::EMPTY.as_ptr(),
                        ));
                    TypedCodeAssemblerVariable::<Object>::assign(
                        var_result,
                        CodeAssembler::call_builtin::<Object, String, Object>(
                            &raw mut (*this).base.base_code_assembler,
                            builtin::StringAdd_NoMapCheck,
                            TNode::<Object>::from_t_node_context(function_2::<TNode<Context>>::call(context)),
                            lhs,
                            rhs_string,
                        ),
                    );
                    CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, end);
                }
            }
        }
        // TODO(v8:12199): Support "string wrapper + string" concatenation too.

        bind!(this, check_rhsisoddball);
        // Check if rhs is an oddball. At this point we know lhs is either a
        // Smi or number or oddball and rhs is not a number or Smi.
        let rhs_instance_type =
            CodeStubAssembler::load_instance_type(this as *mut CodeStubAssembler, cast_2!(this, rhs));
        let rhs_is_oddball = CodeStubAssembler::instance_type_equal(
            this as *mut CodeStubAssembler,
            TNode::<Int32T>::from_t_node_uint16_t(rhs_instance_type),
            instance_types::ODDBALL_TYPE as i32,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(rhs_is_oddball),
            call_with_oddball_feedback,
            GotoHint::None,
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, call_with_any_feedback);
        if CodeAssembler::is64(&raw const (*this).base.base_code_assembler) {
            bind!(this, bigint64);
            {
                // Both {lhs} and {rhs} are of BigInt type and can fit in 64-bit
                // registers.
                rt::object!(
                    if_overflow = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                rt::object!(
                    TypedCodeAssemblerVariable<UintPtrT>,
                    lhs_raw = TypedCodeAssemblerVariable::<UintPtrT>::construct::<
                        { PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 },
                    >(&raw mut (*this).base.base_code_assembler)
                );
                rt::object!(
                    TypedCodeAssemblerVariable<UintPtrT>,
                    rhs_raw = TypedCodeAssemblerVariable::<UintPtrT>::construct::<
                        { PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 },
                    >(&raw mut (*this).base.base_code_assembler)
                );
                CodeStubAssembler::bigint_to_raw_bytes_with_var_low(
                    this as *mut CodeStubAssembler,
                    <CodeAssemblerCheckedNode<Object, true>>::to_bigint_t_node(
                        &mut CodeAssembler::cast_t_node::<Object>(
                            &raw mut (*this).base.base_code_assembler,
                            lhs,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                    lhs_raw,
                    lhs_raw,
                );
                CodeStubAssembler::bigint_to_raw_bytes_with_var_low(
                    this as *mut CodeStubAssembler,
                    <CodeAssemblerCheckedNode<Object, true>>::to_bigint_t_node(
                        &mut CodeAssembler::cast_t_node::<Object>(
                            &raw mut (*this).base.base_code_assembler,
                            rhs,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                    rhs_raw,
                    rhs_raw,
                );
                TypedCodeAssemblerVariable::<Object>::assign(
                    var_result,
                    TNode::<Object>::from_t_node_bigint(CodeStubAssembler::bigint_from_int64(
                        this as *mut CodeStubAssembler,
                        CodeStubAssembler::try_int_ptr_add(
                            this as *mut CodeStubAssembler,
                            CodeAssembler::unchecked_cast_t_node::<UintPtrT, IntPtrT>(
                                &raw mut (*this).base.base_code_assembler,
                                TypedCodeAssemblerVariable::<UintPtrT>::value(lhs_raw),
                            ),
                            CodeAssembler::unchecked_cast_t_node::<UintPtrT, IntPtrT>(
                                &raw mut (*this).base.base_code_assembler,
                                TypedCodeAssemblerVariable::<UintPtrT>::value(rhs_raw),
                            ),
                            if_overflow,
                        ),
                    )),
                );
                TypedCodeAssemblerVariable::<Smi>::assign(
                    var_type_feedback,
                    CodeAssembler::smi_constant_binary_operation_feedback_type(
                        &raw mut (*this).base.base_code_assembler,
                        BinaryOperationFeedbackType::BigInt64,
                    ),
                );
                function_102::call(feedback_updater, TypedCodeAssemblerVariable::<Smi>::value(var_type_feedback));
                CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, end);
                bind!(this, if_overflow);
                CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, bigint);
            }
        }
        bind!(this, bigint);
        {
            // Both {lhs} and {rhs} are of BigInt type.
            rt::object!(
                bigint_too_big = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            TypedCodeAssemblerVariable::<Object>::assign(
                var_result,
                CodeAssembler::call_builtin::<Object, Object, Object>(
                    &raw mut (*this).base.base_code_assembler,
                    builtin::BigIntAddNoThrow,
                    TNode::<Object>::from_t_node_context(function_2::<TNode<Context>>::call(context)),
                    lhs,
                    rhs,
                ),
            );
            // Check for sentinel that signals BigIntTooBig exception.
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                    this as *mut CodeStubAssembler,
                    TNode::<UnionHeapObject>::from_t_node_object(TypedCodeAssemblerVariable::<Object>::value(
                        var_result,
                    )),
                )),
                bigint_too_big,
                GotoHint::None,
            );
            TypedCodeAssemblerVariable::<Smi>::assign(
                var_type_feedback,
                CodeAssembler::smi_constant_binary_operation_feedback_type(
                    &raw mut (*this).base.base_code_assembler,
                    BinaryOperationFeedbackType::BigInt,
                ),
            );
            function_102::call(feedback_updater, TypedCodeAssemblerVariable::<Smi>::value(var_type_feedback));
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, end);
            bind!(this, bigint_too_big);
            // Update feedback to prevent deopt loop.
            function_102::call(
                feedback_updater,
                CodeAssembler::smi_constant_binary_operation_feedback_type(
                    &raw mut (*this).base.base_code_assembler,
                    BinaryOperationFeedbackType::Any,
                ),
            );
            CodeStubAssembler::throw_range_error(
                this as *mut CodeStubAssembler,
                function_2::<TNode<Context>>::call(context),
                MessageTemplate::BigIntTooBig,
                optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
                optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
                optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
            );
        }
        bind!(this, call_with_oddball_feedback);
        TypedCodeAssemblerVariable::<Smi>::assign(
            var_type_feedback,
            CodeAssembler::smi_constant_binary_operation_feedback_type(
                &raw mut (*this).base.base_code_assembler,
                BinaryOperationFeedbackType::NumberOrOddball,
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, call_add_stub);
        bind!(this, call_with_any_feedback);
        TypedCodeAssemblerVariable::<Smi>::assign(
            var_type_feedback,
            CodeAssembler::smi_constant_binary_operation_feedback_type(
                &raw mut (*this).base.base_code_assembler,
                BinaryOperationFeedbackType::Any,
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, call_add_stub);
        bind!(this, call_add_stub);
        function_102::call(feedback_updater, TypedCodeAssemblerVariable::<Smi>::value(var_type_feedback));
        TypedCodeAssemblerVariable::<Object>::assign(
            var_result,
            CodeAssembler::call_builtin::<Object, Object, Object>(
                &raw mut (*this).base.base_code_assembler,
                builtin::Add,
                TNode::<Object>::from_t_node_context(function_2::<TNode<Context>>::call(context)),
                lhs,
                rhs,
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, end);
        bind!(this, end);
        TypedCodeAssemblerVariable::<Object>::value(var_result)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryOpAssemblerGenerateAddWithFeedbackClosure_3 {
    pub this_: *mut BinaryOpAssembler,
}

impl BinaryOpAssemblerGenerateAddWithFeedbackClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self, mut value: TNode<Float64T>) -> TNode<BoolT> {
        rt::temp!(t, function_2<TNode<BoolT>>);
        rt::temp!(t_2, function_2<TNode<BoolT>>);
        CodeStubAssembler::select::<BoolT, { PHI_MACHINE_REPRESENTATION_OF as u8 }>(
            (*this).this_ as *mut CodeStubAssembler,
            CodeStubAssembler::is_additive_safe_integer_feedback_enabled((*this).this_ as *mut CodeStubAssembler),
            {
                function_2::<TNode<BoolT>>::construct::<BinaryOpAssemblerGenerateAddWithFeedbackClosure>(
                    t.p(),
                    BinaryOpAssemblerGenerateAddWithFeedbackClosure { this_: (*this).this_, value: &raw mut value },
                );
                t.live()
            },
            {
                function_2::<TNode<BoolT>>::construct::<BinaryOpAssemblerGenerateAddWithFeedbackClosure_2>(
                    t_2.p(),
                    BinaryOpAssemblerGenerateAddWithFeedbackClosure_2 { this_: (*this).this_ },
                );
                t_2.live()
            },
            BranchHint::None,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryOpAssemblerGenerateAddWithFeedbackClosure {
    pub this_: *mut BinaryOpAssembler,
    pub value: *mut TNode<Float64T>,
}

impl BinaryOpAssemblerGenerateAddWithFeedbackClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<BoolT> {
        CodeStubAssembler::is_additive_safe_integer((*this).this_ as *mut CodeStubAssembler, *(*this).value)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryOpAssemblerGenerateAddWithFeedbackClosure_2 {
    pub this_: *mut BinaryOpAssembler,
}

impl BinaryOpAssemblerGenerateAddWithFeedbackClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<BoolT> {
        CodeAssembler::bool_constant(&raw mut (*(*this).this_).base.base_code_assembler, false)
    }
}

impl selftest_selection::Call<TNode<BoolT>, 0> for BinaryOpAssemblerGenerateAddWithFeedbackClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<BoolT> { BinaryOpAssemblerGenerateAddWithFeedbackClosure::call(this) }
}

impl selftest_selection::Call<TNode<BoolT>, 0> for BinaryOpAssemblerGenerateAddWithFeedbackClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<BoolT> { BinaryOpAssemblerGenerateAddWithFeedbackClosure_2::call(this) }
}

impl BinaryOpAssembler {
    pub unsafe fn generate_add_lhs_is_string_constant_internalize_with_feedback(
        this: *mut Self,
        context: *const function_2<TNode<Context>>,
        lhs: TNode<Object>,
        rhs: TNode<Object>,
        slot_id: TNode<UintPtrT>,
        maybe_feedback_vector: *const function_2<TNode<HeapObject>>,
        update_feedback_mode: UpdateFeedbackMode,
        rhs_known_smi: bool,
    ) -> TNode<Object> {
        Self::generate_add_string_constant_internalize_with_feedback(
            this,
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
        this: *mut Self,
        context: *const function_2<TNode<Context>>,
        lhs: TNode<Object>,
        rhs: TNode<Object>,
        slot_id: TNode<UintPtrT>,
        maybe_feedback_vector: *const function_2<TNode<HeapObject>>,
        update_feedback_mode: UpdateFeedbackMode,
        rhs_known_smi: bool,
    ) -> TNode<Object> {
        Self::generate_add_string_constant_internalize_with_feedback(
            this,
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
        this: *mut Self,
        context: *const function_2<TNode<Context>>,
        mut lhs: TNode<Object>,
        mut rhs: TNode<Object>,
        slot_id: TNode<UintPtrT>,
        maybe_feedback_vector: *const function_2<TNode<HeapObject>>,
        update_feedback_mode: UpdateFeedbackMode,
        rhs_known_smi: bool,
        as_variant: AddStringConstantAndInternalizeVariant,
    ) -> TNode<Object> {
        rt::object!(
            call_with_any_feedback = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            call_add_stub = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            slow = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            end = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<Smi>,
            var_type_feedback = TypedCodeAssemblerVariable::<Smi>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_SMI as u8 },
            >(
                CodeAssembler::smi_constant_binary_operation_feedback_type(
                    &raw mut (*this).base.base_code_assembler,
                    BinaryOperationFeedbackType::Any
                ),
                &raw mut (*this).base.base_code_assembler
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_result = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        let other_operand = *if matches!(as_variant, AddStringConstantAndInternalizeVariant::LhsIsStringConstant) {
            &raw mut rhs
        } else {
            &raw mut lhs
        };
        // Either lhs or rhs is an internalized string constant. Since our cache is
        // stored in the feedback vector and is thus specific to a particular
        // bytecode, we can ignore the constant and use the other parameter as the
        // cache key instead. This is our optimization:
        //
        //   Instead of: return internalize(lhs + rhs)
        //   .. we do:   return cache[rhs]  // .. (or lhs) if possible.
        // We need the cache slot for our optimization. Without it, delegate to the
        // generic Add logic.
        {
            rt::object!(
                next = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_undefined(
                    this as *mut CodeStubAssembler,
                    TNode::<Object>::from_t_node_heap_object(function_2::<TNode<HeapObject>>::call(
                        maybe_feedback_vector,
                    )),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1815_VALUE.p() }),
                )),
                next,
                GotoHint::None,
            );
            // TODO(jgruber): This could be a builtin call. Add a builtin that expects
            // a possibly-undefined feedback vector.
            TypedCodeAssemblerVariable::<Object>::assign(
                var_result,
                Self::generate_add_with_feedback_uint_ptr_t(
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
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, end);
            bind!(this, next);
        }
        let fv =
            <CodeAssemblerCheckedNode<HeapObject, true>>::to_feedback_vector_t_node(&mut CodeAssembler::cast_t_node::<
                HeapObject,
            >(
                &raw mut (*this).base.base_code_assembler,
                function_2::<TNode<HeapObject>>::call(maybe_feedback_vector),
                rt::EMPTY.as_ptr(),
            ));
        // Ensure other_operand is internalized so we can query the cache.
        // TODO(jgruber): We could TryInternalize in CSA.
        {
            rt::object!(
                set_feedback_to_any_then_slow = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                next = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                    this as *mut CodeStubAssembler,
                    TNode::<UnionHeapObject>::from_t_node_object(other_operand),
                )),
                set_feedback_to_any_then_slow,
                GotoHint::None,
            );
            let itype =
                CodeStubAssembler::load_instance_type(this as *mut CodeStubAssembler, cast_2!(this, other_operand));
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_string_instance_type(
                    this as *mut CodeStubAssembler,
                    TNode::<Int32T>::from_t_node_uint16_t(itype),
                )),
                set_feedback_to_any_then_slow,
                GotoHint::None,
            );
            TypedCodeAssemblerVariable::<Smi>::assign(
                var_type_feedback,
                CodeAssembler::smi_constant_binary_operation_feedback_type(
                    &raw mut (*this).base.base_code_assembler,
                    BinaryOperationFeedbackType::String,
                ),
            );
            CodeStubAssembler::update_feedback_heap_object(
                this as *mut CodeStubAssembler,
                TypedCodeAssemblerVariable::<Smi>::value(var_type_feedback),
                function_2::<TNode<HeapObject>>::call(maybe_feedback_vector),
                slot_id,
                update_feedback_mode,
            );
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_internalized_string_instance_type(
                    this as *mut CodeStubAssembler,
                    TNode::<Int32T>::from_t_node_uint16_t(itype),
                )),
                slow,
                GotoHint::None,
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
            bind!(this, set_feedback_to_any_then_slow);
            TypedCodeAssemblerVariable::<Smi>::assign(
                var_type_feedback,
                CodeAssembler::smi_constant_binary_operation_feedback_type(
                    &raw mut (*this).base.base_code_assembler,
                    BinaryOperationFeedbackType::Any,
                ),
            );
            CodeStubAssembler::update_feedback_heap_object(
                this as *mut CodeStubAssembler,
                TypedCodeAssemblerVariable::<Smi>::value(var_type_feedback),
                function_2::<TNode<HeapObject>>::call(maybe_feedback_vector),
                slot_id,
                update_feedback_mode,
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, slow);
            bind!(this, next);
        }
        let other_operand_internalized =
            <CodeAssemblerCheckedNode<Object, true>>::to_string_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base_code_assembler,
                other_operand,
                rt::EMPTY.as_ptr(),
            ));
        // Get or create the cache object.
        let cache: TNode<SimpleNameDictionary> = {
            rt::object!(
                next = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                TypedCodeAssemblerVariable<Object>,
                var_maybe_cache = TypedCodeAssemblerVariable::<Object>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
                >(&raw mut (*this).base.base_code_assembler)
            );
            TypedCodeAssemblerVariable::<Object>::assign(
                var_maybe_cache,
                <CodeAssemblerCheckedNode<UnionHeapObject, true>>::to_object_t_node(&mut CodeAssembler::cast_t_node::<
                    UnionHeapObject,
                >(
                    &raw mut (*this).base.base_code_assembler,
                    CodeStubAssembler::load_feedback_vector_slot::<UintPtrT>(
                        this as *mut CodeStubAssembler,
                        fv,
                        CodeAssembler::uint_ptr_add(
                            &raw mut (*this).base.base_code_assembler,
                            slot_id,
                            CodeAssembler::uint_ptr_constant(
                                &raw mut (*this).base.base_code_assembler,
                                SLOT_OFFSET as usize,
                            ),
                        ),
                        0,
                    ),
                    rt::EMPTY.as_ptr(),
                )),
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_not_equal(
                    this as *mut CodeStubAssembler,
                    TNode::<UnionObject>::from_t_node_object(TypedCodeAssemblerVariable::<Object>::value(
                        var_maybe_cache,
                    )),
                    TNode::<UnionObject>::from_t_node_symbol_read_only(
                        CodeStubAssembler::uninitialized_symbol_constant(this as *mut CodeStubAssembler),
                    ),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1796_VALUE.p() }),
                )),
                next,
                GotoHint::None,
            );
            TypedCodeAssemblerVariable::<Object>::assign(
                var_maybe_cache,
                TNode::<Object>::from_t_node_simple_name_dictionary(
                    CodeStubAssembler::allocate_simple_name_dictionary(this as *mut CodeStubAssembler, 1),
                ),
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
            bind!(this, next);
            <CodeAssemblerCheckedNode<Object, true>>::to_simple_name_dictionary_t_node(
                &mut CodeAssembler::cast_t_node::<Object>(
                    &raw mut (*this).base.base_code_assembler,
                    TypedCodeAssemblerVariable::<Object>::value(var_maybe_cache),
                    rt::EMPTY.as_ptr(),
                ),
            )
        };
        {
            // TODO(jgruber): Fill the cache in CSA.
            rt::object!(
                TypedCodeAssemblerVariable<IntPtrT>,
                var_entry = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                >(&raw mut (*this).base.base_code_assembler)
            );
            rt::object!(
                index_found = CodeAssemblerLabel::construct_with_vars(
                    &raw mut (*this).base.base_code_assembler,
                    initializer_list::<*mut CodeAssemblerVariable> {
                        __begin: &[var_entry as *mut CodeAssemblerVariable] as *const [*mut CodeAssemblerVariable; 1]
                            as *const *mut CodeAssemblerVariable,
                        __size: 1
                    },
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            CodeStubAssembler::name_dictionary_lookup::<
                SimpleNameDictionary,
                { HashTable::<SimpleNameDictionary, SimpleNameDictionaryShape>::ENTRY_SIZE },
                { HashTable::<SimpleNameDictionary, SimpleNameDictionaryShape>::ELEMENTS_START_INDEX },
                { SimpleNameDictionaryShape::MATCH_NEEDS_HOLE_CHECK },
            >(
                this as *mut CodeStubAssembler,
                cache,
                TNode::<Name>::from_t_node_string(other_operand_internalized),
                index_found,
                var_entry,
                slow,
                LookupMode::FindExisting,
            );
            bind!(this, index_found);
            TypedCodeAssemblerVariable::<Object>::assign(
                var_result,
                CodeStubAssembler::load_value_by_key_index_container::<
                    SimpleNameDictionary,
                    { SimpleNameDictionary::ENTRY_VALUE_INDEX },
                >(
                    this as *mut CodeStubAssembler, cache, TypedCodeAssemblerVariable::<IntPtrT>::value(var_entry)
                ),
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, end);
        }
        bind!(this, slow);
        let target: FunctionId = if matches!(as_variant, AddStringConstantAndInternalizeVariant::LhsIsStringConstant) {
            FunctionId::StringAdd_LhsIsStringConstant_Internalize
        } else {
            FunctionId::StringAdd_RhsIsStringConstant_Internalize
        };
        TypedCodeAssemblerVariable::<Object>::assign(
            var_result,
            CodeAssembler::call_runtime_t_node_object_2::<HeapObject, TaggedIndex>(
                &raw mut (*this).base.base_code_assembler,
                target,
                TNode::<Object>::from_t_node_context(function_2::<TNode<Context>>::call(context)),
                lhs,
                rhs,
                function_2::<TNode<HeapObject>>::call(maybe_feedback_vector),
                CodeStubAssembler::int_ptr_to_tagged_index(
                    this as *mut CodeStubAssembler,
                    CodeAssembler::signed_word_t(
                        &raw mut (*this).base.base_code_assembler,
                        TNode::<WordT>::from_t_node_uint_ptr_t(slot_id),
                    ),
                ),
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, end);
        bind!(this, end);
        TypedCodeAssemblerVariable::<Object>::value(var_result)
    }
}

pub const SLOT_OFFSET: i32 = ADD_STRING_CONSTANT_INTERNALIZE_CACHE_SLOT_OFFSET;

impl BinaryOpAssembler {
    pub unsafe fn generate_binary_operation_with_feedback(
        this: *mut Self,
        context: *const function_2<TNode<Context>>,
        lhs: TNode<Object>,
        rhs: TNode<Object>,
        feedback_updater: *const function_102,
        smi_operation: *const function_59,
        float_operation: *const function_55,
        op: Operation,
        rhs_known_smi: bool,
    ) -> TNode<Object> {
        rt::object!(
            do_float_operation = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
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
            call_stub = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            check_rhsisoddball = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            call_with_any_feedback = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_lhsisnotnumber = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            if_both_bigint = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            if_both_bigint64 = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<Float64T>,
            var_float_lhs = TypedCodeAssemblerVariable::<Float64T>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_FLOAT64_T as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            TypedCodeAssemblerVariable<Float64T>,
            var_float_rhs = TypedCodeAssemblerVariable::<Float64T>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_FLOAT64_T as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            TypedCodeAssemblerVariable<Smi>,
            var_type_feedback = TypedCodeAssemblerVariable::<Smi>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_SMI as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_result = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            if_lhsissmi = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        // If rhs is known to be an Smi (in the SubSmi, MulSmi, DivSmi, ModSmi
        // bytecode handlers) we want to fast path Smi operation. For the normal
        // operation, we want to fast path both Smi and Number operations, so this
        // path should not be marked as Deferred.
        rt::object!(
            if_lhsisnotsmi = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                if rhs_known_smi { CodeAssemblerLabelType::Deferred } else { CodeAssemblerLabelType::NonDeferred }
            )
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_not_smi(
                this as *mut CodeStubAssembler,
                TNode::<UnionHeapObject>::from_t_node_object(lhs),
            )),
            if_lhsisnotsmi,
            if_lhsissmi,
            BranchHint::None,
        );
        // Check if the {lhs} is a Smi or a HeapObject.
        bind!(this, if_lhsissmi);
        CodeAssembler::comment_message_with_source_location(
            &raw mut (*this).base.base_code_assembler,
            MessageWithSourceLocation::new(
                c"lhs is Smi".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_279_VALUE.p() }),
            ),
        );
        let lhs_smi =
            <CodeAssemblerCheckedNode<Object, true>>::to_smi_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base_code_assembler,
                lhs,
                rt::EMPTY.as_ptr(),
            ));
        if !rhs_known_smi {
            // Check if the {rhs} is also a Smi.
            rt::object!(
                if_rhsissmi = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                if_rhsisnotsmi = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            CodeAssembler::branch_integral_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                    this as *mut CodeStubAssembler,
                    TNode::<UnionHeapObject>::from_t_node_object(rhs),
                )),
                if_rhsissmi,
                if_rhsisnotsmi,
                BranchHint::None,
            );
            bind!(this, if_rhsisnotsmi);
            // Check if {rhs} is a HeapNumber.
            let rhs_heap_object = cast_2!(this, rhs);
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(TorqueGeneratedExportedMacrosAssembler::IsHeapNumber(
                    &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                    rhs_heap_object,
                )),
                check_rhsisoddball,
                GotoHint::None,
            );
            // Perform a floating point operation.
            TypedCodeAssemblerVariable::<Float64T>::assign(
                var_float_lhs,
                CodeStubAssembler::smi_to_float64(this as *mut CodeStubAssembler, lhs_smi),
            );
            TypedCodeAssemblerVariable::<Float64T>::assign(
                var_float_rhs,
                CodeStubAssembler::load_heap_number_value(this as *mut CodeStubAssembler, rhs_heap_object),
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, do_float_operation);
            bind!(this, if_rhsissmi);
        }
        CodeAssembler::comment_message_with_source_location(
            &raw mut (*this).base.base_code_assembler,
            MessageWithSourceLocation::new(
                c"perform smi operation".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1218_VALUE.p() }),
            ),
        );
        TypedCodeAssemblerVariable::<Object>::assign(
            var_result,
            function_59::call::<*mut TypedCodeAssemblerVariable<Smi>>(
                smi_operation,
                lhs_smi,
                <CodeAssemblerCheckedNode<Object, true>>::to_smi_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                    &raw mut (*this).base.base_code_assembler,
                    rhs,
                    rt::EMPTY.as_ptr(),
                )),
                var_type_feedback,
            ),
        );
        function_102::call(feedback_updater, TypedCodeAssemblerVariable::<Smi>::value(var_type_feedback));
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, end);
        bind!(this, if_lhsisnotsmi);
        CodeAssembler::comment_message_with_source_location(
            &raw mut (*this).base.base_code_assembler,
            MessageWithSourceLocation::new(
                c"lhs is not Smi".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_778_VALUE.p() }),
            ),
        );
        // Check if the {lhs} is a HeapNumber.
        let lhs_heap_object = cast_2!(this, lhs);
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(TorqueGeneratedExportedMacrosAssembler::IsHeapNumber(
                &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                lhs_heap_object,
            )),
            if_lhsisnotnumber,
            GotoHint::None,
        );
        if !rhs_known_smi {
            // Check if the {rhs} is a Smi.
            rt::object!(
                if_rhsissmi = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                if_rhsisnotsmi = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            CodeAssembler::branch_integral_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                    this as *mut CodeStubAssembler,
                    TNode::<UnionHeapObject>::from_t_node_object(rhs),
                )),
                if_rhsissmi,
                if_rhsisnotsmi,
                BranchHint::None,
            );
            bind!(this, if_rhsisnotsmi);
            // Check if the {rhs} is a HeapNumber.
            let rhs_heap_object = cast_2!(this, rhs);
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(TorqueGeneratedExportedMacrosAssembler::IsHeapNumber(
                    &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                    rhs_heap_object,
                )),
                check_rhsisoddball,
                GotoHint::None,
            );
            // Perform a floating point operation.
            TypedCodeAssemblerVariable::<Float64T>::assign(
                var_float_lhs,
                CodeStubAssembler::load_heap_number_value(this as *mut CodeStubAssembler, lhs_heap_object),
            );
            TypedCodeAssemblerVariable::<Float64T>::assign(
                var_float_rhs,
                CodeStubAssembler::load_heap_number_value(this as *mut CodeStubAssembler, rhs_heap_object),
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, do_float_operation);
            bind!(this, if_rhsissmi);
        }
        // Perform floating point operation.
        TypedCodeAssemblerVariable::<Float64T>::assign(
            var_float_lhs,
            CodeStubAssembler::load_heap_number_value(this as *mut CodeStubAssembler, lhs_heap_object),
        );
        TypedCodeAssemblerVariable::<Float64T>::assign(
            var_float_rhs,
            CodeStubAssembler::smi_to_float64(
                this as *mut CodeStubAssembler,
                <CodeAssemblerCheckedNode<Object, true>>::to_smi_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                    &raw mut (*this).base.base_code_assembler,
                    rhs,
                    rt::EMPTY.as_ptr(),
                )),
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, do_float_operation);
        bind!(this, do_float_operation);
        TypedCodeAssemblerVariable::<Smi>::assign(
            var_type_feedback,
            CodeAssembler::smi_constant_binary_operation_feedback_type(
                &raw mut (*this).base.base_code_assembler,
                BinaryOperationFeedbackType::Number,
            ),
        );
        function_102::call(feedback_updater, TypedCodeAssemblerVariable::<Smi>::value(var_type_feedback));
        let lhs_value = TypedCodeAssemblerVariable::<Float64T>::value(var_float_lhs);
        let rhs_value = TypedCodeAssemblerVariable::<Float64T>::value(var_float_rhs);
        let value = function_55::call(float_operation, lhs_value, rhs_value);
        TypedCodeAssemblerVariable::<Object>::assign(
            var_result,
            TNode::<Object>::from_t_node_heap_number(CodeStubAssembler::allocate_heap_number_with_value(
                this as *mut CodeStubAssembler,
                value,
            )),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, end);
        bind!(this, if_lhsisnotnumber);
        {
            // No checks on rhs are done yet. We just know lhs is not a number or Smi.
            rt::object!(
                if_left_bigint = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                if_left_oddball = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            let lhs_instance_type =
                CodeStubAssembler::load_instance_type(this as *mut CodeStubAssembler, cast_2!(this, lhs));
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_bigint_instance_type(
                    this as *mut CodeStubAssembler,
                    TNode::<Int32T>::from_t_node_uint16_t(lhs_instance_type),
                )),
                if_left_bigint,
                GotoHint::None,
            );
            let lhs_is_oddball = CodeStubAssembler::instance_type_equal(
                this as *mut CodeStubAssembler,
                TNode::<Int32T>::from_t_node_uint16_t(lhs_instance_type),
                instance_types::ODDBALL_TYPE as i32,
            );
            CodeAssembler::branch_integral_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(lhs_is_oddball),
                if_left_oddball,
                call_with_any_feedback,
                BranchHint::None,
            );
            bind!(this, if_left_oddball);
            {
                rt::object!(
                    if_rhsissmi = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                rt::object!(
                    if_rhsisnotsmi = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                CodeAssembler::branch_integral_t(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                        this as *mut CodeStubAssembler,
                        TNode::<UnionHeapObject>::from_t_node_object(rhs),
                    )),
                    if_rhsissmi,
                    if_rhsisnotsmi,
                    BranchHint::None,
                );
                bind!(this, if_rhsissmi);
                TypedCodeAssemblerVariable::<Smi>::assign(
                    var_type_feedback,
                    CodeAssembler::smi_constant_binary_operation_feedback_type(
                        &raw mut (*this).base.base_code_assembler,
                        BinaryOperationFeedbackType::NumberOrOddball,
                    ),
                );
                CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, call_stub);
                bind!(this, if_rhsisnotsmi);
                // Check if {rhs} is a HeapNumber.
                CodeAssembler::goto_if_not(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(TorqueGeneratedExportedMacrosAssembler::IsHeapNumber(
                        &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                        cast_2!(this, rhs),
                    )),
                    check_rhsisoddball,
                    GotoHint::None,
                );
                TypedCodeAssemblerVariable::<Smi>::assign(
                    var_type_feedback,
                    CodeAssembler::smi_constant_binary_operation_feedback_type(
                        &raw mut (*this).base.base_code_assembler,
                        BinaryOperationFeedbackType::NumberOrOddball,
                    ),
                );
                CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, call_stub);
            }
            bind!(this, if_left_bigint);
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                    this as *mut CodeStubAssembler,
                    TNode::<UnionHeapObject>::from_t_node_object(rhs),
                )),
                call_with_any_feedback,
                GotoHint::None,
            );
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_bigint(
                    this as *mut CodeStubAssembler,
                    cast_2!(this, rhs),
                )),
                call_with_any_feedback,
                GotoHint::None,
            );
            if is_bigint64_op_supported(this, op) {
                CodeStubAssembler::goto_if_large_bigint(
                    this as *mut CodeStubAssembler,
                    <CodeAssemblerCheckedNode<Object, true>>::to_bigint_t_node(
                        &mut CodeAssembler::cast_t_node::<Object>(
                            &raw mut (*this).base.base_code_assembler,
                            lhs,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                    if_both_bigint,
                );
                CodeStubAssembler::goto_if_large_bigint(
                    this as *mut CodeStubAssembler,
                    <CodeAssemblerCheckedNode<Object, true>>::to_bigint_t_node(
                        &mut CodeAssembler::cast_t_node::<Object>(
                            &raw mut (*this).base.base_code_assembler,
                            rhs,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                    if_both_bigint,
                );
                CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, if_both_bigint64);
            } else {
                CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, if_both_bigint);
            }
        }
        bind!(this, check_rhsisoddball);
        // Check if rhs is an oddball. At this point we know lhs is either a
        // Smi or number or oddball and rhs is not a number or Smi.
        let rhs_instance_type =
            CodeStubAssembler::load_instance_type(this as *mut CodeStubAssembler, cast_2!(this, rhs));
        let rhs_is_oddball = CodeStubAssembler::instance_type_equal(
            this as *mut CodeStubAssembler,
            TNode::<Int32T>::from_t_node_uint16_t(rhs_instance_type),
            instance_types::ODDBALL_TYPE as i32,
        );
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(rhs_is_oddball),
            call_with_any_feedback,
            GotoHint::None,
        );
        TypedCodeAssemblerVariable::<Smi>::assign(
            var_type_feedback,
            CodeAssembler::smi_constant_binary_operation_feedback_type(
                &raw mut (*this).base.base_code_assembler,
                BinaryOperationFeedbackType::NumberOrOddball,
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, call_stub);
        if is_bigint64_op_supported(this, op) {
            bind!(this, if_both_bigint64);
            TypedCodeAssemblerVariable::<Smi>::assign(
                var_type_feedback,
                CodeAssembler::smi_constant_binary_operation_feedback_type(
                    &raw mut (*this).base.base_code_assembler,
                    BinaryOperationFeedbackType::BigInt64,
                ),
            );
            function_102::call(feedback_updater, TypedCodeAssemblerVariable::<Smi>::value(var_type_feedback));
            rt::object!(
                TypedCodeAssemblerVariable<UintPtrT>,
                lhs_raw = TypedCodeAssemblerVariable::<UintPtrT>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 },
                >(&raw mut (*this).base.base_code_assembler)
            );
            rt::object!(
                TypedCodeAssemblerVariable<UintPtrT>,
                rhs_raw = TypedCodeAssemblerVariable::<UintPtrT>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 },
                >(&raw mut (*this).base.base_code_assembler)
            );
            CodeStubAssembler::bigint_to_raw_bytes_with_var_low(
                this as *mut CodeStubAssembler,
                <CodeAssemblerCheckedNode<Object, true>>::to_bigint_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                    &raw mut (*this).base.base_code_assembler,
                    lhs,
                    rt::EMPTY.as_ptr(),
                )),
                lhs_raw,
                lhs_raw,
            );
            CodeStubAssembler::bigint_to_raw_bytes_with_var_low(
                this as *mut CodeStubAssembler,
                <CodeAssemblerCheckedNode<Object, true>>::to_bigint_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                    &raw mut (*this).base.base_code_assembler,
                    rhs,
                    rt::EMPTY.as_ptr(),
                )),
                rhs_raw,
                rhs_raw,
            );
            match op {
                Operation::Subtract => {
                    TypedCodeAssemblerVariable::<Object>::assign(
                        var_result,
                        TNode::<Object>::from_t_node_bigint(CodeStubAssembler::bigint_from_int64(
                            this as *mut CodeStubAssembler,
                            CodeStubAssembler::try_int_ptr_sub(
                                this as *mut CodeStubAssembler,
                                CodeAssembler::unchecked_cast_t_node::<UintPtrT, IntPtrT>(
                                    &raw mut (*this).base.base_code_assembler,
                                    TypedCodeAssemblerVariable::<UintPtrT>::value(lhs_raw),
                                ),
                                CodeAssembler::unchecked_cast_t_node::<UintPtrT, IntPtrT>(
                                    &raw mut (*this).base.base_code_assembler,
                                    TypedCodeAssemblerVariable::<UintPtrT>::value(rhs_raw),
                                ),
                                if_both_bigint,
                            ),
                        )),
                    );
                    CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, end);
                }
                Operation::Multiply => {
                    TypedCodeAssemblerVariable::<Object>::assign(
                        var_result,
                        TNode::<Object>::from_t_node_bigint(CodeStubAssembler::bigint_from_int64(
                            this as *mut CodeStubAssembler,
                            CodeStubAssembler::try_int_ptr_mul(
                                this as *mut CodeStubAssembler,
                                CodeAssembler::unchecked_cast_t_node::<UintPtrT, IntPtrT>(
                                    &raw mut (*this).base.base_code_assembler,
                                    TypedCodeAssemblerVariable::<UintPtrT>::value(lhs_raw),
                                ),
                                CodeAssembler::unchecked_cast_t_node::<UintPtrT, IntPtrT>(
                                    &raw mut (*this).base.base_code_assembler,
                                    TypedCodeAssemblerVariable::<UintPtrT>::value(rhs_raw),
                                ),
                                if_both_bigint,
                            ),
                        )),
                    );
                    CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, end);
                }
                Operation::Divide => {
                    // No need to check overflow because INT_MIN is excluded
                    // from the range of small BigInts.
                    rt::object!(
                        if_div_zero = CodeAssemblerLabel::construct(
                            &raw mut (*this).base.base_code_assembler,
                            CodeAssemblerLabelType::NonDeferred
                        )
                    );
                    TypedCodeAssemblerVariable::<Object>::assign(
                        var_result,
                        TNode::<Object>::from_t_node_bigint(CodeStubAssembler::bigint_from_int64(
                            this as *mut CodeStubAssembler,
                            CodeStubAssembler::try_int_ptr_div(
                                this as *mut CodeStubAssembler,
                                CodeAssembler::unchecked_cast_t_node::<UintPtrT, IntPtrT>(
                                    &raw mut (*this).base.base_code_assembler,
                                    TypedCodeAssemblerVariable::<UintPtrT>::value(lhs_raw),
                                ),
                                CodeAssembler::unchecked_cast_t_node::<UintPtrT, IntPtrT>(
                                    &raw mut (*this).base.base_code_assembler,
                                    TypedCodeAssemblerVariable::<UintPtrT>::value(rhs_raw),
                                ),
                                if_div_zero,
                            ),
                        )),
                    );
                    CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, end);
                    bind!(this, if_div_zero);
                    // Update feedback to prevent deopt loop.
                    function_102::call(
                        feedback_updater,
                        CodeAssembler::smi_constant_binary_operation_feedback_type(
                            &raw mut (*this).base.base_code_assembler,
                            BinaryOperationFeedbackType::Any,
                        ),
                    );
                    CodeStubAssembler::throw_range_error(
                        this as *mut CodeStubAssembler,
                        function_2::<TNode<Context>>::call(context),
                        MessageTemplate::BigIntDivZero,
                        optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
                        optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
                        optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
                    );
                }
                Operation::Modulus => {
                    rt::object!(
                        if_div_zero = CodeAssemblerLabel::construct(
                            &raw mut (*this).base.base_code_assembler,
                            CodeAssemblerLabelType::NonDeferred
                        )
                    );
                    TypedCodeAssemblerVariable::<Object>::assign(
                        var_result,
                        TNode::<Object>::from_t_node_bigint(CodeStubAssembler::bigint_from_int64(
                            this as *mut CodeStubAssembler,
                            CodeStubAssembler::try_int_ptr_mod(
                                this as *mut CodeStubAssembler,
                                CodeAssembler::unchecked_cast_t_node::<UintPtrT, IntPtrT>(
                                    &raw mut (*this).base.base_code_assembler,
                                    TypedCodeAssemblerVariable::<UintPtrT>::value(lhs_raw),
                                ),
                                CodeAssembler::unchecked_cast_t_node::<UintPtrT, IntPtrT>(
                                    &raw mut (*this).base.base_code_assembler,
                                    TypedCodeAssemblerVariable::<UintPtrT>::value(rhs_raw),
                                ),
                                if_div_zero,
                            ),
                        )),
                    );
                    CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, end);
                    bind!(this, if_div_zero);
                    // Update feedback to prevent deopt loop.
                    function_102::call(
                        feedback_updater,
                        CodeAssembler::smi_constant_binary_operation_feedback_type(
                            &raw mut (*this).base.base_code_assembler,
                            BinaryOperationFeedbackType::Any,
                        ),
                    );
                    CodeStubAssembler::throw_range_error(
                        this as *mut CodeStubAssembler,
                        function_2::<TNode<Context>>::call(context),
                        MessageTemplate::BigIntDivZero,
                        optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
                        optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
                        optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
                    );
                }
                _ => {
                    unreachable!();
                }
            }
        }
        bind!(this, if_both_bigint);
        TypedCodeAssemblerVariable::<Smi>::assign(
            var_type_feedback,
            CodeAssembler::smi_constant_binary_operation_feedback_type(
                &raw mut (*this).base.base_code_assembler,
                BinaryOperationFeedbackType::BigInt,
            ),
        );
        function_102::call(feedback_updater, TypedCodeAssemblerVariable::<Smi>::value(var_type_feedback));
        match op {
            Operation::Subtract => {
                TypedCodeAssemblerVariable::<Object>::assign(
                    var_result,
                    CodeAssembler::call_builtin::<Object, Object, Object>(
                        &raw mut (*this).base.base_code_assembler,
                        builtin::BigIntSubtractNoThrow,
                        TNode::<Object>::from_t_node_context(function_2::<TNode<Context>>::call(context)),
                        lhs,
                        rhs,
                    ),
                );
                // Check for sentinel that signals BigIntTooBig exception.
                CodeAssembler::goto_if_not(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                        this as *mut CodeStubAssembler,
                        TNode::<UnionHeapObject>::from_t_node_object(TypedCodeAssemblerVariable::<Object>::value(
                            var_result,
                        )),
                    )),
                    end,
                    GotoHint::None,
                );
                // Update feedback to prevent deopt loop.
                function_102::call(
                    feedback_updater,
                    CodeAssembler::smi_constant_binary_operation_feedback_type(
                        &raw mut (*this).base.base_code_assembler,
                        BinaryOperationFeedbackType::Any,
                    ),
                );
                CodeStubAssembler::throw_range_error(
                    this as *mut CodeStubAssembler,
                    function_2::<TNode<Context>>::call(context),
                    MessageTemplate::BigIntTooBig,
                    optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
                    optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
                    optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
                );
            }
            Operation::Multiply => {
                rt::object!(
                    termination_requested = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssemblerLabelType::Deferred
                    )
                );
                TypedCodeAssemblerVariable::<Object>::assign(
                    var_result,
                    CodeAssembler::call_builtin::<Object, Object, Object>(
                        &raw mut (*this).base.base_code_assembler,
                        builtin::BigIntMultiplyNoThrow,
                        TNode::<Object>::from_t_node_context(function_2::<TNode<Context>>::call(context)),
                        lhs,
                        rhs,
                    ),
                );
                CodeAssembler::goto_if_not(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                        this as *mut CodeStubAssembler,
                        TNode::<UnionHeapObject>::from_t_node_object(TypedCodeAssemblerVariable::<Object>::value(
                            var_result,
                        )),
                    )),
                    end,
                    GotoHint::None,
                );
                // Check for sentinel that signals TerminationRequested exception.
                CodeAssembler::goto_if(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                        this as *mut CodeStubAssembler,
                        TNode::<UnionObject>::from_t_node_object(TypedCodeAssemblerVariable::<Object>::value(
                            var_result,
                        )),
                        TNode::<UnionObject>::from_t_node_smi(CodeAssembler::smi_constant_i32(
                            &raw mut (*this).base.base_code_assembler,
                            1,
                        )),
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1494_VALUE.p() }),
                    )),
                    termination_requested,
                    GotoHint::None,
                );
                // Handles BigIntTooBig exception.
                // Update feedback to prevent deopt loop.
                function_102::call(
                    feedback_updater,
                    CodeAssembler::smi_constant_binary_operation_feedback_type(
                        &raw mut (*this).base.base_code_assembler,
                        BinaryOperationFeedbackType::Any,
                    ),
                );
                CodeStubAssembler::throw_range_error(
                    this as *mut CodeStubAssembler,
                    function_2::<TNode<Context>>::call(context),
                    MessageTemplate::BigIntTooBig,
                    optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
                    optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
                    optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
                );
                bind!(this, termination_requested);
                CodeStubAssembler::terminate_execution(
                    this as *mut CodeStubAssembler,
                    function_2::<TNode<Context>>::call(context),
                );
            }
            Operation::Divide => {
                rt::object!(
                    termination_requested = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssemblerLabelType::Deferred
                    )
                );
                TypedCodeAssemblerVariable::<Object>::assign(
                    var_result,
                    CodeAssembler::call_builtin::<Object, Object, Object>(
                        &raw mut (*this).base.base_code_assembler,
                        builtin::BigIntDivideNoThrow,
                        TNode::<Object>::from_t_node_context(function_2::<TNode<Context>>::call(context)),
                        lhs,
                        rhs,
                    ),
                );
                CodeAssembler::goto_if_not(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                        this as *mut CodeStubAssembler,
                        TNode::<UnionHeapObject>::from_t_node_object(TypedCodeAssemblerVariable::<Object>::value(
                            var_result,
                        )),
                    )),
                    end,
                    GotoHint::None,
                );
                // Check for sentinel that signals TerminationRequested exception.
                CodeAssembler::goto_if(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                        this as *mut CodeStubAssembler,
                        TNode::<UnionObject>::from_t_node_object(TypedCodeAssemblerVariable::<Object>::value(
                            var_result,
                        )),
                        TNode::<UnionObject>::from_t_node_smi(CodeAssembler::smi_constant_i32(
                            &raw mut (*this).base.base_code_assembler,
                            1,
                        )),
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_108_VALUE.p() }),
                    )),
                    termination_requested,
                    GotoHint::None,
                );
                // Handles BigIntDivZero exception.
                // Update feedback to prevent deopt loop.
                function_102::call(
                    feedback_updater,
                    CodeAssembler::smi_constant_binary_operation_feedback_type(
                        &raw mut (*this).base.base_code_assembler,
                        BinaryOperationFeedbackType::Any,
                    ),
                );
                CodeStubAssembler::throw_range_error(
                    this as *mut CodeStubAssembler,
                    function_2::<TNode<Context>>::call(context),
                    MessageTemplate::BigIntDivZero,
                    optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
                    optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
                    optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
                );
                bind!(this, termination_requested);
                CodeStubAssembler::terminate_execution(
                    this as *mut CodeStubAssembler,
                    function_2::<TNode<Context>>::call(context),
                );
            }
            Operation::Modulus => {
                rt::object!(
                    termination_requested = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssemblerLabelType::Deferred
                    )
                );
                TypedCodeAssemblerVariable::<Object>::assign(
                    var_result,
                    CodeAssembler::call_builtin::<Object, Object, Object>(
                        &raw mut (*this).base.base_code_assembler,
                        builtin::BigIntModulusNoThrow,
                        TNode::<Object>::from_t_node_context(function_2::<TNode<Context>>::call(context)),
                        lhs,
                        rhs,
                    ),
                );
                CodeAssembler::goto_if_not(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                        this as *mut CodeStubAssembler,
                        TNode::<UnionHeapObject>::from_t_node_object(TypedCodeAssemblerVariable::<Object>::value(
                            var_result,
                        )),
                    )),
                    end,
                    GotoHint::None,
                );
                // Check for sentinel that signals TerminationRequested exception.
                CodeAssembler::goto_if(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                        this as *mut CodeStubAssembler,
                        TNode::<UnionObject>::from_t_node_object(TypedCodeAssemblerVariable::<Object>::value(
                            var_result,
                        )),
                        TNode::<UnionObject>::from_t_node_smi(CodeAssembler::smi_constant_i32(
                            &raw mut (*this).base.base_code_assembler,
                            1,
                        )),
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1133_VALUE.p() }),
                    )),
                    termination_requested,
                    GotoHint::None,
                );
                // Handles BigIntDivZero exception.
                // Update feedback to prevent deopt loop.
                function_102::call(
                    feedback_updater,
                    CodeAssembler::smi_constant_binary_operation_feedback_type(
                        &raw mut (*this).base.base_code_assembler,
                        BinaryOperationFeedbackType::Any,
                    ),
                );
                CodeStubAssembler::throw_range_error(
                    this as *mut CodeStubAssembler,
                    function_2::<TNode<Context>>::call(context),
                    MessageTemplate::BigIntDivZero,
                    optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
                    optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
                    optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
                );
                bind!(this, termination_requested);
                CodeStubAssembler::terminate_execution(
                    this as *mut CodeStubAssembler,
                    function_2::<TNode<Context>>::call(context),
                );
            }
            Operation::Exponentiate => {
                // TODO(panq): replace the runtime with builtin once it is implemented.
                TypedCodeAssemblerVariable::<Object>::assign(
                    var_result,
                    CodeAssembler::call_runtime_function_id_3::<Object>(
                        &raw mut (*this).base.base_code_assembler,
                        FunctionId::BigIntExponentiate,
                        TNode::<Object>::from_t_node_context(function_2::<TNode<Context>>::call(context)),
                        lhs,
                        rhs,
                    ),
                );
                CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, end);
            }
            _ => {
                unreachable!();
            }
        }
        bind!(this, call_with_any_feedback);
        TypedCodeAssemblerVariable::<Smi>::assign(
            var_type_feedback,
            CodeAssembler::smi_constant_binary_operation_feedback_type(
                &raw mut (*this).base.base_code_assembler,
                BinaryOperationFeedbackType::Any,
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, call_stub);
        bind!(this, call_stub);
        function_102::call(feedback_updater, TypedCodeAssemblerVariable::<Smi>::value(var_type_feedback));
        let result: TNode<Object> = match op {
            Operation::Subtract => CodeAssembler::call_builtin::<Object, Object, Object>(
                &raw mut (*this).base.base_code_assembler,
                builtin::Subtract,
                TNode::<Object>::from_t_node_context(function_2::<TNode<Context>>::call(context)),
                lhs,
                rhs,
            ),
            Operation::Multiply => CodeAssembler::call_builtin::<Object, Object, Object>(
                &raw mut (*this).base.base_code_assembler,
                builtin::Multiply,
                TNode::<Object>::from_t_node_context(function_2::<TNode<Context>>::call(context)),
                lhs,
                rhs,
            ),
            Operation::Divide => CodeAssembler::call_builtin::<Object, Object, Object>(
                &raw mut (*this).base.base_code_assembler,
                builtin::Divide,
                TNode::<Object>::from_t_node_context(function_2::<TNode<Context>>::call(context)),
                lhs,
                rhs,
            ),
            Operation::Modulus => CodeAssembler::call_builtin::<Object, Object, Object>(
                &raw mut (*this).base.base_code_assembler,
                builtin::Modulus,
                TNode::<Object>::from_t_node_context(function_2::<TNode<Context>>::call(context)),
                lhs,
                rhs,
            ),
            Operation::Exponentiate => CodeAssembler::call_builtin::<Object, Object, Object>(
                &raw mut (*this).base.base_code_assembler,
                builtin::Exponentiate,
                TNode::<Object>::from_t_node_context(function_2::<TNode<Context>>::call(context)),
                lhs,
                rhs,
            ),
            _ => unreachable!(),
        };
        TypedCodeAssemblerVariable::<Object>::assign(var_result, result);
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, end);
        bind!(this, end);
        TypedCodeAssemblerVariable::<Object>::value(var_result)
    }

    pub unsafe fn generate_subtract_with_feedback(
        this: *mut Self,
        context: *const function_2<TNode<Context>>,
        lhs: TNode<Object>,
        rhs: TNode<Object>,
        feedback_updater: *const function_102,
        rhs_known_smi: bool,
    ) -> TNode<Object> {
        let smi_function = BinaryOpAssemblerGenerateSubtractWithFeedbackClosure { this_: this, rhs_known_smi };
        let float_function = BinaryOpAssemblerGenerateSubtractWithFeedbackClosure_2 { this_: this };
        {
            rt::temp!(t, function_59);
            rt::temp!(t_2, function_55);
            function_59::construct::<BinaryOpAssemblerGenerateSubtractWithFeedbackClosure>(t.p(), smi_function);
            Self::generate_binary_operation_with_feedback(
                this,
                context,
                lhs,
                rhs,
                feedback_updater,
                t.live(),
                {
                    function_55::construct::<BinaryOpAssemblerGenerateSubtractWithFeedbackClosure_2>(
                        t_2.p(),
                        float_function,
                    );
                    t_2.live()
                },
                Operation::Subtract,
                rhs_known_smi,
            )
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryOpAssemblerGenerateSubtractWithFeedbackClosure {
    pub this_: *mut BinaryOpAssembler,
    pub rhs_known_smi: bool,
}

impl BinaryOpAssemblerGenerateSubtractWithFeedbackClosure {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        lhs: TNode<Smi>,
        rhs: TNode<Smi>,
        var_type_feedback: *mut TypedCodeAssemblerVariable<Smi>,
    ) -> TNodeNumber {
        rt::object!(
            end = CodeAssemblerLabel::construct(
                &raw mut (*(*this).this_).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            TypedCodeAssemblerVariableHeapNumber,
            var_result = TypedCodeAssemblerVariableHeapNumber::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_NUMBER as u8 },
            >(&raw mut (*(*this).this_).base.base_code_assembler)
        );
        // If rhs is known to be an Smi (for SubSmi) we want to fast path Smi
        // operation. For the normal Sub operation, we want to fast path both
        // Smi and Number operations, so this path should not be marked as Deferred.
        rt::object!(
            if_overflow = CodeAssemblerLabel::construct(
                &raw mut (*(*this).this_).base.base_code_assembler,
                if (*this).rhs_known_smi {
                    CodeAssemblerLabelType::Deferred
                } else {
                    CodeAssemblerLabelType::NonDeferred
                }
            )
        );
        TypedCodeAssemblerVariableHeapNumber::assign(
            var_result,
            TNodeNumber::from_t_node_smi(CodeStubAssembler::try_smi_sub(
                (*this).this_ as *mut CodeStubAssembler,
                lhs,
                rhs,
                if_overflow,
            )),
        );
        TypedCodeAssemblerVariable::<Smi>::assign(
            var_type_feedback,
            CodeAssembler::smi_constant_binary_operation_feedback_type(
                &raw mut (*(*this).this_).base.base_code_assembler,
                BinaryOperationFeedbackType::SignedSmall,
            ),
        );
        CodeAssembler::goto(&raw mut (*(*this).this_).base.base_code_assembler, end);
        bind_4!(this, if_overflow);
        TypedCodeAssemblerVariable::<Smi>::assign(
            var_type_feedback,
            CodeAssembler::smi_constant_binary_operation_feedback_type(
                &raw mut (*(*this).this_).base.base_code_assembler,
                BinaryOperationFeedbackType::Number,
            ),
        );
        let value = CodeAssembler::float64_sub(
            &raw mut (*(*this).this_).base.base_code_assembler,
            CodeStubAssembler::smi_to_float64((*this).this_ as *mut CodeStubAssembler, lhs),
            CodeStubAssembler::smi_to_float64((*this).this_ as *mut CodeStubAssembler, rhs),
        );
        TypedCodeAssemblerVariableHeapNumber::assign(
            var_result,
            TNodeNumber::from_t_node_heap_number(CodeStubAssembler::allocate_heap_number_with_value(
                (*this).this_ as *mut CodeStubAssembler,
                value,
            )),
        );
        CodeAssembler::goto(&raw mut (*(*this).this_).base.base_code_assembler, end);
        bind_4!(this, end);
        TypedCodeAssemblerVariableHeapNumber::value(var_result)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryOpAssemblerGenerateSubtractWithFeedbackClosure_2 {
    pub this_: *mut BinaryOpAssembler,
}

impl BinaryOpAssemblerGenerateSubtractWithFeedbackClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs: TNode<Float64T>, rhs: TNode<Float64T>) -> TNode<Float64T> {
        CodeAssembler::float64_sub(&raw mut (*(*this).this_).base.base_code_assembler, lhs, rhs)
    }
}

impl phase::Call<TNode<Smi>, TNode<Smi>, *mut TypedCodeAssemblerVariable<Smi>, TNodeNumber>
    for BinaryOpAssemblerGenerateSubtractWithFeedbackClosure
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: TNode<Smi>,
        rhs: TNode<Smi>,
        var_type_feedback: *mut TypedCodeAssemblerVariable<Smi>,
    ) -> TNodeNumber {
        BinaryOpAssemblerGenerateSubtractWithFeedbackClosure::call(this, lhs, rhs, var_type_feedback)
    }
}

impl tunable::Call<TNode<Float64T>, TNode<Float64T>, TNode<Float64T>>
    for BinaryOpAssemblerGenerateSubtractWithFeedbackClosure_2
{
    #[inline(always)]
    unsafe fn call(this: *const Self, lhs: TNode<Float64T>, rhs: TNode<Float64T>) -> TNode<Float64T> {
        BinaryOpAssemblerGenerateSubtractWithFeedbackClosure_2::call(this, lhs, rhs)
    }
}

impl BinaryOpAssembler {
    pub unsafe fn generate_multiply_with_feedback(
        this: *mut Self,
        context: *const function_2<TNode<Context>>,
        lhs: TNode<Object>,
        rhs: TNode<Object>,
        feedback_updater: *const function_102,
        rhs_known_smi: bool,
    ) -> TNode<Object> {
        let smi_function = BinaryOpAssemblerGenerateMultiplyWithFeedbackClosure { this_: this };
        let float_function = BinaryOpAssemblerGenerateMultiplyWithFeedbackClosure_2 { this_: this };
        {
            rt::temp!(t, function_59);
            rt::temp!(t_2, function_55);
            function_59::construct::<BinaryOpAssemblerGenerateMultiplyWithFeedbackClosure>(t.p(), smi_function);
            Self::generate_binary_operation_with_feedback(
                this,
                context,
                lhs,
                rhs,
                feedback_updater,
                t.live(),
                {
                    function_55::construct::<BinaryOpAssemblerGenerateMultiplyWithFeedbackClosure_2>(
                        t_2.p(),
                        float_function,
                    );
                    t_2.live()
                },
                Operation::Multiply,
                rhs_known_smi,
            )
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryOpAssemblerGenerateMultiplyWithFeedbackClosure {
    pub this_: *mut BinaryOpAssembler,
}

impl BinaryOpAssemblerGenerateMultiplyWithFeedbackClosure {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        lhs: TNode<Smi>,
        rhs: TNode<Smi>,
        var_type_feedback: *mut TypedCodeAssemblerVariable<Smi>,
    ) -> TNodeNumber {
        let result = CodeStubAssembler::smi_mul((*this).this_ as *mut CodeStubAssembler, lhs, rhs);
        TypedCodeAssemblerVariable::<Smi>::assign(
            var_type_feedback,
            CodeStubAssembler::select_smi_constant(
                (*this).this_ as *mut CodeStubAssembler,
                CodeStubAssembler::tagged_is_smi(
                    (*this).this_ as *mut CodeStubAssembler,
                    TNode::<UnionHeapObject>::from_t_node_number(result),
                ),
                BinaryOperationFeedbackType::SignedSmall as i32,
                BinaryOperationFeedbackType::Number as i32,
            ),
        );
        result
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryOpAssemblerGenerateMultiplyWithFeedbackClosure_2 {
    pub this_: *mut BinaryOpAssembler,
}

impl BinaryOpAssemblerGenerateMultiplyWithFeedbackClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs: TNode<Float64T>, rhs: TNode<Float64T>) -> TNode<Float64T> {
        CodeAssembler::float64_mul(&raw mut (*(*this).this_).base.base_code_assembler, lhs, rhs)
    }
}

impl phase::Call<TNode<Smi>, TNode<Smi>, *mut TypedCodeAssemblerVariable<Smi>, TNodeNumber>
    for BinaryOpAssemblerGenerateMultiplyWithFeedbackClosure
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: TNode<Smi>,
        rhs: TNode<Smi>,
        var_type_feedback: *mut TypedCodeAssemblerVariable<Smi>,
    ) -> TNodeNumber {
        BinaryOpAssemblerGenerateMultiplyWithFeedbackClosure::call(this, lhs, rhs, var_type_feedback)
    }
}

impl tunable::Call<TNode<Float64T>, TNode<Float64T>, TNode<Float64T>>
    for BinaryOpAssemblerGenerateMultiplyWithFeedbackClosure_2
{
    #[inline(always)]
    unsafe fn call(this: *const Self, lhs: TNode<Float64T>, rhs: TNode<Float64T>) -> TNode<Float64T> {
        BinaryOpAssemblerGenerateMultiplyWithFeedbackClosure_2::call(this, lhs, rhs)
    }
}

impl BinaryOpAssembler {
    pub unsafe fn generate_divide_with_feedback(
        this: *mut Self,
        context: *const function_2<TNode<Context>>,
        dividend: TNode<Object>,
        divisor: TNode<Object>,
        feedback_updater: *const function_102,
        rhs_known_smi: bool,
    ) -> TNode<Object> {
        let smi_function = BinaryOpAssemblerGenerateDivideWithFeedbackClosure { this_: this, rhs_known_smi };
        let float_function = BinaryOpAssemblerGenerateDivideWithFeedbackClosure_2 { this_: this };
        {
            rt::temp!(t, function_59);
            rt::temp!(t_2, function_55);
            function_59::construct::<BinaryOpAssemblerGenerateDivideWithFeedbackClosure>(t.p(), smi_function);
            Self::generate_binary_operation_with_feedback(
                this,
                context,
                dividend,
                divisor,
                feedback_updater,
                t.live(),
                {
                    function_55::construct::<BinaryOpAssemblerGenerateDivideWithFeedbackClosure_2>(
                        t_2.p(),
                        float_function,
                    );
                    t_2.live()
                },
                Operation::Divide,
                rhs_known_smi,
            )
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryOpAssemblerGenerateDivideWithFeedbackClosure {
    pub this_: *mut BinaryOpAssembler,
    pub rhs_known_smi: bool,
}

impl BinaryOpAssemblerGenerateDivideWithFeedbackClosure {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        lhs: TNode<Smi>,
        rhs: TNode<Smi>,
        var_type_feedback: *mut TypedCodeAssemblerVariable<Smi>,
    ) -> TNode<Object> {
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_result = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(&raw mut (*(*this).this_).base.base_code_assembler)
        );
        // If rhs is known to be an Smi (for DivSmi) we want to fast path Smi
        // operation. For the normal Div operation, we want to fast path both
        // Smi and Number operations, so this path should not be marked as Deferred.
        rt::object!(
            bailout = CodeAssemblerLabel::construct(
                &raw mut (*(*this).this_).base.base_code_assembler,
                if (*this).rhs_known_smi {
                    CodeAssemblerLabelType::Deferred
                } else {
                    CodeAssemblerLabelType::NonDeferred
                }
            )
        );
        rt::object!(
            end = CodeAssemblerLabel::construct(
                &raw mut (*(*this).this_).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        TypedCodeAssemblerVariable::<Object>::assign(
            var_result,
            TNode::<Object>::from_t_node_smi(CodeStubAssembler::try_smi_div(
                (*this).this_ as *mut CodeStubAssembler,
                lhs,
                rhs,
                bailout,
            )),
        );
        TypedCodeAssemblerVariable::<Smi>::assign(
            var_type_feedback,
            CodeAssembler::smi_constant_binary_operation_feedback_type(
                &raw mut (*(*this).this_).base.base_code_assembler,
                BinaryOperationFeedbackType::SignedSmall,
            ),
        );
        CodeAssembler::goto(&raw mut (*(*this).this_).base.base_code_assembler, end);
        bind_4!(this, bailout);
        TypedCodeAssemblerVariable::<Smi>::assign(
            var_type_feedback,
            CodeAssembler::smi_constant_binary_operation_feedback_type(
                &raw mut (*(*this).this_).base.base_code_assembler,
                BinaryOperationFeedbackType::SignedSmallInputs,
            ),
        );
        let value = CodeAssembler::float64_div(
            &raw mut (*(*this).this_).base.base_code_assembler,
            CodeStubAssembler::smi_to_float64((*this).this_ as *mut CodeStubAssembler, lhs),
            CodeStubAssembler::smi_to_float64((*this).this_ as *mut CodeStubAssembler, rhs),
        );
        TypedCodeAssemblerVariable::<Object>::assign(
            var_result,
            TNode::<Object>::from_t_node_heap_number(CodeStubAssembler::allocate_heap_number_with_value(
                (*this).this_ as *mut CodeStubAssembler,
                value,
            )),
        );
        CodeAssembler::goto(&raw mut (*(*this).this_).base.base_code_assembler, end);
        bind_4!(this, end);
        TypedCodeAssemblerVariable::<Object>::value(var_result)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryOpAssemblerGenerateDivideWithFeedbackClosure_2 {
    pub this_: *mut BinaryOpAssembler,
}

impl BinaryOpAssemblerGenerateDivideWithFeedbackClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs: TNode<Float64T>, rhs: TNode<Float64T>) -> TNode<Float64T> {
        CodeAssembler::float64_div(&raw mut (*(*this).this_).base.base_code_assembler, lhs, rhs)
    }
}

impl phase::Call<TNode<Smi>, TNode<Smi>, *mut TypedCodeAssemblerVariable<Smi>, TNode<Object>>
    for BinaryOpAssemblerGenerateDivideWithFeedbackClosure
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: TNode<Smi>,
        rhs: TNode<Smi>,
        var_type_feedback: *mut TypedCodeAssemblerVariable<Smi>,
    ) -> TNode<Object> {
        BinaryOpAssemblerGenerateDivideWithFeedbackClosure::call(this, lhs, rhs, var_type_feedback)
    }
}

impl tunable::Call<TNode<Float64T>, TNode<Float64T>, TNode<Float64T>>
    for BinaryOpAssemblerGenerateDivideWithFeedbackClosure_2
{
    #[inline(always)]
    unsafe fn call(this: *const Self, lhs: TNode<Float64T>, rhs: TNode<Float64T>) -> TNode<Float64T> {
        BinaryOpAssemblerGenerateDivideWithFeedbackClosure_2::call(this, lhs, rhs)
    }
}

impl BinaryOpAssembler {
    pub unsafe fn generate_modulus_with_feedback(
        this: *mut Self,
        context: *const function_2<TNode<Context>>,
        dividend: TNode<Object>,
        divisor: TNode<Object>,
        feedback_updater: *const function_102,
        rhs_known_smi: bool,
    ) -> TNode<Object> {
        let smi_function = BinaryOpAssemblerGenerateModulusWithFeedbackClosure { this_: this };
        let float_function = BinaryOpAssemblerGenerateModulusWithFeedbackClosure_2 { this_: this };
        {
            rt::temp!(t, function_59);
            rt::temp!(t_2, function_55);
            function_59::construct::<BinaryOpAssemblerGenerateModulusWithFeedbackClosure>(t.p(), smi_function);
            Self::generate_binary_operation_with_feedback(
                this,
                context,
                dividend,
                divisor,
                feedback_updater,
                t.live(),
                {
                    function_55::construct::<BinaryOpAssemblerGenerateModulusWithFeedbackClosure_2>(
                        t_2.p(),
                        float_function,
                    );
                    t_2.live()
                },
                Operation::Modulus,
                rhs_known_smi,
            )
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryOpAssemblerGenerateModulusWithFeedbackClosure {
    pub this_: *mut BinaryOpAssembler,
}

impl BinaryOpAssemblerGenerateModulusWithFeedbackClosure {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        lhs: TNode<Smi>,
        rhs: TNode<Smi>,
        var_type_feedback: *mut TypedCodeAssemblerVariable<Smi>,
    ) -> TNodeNumber {
        let result = CodeStubAssembler::smi_mod((*this).this_ as *mut CodeStubAssembler, lhs, rhs);
        TypedCodeAssemblerVariable::<Smi>::assign(
            var_type_feedback,
            CodeStubAssembler::select_smi_constant(
                (*this).this_ as *mut CodeStubAssembler,
                CodeStubAssembler::tagged_is_smi(
                    (*this).this_ as *mut CodeStubAssembler,
                    TNode::<UnionHeapObject>::from_t_node_number(result),
                ),
                BinaryOperationFeedbackType::SignedSmall as i32,
                BinaryOperationFeedbackType::Number as i32,
            ),
        );
        result
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryOpAssemblerGenerateModulusWithFeedbackClosure_2 {
    pub this_: *mut BinaryOpAssembler,
}

impl BinaryOpAssemblerGenerateModulusWithFeedbackClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs: TNode<Float64T>, rhs: TNode<Float64T>) -> TNode<Float64T> {
        CodeAssembler::float64_mod(&raw mut (*(*this).this_).base.base_code_assembler, lhs, rhs)
    }
}

impl phase::Call<TNode<Smi>, TNode<Smi>, *mut TypedCodeAssemblerVariable<Smi>, TNodeNumber>
    for BinaryOpAssemblerGenerateModulusWithFeedbackClosure
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        lhs: TNode<Smi>,
        rhs: TNode<Smi>,
        var_type_feedback: *mut TypedCodeAssemblerVariable<Smi>,
    ) -> TNodeNumber {
        BinaryOpAssemblerGenerateModulusWithFeedbackClosure::call(this, lhs, rhs, var_type_feedback)
    }
}

impl tunable::Call<TNode<Float64T>, TNode<Float64T>, TNode<Float64T>>
    for BinaryOpAssemblerGenerateModulusWithFeedbackClosure_2
{
    #[inline(always)]
    unsafe fn call(this: *const Self, lhs: TNode<Float64T>, rhs: TNode<Float64T>) -> TNode<Float64T> {
        BinaryOpAssemblerGenerateModulusWithFeedbackClosure_2::call(this, lhs, rhs)
    }
}

impl BinaryOpAssembler {
    pub unsafe fn generate_exponentiate_with_feedback(
        this: *mut Self,
        context: *const function_2<TNode<Context>>,
        base: TNode<Object>,
        exponent: TNode<Object>,
        feedback_updater: *const function_102,
        rhs_known_smi: bool,
    ) -> TNode<Object> {
        let smi_function = BinaryOpAssemblerGenerateExponentiateWithFeedbackClosure { this_: this };
        let float_function = BinaryOpAssemblerGenerateExponentiateWithFeedbackClosure_2 { this_: this };
        {
            rt::temp!(t, function_59);
            rt::temp!(t_2, function_55);
            function_59::construct::<BinaryOpAssemblerGenerateExponentiateWithFeedbackClosure>(t.p(), smi_function);
            Self::generate_binary_operation_with_feedback(
                this,
                context,
                base,
                exponent,
                feedback_updater,
                t.live(),
                {
                    function_55::construct::<BinaryOpAssemblerGenerateExponentiateWithFeedbackClosure_2>(
                        t_2.p(),
                        float_function,
                    );
                    t_2.live()
                },
                Operation::Exponentiate,
                rhs_known_smi,
            )
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryOpAssemblerGenerateExponentiateWithFeedbackClosure {
    pub this_: *mut BinaryOpAssembler,
}

impl BinaryOpAssemblerGenerateExponentiateWithFeedbackClosure {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        base: TNode<Smi>,
        exponent: TNode<Smi>,
        var_type_feedback: *mut TypedCodeAssemblerVariable<Smi>,
    ) -> TNode<HeapNumber> {
        TypedCodeAssemblerVariable::<Smi>::assign(
            var_type_feedback,
            CodeAssembler::smi_constant_binary_operation_feedback_type(
                &raw mut (*(*this).this_).base.base_code_assembler,
                BinaryOperationFeedbackType::Number,
            ),
        );
        CodeStubAssembler::allocate_heap_number_with_value(
            (*this).this_ as *mut CodeStubAssembler,
            CodeAssembler::float64_pow(
                &raw mut (*(*this).this_).base.base_code_assembler,
                CodeStubAssembler::smi_to_float64((*this).this_ as *mut CodeStubAssembler, base),
                CodeStubAssembler::smi_to_float64((*this).this_ as *mut CodeStubAssembler, exponent),
            ),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryOpAssemblerGenerateExponentiateWithFeedbackClosure_2 {
    pub this_: *mut BinaryOpAssembler,
}

impl BinaryOpAssemblerGenerateExponentiateWithFeedbackClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, base: TNode<Float64T>, exponent: TNode<Float64T>) -> TNode<Float64T> {
        CodeAssembler::float64_pow(&raw mut (*(*this).this_).base.base_code_assembler, base, exponent)
    }
}

impl phase::Call<TNode<Smi>, TNode<Smi>, *mut TypedCodeAssemblerVariable<Smi>, TNode<HeapNumber>>
    for BinaryOpAssemblerGenerateExponentiateWithFeedbackClosure
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        base: TNode<Smi>,
        exponent: TNode<Smi>,
        var_type_feedback: *mut TypedCodeAssemblerVariable<Smi>,
    ) -> TNode<HeapNumber> {
        BinaryOpAssemblerGenerateExponentiateWithFeedbackClosure::call(this, base, exponent, var_type_feedback)
    }
}

impl tunable::Call<TNode<Float64T>, TNode<Float64T>, TNode<Float64T>>
    for BinaryOpAssemblerGenerateExponentiateWithFeedbackClosure_2
{
    #[inline(always)]
    unsafe fn call(this: *const Self, base: TNode<Float64T>, exponent: TNode<Float64T>) -> TNode<Float64T> {
        BinaryOpAssemblerGenerateExponentiateWithFeedbackClosure_2::call(this, base, exponent)
    }
}

impl BinaryOpAssembler {
    pub unsafe fn generate_bitwise_binary_op_with_optional_feedback(
        this: *mut Self,
        bitwise_op: Operation,
        left: TNode<Object>,
        right: TNode<Object>,
        context: *const function_2<TNode<Context>>,
        feedback_updater: *const function_102,
    ) -> TNode<Object> {
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            result = TypedCodeAssemblerVariable::<Object>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 }>(
                &raw mut (*this).base.base_code_assembler
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<Smi>,
            var_left_feedback = TypedCodeAssemblerVariable::<Smi>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_SMI as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            TypedCodeAssemblerVariable<Smi>,
            var_right_feedback = TypedCodeAssemblerVariable::<Smi>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_SMI as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            TypedCodeAssemblerVariable<Word32T>,
            var_left_word32 = TypedCodeAssemblerVariable::<Word32T>::construct::<{ PHI_MACHINE_REPRESENTATION_OF as u8 }>(
                &raw mut (*this).base.base_code_assembler
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<Word32T>,
            var_right_word32 = TypedCodeAssemblerVariable::<Word32T>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            TypedCodeAssemblerVariable<BigInt>,
            var_left_bigint = TypedCodeAssemblerVariable::<BigInt>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_BIGINT as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            done = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_left_number = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            do_number_op = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_left_bigint = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_left_bigint64 = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_left_number_right_bigint = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        let mut feedback_values: FeedbackValues = if !feedback_updater.is_null() {
            FeedbackValues {
                var_feedback: var_left_feedback,
                maybe_feedback_vector: std::ptr::null::<function_2<TNode<HeapObject>>>(),
                slot: std::ptr::null_mut::<TNode<UintPtrT>>(),
                update_mode: UpdateFeedbackMode::NoFeedback,
                feedback_updater,
            }
        } else {
            FeedbackValues::new()
        };
        CodeStubAssembler::tagged_to_word32_or_bigint_with_feedback(
            this as *mut CodeStubAssembler,
            function_2::<TNode<Context>>::call(context),
            left,
            if_left_number,
            var_left_word32,
            if_left_bigint,
            if is_bigint64_op_supported(this, bitwise_op) {
                if_left_bigint64
            } else {
                std::ptr::null_mut::<CodeAssemblerLabel>()
            },
            var_left_bigint,
            &raw const feedback_values,
        );
        bind!(this, if_left_number);
        feedback_values.var_feedback = if !feedback_updater.is_null() {
            var_right_feedback
        } else {
            std::ptr::null_mut::<TypedCodeAssemblerVariable<Smi>>()
        };
        CodeStubAssembler::tagged_to_word32_or_bigint_with_feedback(
            this as *mut CodeStubAssembler,
            function_2::<TNode<Context>>::call(context),
            right,
            do_number_op,
            var_right_word32,
            if_left_number_right_bigint,
            std::ptr::null_mut::<CodeAssemblerLabel>(),
            std::ptr::null_mut::<TypedCodeAssemblerVariable<BigInt>>(),
            &raw const feedback_values,
        );
        bind!(this, if_left_number_right_bigint);
        if !feedback_updater.is_null() {
            // Ensure that the feedback is updated before we throw.
            function_102::call(
                feedback_updater,
                CodeAssembler::smi_constant_binary_operation_feedback_type(
                    &raw mut (*this).base.base_code_assembler,
                    BinaryOperationFeedbackType::Any,
                ),
            );
        }
        CodeStubAssembler::throw_type_error(
            this as *mut CodeStubAssembler,
            function_2::<TNode<Context>>::call(context),
            MessageTemplate::BigIntMixedTypes,
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
        );
        bind!(this, do_number_op);
        TypedCodeAssemblerVariable::<Object>::assign(
            result,
            TNode::<Object>::from_t_node_number(CodeStubAssembler::bitwise_op(
                this as *mut CodeStubAssembler,
                TypedCodeAssemblerVariable::<Word32T>::value(var_left_word32),
                TypedCodeAssemblerVariable::<Word32T>::value(var_right_word32),
                bitwise_op,
            )),
        );
        if !feedback_updater.is_null() {
            let result_type = CodeStubAssembler::select_smi_constant(
                this as *mut CodeStubAssembler,
                CodeStubAssembler::tagged_is_smi(
                    this as *mut CodeStubAssembler,
                    TNode::<UnionHeapObject>::from_t_node_object(TypedCodeAssemblerVariable::<Object>::value(result)),
                ),
                BinaryOperationFeedbackType::SignedSmall as i32,
                BinaryOperationFeedbackType::Number as i32,
            );
            let input_feedback = CodeStubAssembler::smi_or(
                this as *mut CodeStubAssembler,
                TypedCodeAssemblerVariable::<Smi>::value(var_left_feedback),
                TypedCodeAssemblerVariable::<Smi>::value(var_right_feedback),
            );
            let feedback = CodeStubAssembler::smi_or(this as *mut CodeStubAssembler, result_type, input_feedback);
            function_102::call(feedback_updater, feedback);
        }
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, done);
        // BigInt cases.
        {
            rt::object!(
                TypedCodeAssemblerVariable<BigInt>,
                var_right_bigint = TypedCodeAssemblerVariable::<BigInt>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_BIGINT as u8 },
                >(&raw mut (*this).base.base_code_assembler)
            );
            rt::object!(
                if_both_bigint = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                if_both_bigint64 = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                if_bigint_mix = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::Deferred
                )
            );
            bind!(this, if_left_bigint);
            CodeStubAssembler::tagged_to_bigint(
                this as *mut CodeStubAssembler,
                function_2::<TNode<Context>>::call(context),
                right,
                if_bigint_mix,
                if_both_bigint,
                std::ptr::null_mut::<CodeAssemblerLabel>(),
                var_right_bigint,
                if !feedback_updater.is_null() {
                    var_right_feedback
                } else {
                    std::ptr::null_mut::<TypedCodeAssemblerVariable<Smi>>()
                },
            );
            if is_bigint64_op_supported(this, bitwise_op) {
                bind!(this, if_left_bigint64);
                CodeStubAssembler::tagged_to_bigint(
                    this as *mut CodeStubAssembler,
                    function_2::<TNode<Context>>::call(context),
                    right,
                    if_bigint_mix,
                    if_both_bigint,
                    if_both_bigint64,
                    var_right_bigint,
                    if !feedback_updater.is_null() {
                        var_right_feedback
                    } else {
                        std::ptr::null_mut::<TypedCodeAssemblerVariable<Smi>>()
                    },
                );
                bind!(this, if_both_bigint64);
                if !feedback_updater.is_null() {
                    // {feedback} is Any if {left} or {right} is non-number.
                    let feedback = CodeStubAssembler::smi_or(
                        this as *mut CodeStubAssembler,
                        TypedCodeAssemblerVariable::<Smi>::value(var_left_feedback),
                        TypedCodeAssemblerVariable::<Smi>::value(var_right_feedback),
                    );
                    function_102::call(feedback_updater, feedback);
                }
                rt::object!(
                    TypedCodeAssemblerVariable<UintPtrT>,
                    left_raw = TypedCodeAssemblerVariable::<UintPtrT>::construct::<
                        { PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 },
                    >(&raw mut (*this).base.base_code_assembler)
                );
                rt::object!(
                    TypedCodeAssemblerVariable<UintPtrT>,
                    right_raw = TypedCodeAssemblerVariable::<UintPtrT>::construct::<
                        { PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 },
                    >(&raw mut (*this).base.base_code_assembler)
                );
                CodeStubAssembler::bigint_to_raw_bytes_with_var_low(
                    this as *mut CodeStubAssembler,
                    TypedCodeAssemblerVariable::<BigInt>::value(var_left_bigint),
                    left_raw,
                    left_raw,
                );
                CodeStubAssembler::bigint_to_raw_bytes_with_var_low(
                    this as *mut CodeStubAssembler,
                    TypedCodeAssemblerVariable::<BigInt>::value(var_right_bigint),
                    right_raw,
                    right_raw,
                );
                match bitwise_op {
                    Operation::BitwiseAnd => {
                        TypedCodeAssemblerVariable::<Object>::assign(
                            result,
                            TNode::<Object>::from_t_node_bigint(CodeStubAssembler::bigint_from_int64(
                                this as *mut CodeStubAssembler,
                                CodeAssembler::unchecked_cast_t_node::<UintPtrT, IntPtrT>(
                                    &raw mut (*this).base.base_code_assembler,
                                    CodeAssembler::word_and_uint_ptr_t(
                                        &raw mut (*this).base.base_code_assembler,
                                        TypedCodeAssemblerVariable::<UintPtrT>::value(left_raw),
                                        TypedCodeAssemblerVariable::<UintPtrT>::value(right_raw),
                                    ),
                                ),
                            )),
                        );
                        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, done);
                    }
                    Operation::BitwiseOr => {
                        TypedCodeAssemblerVariable::<Object>::assign(
                            result,
                            TNode::<Object>::from_t_node_bigint(CodeStubAssembler::bigint_from_int64(
                                this as *mut CodeStubAssembler,
                                CodeAssembler::unchecked_cast_t_node::<WordT, IntPtrT>(
                                    &raw mut (*this).base.base_code_assembler,
                                    CodeAssembler::word_or_word_t(
                                        &raw mut (*this).base.base_code_assembler,
                                        TNode::<WordT>::from_t_node_uint_ptr_t(
                                            TypedCodeAssemblerVariable::<UintPtrT>::value(left_raw),
                                        ),
                                        TNode::<WordT>::from_t_node_uint_ptr_t(
                                            TypedCodeAssemblerVariable::<UintPtrT>::value(right_raw),
                                        ),
                                    ),
                                ),
                            )),
                        );
                        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, done);
                    }
                    Operation::BitwiseXor => {
                        TypedCodeAssemblerVariable::<Object>::assign(
                            result,
                            TNode::<Object>::from_t_node_bigint(CodeStubAssembler::bigint_from_int64(
                                this as *mut CodeStubAssembler,
                                CodeAssembler::unchecked_cast_t_node::<WordT, IntPtrT>(
                                    &raw mut (*this).base.base_code_assembler,
                                    CodeAssembler::word_xor(
                                        &raw mut (*this).base.base_code_assembler,
                                        TNode::<WordT>::from_t_node_uint_ptr_t(
                                            TypedCodeAssemblerVariable::<UintPtrT>::value(left_raw),
                                        ),
                                        TNode::<WordT>::from_t_node_uint_ptr_t(
                                            TypedCodeAssemblerVariable::<UintPtrT>::value(right_raw),
                                        ),
                                    ),
                                ),
                            )),
                        );
                        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, done);
                    }
                    _ => {
                        unreachable!();
                    }
                }
            }
            bind!(this, if_both_bigint);
            if !feedback_updater.is_null() {
                // Ensure that the feedback is updated even if the runtime call below
                // would throw.
                let feedback = CodeStubAssembler::smi_or(
                    this as *mut CodeStubAssembler,
                    TypedCodeAssemblerVariable::<Smi>::value(var_left_feedback),
                    TypedCodeAssemblerVariable::<Smi>::value(var_right_feedback),
                );
                function_102::call(feedback_updater, feedback);
            }
            match bitwise_op {
                Operation::BitwiseAnd => {
                    TypedCodeAssemblerVariable::<Object>::assign(
                        result,
                        CodeAssembler::call_builtin::<BigInt, BigInt, Object>(
                            &raw mut (*this).base.base_code_assembler,
                            builtin::BigIntBitwiseAndNoThrow,
                            TNode::<Object>::from_t_node_context(function_2::<TNode<Context>>::call(context)),
                            TypedCodeAssemblerVariable::<BigInt>::value(var_left_bigint),
                            TypedCodeAssemblerVariable::<BigInt>::value(var_right_bigint),
                        ),
                    );
                    // Check for sentinel that signals BigIntTooBig exception.
                    CodeAssembler::goto_if_not(
                        &raw mut (*this).base.base_code_assembler,
                        TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                            this as *mut CodeStubAssembler,
                            TNode::<UnionHeapObject>::from_t_node_object(TypedCodeAssemblerVariable::<Object>::value(
                                result,
                            )),
                        )),
                        done,
                        GotoHint::None,
                    );
                    if !feedback_updater.is_null() {
                        // Update feedback to prevent deopt loop.
                        function_102::call(
                            feedback_updater,
                            CodeAssembler::smi_constant_binary_operation_feedback_type(
                                &raw mut (*this).base.base_code_assembler,
                                BinaryOperationFeedbackType::Any,
                            ),
                        );
                    }
                    CodeStubAssembler::throw_range_error(
                        this as *mut CodeStubAssembler,
                        function_2::<TNode<Context>>::call(context),
                        MessageTemplate::BigIntTooBig,
                        optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
                        optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
                        optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
                    );
                }
                Operation::BitwiseOr => {
                    TypedCodeAssemblerVariable::<Object>::assign(
                        result,
                        CodeAssembler::call_builtin::<BigInt, BigInt, Object>(
                            &raw mut (*this).base.base_code_assembler,
                            builtin::BigIntBitwiseOrNoThrow,
                            TNode::<Object>::from_t_node_context(function_2::<TNode<Context>>::call(context)),
                            TypedCodeAssemblerVariable::<BigInt>::value(var_left_bigint),
                            TypedCodeAssemblerVariable::<BigInt>::value(var_right_bigint),
                        ),
                    );
                    // Check for sentinel that signals BigIntTooBig exception.
                    CodeAssembler::goto_if_not(
                        &raw mut (*this).base.base_code_assembler,
                        TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                            this as *mut CodeStubAssembler,
                            TNode::<UnionHeapObject>::from_t_node_object(TypedCodeAssemblerVariable::<Object>::value(
                                result,
                            )),
                        )),
                        done,
                        GotoHint::None,
                    );
                    if !feedback_updater.is_null() {
                        // Update feedback to prevent deopt loop.
                        function_102::call(
                            feedback_updater,
                            CodeAssembler::smi_constant_binary_operation_feedback_type(
                                &raw mut (*this).base.base_code_assembler,
                                BinaryOperationFeedbackType::Any,
                            ),
                        );
                    }
                    CodeStubAssembler::throw_range_error(
                        this as *mut CodeStubAssembler,
                        function_2::<TNode<Context>>::call(context),
                        MessageTemplate::BigIntTooBig,
                        optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
                        optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
                        optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
                    );
                }
                Operation::BitwiseXor => {
                    TypedCodeAssemblerVariable::<Object>::assign(
                        result,
                        CodeAssembler::call_builtin::<BigInt, BigInt, Object>(
                            &raw mut (*this).base.base_code_assembler,
                            builtin::BigIntBitwiseXorNoThrow,
                            TNode::<Object>::from_t_node_context(function_2::<TNode<Context>>::call(context)),
                            TypedCodeAssemblerVariable::<BigInt>::value(var_left_bigint),
                            TypedCodeAssemblerVariable::<BigInt>::value(var_right_bigint),
                        ),
                    );
                    // Check for sentinel that signals BigIntTooBig exception.
                    CodeAssembler::goto_if_not(
                        &raw mut (*this).base.base_code_assembler,
                        TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                            this as *mut CodeStubAssembler,
                            TNode::<UnionHeapObject>::from_t_node_object(TypedCodeAssemblerVariable::<Object>::value(
                                result,
                            )),
                        )),
                        done,
                        GotoHint::None,
                    );
                    if !feedback_updater.is_null() {
                        // Update feedback to prevent deopt loop.
                        function_102::call(
                            feedback_updater,
                            CodeAssembler::smi_constant_binary_operation_feedback_type(
                                &raw mut (*this).base.base_code_assembler,
                                BinaryOperationFeedbackType::Any,
                            ),
                        );
                    }
                    CodeStubAssembler::throw_range_error(
                        this as *mut CodeStubAssembler,
                        function_2::<TNode<Context>>::call(context),
                        MessageTemplate::BigIntTooBig,
                        optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
                        optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
                        optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
                    );
                }
                Operation::ShiftLeft => {
                    TypedCodeAssemblerVariable::<Object>::assign(
                        result,
                        CodeAssembler::call_builtin::<BigInt, BigInt, Object>(
                            &raw mut (*this).base.base_code_assembler,
                            builtin::BigIntShiftLeftNoThrow,
                            TNode::<Object>::from_t_node_context(function_2::<TNode<Context>>::call(context)),
                            TypedCodeAssemblerVariable::<BigInt>::value(var_left_bigint),
                            TypedCodeAssemblerVariable::<BigInt>::value(var_right_bigint),
                        ),
                    );
                    // Check for sentinel that signals BigIntTooBig exception.
                    CodeAssembler::goto_if_not(
                        &raw mut (*this).base.base_code_assembler,
                        TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                            this as *mut CodeStubAssembler,
                            TNode::<UnionHeapObject>::from_t_node_object(TypedCodeAssemblerVariable::<Object>::value(
                                result,
                            )),
                        )),
                        done,
                        GotoHint::None,
                    );
                    if !feedback_updater.is_null() {
                        // Update feedback to prevent deopt loop.
                        function_102::call(
                            feedback_updater,
                            CodeAssembler::smi_constant_binary_operation_feedback_type(
                                &raw mut (*this).base.base_code_assembler,
                                BinaryOperationFeedbackType::Any,
                            ),
                        );
                    }
                    CodeStubAssembler::throw_range_error(
                        this as *mut CodeStubAssembler,
                        function_2::<TNode<Context>>::call(context),
                        MessageTemplate::BigIntTooBig,
                        optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
                        optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
                        optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
                    );
                }
                Operation::ShiftRight => {
                    TypedCodeAssemblerVariable::<Object>::assign(
                        result,
                        CodeAssembler::call_builtin::<BigInt, BigInt, Object>(
                            &raw mut (*this).base.base_code_assembler,
                            builtin::BigIntShiftRightNoThrow,
                            TNode::<Object>::from_t_node_context(function_2::<TNode<Context>>::call(context)),
                            TypedCodeAssemblerVariable::<BigInt>::value(var_left_bigint),
                            TypedCodeAssemblerVariable::<BigInt>::value(var_right_bigint),
                        ),
                    );
                    // Check for sentinel that signals BigIntTooBig exception.
                    CodeAssembler::goto_if_not(
                        &raw mut (*this).base.base_code_assembler,
                        TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                            this as *mut CodeStubAssembler,
                            TNode::<UnionHeapObject>::from_t_node_object(TypedCodeAssemblerVariable::<Object>::value(
                                result,
                            )),
                        )),
                        done,
                        GotoHint::None,
                    );
                    if !feedback_updater.is_null() {
                        // Update feedback to prevent deopt loop.
                        function_102::call(
                            feedback_updater,
                            CodeAssembler::smi_constant_binary_operation_feedback_type(
                                &raw mut (*this).base.base_code_assembler,
                                BinaryOperationFeedbackType::Any,
                            ),
                        );
                    }
                    CodeStubAssembler::throw_range_error(
                        this as *mut CodeStubAssembler,
                        function_2::<TNode<Context>>::call(context),
                        MessageTemplate::BigIntTooBig,
                        optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
                        optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
                        optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
                    );
                }
                Operation::ShiftRightLogical => {
                    if !feedback_updater.is_null() {
                        // Ensure that the feedback is updated before we throw.
                        function_102::call(
                            feedback_updater,
                            CodeAssembler::smi_constant_binary_operation_feedback_type(
                                &raw mut (*this).base.base_code_assembler,
                                BinaryOperationFeedbackType::Any,
                            ),
                        );
                    }
                    // BigInt does not support logical right shift.
                    CodeStubAssembler::throw_type_error(
                        this as *mut CodeStubAssembler,
                        function_2::<TNode<Context>>::call(context),
                        MessageTemplate::BigIntShr,
                        std::ptr::null::<i8>(),
                        std::ptr::null::<i8>(),
                    );
                }
                _ => {
                    unreachable!();
                }
            }
            bind!(this, if_bigint_mix);
            if !feedback_updater.is_null() {
                // Ensure that the feedback is updated before we throw.
                function_102::call(
                    feedback_updater,
                    CodeAssembler::smi_constant_binary_operation_feedback_type(
                        &raw mut (*this).base.base_code_assembler,
                        BinaryOperationFeedbackType::Any,
                    ),
                );
            }
            CodeStubAssembler::throw_type_error(
                this as *mut CodeStubAssembler,
                function_2::<TNode<Context>>::call(context),
                MessageTemplate::BigIntMixedTypes,
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
            );
        }
        bind!(this, done);
        TypedCodeAssemblerVariable::<Object>::value(result)
    }

    pub unsafe fn generate_bitwise_binary_op_with_smi_operand_and_optional_feedback(
        this: *mut Self,
        bitwise_op: Operation,
        left: TNode<Object>,
        right: TNode<Object>,
        context: *const function_2<TNode<Context>>,
        feedback_updater: *const function_102,
    ) -> TNode<Object> {
        let right_smi =
            <CodeAssemblerCheckedNode<Object, true>>::to_smi_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base_code_assembler,
                right,
                rt::EMPTY.as_ptr(),
            ));
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            result = TypedCodeAssemblerVariable::<Object>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 }>(
                &raw mut (*this).base.base_code_assembler
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<Smi>,
            var_left_feedback = TypedCodeAssemblerVariable::<Smi>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_SMI as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            TypedCodeAssemblerVariable<Word32T>,
            var_left_word32 = TypedCodeAssemblerVariable::<Word32T>::construct::<{ PHI_MACHINE_REPRESENTATION_OF as u8 }>(
                &raw mut (*this).base.base_code_assembler
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<BigInt>,
            var_left_bigint = TypedCodeAssemblerVariable::<BigInt>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_BIGINT as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            TypedCodeAssemblerVariable<Smi>,
            feedback = TypedCodeAssemblerVariable::<Smi>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_SMI as u8 }>(
                &raw mut (*this).base.base_code_assembler
            )
        );
        // Check if the {lhs} is a Smi or a HeapObject.
        rt::object!(
            if_lhsissmi = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_lhsisnotsmi = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            do_number_op = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_bigint_mix = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            done = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                this as *mut CodeStubAssembler,
                TNode::<UnionHeapObject>::from_t_node_object(left),
            )),
            if_lhsissmi,
            if_lhsisnotsmi,
            BranchHint::None,
        );
        bind!(this, if_lhsissmi);
        let left_smi =
            <CodeAssemblerCheckedNode<Object, true>>::to_smi_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base_code_assembler,
                left,
                rt::EMPTY.as_ptr(),
            ));
        TypedCodeAssemblerVariable::<Object>::assign(
            result,
            TNode::<Object>::from_t_node_number(CodeStubAssembler::bitwise_smi_op(
                this as *mut CodeStubAssembler,
                left_smi,
                right_smi,
                bitwise_op,
            )),
        );
        if !feedback_updater.is_null() {
            if Self::is_bitwise_output_known_smi(this, bitwise_op) {
                TypedCodeAssemblerVariable::<Smi>::assign(
                    feedback,
                    CodeAssembler::smi_constant_binary_operation_feedback_type(
                        &raw mut (*this).base.base_code_assembler,
                        BinaryOperationFeedbackType::SignedSmall,
                    ),
                );
            } else {
                TypedCodeAssemblerVariable::<Smi>::assign(
                    feedback,
                    CodeStubAssembler::select_smi_constant(
                        this as *mut CodeStubAssembler,
                        CodeStubAssembler::tagged_is_smi(
                            this as *mut CodeStubAssembler,
                            TNode::<UnionHeapObject>::from_t_node_object(TypedCodeAssemblerVariable::<Object>::value(
                                result,
                            )),
                        ),
                        BinaryOperationFeedbackType::SignedSmall as i32,
                        BinaryOperationFeedbackType::Number as i32,
                    ),
                );
            }
        }
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, done);
        bind!(this, if_lhsisnotsmi);
        let left_pointer = cast_2!(this, left);
        let feedback_values = FeedbackValues {
            var_feedback: var_left_feedback,
            maybe_feedback_vector: std::ptr::null::<function_2<TNode<HeapObject>>>(),
            slot: std::ptr::null_mut::<TNode<UintPtrT>>(),
            update_mode: UpdateFeedbackMode::NoFeedback,
            feedback_updater,
        };
        CodeStubAssembler::tagged_pointer_to_word32_or_bigint_with_feedback(
            this as *mut CodeStubAssembler,
            function_2::<TNode<Context>>::call(context),
            left_pointer,
            do_number_op,
            var_left_word32,
            if_bigint_mix,
            std::ptr::null_mut::<CodeAssemblerLabel>(),
            var_left_bigint,
            &raw const feedback_values,
        );
        bind!(this, do_number_op);
        TypedCodeAssemblerVariable::<Object>::assign(
            result,
            TNode::<Object>::from_t_node_number(CodeStubAssembler::bitwise_op(
                this as *mut CodeStubAssembler,
                TypedCodeAssemblerVariable::<Word32T>::value(var_left_word32),
                TNode::<Word32T>::from_t_node_int32_t(CodeStubAssembler::smi_to_int32(
                    this as *mut CodeStubAssembler,
                    right_smi,
                )),
                bitwise_op,
            )),
        );
        if !feedback_updater.is_null() {
            let result_type = CodeStubAssembler::select_smi_constant(
                this as *mut CodeStubAssembler,
                CodeStubAssembler::tagged_is_smi(
                    this as *mut CodeStubAssembler,
                    TNode::<UnionHeapObject>::from_t_node_object(TypedCodeAssemblerVariable::<Object>::value(result)),
                ),
                BinaryOperationFeedbackType::SignedSmall as i32,
                BinaryOperationFeedbackType::Number as i32,
            );
            TypedCodeAssemblerVariable::<Smi>::assign(
                feedback,
                CodeStubAssembler::smi_or(
                    this as *mut CodeStubAssembler,
                    result_type,
                    TypedCodeAssemblerVariable::<Smi>::value(var_left_feedback),
                ),
            );
        }
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, done);
        bind!(this, if_bigint_mix);
        if !feedback_updater.is_null() {
            // Ensure that the feedback is updated before we throw.
            function_102::call(
                feedback_updater,
                CodeAssembler::smi_constant_binary_operation_feedback_type(
                    &raw mut (*this).base.base_code_assembler,
                    BinaryOperationFeedbackType::Any,
                ),
            );
        }
        CodeStubAssembler::throw_type_error(
            this as *mut CodeStubAssembler,
            function_2::<TNode<Context>>::call(context),
            MessageTemplate::BigIntMixedTypes,
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
        );
        bind!(this, done);
        if !feedback_updater.is_null() {
            function_102::call(feedback_updater, TypedCodeAssemblerVariable::<Smi>::value(feedback));
        }
        TypedCodeAssemblerVariable::<Object>::value(result)
    }
}
