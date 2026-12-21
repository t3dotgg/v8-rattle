// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/turboshaft-builtins-assembler-inl.h

use crate::instance_types;
use crate::include::v8_internal::is64;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::functional::function_3;
use crate::lib::optional::{NULLOPT, optional_2, optional_3};
use crate::lib::source_location::source_location;
use crate::lib::tuple::TupleBoolLoopLabel;
use crate::opaque::IsKnownTaggedPointerTag;
use crate::src::base::logging::{unimplemented, unreachable};
use crate::src::base::strong_alias::{LazyDeoptOnThrow, SharedFlag, StrongAlias};
use crate::src::base::template_meta_programming::list::List1_2;
use crate::src::builtins::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_1295_VALUE, SOURCE_LOCATION_IMPL_503_VALUE, SOURCE_LOCATION_IMPL_864_VALUE,
    SOURCE_LOCATION_IMPL_873_VALUE, SOURCE_LOCATION_IMPL_901_VALUE, SOURCE_LOCATION_IMPL_935_VALUE,
};
use crate::src::builtins::copies::src::compiler::turboshaft::assembler::AssemblerBytecodeHandlerReducer;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::common::globals::{BinaryOperationFeedbackType, BranchHint};
use crate::src::compiler::code_assembler::MessageWithSourceLocation;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::turboshaft::access_builder::AccessBuilderTS;
use crate::src::compiler::turboshaft::assembler::{
    ArgumentsToVectorBigintUnaryOpArguments, AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer,
    ConditionWithHint, ControlFlowHelperIfStateBytecodeHandlerReducer, EmitProjectionReducer, HasEffects_8, Label,
    LabelBase, LabelBaseLikelyness, LabelBase_2, ScopedVar, Var,
};
use crate::src::compiler::turboshaft::builtin_call_descriptors::NonNumberToNumericArguments;
use crate::src::compiler::turboshaft::call_descriptors_util::CallDescriptorBuilder;
use crate::src::compiler::turboshaft::define_assembler_macros::{goto, goto_3, goto_if, goto_if_2};
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::{Any, ConstOrV, Float64, OptionalOpIndex, OptionalV, V, Word32, Word64};
use crate::src::compiler::turboshaft::machine_lowering_reducer::MachineLoweringReducer;
use crate::src::compiler::turboshaft::operation_matcher::OperationMatcher;
use crate::src::compiler::turboshaft::operations::LoadOpKind;
use crate::src::compiler::turboshaft::representations::MemoryRepresentation;
use crate::src::compiler::turboshaft::runtime_call_descriptors::{
    HasProperties, ReThrow, ReThrowArguments, RuntimeDescriptor,
};
use crate::src::compiler::turboshaft::variable_reducer::VariableReducer;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::execution::isolate::Isolate;
use crate::src::heap::factory::Factory;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::contexts::Context;
use crate::src::objects::elements_kind::{ElementsKind, elements_kind_to_shift_size};
use crate::src::objects::feedback_vector::{FeedbackVector, UpdateFeedbackMode};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::{Object, ObjectConversion, WriteBarrierMode};
use crate::src::objects::oddball::{Oddball, Undefined};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::TaggedSmi;
use crate::src::objects::union::{MaybeObject, Numeric, Union};
use crate::src::sandbox::trusted_pointer_tag::TRUSTED_POINTER_NULL_TAG;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackCollectorReducer {
    pub base: VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>>,
    pub isolate: Ptr<Isolate>,
    pub factory: Ptr<Factory>,
    pub broker: Ptr<JSHeapBroker>,
    pub undetectable_objects_protector: optional_2<bool>,
    pub maybe_feedback_vector: V<Union<FeedbackVector, Undefined>>,
    pub slot_id: V<Word64>,
    pub bytecode_array: V<BytecodeArray>,
    pub embedded_feedback_offset: V<Word64>,
    pub feedback_mode: FeedbackMode,
    pub feedback: Var<Smi, AssemblerBytecodeHandlerReducer>,
    pub feedback_on_exception: Var<Smi, AssemblerBytecodeHandlerReducer>,
    pub mode: UpdateFeedbackMode,
}

rt::derives!(FeedbackCollectorReducer, base: VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>>);

