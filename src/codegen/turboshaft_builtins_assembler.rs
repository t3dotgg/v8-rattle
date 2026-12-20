// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/turboshaft-builtins-assembler-inl.h

use crate::instance_types;
use crate::experimental::redline::commands::selftest_selection::Call;
use crate::include::v8_internal::is64;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::functional::function_69;
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::source_location::source_location;
use crate::lib::tuple::{TupleLoopLabel, TupleWord32, tuple, tuple_5};
use crate::opaque::{IsKnownTaggedPointerTag, LazyDeoptOnThrowTag, SharedFlagTag};
use crate::src::base::logging::{unimplemented, unreachable};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::builtins::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_1652_VALUE, SOURCE_LOCATION_IMPL_1680_VALUE, SOURCE_LOCATION_IMPL_1694_VALUE,
    SOURCE_LOCATION_IMPL_302_VALUE, SOURCE_LOCATION_IMPL_514_VALUE, SOURCE_LOCATION_IMPL_783_VALUE,
};
use crate::src::builtins::copies::src::compiler::turboshaft::assembler::AssemblerBytecodeHandlerReducer;
use crate::src::builtins::number_builtins_reducer::Asm;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::common::globals::{BinaryOperationFeedbackType, BranchHint};
use crate::src::compiler::code_assembler::MessageWithSourceLocation;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::turboshaft::access_builder::AccessBuilderTS;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterface, ConditionWithHint, ControlFlowHelperIfState,
    EmitProjectionReducerBytecodeHandlerReducer, GraphEmitterBytecodeHandlerReducer, Label, LabelBase,
    LabelBaseLikelyness, LabelBaseWord32NoLoop, LabelBase_2, Label_2, ReducerBase, ScopedVar, Var,
};
use crate::src::compiler::turboshaft::builtin_call_descriptors::{CollectArguments, NonNumberToNumericArguments};
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::{
    Any, ConstOrV, ConstOrVFloat64, ConstOrVWord32, ConstOrVWord64, LazyFrameState, OptionalOpIndex, OptionalV, V,
    VFeedbackVector, WordWithBits,
};
use crate::src::compiler::turboshaft::machine_lowering_reducer::MachineLoweringReducer;
use crate::src::compiler::turboshaft::operation_matcher::OperationMatcher;
use crate::src::compiler::turboshaft::operations::LoadOpKind;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::representations::MemoryRepresentation;
use crate::src::compiler::turboshaft::runtime_call_descriptors::{Create, ReThrow, ReThrowArguments, RuntimeDescriptor};
use crate::src::compiler::turboshaft::variable_reducer::VariableReducer;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::execution::isolate::Isolate;
use crate::src::heap::factory::Factory;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::contexts::Context;
use crate::src::objects::elements_kind::{ElementsKind, elements_kind_to_shift_size};
use crate::src::objects::feedback_vector::{FeedbackVector, UpdateFeedbackMode};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::{Object, ObjectConversion, WriteBarrierMode};
use crate::src::objects::oddball::{Oddball, Undefined};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::TaggedSmi;
use crate::src::objects::union::{Union, UnionHeapNumberBigInt_4, UnionHeapObject, UnionStringBigInt};
use crate::src::sandbox::trusted_pointer_tag::TRUSTED_POINTER_NULL_TAG;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackCollectorReducer {
    pub base: VariableReducer<EmitProjectionReducerBytecodeHandlerReducer>,
    pub isolate: *mut Isolate,
    pub factory: *mut Factory,
    pub broker: *mut JSHeapBroker,
    pub undetectable_objects_protector: optional<bool>,
    pub maybe_feedback_vector: VFeedbackVector,
    pub slot_id: V<WordWithBits<64>>,
    pub bytecode_array: V<BytecodeArray>,
    pub embedded_feedback_offset: V<WordWithBits<64>>,
    pub feedback_mode: FeedbackMode,
    pub feedback: Var<Smi, AssemblerBytecodeHandlerReducer>,
    pub feedback_on_exception: Var<Smi, AssemblerBytecodeHandlerReducer>,
    pub mode: UpdateFeedbackMode,
}

