// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/turboshaft-builtins-assembler-inl.h

use crate::instance_types;
use crate::include::v8_internal::is64;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::functional::function_2;
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::source_location::source_location;
use crate::lib::tuple::{TupleBoolLoopLabel, TupleConstOrV, TupleV, tuple_0};
use crate::lib::type_traits::Call;
use crate::opaque::IsKnownTaggedPointerTag;
use crate::src::base::logging::{unimplemented, unreachable};
use crate::src::base::strong_alias::{LazyDeoptOnThrow, SharedFlag, StrongAlias};
use crate::src::base::template_meta_programming::list::List1_2;
use crate::src::builtins::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_1650_VALUE, SOURCE_LOCATION_IMPL_1678_VALUE, SOURCE_LOCATION_IMPL_1692_VALUE,
    SOURCE_LOCATION_IMPL_301_VALUE, SOURCE_LOCATION_IMPL_514_VALUE, SOURCE_LOCATION_IMPL_779_VALUE,
};
use crate::src::builtins::copies::src::compiler::turboshaft::assembler::AssemblerBytecodeHandlerReducer;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::common::globals::{BinaryOperationFeedbackType, BranchHint};
use crate::src::compiler::code_assembler::MessageWithSourceLocation;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::turboshaft::access_builder::AccessBuilderTS;
use crate::src::compiler::turboshaft::assembler::{
    Asm_3, AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer, ConditionWithHint,
    ControlFlowHelperIfStateBytecodeHandlerReducer, Create, EmitProjectionReducer, Label, LabelBase,
    LabelBaseLikelyness, LabelBase_2, ScopedVar, Var,
};
use crate::src::compiler::turboshaft::builtin_call_descriptors::NonNumberToNumericArguments;
use crate::src::compiler::turboshaft::call_descriptors_util::CollectArguments;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::{
    Any, ConstOrV, Float64, LazyFrameState, OptionalOpIndex, OptionalV, V, Word32, Word64,
};
use crate::src::compiler::turboshaft::machine_lowering_reducer::MachineLoweringReducer;
use crate::src::compiler::turboshaft::operation_matcher::OperationMatcher;
use crate::src::compiler::turboshaft::operations::LoadOpKind;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::representations::MemoryRepresentation;
use crate::src::compiler::turboshaft::runtime_call_descriptors::{ReThrow, ReThrowArguments, RuntimeDescriptor};
use crate::src::compiler::turboshaft::variable_reducer::VariableReducer;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::lib::tuple::TupleBool;
use crate::src::execution::isolate::Isolate;
use crate::src::heap::factory::Factory;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::contexts::Context;
use crate::src::objects::elements_kind::{ElementsKind, elements_kind_to_shift_size};
use crate::src::objects::feedback_vector::{FeedbackVector, UpdateFeedbackMode};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::map::Map;
use crate::src::objects::objects::{Object, ObjectConversion, WriteBarrierMode};
use crate::src::objects::oddball::{Oddball, Undefined};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::TaggedSmi;
use crate::src::objects::union::{JSAnyNotNumber, MaybeObject, Numeric, Union};
use crate::src::sandbox::trusted_pointer_tag::TRUSTED_POINTER_NULL_TAG;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackCollectorReducer {
    pub base: VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>>,
    pub isolate: *mut Isolate,
    pub factory: *mut Factory,
    pub broker: *mut JSHeapBroker,
    pub undetectable_objects_protector: optional<bool>,
    pub maybe_feedback_vector: V<Union<FeedbackVector, Undefined>>,
    pub slot_id: V<Word64>,
    pub bytecode_array: V<BytecodeArray>,
    pub embedded_feedback_offset: V<Word64>,
    pub feedback_mode: FeedbackMode,
    pub feedback: Var<Smi, AssemblerBytecodeHandlerReducer>,
    pub feedback_on_exception: Var<Smi, AssemblerBytecodeHandlerReducer>,
    pub mode: UpdateFeedbackMode,
}