impl FeedbackCollectorReducer {
    #[inline]
    pub unsafe fn construct(&self) {
        self.p().cast::<MachineLoweringReducer<VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>>>>().construct();
        self.m().maybe_feedback_vector = V::<Union<FeedbackVector, Undefined>>::new();
        self.m().slot_id = V::<Word64>::new();
        self.m().bytecode_array = V::<BytecodeArray>::new();
        self.m().embedded_feedback_offset = V::<Word64>::new();
        self.m().feedback_mode = FeedbackMode::VectorSlot;
        self.m().feedback = Var::<Smi, AssemblerBytecodeHandlerReducer>::from_graph_emitter(self.p());
        self.m().feedback_on_exception = Var::<Smi, AssemblerBytecodeHandlerReducer>::from_graph_emitter(self.p());
        self.m().mode = Self::default_update_feedback_mode();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.p().cast::<MachineLoweringReducer<VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>>>>().destroy();
    }

    #[inline]
    pub unsafe fn asm(&self) -> Ptr<AssemblerBytecodeHandlerReducer> {
        self.p().cast::<u8>().sub(size_of::<AssemblerData>()).cast()
    }

    #[inline]
    pub unsafe fn has_feedback_collector() -> bool { true }

    #[inline]
    pub unsafe fn combine_feedback(&self, additional_feedback: i32) {
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer).code_comment(
            MessageWithSourceLocation::new(
                c"CombineFeedback".p(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1295_VALUE.p() }),
            ),
        );
        self.feedback.assign::<_, EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>, List1_2>(
            ConstOrV::<Smi, TaggedSmi, optional_3<TaggedSmi>>::from_v(
                rt::base_after!(self.asm(), AssemblerData, Self).smi_bitwise_or(
                    self.feedback.to_v::<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>>(),
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                        .smi_constant(Smi::from_int(additional_feedback)),
                ),
            ),
        );
    }

    #[inline]
    pub unsafe fn overwrite_feedback(&self, new_feedback: i32) {
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer).code_comment(
            MessageWithSourceLocation::new(
                c"OverwriteFeedback".p(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_864_VALUE.p() }),
            ),
        );
        self.feedback.assign::<_, EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>, List1_2>(
            ConstOrV::<Smi, TaggedSmi, optional_3<TaggedSmi>>::from_v(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                    .smi_constant(Smi::from_int(new_feedback)),
            ),
        );
    }

    #[inline]
    pub unsafe fn combine_exception_feedback(&self) {
        self.feedback.assign::<_, EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>, List1_2>(
            ConstOrV::<Smi, TaggedSmi, optional_3<TaggedSmi>>::from_v(
                rt::base_after!(self.asm(), AssemblerData, Self).smi_bitwise_or(
                    self.feedback.to_v::<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>>(),
                    self.feedback_on_exception
                        .to_v::<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>>(),
                ),
            ),
        );
    }

    #[inline]
    pub unsafe fn load_feedback_vector_slot(
        &self,
        feedback_vector: V<FeedbackVector>,
        slot: V<Word64>,
        additional_offset: i32,
    ) -> V<MaybeObject> {
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer).code_comment(
            MessageWithSourceLocation::new(
                c"LoadFeedbackVectorSlot".p(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_901_VALUE.p() }),
            ),
        );
        let header_size = FeedbackVector::RAW_FEEDBACK_SLOTS_OFFSET.wrapping_add(additional_offset);
        let offset = rt::base_after!(self.asm(), AssemblerData, BuiltinsReducer).element_offset_from_index(
            ConstOrV::from_v(slot),
            ElementsKind::HOLEY_ELEMENTS,
            header_size as isize,
        );
        V::cast_op_index(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                .load_optional_op_index(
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
        &self,
        feedback_vector: V<FeedbackVector>,
        slot: V<Word64>,
        value: V<Object>,
        barrier_mode: WriteBarrierMode,
        additional_offset: i32,
    ) {
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer).code_comment(
            MessageWithSourceLocation::new(
                c"StoreFeedbackVectorSlot".p(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_935_VALUE.p() }),
            ),
        );
        // DCHECK(is_aligned(additional_offset, TAGGED_SIZE));
        let header_size = FeedbackVector::RAW_FEEDBACK_SLOTS_OFFSET.wrapping_add(additional_offset);
        let offset = rt::base_after!(self.asm(), AssemblerData, BuiltinsReducer).element_offset_from_index(
            ConstOrV::from_v(slot),
            ElementsKind::HOLEY_ELEMENTS,
            header_size as isize,
        );
        match barrier_mode {
            WriteBarrierMode::SKIP_WRITE_BARRIER => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                    .store_optional_op_index(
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
    pub unsafe fn set_embedded_feedback(&self, bytecode_array: V<BytecodeArray>, feedback_offset: V<Word64>) {
        self.m().bytecode_array = bytecode_array;
        self.m().embedded_feedback_offset = feedback_offset;
        self.feedback.assign::<_, EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>, List1_2>(
            ConstOrV::<Smi, TaggedSmi, optional_3<TaggedSmi>>::from_v(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                    .smi_constant(Smi::from_int(0)),
            ),
        );
        self.feedback_on_exception
            .assign::<_, EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>, List1_2>(ConstOrV::<
                Smi,
                TaggedSmi,
                optional_3<TaggedSmi>,
            >::from_v(
                self.feedback.get::<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>>(),
            ));
        self.m().feedback_mode = FeedbackMode::Embedded;
    }

    #[inline]
    pub unsafe fn default_update_feedback_mode() -> UpdateFeedbackMode { UpdateFeedbackMode::OptionalFeedback }

    #[inline]
    pub unsafe fn update_feedback(&self) {
        if matches!(self.feedback_mode, FeedbackMode::Embedded) {
            self.update_embedded_feedback();
            return;
        }
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer).code_comment(
            MessageWithSourceLocation::new(
                c"UpdateFeedback".p(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_503_VALUE.p() }),
            ),
        );
        if matches!(self.mode, UpdateFeedbackMode::NoFeedback) {
            unreachable!();
        }
        rt::object!(
            done = Label::<LabelBase_2<false>>::construct(
                self.p(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        if matches!(self.mode, UpdateFeedbackMode::OptionalFeedback) {
            goto_if!(
                self,
                ConditionWithHint::new(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                        .is_undefined(V::<Object>::from_v_feedback_vector_union(self.maybe_feedback_vector)),
                    BranchHint::None
                ),
                done,
                AssemblerOpInterfaceBytecodeHandlerReducer
            );
            // DCHECK_EQ(mode, UpdateFeedbackMode::GuaranteedFeedback);
        }
        let feedback_vector = V::<FeedbackVector>::cast(self.maybe_feedback_vector);
        let feedback_element = self.load_feedback_vector_slot(feedback_vector, self.slot_id, 0);
        let previous_feedback = V::<Smi>::cast(feedback_element);
        let combined_feedback = rt::base_after!(self.asm(), AssemblerData, Self).smi_bitwise_or(
            previous_feedback,
            self.feedback.to_v::<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>>(),
        );
        {
            let mut state = rt::room!(ControlFlowHelperIfStateBytecodeHandlerReducer);
            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                .control_flow_helper_bind_if_not(
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                            .smi_equal(
                                ConstOrV::<Smi, TaggedSmi, optional_3<TaggedSmi>>::from_v(previous_feedback),
                                ConstOrV::<Smi, TaggedSmi, optional_3<TaggedSmi>>::from_v(combined_feedback),
                            ),
                        BranchHint::None,
                    ),
                    state.p(),
                )
            {
                self.store_feedback_vector_slot(
                    feedback_vector,
                    self.slot_id,
                    V::from_v_smi(combined_feedback),
                    WriteBarrierMode::SKIP_WRITE_BARRIER,
                    0,
                );
                // TODO(nicohartmann):
                // ReportFeedbackUpdate(maybe_feedback_vector, slot_id,
                // "UpdateFeedback");
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                .control_flow_helper_end_if(state.p());
        }
        goto_3!(self, done, AssemblerOpInterfaceBytecodeHandlerReducer);
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
            .control_flow_helper_bind_label(done, SourceLocation::current_if_debug())
            .parts();
    }

    #[inline]
    pub unsafe fn smi_bitwise_or(&self, a: V<Smi>, b: V<Smi>) -> V<Smi> {
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer).bitcast_word_ptr_to_smi(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer).word_ptr_bitwise_or(
                ConstOrV::from_v(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                        .bitcast_smi_to_word_ptr(a),
                ),
                ConstOrV::from_v(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                        .bitcast_smi_to_word_ptr(b),
                ),
            ),
        )
    }

    #[inline]
    pub unsafe fn update_embedded_feedback(&self) {
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer).code_comment(
            MessageWithSourceLocation::new(
                c"UpdateEmbeddedFeedback".p(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_873_VALUE.p() }),
            ),
        );
        rt::object!(
            done = Label::<LabelBase_2<false>>::construct(
                self.p(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        // Load old encoded feedback byte from BytecodeArray.
        let old_feedback = V::<Word32>::from_op_index(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                .load_optional_op_index(
                    self.bytecode_array.base,
                    OptionalOpIndex::from_op_index(self.embedded_feedback_offset.base),
                    LoadOpKind::tagged_base(),
                    MemoryRepresentation::uint8(),
                    0,
                    0,
                ),
        );
        // Encode current feedback (Smi bits → type index via encode table).
        let encode_table = V::<Word64>::from_op_index(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                .external_constant(ExternalReference::binary_operation_feedback_encode_table()),
        );
        let feedback_word = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
            .change_uint32_to_uint_ptr(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                    .untag_smi_assembler(
                        self.feedback.to_v::<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>>(),
                    ),
            );
        let current_index = V::<Word32>::from_op_index(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                .load_optional_op_index(
                    encode_table.base,
                    OptionalOpIndex::from_op_index(feedback_word.base),
                    LoadOpKind::raw_aligned(),
                    MemoryRepresentation::uint8(),
                    0,
                    0,
                ),
        );
        // Combine via transition table: table[old << kShift | current].
        let shift: i32 = 4;
        let transition_table = V::<Word64>::from_op_index(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                .external_constant(ExternalReference::binary_operation_feedback_transition_table()),
        );
        let table_index = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
            .word32_bitwise_or(
                ConstOrV::from_v(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                        .word32_shift_left(ConstOrV::from_v(old_feedback), <ConstOrV<Word32, u32>>::new(shift as u32)),
                ),
                ConstOrV::from_v(current_index),
            );
        let new_feedback = V::<Word32>::from_op_index(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                .load_optional_op_index(
                    transition_table.base,
                    OptionalOpIndex::from_op_index(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                            .change_uint32_to_uint_ptr(table_index)
                            .base,
                    ),
                    LoadOpKind::raw_aligned(),
                    MemoryRepresentation::uint8(),
                    0,
                    0,
                ),
        );
        goto_if!(
            self,
            ConditionWithHint::new(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                    .word32_equal(ConstOrV::from_v(old_feedback), ConstOrV::from_v(new_feedback)),
                BranchHint::None
            ),
            done,
            AssemblerOpInterfaceBytecodeHandlerReducer
        );
        // Store updated feedback byte back to BytecodeArray.
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer).store_optional_op_index(
            self.bytecode_array.base,
            OptionalOpIndex::from_op_index(self.embedded_feedback_offset.base),
            new_feedback.base,
            LoadOpKind::tagged_base(),
            MemoryRepresentation::uint8(),
            WriteBarrierKind::NoWriteBarrier,
            0,
            0,
            false,
            TRUSTED_POINTER_NULL_TAG,
        );
        goto_3!(self, done, AssemblerOpInterfaceBytecodeHandlerReducer);
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
            .control_flow_helper_bind_label(done, SourceLocation::current_if_debug())
            .parts();
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FeedbackMode {
    VectorSlot,
    Embedded,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinsReducer {
    pub base: FeedbackCollectorReducer,
    pub matcher: OperationMatcher,
}

rt::derives!(BuiltinsReducer, base: FeedbackCollectorReducer);

impl BuiltinsReducer {
    #[inline]
    pub unsafe fn construct(&self) {
        FeedbackCollectorReducer::construct(self);
        self.m().matcher = OperationMatcher::new(self.asm().data().graph());
    }

    #[inline]
    pub unsafe fn destroy(&self) { FeedbackCollectorReducer::destroy(self); }

    #[inline]
    pub unsafe fn asm(&self) -> Ptr<AssemblerBytecodeHandlerReducer> {
        self.p().cast::<u8>().sub(size_of::<AssemblerData>()).cast()
    }

    #[inline]
    pub unsafe fn emit_epilog(&self, catch_block: Ptr<Block>) {
        // DCHECK_EQ(__ has_feedback_collector(), catch_block != nullptr);
        if !catch_block.is_null() {
            // If the handler can potentially throw, we catch the exception here and
            // update the feedback vector before we rethrow the exception.
            if self.asm().bind(catch_block) {
                let exception = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                    .catch_block_begin();
                rt::base_after!(self.asm(), AssemblerData, FeedbackCollectorReducer).combine_exception_feedback();
                rt::base_after!(self.asm(), AssemblerData, FeedbackCollectorReducer).update_feedback();
                rt::base_after!(self.asm(), AssemblerData, Self)
                    .call_runtime::<ReThrow, _, Any, { ReThrow::FUNCTION as i32 }, { ReThrow::CAN_TRIGGER_LAZY_DEOPT }>(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                            .no_context_constant(),
                        Ptr::to(&mut ReThrowArguments { exception }),
                    );
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer).unreachable();
            }
        }
    }

    #[inline]
    pub unsafe fn is_bigint_instance_type(&self, instance_type: ConstOrV<Word32, u32>) -> V<Word32> {
        self.instance_type_equal(instance_type, <ConstOrV<Word32, u32>>::new(instance_types::BIGINT_TYPE as u32))
    }

    #[inline]
    pub unsafe fn is_small_bigint(&self, value: V<BigInt>) -> V<Word32> { unimplemented!() }

    #[inline]
    pub unsafe fn instance_type_equal(
        &self,
        instance_type: ConstOrV<Word32, u32>,
        other_instance_type: ConstOrV<Word32, u32>,
    ) -> V<Word32> {
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
            .word32_equal(instance_type, other_instance_type)
    }

    #[inline]
    pub unsafe fn element_offset_from_index(
        &self,
        index: ConstOrV<Word64, usize, optional_2<usize>>,
        kind: ElementsKind,
        base_size: isize,
    ) -> V<Word64> {
        let element_size_shift = elements_kind_to_shift_size(kind);
        let constant_index = self.try_to_int_ptr_constant(index);
        if constant_index.to_bool() {
            return rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                .word_ptr_constant(base_size.wrapping_add(
                    (1i32.wrapping_shl(element_size_shift as u32) as isize).wrapping_mul(*constant_index.deref_mut()),
                ) as usize);
        }
        if element_size_shift == 0 {
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                .word_ptr_add(ConstOrV::<Word64, usize, optional_2<usize>>::new(base_size as usize), index)
        } else {
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer).word_ptr_add(
                ConstOrV::<Word64, usize, optional_2<usize>>::new(base_size as usize),
                ConstOrV::from_v(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                        .word_ptr_shift_left(index, <ConstOrV<Word32, u32>>::new(element_size_shift as u32)),
                ),
            )
        }
    }

    #[inline]
    pub unsafe fn try_to_int_ptr_constant(
        &self,
        index: ConstOrV<Word64, usize, optional_2<usize>>,
    ) -> optional_2<isize> {
        if index.is_constant() {
            return optional_2::<isize>::from_value_usize(index.constant_value());
        }
        let mut value: isize = 0;
        if self.matcher.match_integral_word_ptr_constant(V::from_v_word64_word_with_bits(index.value()), value.p()) {
            return optional_2::from_value(value);
        }
        optional_2::from_nullopt_t(NULLOPT)
    }

    #[inline]
    pub unsafe fn tagged_to_word32_or_bigint_impl(
        &self,
        context: V<Context>,
        value: V<Object>,
        is_known_tagged_pointer: StrongAlias<IsKnownTaggedPointerTag, bool>,
        if_number: Ptr<Label<LabelBase<false, Word32>>>,
        if_bigint: Ptr<Label<LabelBase<false, BigInt>>>,
        if_bigint64: Ptr<Label<LabelBase<false, BigInt>>>,
    ) {
        // DCHECK_EQ(Conversion == Object::Conversion::ToNumeric, if_bigint != nullptr);
        if !*is_known_tagged_pointer.to_ref() {
            let mut state = rt::room!(ControlFlowHelperIfStateBytecodeHandlerReducer);
            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                .control_flow_helper_bind_if(
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                            .is_smi(value),
                        BranchHint::None,
                    ),
                    state.p(),
                )
            {
                rt::base_after!(self.asm(), AssemblerData, FeedbackCollectorReducer)
                    .combine_feedback(BinaryOperationFeedbackType::SignedSmall as i32);
                goto!(self, if_number, rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer).untag_smi_assembler(V::<Smi>::cast(value)), AssemblerOpInterfaceBytecodeHandlerReducer, ConstOrV<Word32, u32>);
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                .control_flow_helper_end_if(state.p());
        }
        rt::object!(ScopedVar<HeapObject, AssemblerBytecodeHandlerReducer>, value_heap_object = ScopedVar::<HeapObject, AssemblerBytecodeHandlerReducer>::construct::<Self, V<HeapObject>, (), EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>, List1_2>(self.p(), V::<HeapObject>::cast(value)));
        {
            rt::local!(parts, TupleBoolLoopLabel);
            {
                rt::temp!(t, function_3<V<Word32>>);
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                    .control_flow_helper_while(parts, {
                        t.p().construct(TaggedToWord32OrBigIntImplClosure { this_: self.p() });
                        t.live()
                    });
            }
            let _parts = rt::guard(parts);
            let run_loop_667 = parts.__base.__value.p();
            let loop_header_xx = parts.__base.base___tuple_leaf_.__value.p();
            let loop_exit_xx = parts.__base.base___tuple_leaf__.__value.p();
            if *run_loop_667 {
                let map = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                    .load_map_field(
                        value_heap_object
                            .to_v_2::<Object, EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>>(),
                        SharedFlag::new(false),
                    );
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateBytecodeHandlerReducer);
                    if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                        .control_flow_helper_bind_if(
                            ConditionWithHint::new(
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                                    .is_heap_number_map(V::<Object>::from_v_map(map)),
                                BranchHint::None,
                            ),
                            state.p(),
                        )
                    {
                        rt::base_after!(self.asm(), AssemblerData, FeedbackCollectorReducer)
                            .combine_feedback(BinaryOperationFeedbackType::Number as i32);
                        let value_float64 =
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                                .load_heap_number_value(V::cast_op_index(value_heap_object.to_op_index::<List1_2>()));
                        goto!(self, if_number, rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer).js_truncate_float64_to_word32(<ConstOrV<Float64, f64>>::from_v(value_float64)), AssemblerOpInterfaceBytecodeHandlerReducer, ConstOrV<Word32, u32>);
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                            .control_flow_helper_finish_if_block(state.p());
                    }
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                        .control_flow_helper_end_if(state.p());
                }
                let instance_type =
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                        .load_instance_type_field(map);
                if ObjectConversion::ToNumeric == ObjectConversion::ToNumeric {
                    let mut state = rt::room!(ControlFlowHelperIfStateBytecodeHandlerReducer);
                    if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                        .control_flow_helper_bind_if(
                            ConditionWithHint::new(
                                self.is_bigint_instance_type(ConstOrV::from_v(instance_type)),
                                BranchHint::None,
                            ),
                            state.p(),
                        )
                    {
                        let value_bigint = V::<BigInt>::cast_op_index(value_heap_object.to_op_index::<List1_2>());
                        if is64() && !if_bigint64.is_null() {
                            let mut state = rt::room!(ControlFlowHelperIfStateBytecodeHandlerReducer);
                            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                                .control_flow_helper_bind_if(
                                    ConditionWithHint::new(self.is_small_bigint(value_bigint), BranchHint::None),
                                    state.p(),
                                )
                            {
                                rt::base_after!(self.asm(), AssemblerData, FeedbackCollectorReducer)
                                    .combine_feedback(BinaryOperationFeedbackType::BigInt64 as i32);
                                goto!(self, if_bigint64, value_bigint, AssemblerOpInterfaceBytecodeHandlerReducer);
                                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                                    .control_flow_helper_finish_if_block(state.p());
                            }
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                                .control_flow_helper_end_if(state.p());
                        }
                        rt::base_after!(self.asm(), AssemblerData, FeedbackCollectorReducer)
                            .combine_feedback(BinaryOperationFeedbackType::BigInt as i32);
                        goto!(self, if_bigint, value_bigint, AssemblerOpInterfaceBytecodeHandlerReducer);
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                            .control_flow_helper_finish_if_block(state.p());
                    }
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                        .control_flow_helper_end_if(state.p());
                }
                // Not HeapNumber (or BigInt if conversion == ToNumeric).
                if FeedbackCollectorReducer::has_feedback_collector() {
                    // We do not require an Or with earlier feedback here because once we
                    // convert the value to a Numeric, we cannot reach this path. We can
                    // only reach this path on the first pass when the feedback is kNone.
                }
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateBytecodeHandlerReducer);
                    if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                        .control_flow_helper_bind_if(
                            ConditionWithHint::new(
                                self.instance_type_equal(
                                    ConstOrV::from_v(instance_type),
                                    <ConstOrV<Word32, u32>>::new(instance_types::ODDBALL_TYPE as u32),
                                ),
                                BranchHint::None,
                            ),
                            state.p(),
                        )
                    {
                        rt::base_after!(self.asm(), AssemblerData, FeedbackCollectorReducer)
                            .overwrite_feedback(BinaryOperationFeedbackType::NumberOrOddball as i32);
                        let oddball_value =
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                                .load_field_object(
                                    V::<Oddball>::cast_op_index(value_heap_object.to_op_index::<List1_2>()),
                                    Ptr::to(&mut AccessBuilderTS::for_heap_number_or_oddball_value()),
                                );
                        goto!(self, if_number, rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer).js_truncate_float64_to_word32(<ConstOrV<Float64, f64>>::from_v(oddball_value)), AssemblerOpInterfaceBytecodeHandlerReducer, ConstOrV<Word32, u32>);
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                            .control_flow_helper_finish_if_block(state.p());
                    }
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                        .control_flow_helper_end_if(state.p());
                }
                // Not an oddball either -> convert.
                // TODO(nicohartmann): We have to make sure that we store the feedback if
                // any of those calls throws an exception.
                rt::base_after!(self.asm(), AssemblerData, FeedbackCollectorReducer)
                    .overwrite_feedback(BinaryOperationFeedbackType::Any as i32);
                let converted_value =
                    V::<Object>::from_v_numeric(rt::base_after!(self.asm(), AssemblerData, Self).call_builtin(
                        context,
                        Ptr::to(&mut NonNumberToNumericArguments {
                            input: V::cast_op_index(value_heap_object.to_op_index::<List1_2>()),
                        }),
                    ));
                goto_if_2!(self, ConditionWithHint::new(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer).is_smi(converted_value), BranchHint::None), if_number, rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer).untag_smi_assembler(V::<Smi>::cast(converted_value)), AssemblerOpInterfaceBytecodeHandlerReducer, ConstOrV<Word32, u32>);
                value_heap_object.assign::<V<HeapObject>, EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>, List1_2>(V::<HeapObject>::cast(converted_value));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                    .control_flow_helper_end_while_loop(loop_header_xx, loop_exit_xx);
            }
        }
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer).unreachable();
    }

    #[inline]
    pub unsafe fn call_runtime<Desc: Copy, T: Copy, U: Copy, const N: i32, const M: bool>(
        &self,
        context: V<Context>,
        args: Ptr<T>,
    ) -> V<U>
    where
        CallDescriptorBuilder: ArgumentsToVectorBigintUnaryOpArguments<T>,
        Desc: HasProperties,
        RuntimeDescriptor<Desc>: HasEffects_8,
    {
        AssemblerOpInterfaceBytecodeHandlerReducer::call_runtime::<Desc, T, U, N, M, ()>(self, context, args)
    }

    #[inline]
    pub unsafe fn call_builtin(&self, context: V<Context>, args: Ptr<NonNumberToNumericArguments>) -> V<Numeric> {
        AssemblerOpInterfaceBytecodeHandlerReducer::call_builtin_lazy_frame_state_context(
            self,
            OptionalV::nullopt(),
            context,
            args,
            LazyDeoptOnThrow::new(false),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedToWord32OrBigIntImplClosure {
    pub this_: Ptr<BuiltinsReducer>,
}

impl TaggedToWord32OrBigIntImplClosure {
    #[inline]
    pub unsafe fn call(&self) -> V<Word32> {
        rt::base_after!(self.this_.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
            .resolve_word32(Ptr::to(&mut <ConstOrV<Word32, u32>>::new(1)))
    }
}