impl FeedbackCollectorReducer {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MachineLoweringReducer::<VariableReducer<EmitProjectionReducerBytecodeHandlerReducer>>::construct::<
            AssemblerBytecodeHandlerReducer,
            AssemblerBytecodeHandlerReducer,
        >(this as *mut MachineLoweringReducer<VariableReducer<EmitProjectionReducerBytecodeHandlerReducer>>);
        (*this).maybe_feedback_vector = VFeedbackVector::new();
        (*this).slot_id = V::<WordWithBits<64>>::new();
        (*this).bytecode_array = V::<BytecodeArray>::new();
        (*this).embedded_feedback_offset = V::<WordWithBits<64>>::new();
        (*this).feedback_mode = FeedbackMode::VectorSlot;
        (*this).feedback = Var::<Smi, AssemblerBytecodeHandlerReducer>::new::<Self>(this);
        (*this).feedback_on_exception = Var::<Smi, AssemblerBytecodeHandlerReducer>::new::<Self>(this);
        (*this).mode = Self::default_update_feedback_mode();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MachineLoweringReducer::<VariableReducer<EmitProjectionReducerBytecodeHandlerReducer>>::destroy(
            this as *mut MachineLoweringReducer<VariableReducer<EmitProjectionReducerBytecodeHandlerReducer>>,
        );
    }

    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerBytecodeHandlerReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut AssemblerBytecodeHandlerReducer
    }

    #[inline]
    pub unsafe fn has_feedback_collector() -> bool { true }

    #[inline]
    pub unsafe fn combine_feedback(this: *mut Self, additional_feedback: i32) {
        AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::code_comment(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
            MessageWithSourceLocation::new(
                c"CombineFeedback".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_302_VALUE.p() }),
            ),
        );
        Var::<Smi, AssemblerBytecodeHandlerReducer>::assign::<ConstOrV<Smi, TaggedSmi>>(
            &raw mut (*this).feedback,
            ConstOrV::<Smi, TaggedSmi>::from_v(Self::smi_bitwise_or(
                &raw mut (*Self::asm(this)).base_reducer_stack as *mut Self,
                Var::<Smi, AssemblerBytecodeHandlerReducer>::to_smi_v(&raw const (*this).feedback),
                AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::smi_constant(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                    Smi::from_int(additional_feedback),
                ),
            )),
        );
    }

    #[inline]
    pub unsafe fn overwrite_feedback(this: *mut Self, new_feedback: i32) {
        AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::code_comment(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
            MessageWithSourceLocation::new(
                c"OverwriteFeedback".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1652_VALUE.p() }),
            ),
        );
        Var::<Smi, AssemblerBytecodeHandlerReducer>::assign::<ConstOrV<Smi, TaggedSmi>>(
            &raw mut (*this).feedback,
            ConstOrV::<Smi, TaggedSmi>::from_v(
                AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::smi_constant(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                    Smi::from_int(new_feedback),
                ),
            ),
        );
    }

    #[inline]
    pub unsafe fn combine_exception_feedback(this: *mut Self) {
        Var::<Smi, AssemblerBytecodeHandlerReducer>::assign::<ConstOrV<Smi, TaggedSmi>>(
            &raw mut (*this).feedback,
            ConstOrV::<Smi, TaggedSmi>::from_v(Self::smi_bitwise_or(
                &raw mut (*Self::asm(this)).base_reducer_stack as *mut Self,
                Var::<Smi, AssemblerBytecodeHandlerReducer>::to_smi_v(&raw const (*this).feedback),
                Var::<Smi, AssemblerBytecodeHandlerReducer>::to_smi_v(&raw const (*this).feedback_on_exception),
            )),
        );
    }

    #[inline]
    pub unsafe fn load_feedback_vector_slot(
        this: *mut Self,
        feedback_vector: V<FeedbackVector>,
        slot: V<WordWithBits<64>>,
        additional_offset: i32,
    ) -> V<UnionHeapObject> {
        AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::code_comment(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
            MessageWithSourceLocation::new(
                c"LoadFeedbackVectorSlot".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1680_VALUE.p() }),
            ),
        );
        let header_size = FeedbackVector::RAW_FEEDBACK_SLOTS_OFFSET.wrapping_add(additional_offset);
        let offset = BuiltinsReducer::element_offset_from_index(
            &raw mut (*Self::asm(this)).base_reducer_stack as *mut BuiltinsReducer,
            ConstOrVWord64::from_v(slot),
            ElementsKind::HOLEY_ELEMENTS,
            header_size as isize,
        );
        V::cast_op_index(
            AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::load_optional_op_index(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                feedback_vector.base,
                OptionalOpIndex::from_op_index(offset.base),
                LoadOpKind::tagged_base(),
                MemoryRepresentation::any_tagged(),
                0,
                0,
            ),
        )
    }

    #[inline]
    pub unsafe fn store_feedback_vector_slot(
        this: *mut Self,
        feedback_vector: V<FeedbackVector>,
        slot: V<WordWithBits<64>>,
        value: V<Object>,
        barrier_mode: WriteBarrierMode,
        additional_offset: i32,
    ) {
        AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::code_comment(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
            MessageWithSourceLocation::new(
                c"StoreFeedbackVectorSlot".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1694_VALUE.p() }),
            ),
        );
        let header_size = FeedbackVector::RAW_FEEDBACK_SLOTS_OFFSET.wrapping_add(additional_offset);
        let offset = BuiltinsReducer::element_offset_from_index(
            &raw mut (*Self::asm(this)).base_reducer_stack as *mut BuiltinsReducer,
            ConstOrVWord64::from_v(slot),
            ElementsKind::HOLEY_ELEMENTS,
            header_size as isize,
        );
        match barrier_mode {
            WriteBarrierMode::SKIP_WRITE_BARRIER => {
                AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::store_optional_op_index(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                    feedback_vector.base,
                    OptionalOpIndex::from_op_index(offset.base),
                    value.base,
                    LoadOpKind::tagged_base(),
                    MemoryRepresentation::any_tagged(),
                    WriteBarrierKind::NoWriteBarrier,
                    0,
                    0,
                    false,
                    TRUSTED_POINTER_NULL_TAG,
                );
            }
            WriteBarrierMode::SKIP_WRITE_BARRIER_SCOPE
            | WriteBarrierMode::SKIP_WRITE_BARRIER_FOR_GC
            | WriteBarrierMode::UNSAFE_SKIP_WRITE_BARRIER
            | WriteBarrierMode::UPDATE_WRITE_BARRIER => {
                unimplemented!();
            }
            WriteBarrierMode::UPDATE_EPHEMERON_KEY_WRITE_BARRIER => {
                unreachable!();
            }
        }
    }

    #[inline]
    pub unsafe fn set_embedded_feedback(
        this: *mut Self,
        bytecode_array: V<BytecodeArray>,
        feedback_offset: V<WordWithBits<64>>,
    ) {
        (*this).bytecode_array = bytecode_array;
        (*this).embedded_feedback_offset = feedback_offset;
        Var::<Smi, AssemblerBytecodeHandlerReducer>::assign::<ConstOrV<Smi, TaggedSmi>>(
            &raw mut (*this).feedback,
            ConstOrV::<Smi, TaggedSmi>::from_v(
                AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::smi_constant(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                    Smi::from_int(0),
                ),
            ),
        );
        Var::<Smi, AssemblerBytecodeHandlerReducer>::assign::<ConstOrV<Smi, TaggedSmi>>(
            &raw mut (*this).feedback_on_exception,
            ConstOrV::<Smi, TaggedSmi>::from_v(Var::<Smi, AssemblerBytecodeHandlerReducer>::get(
                &raw const (*this).feedback,
            )),
        );
        (*this).feedback_mode = FeedbackMode::Embedded;
    }

    #[inline]
    pub unsafe fn default_update_feedback_mode() -> UpdateFeedbackMode { UpdateFeedbackMode::OptionalFeedback }

    #[inline]
    pub unsafe fn update_feedback(this: *mut Self) {
        if matches!((*this).feedback_mode, FeedbackMode::Embedded) {
            Self::update_embedded_feedback(this);
            return;
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::code_comment(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
            MessageWithSourceLocation::new(
                c"UpdateFeedback".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_783_VALUE.p() }),
            ),
        );
        if matches!((*this).mode, UpdateFeedbackMode::NoFeedback) {
            unreachable!();
        }
        rt::object!(
            Label_2,
            done = Label_2::construct::<Self, AssemblerBytecodeHandlerReducer>(
                this,
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        if matches!((*this).mode, UpdateFeedbackMode::OptionalFeedback) {
            AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_goto_if::<
                Label_2,
                tuple_5,
                tuple_5,
                tuple_5,
                LabelBase_2<false>,
            >(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                ConditionWithHint::new(
                    AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::is_undefined(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                        V::<Object>::from_v_feedback_vector_union((*this).maybe_feedback_vector),
                    ),
                    BranchHint::None,
                ),
                done,
                rt::zeroed!(tuple_5),
            );
        }
        let feedback_vector =
            V::<FeedbackVector>::cast::<Union<FeedbackVector, Undefined>>((*this).maybe_feedback_vector);
        let feedback_element = Self::load_feedback_vector_slot(this, feedback_vector, (*this).slot_id, 0);
        let previous_feedback = V::<Smi>::cast::<UnionHeapObject>(feedback_element);
        let combined_feedback = Self::smi_bitwise_or(
            &raw mut (*Self::asm(this)).base_reducer_stack as *mut Self,
            previous_feedback,
            Var::<Smi, AssemblerBytecodeHandlerReducer>::to_smi_v(&raw const (*this).feedback),
        );
        {
            let mut state = rt::room!(ControlFlowHelperIfState<ReducerBase<GraphEmitterBytecodeHandlerReducer>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_end_if_bytecode_handler_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_bind_if_not(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::smi_equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConstOrV::<Smi, TaggedSmi>::from_v(previous_feedback), ConstOrV::<Smi, TaggedSmi>::from_v(combined_feedback)), BranchHint::None), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    Self::store_feedback_vector_slot(
                        this,
                        feedback_vector,
                        (*this).slot_id,
                        V::<Object>::from_v_smi(combined_feedback),
                        WriteBarrierMode::SKIP_WRITE_BARRIER,
                        0,
                    );
                    // TODO(nicohartmann):
                    // ReportFeedbackUpdate(maybe_feedback_vector, slot_id,
                    // "UpdateFeedback");
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_finish_if_block_bytecode_handler_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_goto::<
            Label_2,
            tuple_5,
            tuple_5,
            tuple_5,
            LabelBase_2<false>,
        >(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
            done,
            rt::zeroed!(tuple_5),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_bind::<
            Label_2,
            tuple<bool>,
            LabelBase_2<false>,
        >(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
            done,
            SourceLocation::current_if_debug(),
        )
        .parts();
    }

    #[inline]
    pub unsafe fn smi_bitwise_or(this: *mut Self, a: V<Smi>, b: V<Smi>) -> V<Smi> {
        AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::bitcast_word_ptr_to_smi(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
            AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::word_ptr_bitwise_or(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                ConstOrVWord64::from_v(
                    AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::bitcast_smi_to_word_ptr(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                        a,
                    ),
                ),
                ConstOrVWord64::from_v(
                    AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::bitcast_smi_to_word_ptr(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                        b,
                    ),
                ),
            ),
        )
    }

    #[inline]
    pub unsafe fn update_embedded_feedback(this: *mut Self) {
        AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::code_comment(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
            MessageWithSourceLocation::new(
                c"UpdateEmbeddedFeedback".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_514_VALUE.p() }),
            ),
        );
        rt::object!(
            Label_2,
            done = Label_2::construct::<Self, AssemblerBytecodeHandlerReducer>(
                this,
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        // Load old encoded feedback byte from BytecodeArray.
        let old_feedback = V::<WordWithBits<32>>::from_op_index(AssemblerOpInterface::<
            ReducerBase<GraphEmitterBytecodeHandlerReducer>,
        >::load_optional_op_index(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
            (*this).bytecode_array.base,
            OptionalOpIndex::from_op_index((*this).embedded_feedback_offset.base),
            LoadOpKind::tagged_base(),
            MemoryRepresentation::uint8(),
            0,
            0,
        ));
        // Encode current feedback (Smi bits → type index via encode table).
        let encode_table = V::<WordWithBits<64>>::from_op_index(AssemblerOpInterface::<
            ReducerBase<GraphEmitterBytecodeHandlerReducer>,
        >::external_constant(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
            ExternalReference::binary_operation_feedback_encode_table(),
        ));
        let feedback_word = AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::change_uint32_to_uint_ptr(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::untag_smi_number_builtins_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, Var::<Smi, AssemblerBytecodeHandlerReducer>::to_smi_v(&raw const (*this).feedback)));
        let current_index = V::<WordWithBits<32>>::from_op_index(AssemblerOpInterface::<
            ReducerBase<GraphEmitterBytecodeHandlerReducer>,
        >::load_optional_op_index(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
            encode_table.base,
            OptionalOpIndex::from_op_index(feedback_word.base),
            LoadOpKind::raw_aligned(),
            MemoryRepresentation::uint8(),
            0,
            0,
        ));
        // Combine via transition table: table[old << kShift | current].
        let shift: i32 = 4;
        let transition_table = V::<WordWithBits<64>>::from_op_index(AssemblerOpInterface::<
            ReducerBase<GraphEmitterBytecodeHandlerReducer>,
        >::external_constant(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
            ExternalReference::binary_operation_feedback_transition_table(),
        ));
        let table_index = AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::word32_bitwise_or(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
            ConstOrVWord32::from_v(
                AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::word32_shift_left(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                    ConstOrVWord32::from_v(old_feedback),
                    ConstOrVWord32::new(shift as u32),
                ),
            ),
            ConstOrVWord32::from_v(current_index),
        );
        let new_feedback = V::<WordWithBits<32>>::from_op_index(AssemblerOpInterface::<
            ReducerBase<GraphEmitterBytecodeHandlerReducer>,
        >::load_optional_op_index(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
            transition_table.base,
            OptionalOpIndex::from_op_index(
                AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::change_uint32_to_uint_ptr(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                    table_index,
                )
                .base,
            ),
            LoadOpKind::raw_aligned(),
            MemoryRepresentation::uint8(),
            0,
            0,
        ));
        AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_goto_if::<
            Label_2,
            tuple_5,
            tuple_5,
            tuple_5,
            LabelBase_2<false>,
        >(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
            ConditionWithHint::new(
                AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::word32_equal(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                    ConstOrVWord32::from_v(old_feedback),
                    ConstOrVWord32::from_v(new_feedback),
                ),
                BranchHint::None,
            ),
            done,
            rt::zeroed!(tuple_5),
        );
        // Store updated feedback byte back to BytecodeArray.
        AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::store_optional_op_index(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
            (*this).bytecode_array.base,
            OptionalOpIndex::from_op_index((*this).embedded_feedback_offset.base),
            new_feedback.base,
            LoadOpKind::tagged_base(),
            MemoryRepresentation::uint8(),
            WriteBarrierKind::NoWriteBarrier,
            0,
            0,
            false,
            TRUSTED_POINTER_NULL_TAG,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_goto::<
            Label_2,
            tuple_5,
            tuple_5,
            tuple_5,
            LabelBase_2<false>,
        >(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
            done,
            rt::zeroed!(tuple_5),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_bind::<
            Label_2,
            tuple<bool>,
            LabelBase_2<false>,
        >(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
            done,
            SourceLocation::current_if_debug(),
        )
        .parts();
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FeedbackMode {
    VectorSlot,
    Embedded,
}

impl Asm<AssemblerBytecodeHandlerReducer> for FeedbackCollectorReducer {
    #[inline(always)]
    unsafe fn asm(this: *mut Self) -> *mut AssemblerBytecodeHandlerReducer { FeedbackCollectorReducer::asm(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinsReducer {
    pub base: FeedbackCollectorReducer,
    pub matcher: OperationMatcher,
}

impl BuiltinsReducer {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FeedbackCollectorReducer::construct(this as *mut FeedbackCollectorReducer);
        (*this).matcher =
            OperationMatcher::new(PipelineData::graph(AssemblerBytecodeHandlerReducer::data(Self::asm(this))));
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FeedbackCollectorReducer::destroy(this as *mut FeedbackCollectorReducer); }

    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerBytecodeHandlerReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut AssemblerBytecodeHandlerReducer
    }

    #[inline]
    pub unsafe fn emit_epilog(this: *mut Self, catch_block: *mut Block) {
        if !catch_block.is_null() {
            // If the handler can potentially throw, we catch the exception here and
            // update the feedback vector before we rethrow the exception.
            if AssemblerBytecodeHandlerReducer::bind(Self::asm(this), catch_block) {
                let exception =
                    AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::catch_block_begin(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                    );
                FeedbackCollectorReducer::combine_exception_feedback(
                    &raw mut (*Self::asm(this)).base_reducer_stack as *mut FeedbackCollectorReducer,
                );
                FeedbackCollectorReducer::update_feedback(
                    &raw mut (*Self::asm(this)).base_reducer_stack as *mut FeedbackCollectorReducer,
                );
                Self::call_runtime::<ReThrowArguments, Any, { ReThrow::FUNCTION as i32 }, ReThrow>(
                    &raw mut (*Self::asm(this)).base_reducer_stack as *mut Self,
                    AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::no_context_constant(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                    ),
                    &ReThrowArguments { exception },
                );
                AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::unreachable(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                );
            }
        }
    }

    #[inline]
    pub unsafe fn is_bigint_instance_type(this: *mut Self, instance_type: ConstOrVWord32) -> V<WordWithBits<32>> {
        Self::instance_type_equal(this, instance_type, ConstOrVWord32::new(instance_types::BIGINT_TYPE as u32))
    }

    #[inline]
    pub unsafe fn is_small_bigint(this: *mut Self, value: V<BigInt>) -> V<WordWithBits<32>> { unimplemented!() }

    #[inline]
    pub unsafe fn instance_type_equal(
        this: *mut Self,
        instance_type: ConstOrVWord32,
        other_instance_type: ConstOrVWord32,
    ) -> V<WordWithBits<32>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::word32_equal(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
            instance_type,
            other_instance_type,
        )
    }

    #[inline]
    pub unsafe fn element_offset_from_index(
        this: *mut Self,
        index: ConstOrVWord64,
        kind: ElementsKind,
        base_size: isize,
    ) -> V<WordWithBits<64>> {
        let element_size_shift = elements_kind_to_shift_size(kind);
        let mut constant_index = Self::try_to_int_ptr_constant(this, index);
        if constant_index.to_bool() {
            return AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::word_ptr_constant(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                base_size.wrapping_add(
                    (1i32.wrapping_shl(element_size_shift as u32) as isize)
                        .wrapping_mul(*optional::<isize>::deref_mut(&raw mut constant_index)),
                ) as usize,
            );
        }
        if element_size_shift == 0 {
            AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::word_ptr_add(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                ConstOrVWord64::new(base_size as usize),
                index,
            )
        } else {
            AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::word_ptr_add(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                ConstOrVWord64::new(base_size as usize),
                ConstOrVWord64::from_v(
                    AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::word_ptr_shift_left(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                        index,
                        ConstOrVWord32::new(element_size_shift as u32),
                    ),
                ),
            )
        }
    }

    #[inline]
    pub unsafe fn try_to_int_ptr_constant(this: *mut Self, index: ConstOrVWord64) -> optional<isize> {
        if ConstOrVWord64::is_constant(&raw const index) {
            return optional::<isize>::from_v_usize(ConstOrVWord64::constant_value(&raw const index));
        }
        let mut value: isize = 0;
        if (*this).matcher.match_integral_word_ptr_constant(
            V::<Any>::from_v_word64_word_with_bits(ConstOrVWord64::value(&raw const index)),
            &raw mut value,
        ) {
            return optional::from_v(value);
        }
        optional::<isize>::from_nullopt_t_isize(NULLOPT)
    }

    #[inline]
    pub unsafe fn tagged_to_word32_or_bigint_impl(
        this: *mut Self,
        context: V<Context>,
        value: V<Object>,
        is_known_tagged_pointer: StrongAlias<IsKnownTaggedPointerTag, bool>,
        if_number: *mut Label<WordWithBits<32>>,
        if_bigint: *mut Label<BigInt>,
        if_bigint64: *mut Label<BigInt>,
    ) {
        if !*StrongAlias::<IsKnownTaggedPointerTag, bool>::to_bool(&raw const is_known_tagged_pointer) {
            {
                let mut state = rt::room!(ControlFlowHelperIfState<ReducerBase<GraphEmitterBytecodeHandlerReducer>>);
                let mut iteration: i32 = 0;
                let mut bound = false as i32;
                while iteration < 3 {
                    if iteration == 2 {
                        AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_end_if_bytecode_handler_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, &raw mut state);
                    } else if iteration == 0
                        && {
                            bound = AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_bind_if(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::is_smi(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, value), BranchHint::None), &raw mut state) as i32;
                            bound
                        } != 0
                    {
                        FeedbackCollectorReducer::combine_feedback(
                            &raw mut (*Self::asm(this)).base_reducer_stack as *mut FeedbackCollectorReducer,
                            BinaryOperationFeedbackType::SignedSmall as i32,
                        );
                        AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_goto::<Label<WordWithBits<32>>, *const tuple<ConstOrVWord32>, TupleWord32, tuple<ConstOrVWord32>, LabelBaseWord32NoLoop>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, if_number, &tuple::<ConstOrVWord32>::from_u::<V<WordWithBits<32>>, WordWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::untag_smi_number_builtins_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, V::<Smi>::cast::<Object>(value))));
                    }
                    if bound != 0 {
                        AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_finish_if_block_bytecode_handler_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, &raw mut state);
                    }
                    bound = false as i32;
                    iteration += 1;
                }
            }
        }
        rt::object!(ScopedVar<HeapObject, AssemblerBytecodeHandlerReducer>, value_heap_object = ScopedVar::<HeapObject, AssemblerBytecodeHandlerReducer>::construct::<Self, V<HeapObject>>(this, V::<HeapObject>::cast::<Object>(value)));
        {
            rt::local!(parts, TupleLoopLabel);
            {
                rt::temp!(t, function_69);
                AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_while(
                    parts,
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                    {
                        function_69::construct::<TaggedToWord32OrBigIntImplClosure>(
                            t.p(),
                            TaggedToWord32OrBigIntImplClosure { this_: this },
                        );
                        t.live()
                    },
                );
            }
            let _parts = rt::guard(parts);
            let run_loop_667 = &raw mut (*parts).__base.base___tuple_leaf.__value;
            let loop_header_xx = &raw mut (*parts).__base.base___tuple_leaf_.__value;
            let loop_exit_xx = &raw mut (*parts).__base.base___tuple_leaf__.__value;
            while *run_loop_667 {
                let map = AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::load_map_field(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                    Var::<HeapObject, AssemblerBytecodeHandlerReducer>::to_object_v(
                        value_heap_object as *const Var<HeapObject, AssemblerBytecodeHandlerReducer>,
                    ),
                    StrongAlias::<SharedFlagTag, bool>::from_move(false),
                );
                {
                    let mut state =
                        rt::room!(ControlFlowHelperIfState<ReducerBase<GraphEmitterBytecodeHandlerReducer>>);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_end_if_bytecode_handler_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_bind_if(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::is_heap_number_map(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, V::<Object>::from_v_map(map)), BranchHint::None), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            FeedbackCollectorReducer::combine_feedback(
                                &raw mut (*Self::asm(this)).base_reducer_stack as *mut FeedbackCollectorReducer,
                                BinaryOperationFeedbackType::Number as i32,
                            );
                            let value_float64 = AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::load_heap_number_value(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, V::<HeapNumber>::cast_op_index(Var::<HeapObject, AssemblerBytecodeHandlerReducer>::to_op_index(value_heap_object as *const Var<HeapObject, AssemblerBytecodeHandlerReducer>)));
                            AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_goto::<Label<WordWithBits<32>>, *const tuple<ConstOrVWord32>, TupleWord32, tuple<ConstOrVWord32>, LabelBaseWord32NoLoop>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, if_number, &tuple::<ConstOrVWord32>::from_u::<V<WordWithBits<32>>, WordWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::js_truncate_float64_to_word32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConstOrVFloat64::from_v(value_float64))));
                        }
                        if bound != 0 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_finish_if_block_bytecode_handler_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, &raw mut state);
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
                let instance_type =
                    AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::load_instance_type_field(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                        map,
                    );
                if ObjectConversion::ToNumeric == ObjectConversion::ToNumeric {
                    {
                        let mut state =
                            rt::room!(ControlFlowHelperIfState<ReducerBase<GraphEmitterBytecodeHandlerReducer>>);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_end_if_bytecode_handler_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, &raw mut state);
                            } else if iteration == 0
                                && {
                                    bound = AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_bind_if(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConditionWithHint::new(Self::is_bigint_instance_type(this, ConstOrVWord32::from_v(instance_type)), BranchHint::None), &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                let value_bigint = V::<BigInt>::cast_op_index(Var::<
                                    HeapObject,
                                    AssemblerBytecodeHandlerReducer,
                                >::to_op_index(
                                    value_heap_object as *const Var<HeapObject, AssemblerBytecodeHandlerReducer>,
                                ));
                                if is64() && !if_bigint64.is_null() {
                                    {
                                        let mut state = rt::room!(
                                            ControlFlowHelperIfState<ReducerBase<GraphEmitterBytecodeHandlerReducer>>
                                        );
                                        let mut iteration: i32 = 0;
                                        let mut bound = false as i32;
                                        while iteration < 3 {
                                            if iteration == 2 {
                                                AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_end_if_bytecode_handler_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, &raw mut state);
                                            } else if iteration == 0 && {
                                                bound = AssemblerOpInterface::<
                                                    ReducerBase<GraphEmitterBytecodeHandlerReducer>,
                                                >::control_flow_helper_bind_if(
                                                    &raw mut (*Self::asm(this)).base_reducer_stack
                                                        as *mut AssemblerOpInterface<
                                                            ReducerBase<GraphEmitterBytecodeHandlerReducer>,
                                                        >,
                                                    ConditionWithHint::new(
                                                        Self::is_small_bigint(this, value_bigint),
                                                        BranchHint::None,
                                                    ),
                                                    &raw mut state,
                                                ) as i32;
                                                bound
                                            } != 0
                                            {
                                                FeedbackCollectorReducer::combine_feedback(
                                                    &raw mut (*Self::asm(this)).base_reducer_stack
                                                        as *mut FeedbackCollectorReducer,
                                                    BinaryOperationFeedbackType::BigInt64 as i32,
                                                );
                                                AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_goto::<Label<BigInt>, *const tuple<V<BigInt>>, tuple<V<BigInt>>, tuple<V<BigInt>>, LabelBase<false, BigInt>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, if_bigint64, &tuple::<V<BigInt>>::from_u_2(value_bigint));
                                            }
                                            if bound != 0 {
                                                AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_finish_if_block_bytecode_handler_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, &raw mut state);
                                            }
                                            bound = false as i32;
                                            iteration += 1;
                                        }
                                    }
                                }
                                FeedbackCollectorReducer::combine_feedback(
                                    &raw mut (*Self::asm(this)).base_reducer_stack as *mut FeedbackCollectorReducer,
                                    BinaryOperationFeedbackType::BigInt as i32,
                                );
                                AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_goto::<Label<BigInt>, *const tuple<V<BigInt>>, tuple<V<BigInt>>, tuple<V<BigInt>>, LabelBase<false, BigInt>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, if_bigint, &tuple::<V<BigInt>>::from_u_2(value_bigint));
                            }
                            if bound != 0 {
                                AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_finish_if_block_bytecode_handler_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, &raw mut state);
                            }
                            bound = false as i32;
                            iteration += 1;
                        }
                    }
                }
                // Not HeapNumber (or BigInt if conversion == ToNumeric).
                if FeedbackCollectorReducer::has_feedback_collector() {
                    // We do not require an Or with earlier feedback here because once we
                    // convert the value to a Numeric, we cannot reach this path. We can
                    // only reach this path on the first pass when the feedback is kNone.
                }
                {
                    let mut state =
                        rt::room!(ControlFlowHelperIfState<ReducerBase<GraphEmitterBytecodeHandlerReducer>>);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_end_if_bytecode_handler_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_bind_if(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConditionWithHint::new(Self::instance_type_equal(this, ConstOrVWord32::from_v(instance_type), ConstOrVWord32::new(instance_types::ODDBALL_TYPE as u32)), BranchHint::None), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            FeedbackCollectorReducer::overwrite_feedback(
                                &raw mut (*Self::asm(this)).base_reducer_stack as *mut FeedbackCollectorReducer,
                                BinaryOperationFeedbackType::NumberOrOddball as i32,
                            );
                            let oddball_value = AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::load_field_object::<Oddball, Union<HeapNumber, Oddball>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, V::<Oddball>::cast_op_index(Var::<HeapObject, AssemblerBytecodeHandlerReducer>::to_op_index(value_heap_object as *const Var<HeapObject, AssemblerBytecodeHandlerReducer>)), &AccessBuilderTS::for_heap_number_or_oddball_value());
                            AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_goto::<Label<WordWithBits<32>>, *const tuple<ConstOrVWord32>, TupleWord32, tuple<ConstOrVWord32>, LabelBaseWord32NoLoop>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, if_number, &tuple::<ConstOrVWord32>::from_u::<V<WordWithBits<32>>, WordWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::js_truncate_float64_to_word32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConstOrVFloat64::from_v(oddball_value))));
                        }
                        if bound != 0 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_finish_if_block_bytecode_handler_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, &raw mut state);
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
                // Not an oddball either -> convert.
                // TODO(nicohartmann): We have to make sure that we store the feedback if
                // any of those calls throws an exception.
                FeedbackCollectorReducer::overwrite_feedback(
                    &raw mut (*Self::asm(this)).base_reducer_stack as *mut FeedbackCollectorReducer,
                    BinaryOperationFeedbackType::Any as i32,
                );
                let converted_value = V::<Object>::from_v_numeric(Self::call_builtin(
                    &raw mut (*Self::asm(this)).base_reducer_stack as *mut Self,
                    context,
                    &NonNumberToNumericArguments {
                        input: V::<UnionStringBigInt>::cast_op_index(
                            Var::<HeapObject, AssemblerBytecodeHandlerReducer>::to_op_index(
                                value_heap_object as *const Var<HeapObject, AssemblerBytecodeHandlerReducer>,
                            ),
                        ),
                    },
                ));
                AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_goto_if::<Label<WordWithBits<32>>, *const tuple<ConstOrVWord32>, TupleWord32, tuple<ConstOrVWord32>, LabelBaseWord32NoLoop>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::is_smi(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, converted_value), BranchHint::None), if_number, &tuple::<ConstOrVWord32>::from_u::<V<WordWithBits<32>>, WordWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::untag_smi_number_builtins_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, V::<Smi>::cast::<Object>(converted_value))));
                Var::<HeapObject, AssemblerBytecodeHandlerReducer>::assign::<V<HeapObject>>(
                    value_heap_object as *mut Var<HeapObject, AssemblerBytecodeHandlerReducer>,
                    V::<HeapObject>::cast::<Object>(converted_value),
                );
                AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_end_while_loop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, loop_header_xx, loop_exit_xx);
                *run_loop_667 = false;
            }
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::unreachable(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
        );
    }

    #[inline]
    pub unsafe fn call_runtime<T: Copy, U: Copy, const N: i32, Desc: Copy>(
        this: *mut Self,
        context: V<Context>,
        args: *const T,
    ) -> V<U>
    where
        T: CollectArguments,
        RuntimeDescriptor<Desc>: Create,
    {
        AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::call_runtime::<T, U, N, Desc>(
            this as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
            context,
            args,
        )
    }

    #[inline]
    pub unsafe fn call_builtin(
        this: *mut Self,
        context: V<Context>,
        args: *const NonNumberToNumericArguments,
    ) -> V<UnionHeapNumberBigInt_4> {
        AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::call_builtin_lazy_frame_state_context_non_number_to_numeric(this as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, OptionalV::<LazyFrameState>::nullopt(), context, args, StrongAlias::<LazyDeoptOnThrowTag, bool>::from_move(false))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedToWord32OrBigIntImplClosure {
    pub this_: *mut BuiltinsReducer,
}

impl TaggedToWord32OrBigIntImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> V<WordWithBits<32>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::resolve_word32(
            &raw mut (*BuiltinsReducer::asm((*this).this_)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
            &ConstOrVWord32::new(1),
        )
    }
}

impl Asm<AssemblerBytecodeHandlerReducer> for BuiltinsReducer {
    #[inline(always)]
    unsafe fn asm(this: *mut Self) -> *mut AssemblerBytecodeHandlerReducer { BuiltinsReducer::asm(this) }
}

impl Call<V<WordWithBits<32>>, 0> for TaggedToWord32OrBigIntImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> V<WordWithBits<32>> { TaggedToWord32OrBigIntImplClosure::call(this) }
}