impl FeedbackCollectorReducer {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MachineLoweringReducer::<VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>>>::construct::<AssemblerBytecodeHandlerReducer, AssemblerBytecodeHandlerReducer, (), ()>(this as *mut MachineLoweringReducer<VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>>>);
        (*this).maybe_feedback_vector = V::<Union<FeedbackVector, Undefined>>::new();
        (*this).slot_id = V::<Word64>::new();
        (*this).bytecode_array = V::<BytecodeArray>::new();
        (*this).embedded_feedback_offset = V::<Word64>::new();
        (*this).feedback_mode = FeedbackMode::VectorSlot;
        (*this).feedback = Var::<Smi, AssemblerBytecodeHandlerReducer>::new::<
            Self,
            EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>,
        >(this);
        (*this).feedback_on_exception = Var::<Smi, AssemblerBytecodeHandlerReducer>::new::<
            Self,
            EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>,
        >(this);
        (*this).mode = Self::default_update_feedback_mode();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MachineLoweringReducer::<VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>>>::destroy(this as *mut MachineLoweringReducer<VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>>>);
    }

    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerBytecodeHandlerReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut AssemblerBytecodeHandlerReducer
    }

    #[inline]
    pub unsafe fn has_feedback_collector() -> bool { true }

    #[inline]
    pub unsafe fn combine_feedback(this: *mut Self, additional_feedback: i32) {
        AssemblerOpInterfaceBytecodeHandlerReducer::code_comment(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            MessageWithSourceLocation::new(
                c"CombineFeedback".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_301_VALUE.p() }),
            ),
        );
        Var::<Smi, AssemblerBytecodeHandlerReducer>::assign::<
            ConstOrV<Smi, TaggedSmi>,
            EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>,
            List1_2,
        >(
            &raw mut (*this).feedback,
            ConstOrV::<Smi, TaggedSmi>::from_v(Self::smi_bitwise_or(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                Var::<Smi, AssemblerBytecodeHandlerReducer>::to_smi_v(&raw const (*this).feedback),
                AssemblerOpInterfaceBytecodeHandlerReducer::smi_constant_number_builtins_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Smi::from_int(additional_feedback),
                ),
            )),
        );
    }

    #[inline]
    pub unsafe fn overwrite_feedback(this: *mut Self, new_feedback: i32) {
        AssemblerOpInterfaceBytecodeHandlerReducer::code_comment(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            MessageWithSourceLocation::new(
                c"OverwriteFeedback".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1650_VALUE.p() }),
            ),
        );
        Var::<Smi, AssemblerBytecodeHandlerReducer>::assign::<
            ConstOrV<Smi, TaggedSmi>,
            EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>,
            List1_2,
        >(
            &raw mut (*this).feedback,
            ConstOrV::<Smi, TaggedSmi>::from_v(
                AssemblerOpInterfaceBytecodeHandlerReducer::smi_constant_number_builtins_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Smi::from_int(new_feedback),
                ),
            ),
        );
    }

    #[inline]
    pub unsafe fn combine_exception_feedback(this: *mut Self) {
        Var::<Smi, AssemblerBytecodeHandlerReducer>::assign::<
            ConstOrV<Smi, TaggedSmi>,
            EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>,
            List1_2,
        >(
            &raw mut (*this).feedback,
            ConstOrV::<Smi, TaggedSmi>::from_v(Self::smi_bitwise_or(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                Var::<Smi, AssemblerBytecodeHandlerReducer>::to_smi_v(&raw const (*this).feedback),
                Var::<Smi, AssemblerBytecodeHandlerReducer>::to_smi_v(&raw const (*this).feedback_on_exception),
            )),
        );
    }

    #[inline]
    pub unsafe fn load_feedback_vector_slot(
        this: *mut Self,
        feedback_vector: V<FeedbackVector>,
        slot: V<Word64>,
        additional_offset: i32,
    ) -> V<MaybeObject> {
        AssemblerOpInterfaceBytecodeHandlerReducer::code_comment(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            MessageWithSourceLocation::new(
                c"LoadFeedbackVectorSlot".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1678_VALUE.p() }),
            ),
        );
        let header_size = FeedbackVector::RAW_FEEDBACK_SLOTS_OFFSET.wrapping_add(additional_offset);
        let offset = BuiltinsReducer::element_offset_from_index(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word64, usize>::from_v(slot),
            ElementsKind::HOLEY_ELEMENTS,
            header_size as isize,
        );
        V::cast_op_index(AssemblerOpInterfaceBytecodeHandlerReducer::load_optional_op_index_number_builtins_reducer(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            feedback_vector.base,
            OptionalOpIndex::from_op_index(offset.base),
            LoadOpKind::tagged_base(),
            MemoryRepresentation::any_tagged(),
            0,
            0,
        ))
    }

    #[inline]
    pub unsafe fn store_feedback_vector_slot(
        this: *mut Self,
        feedback_vector: V<FeedbackVector>,
        slot: V<Word64>,
        value: V<Object>,
        barrier_mode: WriteBarrierMode,
        additional_offset: i32,
    ) {
        AssemblerOpInterfaceBytecodeHandlerReducer::code_comment(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            MessageWithSourceLocation::new(
                c"StoreFeedbackVectorSlot".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1692_VALUE.p() }),
            ),
        );
        let header_size = FeedbackVector::RAW_FEEDBACK_SLOTS_OFFSET.wrapping_add(additional_offset);
        let offset = BuiltinsReducer::element_offset_from_index(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word64, usize>::from_v(slot),
            ElementsKind::HOLEY_ELEMENTS,
            header_size as isize,
        );
        match barrier_mode {
            WriteBarrierMode::SKIP_WRITE_BARRIER => {
                AssemblerOpInterfaceBytecodeHandlerReducer::store_optional_op_index_assembler(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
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
    pub unsafe fn set_embedded_feedback(this: *mut Self, bytecode_array: V<BytecodeArray>, feedback_offset: V<Word64>) {
        (*this).bytecode_array = bytecode_array;
        (*this).embedded_feedback_offset = feedback_offset;
        Var::<Smi, AssemblerBytecodeHandlerReducer>::assign::<
            ConstOrV<Smi, TaggedSmi>,
            EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>,
            List1_2,
        >(
            &raw mut (*this).feedback,
            ConstOrV::<Smi, TaggedSmi>::from_v(
                AssemblerOpInterfaceBytecodeHandlerReducer::smi_constant_number_builtins_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Smi::from_int(0),
                ),
            ),
        );
        Var::<Smi, AssemblerBytecodeHandlerReducer>::assign::<
            ConstOrV<Smi, TaggedSmi>,
            EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>,
            List1_2,
        >(
            &raw mut (*this).feedback_on_exception,
            ConstOrV::<Smi, TaggedSmi>::from_v(Var::<Smi, AssemblerBytecodeHandlerReducer>::get::<
                EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>,
            >(&raw const (*this).feedback)),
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
        AssemblerOpInterfaceBytecodeHandlerReducer::code_comment(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            MessageWithSourceLocation::new(
                c"UpdateFeedback".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_779_VALUE.p() }),
            ),
        );
        if matches!((*this).mode, UpdateFeedbackMode::NoFeedback) {
            unreachable!();
        }
        rt::object!(
            Label<LabelBase_2<false>>,
            done = Label::<LabelBase_2<false>>::construct::<Self, AssemblerBytecodeHandlerReducer>(
                this,
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        if matches!((*this).mode, UpdateFeedbackMode::OptionalFeedback) {
            AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_goto_if::<
                LabelBase_2<false>,
                tuple_0,
                tuple_0,
                tuple_0,
                (),
                (),
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConditionWithHint::new(
                    AssemblerOpInterfaceBytecodeHandlerReducer::is_undefined(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        V::<Object>::from_v::<Union<FeedbackVector, Undefined>>((*this).maybe_feedback_vector),
                    ),
                    BranchHint::None,
                ),
                done,
                rt::zeroed!(tuple_0),
            );
        }
        let feedback_vector =
            V::<FeedbackVector>::cast::<Union<FeedbackVector, Undefined>>((*this).maybe_feedback_vector);
        let feedback_element = Self::load_feedback_vector_slot(this, feedback_vector, (*this).slot_id, 0);
        let previous_feedback = V::<Smi>::cast::<MaybeObject>(feedback_element);
        let combined_feedback = Self::smi_bitwise_or(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            previous_feedback,
            Var::<Smi, AssemblerBytecodeHandlerReducer>::to_smi_v(&raw const (*this).feedback),
        );
        {
            let mut state = rt::room!(ControlFlowHelperIfStateBytecodeHandlerReducer);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_end_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    );
                } else if iteration == 0 && {
                    bound = AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_bind_if_not(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConditionWithHint::new(
                            AssemblerOpInterfaceBytecodeHandlerReducer::smi_equal(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Smi, TaggedSmi>::from_v(previous_feedback),
                                ConstOrV::<Smi, TaggedSmi>::from_v(combined_feedback),
                            ),
                            BranchHint::None,
                        ),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    Self::store_feedback_vector_slot(
                        this,
                        feedback_vector,
                        (*this).slot_id,
                        V::<Object>::from_v::<Smi>(combined_feedback),
                        WriteBarrierMode::SKIP_WRITE_BARRIER,
                        0,
                    );
                    // TODO(nicohartmann):
                    // ReportFeedbackUpdate(maybe_feedback_vector, slot_id,
                    // "UpdateFeedback");
                }
                if bound != 0 {
                    AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_finish_if_block(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    );
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_goto::<
            LabelBase_2<false>,
            tuple_0,
            tuple_0,
            tuple_0,
            (),
            (),
            (),
            (),
            (),
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, rt::zeroed!(tuple_0));
        AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_bind::<LabelBase_2<false>, TupleBool, (), ()>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            done,
            SourceLocation::current_if_debug(),
        )
        .parts();
    }

    #[inline]
    pub unsafe fn smi_bitwise_or(this: *mut Self, a: V<Smi>, b: V<Smi>) -> V<Smi> {
        AssemblerOpInterfaceBytecodeHandlerReducer::bitcast_word_ptr_to_smi(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            AssemblerOpInterfaceBytecodeHandlerReducer::word_ptr_bitwise_or(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceBytecodeHandlerReducer::bitcast_smi_to_word_ptr(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    a,
                )),
                ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceBytecodeHandlerReducer::bitcast_smi_to_word_ptr(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    b,
                )),
            ),
        )
    }

    #[inline]
    pub unsafe fn update_embedded_feedback(this: *mut Self) {
        AssemblerOpInterfaceBytecodeHandlerReducer::code_comment(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            MessageWithSourceLocation::new(
                c"UpdateEmbeddedFeedback".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_514_VALUE.p() }),
            ),
        );
        rt::object!(
            Label<LabelBase_2<false>>,
            done = Label::<LabelBase_2<false>>::construct::<Self, AssemblerBytecodeHandlerReducer>(
                this,
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        // Load old encoded feedback byte from BytecodeArray.
        let old_feedback = V::<Word32>::from_op_index(
            AssemblerOpInterfaceBytecodeHandlerReducer::load_optional_op_index_number_builtins_reducer(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                (*this).bytecode_array.base,
                OptionalOpIndex::from_op_index((*this).embedded_feedback_offset.base),
                LoadOpKind::tagged_base(),
                MemoryRepresentation::uint8(),
                0,
                0,
            ),
        );
        // Encode current feedback (Smi bits → type index via encode table).
        let encode_table =
            V::<Word64>::from_op_index(AssemblerOpInterfaceBytecodeHandlerReducer::external_constant_assembler(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ExternalReference::binary_operation_feedback_encode_table(),
            ));
        let feedback_word = AssemblerOpInterfaceBytecodeHandlerReducer::change_uint32_to_uint_ptr(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            AssemblerOpInterfaceBytecodeHandlerReducer::untag_smi_assembler(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                Var::<Smi, AssemblerBytecodeHandlerReducer>::to_smi_v(&raw const (*this).feedback),
            ),
        );
        let current_index = V::<Word32>::from_op_index(
            AssemblerOpInterfaceBytecodeHandlerReducer::load_optional_op_index_number_builtins_reducer(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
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
        let transition_table =
            V::<Word64>::from_op_index(AssemblerOpInterfaceBytecodeHandlerReducer::external_constant_assembler(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ExternalReference::binary_operation_feedback_transition_table(),
            ));
        let table_index = AssemblerOpInterfaceBytecodeHandlerReducer::word32_bitwise_or(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceBytecodeHandlerReducer::word32_shift_left(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConstOrV::<Word32, u32>::from_v(old_feedback),
                ConstOrV::<Word32, u32>::new(shift as u32),
            )),
            ConstOrV::<Word32, u32>::from_v(current_index),
        );
        let new_feedback = V::<Word32>::from_op_index(
            AssemblerOpInterfaceBytecodeHandlerReducer::load_optional_op_index_number_builtins_reducer(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                transition_table.base,
                OptionalOpIndex::from_op_index(
                    AssemblerOpInterfaceBytecodeHandlerReducer::change_uint32_to_uint_ptr(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        table_index,
                    )
                    .base,
                ),
                LoadOpKind::raw_aligned(),
                MemoryRepresentation::uint8(),
                0,
                0,
            ),
        );
        AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_goto_if::<
            LabelBase_2<false>,
            tuple_0,
            tuple_0,
            tuple_0,
            (),
            (),
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConditionWithHint::new(
                AssemblerOpInterfaceBytecodeHandlerReducer::word32_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(old_feedback),
                    ConstOrV::<Word32, u32>::from_v(new_feedback),
                ),
                BranchHint::None,
            ),
            done,
            rt::zeroed!(tuple_0),
        );
        // Store updated feedback byte back to BytecodeArray.
        AssemblerOpInterfaceBytecodeHandlerReducer::store_optional_op_index_assembler(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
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
        AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_goto::<
            LabelBase_2<false>,
            tuple_0,
            tuple_0,
            tuple_0,
            (),
            (),
            (),
            (),
            (),
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, rt::zeroed!(tuple_0));
        AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_bind::<LabelBase_2<false>, TupleBool, (), ()>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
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

rt::forward!(FeedbackCollectorReducer as Asm_3<AssemblerBytecodeHandlerReducer>: asm(this: *mut Self) -> *mut AssemblerBytecodeHandlerReducer = Self::asm);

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
                let exception = AssemblerOpInterfaceBytecodeHandlerReducer::catch_block_begin_bytecode_handler_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                );
                FeedbackCollectorReducer::combine_exception_feedback(rt::base_after::<AssemblerData, _, _>(Self::asm(
                    this,
                )));
                FeedbackCollectorReducer::update_feedback(rt::base_after::<AssemblerData, _, _>(Self::asm(this)));
                Self::call_runtime::<ReThrowArguments, Any, { ReThrow::FUNCTION as i32 }, ReThrow>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    AssemblerOpInterfaceBytecodeHandlerReducer::no_context_constant_assembler(rt::base_after::<
                        AssemblerData,
                        _,
                        _,
                    >(
                        Self::asm(this)
                    )),
                    &ReThrowArguments { exception },
                );
                AssemblerOpInterfaceBytecodeHandlerReducer::unreachable_bytecode_handler_reducer(rt::base_after::<
                    AssemblerData,
                    _,
                    _,
                >(
                    Self::asm(this)
                ));
            }
        }
    }

    #[inline]
    pub unsafe fn is_bigint_instance_type(this: *mut Self, instance_type: ConstOrV<Word32, u32>) -> V<Word32> {
        Self::instance_type_equal(this, instance_type, ConstOrV::<Word32, u32>::new(instance_types::BIGINT_TYPE as u32))
    }

    #[inline]
    pub unsafe fn is_small_bigint(this: *mut Self, value: V<BigInt>) -> V<Word32> { unimplemented!() }

    #[inline]
    pub unsafe fn instance_type_equal(
        this: *mut Self,
        instance_type: ConstOrV<Word32, u32>,
        other_instance_type: ConstOrV<Word32, u32>,
    ) -> V<Word32> {
        AssemblerOpInterfaceBytecodeHandlerReducer::word32_equal(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            instance_type,
            other_instance_type,
        )
    }

    #[inline]
    pub unsafe fn element_offset_from_index(
        this: *mut Self,
        index: ConstOrV<Word64, usize>,
        kind: ElementsKind,
        base_size: isize,
    ) -> V<Word64> {
        let element_size_shift = elements_kind_to_shift_size(kind);
        let mut constant_index = Self::try_to_int_ptr_constant(this, index);
        if constant_index.to_bool() {
            return AssemblerOpInterfaceBytecodeHandlerReducer::word_ptr_constant::<(), (), (), ()>(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                base_size.wrapping_add(
                    (1i32.wrapping_shl(element_size_shift as u32) as isize)
                        .wrapping_mul(*optional::<isize>::deref_mut(&raw mut constant_index)),
                ) as usize,
            );
        }
        if element_size_shift == 0 {
            AssemblerOpInterfaceBytecodeHandlerReducer::word_ptr_add(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConstOrV::<Word64, usize>::new(base_size as usize),
                index,
            )
        } else {
            AssemblerOpInterfaceBytecodeHandlerReducer::word_ptr_add(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConstOrV::<Word64, usize>::new(base_size as usize),
                ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceBytecodeHandlerReducer::word_ptr_shift_left(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    index,
                    ConstOrV::<Word32, u32>::new(element_size_shift as u32),
                )),
            )
        }
    }

    #[inline]
    pub unsafe fn try_to_int_ptr_constant(this: *mut Self, index: ConstOrV<Word64, usize>) -> optional<isize> {
        if ConstOrV::<Word64, usize>::is_constant(&raw const index) {
            return optional::<isize>::from_v_usize(ConstOrV::<Word64, usize>::constant_value(&raw const index));
        }
        let mut value: isize = 0;
        if (*this).matcher.match_integral_word_ptr_constant(
            V::<Any>::from_v::<Word64>(ConstOrV::<Word64, usize>::value(&raw const index)),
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
        if_number: *mut Label<LabelBase<false, Word32>>,
        if_bigint: *mut Label<LabelBase<false, BigInt>>,
        if_bigint64: *mut Label<LabelBase<false, BigInt>>,
    ) {
        if !*StrongAlias::<IsKnownTaggedPointerTag, bool>::to_bool(&raw const is_known_tagged_pointer) {
            {
                let mut state = rt::room!(ControlFlowHelperIfStateBytecodeHandlerReducer);
                let mut iteration: i32 = 0;
                let mut bound = false as i32;
                while iteration < 3 {
                    if iteration == 2 {
                        AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_end_if(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            &raw mut state,
                        );
                    } else if iteration == 0 && {
                        bound = AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_bind_if(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConditionWithHint::new(
                                AssemblerOpInterfaceBytecodeHandlerReducer::is_smi(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    value,
                                ),
                                BranchHint::None,
                            ),
                            &raw mut state,
                        ) as i32;
                        bound
                    } != 0
                    {
                        FeedbackCollectorReducer::combine_feedback(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            BinaryOperationFeedbackType::SignedSmall as i32,
                        );
                        AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_goto::<
                            LabelBase<false, Word32>,
                            *const TupleConstOrV<ConstOrV<Word32, u32>>,
                            TupleV<V<Word32>>,
                            TupleConstOrV<ConstOrV<Word32, u32>>,
                            (),
                            (),
                            (),
                            (),
                            List1_2,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            if_number,
                            &TupleConstOrV::<ConstOrV<Word32, u32>>::new(
                                AssemblerOpInterfaceBytecodeHandlerReducer::untag_smi_assembler(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    V::<Smi>::cast::<Object>(value),
                                ),
                            ),
                        );
                    }
                    if bound != 0 {
                        AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_finish_if_block(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            &raw mut state,
                        );
                    }
                    bound = false as i32;
                    iteration += 1;
                }
            }
        }
        rt::object!(ScopedVar<HeapObject, AssemblerBytecodeHandlerReducer>, value_heap_object = ScopedVar::<HeapObject, AssemblerBytecodeHandlerReducer>::construct::<Self, V<HeapObject>, EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>, List1_2>(this, V::<HeapObject>::cast::<Object>(value)));
        {
            rt::local!(parts, TupleBoolLoopLabel);
            {
                rt::temp!(t, function_2<V<Word32>>);
                AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_while(
                    parts,
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    {
                        function_2::<V<Word32>>::construct::<TaggedToWord32OrBigIntImplClosure>(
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
                let map = AssemblerOpInterfaceBytecodeHandlerReducer::load_map_field(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Var::<HeapObject, AssemblerBytecodeHandlerReducer>::to_object_v::<
                        EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>,
                    >(value_heap_object as *const Var<HeapObject, AssemblerBytecodeHandlerReducer>),
                    SharedFlag::new(false),
                );
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateBytecodeHandlerReducer);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_end_if(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                &raw mut state,
                            );
                        } else if iteration == 0 && {
                            bound = AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_bind_if(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConditionWithHint::new(
                                    AssemblerOpInterfaceBytecodeHandlerReducer::is_heap_number_map(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        V::<Object>::from_v::<Map>(map),
                                    ),
                                    BranchHint::None,
                                ),
                                &raw mut state,
                            ) as i32;
                            bound
                        } != 0
                        {
                            FeedbackCollectorReducer::combine_feedback(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                BinaryOperationFeedbackType::Number as i32,
                            );
                            let value_float64 = AssemblerOpInterfaceBytecodeHandlerReducer::load_heap_number_value(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                V::<HeapNumber>::cast_op_index(
                                    Var::<HeapObject, AssemblerBytecodeHandlerReducer>::to_op_index::<List1_2>(
                                        value_heap_object as *const Var<HeapObject, AssemblerBytecodeHandlerReducer>,
                                    ),
                                ),
                            );
                            AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_goto::<
                                LabelBase<false, Word32>,
                                *const TupleConstOrV<ConstOrV<Word32, u32>>,
                                TupleV<V<Word32>>,
                                TupleConstOrV<ConstOrV<Word32, u32>>,
                                (),
                                (),
                                (),
                                (),
                                List1_2,
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                if_number,
                                &TupleConstOrV::<ConstOrV<Word32, u32>>::new(
                                    AssemblerOpInterfaceBytecodeHandlerReducer::js_truncate_float64_to_word32(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        ConstOrV::<Float64, f64>::from_v(value_float64),
                                    ),
                                ),
                            );
                        }
                        if bound != 0 {
                            AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_finish_if_block(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                &raw mut state,
                            );
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
                let instance_type = AssemblerOpInterfaceBytecodeHandlerReducer::load_instance_type_field(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    map,
                );
                if ObjectConversion::ToNumeric == ObjectConversion::ToNumeric {
                    {
                        let mut state = rt::room!(ControlFlowHelperIfStateBytecodeHandlerReducer);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_end_if(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    &raw mut state,
                                );
                            } else if iteration == 0 && {
                                bound = AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_bind_if(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConditionWithHint::new(
                                        Self::is_bigint_instance_type(
                                            this,
                                            ConstOrV::<Word32, u32>::from_v(instance_type),
                                        ),
                                        BranchHint::None,
                                    ),
                                    &raw mut state,
                                ) as i32;
                                bound
                            } != 0
                            {
                                let value_bigint = V::<BigInt>::cast_op_index(Var::<
                                    HeapObject,
                                    AssemblerBytecodeHandlerReducer,
                                >::to_op_index::<List1_2>(
                                    value_heap_object as *const Var<HeapObject, AssemblerBytecodeHandlerReducer>,
                                ));
                                if is64() && !if_bigint64.is_null() {
                                    {
                                        let mut state = rt::room!(ControlFlowHelperIfStateBytecodeHandlerReducer);
                                        let mut iteration: i32 = 0;
                                        let mut bound = false as i32;
                                        while iteration < 3 {
                                            if iteration == 2 {
                                                AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_end_if(
                                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                    &raw mut state,
                                                );
                                            } else if iteration == 0
                                                && {
                                                    bound = AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(Self::is_small_bigint(this, value_bigint), BranchHint::None), &raw mut state) as i32;
                                                    bound
                                                } != 0
                                            {
                                                FeedbackCollectorReducer::combine_feedback(
                                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                    BinaryOperationFeedbackType::BigInt64 as i32,
                                                );
                                                AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_goto::<
                                                    LabelBase<false, BigInt>,
                                                    *const TupleV<V<BigInt>>,
                                                    TupleV<V<BigInt>>,
                                                    TupleV<V<BigInt>>,
                                                    (),
                                                    (),
                                                    (),
                                                    (),
                                                    List1_2,
                                                >(
                                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                    if_bigint64,
                                                    &TupleV::<V<BigInt>>::from_u(value_bigint),
                                                );
                                            }
                                            if bound != 0 {
                                                AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                            }
                                            bound = false as i32;
                                            iteration += 1;
                                        }
                                    }
                                }
                                FeedbackCollectorReducer::combine_feedback(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    BinaryOperationFeedbackType::BigInt as i32,
                                );
                                AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_goto::<
                                    LabelBase<false, BigInt>,
                                    *const TupleV<V<BigInt>>,
                                    TupleV<V<BigInt>>,
                                    TupleV<V<BigInt>>,
                                    (),
                                    (),
                                    (),
                                    (),
                                    List1_2,
                                >(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    if_bigint,
                                    &TupleV::<V<BigInt>>::from_u(value_bigint),
                                );
                            }
                            if bound != 0 {
                                AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_finish_if_block(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    &raw mut state,
                                );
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
                    let mut state = rt::room!(ControlFlowHelperIfStateBytecodeHandlerReducer);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_end_if(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                &raw mut state,
                            );
                        } else if iteration == 0 && {
                            bound = AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_bind_if(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConditionWithHint::new(
                                    Self::instance_type_equal(
                                        this,
                                        ConstOrV::<Word32, u32>::from_v(instance_type),
                                        ConstOrV::<Word32, u32>::new(instance_types::ODDBALL_TYPE as u32),
                                    ),
                                    BranchHint::None,
                                ),
                                &raw mut state,
                            ) as i32;
                            bound
                        } != 0
                        {
                            FeedbackCollectorReducer::overwrite_feedback(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                BinaryOperationFeedbackType::NumberOrOddball as i32,
                            );
                            let oddball_value = AssemblerOpInterfaceBytecodeHandlerReducer::load_field_object::<
                                Oddball,
                                Union<HeapNumber, Oddball>,
                                (),
                                (),
                                (),
                                (),
                                (),
                                (),
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                V::<Oddball>::cast_op_index(
                                    Var::<HeapObject, AssemblerBytecodeHandlerReducer>::to_op_index::<List1_2>(
                                        value_heap_object as *const Var<HeapObject, AssemblerBytecodeHandlerReducer>,
                                    ),
                                ),
                                &AccessBuilderTS::for_heap_number_or_oddball_value(),
                            );
                            AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_goto::<
                                LabelBase<false, Word32>,
                                *const TupleConstOrV<ConstOrV<Word32, u32>>,
                                TupleV<V<Word32>>,
                                TupleConstOrV<ConstOrV<Word32, u32>>,
                                (),
                                (),
                                (),
                                (),
                                List1_2,
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                if_number,
                                &TupleConstOrV::<ConstOrV<Word32, u32>>::new(
                                    AssemblerOpInterfaceBytecodeHandlerReducer::js_truncate_float64_to_word32(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        ConstOrV::<Float64, f64>::from_v(oddball_value),
                                    ),
                                ),
                            );
                        }
                        if bound != 0 {
                            AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_finish_if_block(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                &raw mut state,
                            );
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
                // Not an oddball either -> convert.
                // TODO(nicohartmann): We have to make sure that we store the feedback if
                // any of those calls throws an exception.
                FeedbackCollectorReducer::overwrite_feedback(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    BinaryOperationFeedbackType::Any as i32,
                );
                let converted_value = V::<Object>::from_v::<Numeric>(Self::call_builtin(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    context,
                    &NonNumberToNumericArguments {
                        input: V::<JSAnyNotNumber>::cast_op_index(
                            Var::<HeapObject, AssemblerBytecodeHandlerReducer>::to_op_index::<List1_2>(
                                value_heap_object as *const Var<HeapObject, AssemblerBytecodeHandlerReducer>,
                            ),
                        ),
                    },
                ));
                AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_goto_if::<
                    LabelBase<false, Word32>,
                    *const TupleConstOrV<ConstOrV<Word32, u32>>,
                    TupleV<V<Word32>>,
                    TupleConstOrV<ConstOrV<Word32, u32>>,
                    (),
                    (),
                    (),
                    (),
                    List1_2,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConditionWithHint::new(
                        AssemblerOpInterfaceBytecodeHandlerReducer::is_smi(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            converted_value,
                        ),
                        BranchHint::None,
                    ),
                    if_number,
                    &TupleConstOrV::<ConstOrV<Word32, u32>>::new(
                        AssemblerOpInterfaceBytecodeHandlerReducer::untag_smi_assembler(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            V::<Smi>::cast::<Object>(converted_value),
                        ),
                    ),
                );
                Var::<HeapObject, AssemblerBytecodeHandlerReducer>::assign::<
                    V<HeapObject>,
                    EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>,
                    List1_2,
                >(
                    value_heap_object as *mut Var<HeapObject, AssemblerBytecodeHandlerReducer>,
                    V::<HeapObject>::cast::<Object>(converted_value),
                );
                AssemblerOpInterfaceBytecodeHandlerReducer::control_flow_helper_end_while_loop(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    loop_header_xx,
                    loop_exit_xx,
                );
                *run_loop_667 = false;
            }
        }
        AssemblerOpInterfaceBytecodeHandlerReducer::unreachable_bytecode_handler_reducer(rt::base_after::<
            AssemblerData,
            _,
            _,
        >(Self::asm(this)));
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
        AssemblerOpInterfaceBytecodeHandlerReducer::call_runtime::<T, U, N, Desc>(
            this as *mut AssemblerOpInterfaceBytecodeHandlerReducer,
            context,
            args,
        )
    }

    #[inline]
    pub unsafe fn call_builtin(
        this: *mut Self,
        context: V<Context>,
        args: *const NonNumberToNumericArguments,
    ) -> V<Numeric> {
        AssemblerOpInterfaceBytecodeHandlerReducer::call_builtin_lazy_frame_state_context(
            this as *mut AssemblerOpInterfaceBytecodeHandlerReducer,
            OptionalV::<LazyFrameState>::nullopt(),
            context,
            args,
            LazyDeoptOnThrow::new(false),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedToWord32OrBigIntImplClosure {
    pub this_: *mut BuiltinsReducer,
}

impl TaggedToWord32OrBigIntImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> V<Word32> {
        AssemblerOpInterfaceBytecodeHandlerReducer::resolve_word32_assembler(
            rt::base_after::<AssemblerData, _, _>(BuiltinsReducer::asm((*this).this_)),
            &ConstOrV::<Word32, u32>::new(1),
        )
    }
}

rt::forward!(BuiltinsReducer as Asm_3<AssemblerBytecodeHandlerReducer>: asm(this: *mut Self) -> *mut AssemblerBytecodeHandlerReducer = Self::asm);
rt::forward!(TaggedToWord32OrBigIntImplClosure as Call<V<Word32>, 0, (), ()>: call(this: *const Self) -> V<Word32> = Self::call);
