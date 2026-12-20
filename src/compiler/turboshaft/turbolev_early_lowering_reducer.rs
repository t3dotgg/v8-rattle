// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/turbolev-early-lowering-reducer-inl.h

use crate::instance_types;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::optional::{OptionalU32Pair, optional};
use crate::lib::tuple::{
    TupleBooleanV, TupleInternalizedStringV, TupleMapV, TupleObjectV, TupleSmi, TupleSmiV, tuple, tuple_5,
};
use crate::opaque::{LazyDeoptOnThrowTag, SharedFlagTag};
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_10, BitFieldBool24, BitFieldBool2U8, BitFieldBool3U8, BitFieldI32_10_20};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::builtins::number_builtins_reducer::Asm;
use crate::src::common::globals::{AllocationAlignment, AllocationType, BranchHint};
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::compilation_dependencies::CompilationDependencies;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::heap_refs::{DescriptorArrayRef, InternalizedStringRef, MapRef};
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterface, AssemblerTurbolevEarlyLoweringReducer, ConditionWithHint,
    ControlFlowHelperIfState, GraphEmitterTurbolevEarlyLoweringReducer, Label, LabelBase, LabelBaseLikelyness,
    LabelBase_2, Label_2, LoopLabel_2, ReducerBase, ScopedVar, ScopedVarTurbolevEarlyLoweringReducerWord32, Var,
    VarTurbolevEarlyLoweringReducerWord32,
};
use crate::src::compiler::turboshaft::call_descriptors_util::NoArguments;
use crate::src::compiler::turboshaft::index::{
    Any, ConstOrVWord32, ConstOrVWord64, EagerFrameState, LazyFrameState, OpIndex, OptionalV, V, WordWithBits,
};
use crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducer;
use crate::src::compiler::turboshaft::operations::{LoadOpKind, StringComparisonOpKind};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::representations::MemoryRepresentation;
use crate::src::compiler::turboshaft::runtime_call_descriptors::{
    ArrayIsArray, ArrayIsArrayArguments, HasInPrototypeChainArguments, RuntimeHasInPrototypeChain,
    RuntimeTransitionElementsKind, ThrowConstructorReturnedNonObject, TransitionElementsKindArguments,
    TryMigrateInstance, TryMigrateInstanceArguments,
};
use crate::src::compiler::turboshaft::simplified_optimization_reducer::SimplifiedOptimizationReducer;
use crate::src::compiler::turboshaft::variable_reducer::VariableReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerRequiredOptimizationReducer;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::Handle;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::local_factory::LocalFactory;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::elements_kind::is_simple_map_change_transition;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instance_type::{
    IS_NOT_INTERNALIZED_MASK, IS_NOT_STRING_MASK, InstanceType, THIN_STRING_TAG_BIT, unique_map_of_instance_type,
    unique_map_range_of_instance_type_range,
};
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_generator::JSGeneratorObject;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::{Boolean, False, True, Undefined};
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::property_details::{PropertyLocation, Representation};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, String};
use crate::src::objects::union::UnionHeapObject;
use crate::src::roots::roots::RootIndex;
use crate::src::sandbox::trusted_pointer_tag::TRUSTED_POINTER_NULL_TAG;
use crate::src::zone::zone_containers::ZoneVector;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurbolevEarlyLoweringReducer {
    pub base: SimplifiedOptimizationReducer<MachineOptimizationReducer<VariableReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerRequiredOptimizationReducer>>,
    pub isolate: *mut Isolate,
    pub local_isolate: *mut LocalIsolate,
    pub broker: *mut JSHeapBroker,
    pub factory: *mut LocalFactory,
}

impl TurbolevEarlyLoweringReducer {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SimplifiedOptimizationReducer::<MachineOptimizationReducer<VariableReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerRequiredOptimizationReducer>>::construct(this as *mut SimplifiedOptimizationReducer<MachineOptimizationReducer<VariableReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerRequiredOptimizationReducer>>);
        (*this).isolate = PipelineData::isolate(AssemblerTurbolevEarlyLoweringReducer::data(Self::asm(this)));
        (*this).local_isolate = Isolate::as_local_isolate((*this).isolate);
        (*this).broker = PipelineData::broker(AssemblerTurbolevEarlyLoweringReducer::data(Self::asm(this)));
        (*this).factory = LocalIsolate::factory((*this).local_isolate);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SimplifiedOptimizationReducer::<MachineOptimizationReducer<VariableReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerRequiredOptimizationReducer>>::destroy(this as *mut SimplifiedOptimizationReducer<MachineOptimizationReducer<VariableReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerRequiredOptimizationReducer>>);
    }

    // This Reducer provides some helpers that are used during
    // TurbolevGraphBuildingPhase to lower some Maglev operators. Depending on
    // what we decide going forward (regarding SimplifiedLowering for instance),
    // we could introduce new Simplified or JS operations instead of using these
    // helpers to lower, and turn the helpers into regular REDUCE methods in the
    // new simplified lowering or in MachineLoweringReducer.

    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerTurbolevEarlyLoweringReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut AssemblerTurbolevEarlyLoweringReducer
    }

    #[inline]
    pub unsafe fn check_instance_type(
        this: *mut Self,
        input: V<Object>,
        frame_state: V<EagerFrameState>,
        feedback: *const FeedbackSource,
        first_instance_type: InstanceType,
        last_instance_type: InstanceType,
        check_smi: bool,
    ) {
        if check_smi {
            AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::deoptimize_if_deoptimize_reason(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::is_smi(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, input), frame_state, DeoptimizeReason::WrongInstanceType, feedback);
        }
        let map = AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::load_map_field(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>,
            input,
            StrongAlias::<SharedFlagTag, bool>::from_move(false),
        );
        if first_instance_type == last_instance_type {
            let mut root_index = unique_map_of_instance_type(first_instance_type);
            if root_index.to_bool() {
                AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::deoptimize_if_not_deoptimize_reason(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::root_equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, V::<Object>::from_v_map(map), *optional::<RootIndex>::deref_mut(&raw mut root_index), (*this).isolate), frame_state, DeoptimizeReason::WrongInstanceType, feedback);
                return;
            }
            let instance_type =
                AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::load_instance_type_field(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>,
                    map,
                );
            AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::deoptimize_if_not_deoptimize_reason(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::word32_equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, ConstOrVWord32::from_v(instance_type), ConstOrVWord32::new(first_instance_type as u32)), frame_state, DeoptimizeReason::WrongInstanceType, feedback);
        } else {
            let mut map_range = unique_map_range_of_instance_type_range(first_instance_type, last_instance_type);
            if map_range.to_bool_3() {
                let compressed_map = AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::truncate_word_ptr_to_word32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, ConstOrVWord64::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::bitcast_heap_object_to_word_ptr(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, V::<HeapObject>::from_v_map(map))));
                let map_check: V<WordWithBits<32>> = if (*OptionalU32Pair::arrow_mut_3(&raw mut map_range)).first == 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::uint32_less_than_or_equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, ConstOrVWord32::from_v(compressed_map), ConstOrVWord32::new((*OptionalU32Pair::arrow_mut_3(&raw mut map_range)).second))
                } else {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::uint32_less_than_or_equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, ConstOrVWord32::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::word32_sub(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, ConstOrVWord32::from_v(compressed_map), ConstOrVWord32::new((*OptionalU32Pair::arrow_mut_3(&raw mut map_range)).first))), ConstOrVWord32::new((*OptionalU32Pair::arrow_mut_3(&raw mut map_range)).second.wrapping_sub((*OptionalU32Pair::arrow_mut_3(&raw mut map_range)).first)))
                };
                AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::deoptimize_if_not_deoptimize_reason(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, map_check, frame_state, DeoptimizeReason::WrongInstanceType, feedback);
                return;
            }
            AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::deoptimize_if_not_deoptimize_reason(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, Self::check_instance_type_is_in_range(this, map, first_instance_type, last_instance_type), frame_state, DeoptimizeReason::WrongInstanceType, feedback);
        }
    }

    #[inline]
    pub unsafe fn checked_internalized_string(
        this: *mut Self,
        object: V<Object>,
        frame_state: V<EagerFrameState>,
        check_smi: bool,
        feedback: *const FeedbackSource,
    ) -> V<InternalizedString> {
        if check_smi {
            AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::deoptimize_if_deoptimize_reason(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::is_smi(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, object), frame_state, DeoptimizeReason::Smi, feedback);
        }
        rt::object!(
            Label<InternalizedString>,
            done = Label::<InternalizedString>::construct::<Self, AssemblerTurbolevEarlyLoweringReducer>(
                this,
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        let map = AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::load_map_field(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>,
            object,
            StrongAlias::<SharedFlagTag, bool>::from_move(false),
        );
        let instance_type =
            AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::load_instance_type_field(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>,
                map,
            );
        // Go to the slow path if this is a non-string, or a non-internalised
        // string.
        {
            let mut state = rt::room!(ControlFlowHelperIfState<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::control_flow_helper_end_if_turbolev_early_lowering_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::control_flow_helper_bind_if(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::word32_bitwise_and(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, ConstOrVWord32::from_v(instance_type), ConstOrVWord32::new(IS_NOT_STRING_MASK | IS_NOT_INTERNALIZED_MASK)), BranchHint::False), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    // Deopt if this isn't a string.
                    AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::deoptimize_if_deoptimize_reason(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::word32_bitwise_and(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, ConstOrVWord32::from_v(instance_type), ConstOrVWord32::new(IS_NOT_STRING_MASK)), frame_state, DeoptimizeReason::WrongMap, feedback);
                    // Deopt if this isn't a thin string.
                    AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::deoptimize_if_not_deoptimize_reason(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::word32_bitwise_and(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, ConstOrVWord32::from_v(instance_type), ConstOrVWord32::new(THIN_STRING_TAG_BIT)), frame_state, DeoptimizeReason::WrongMap, feedback);
                    // Load internalized string from thin string.
                    let intern_string =
                        AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::load_field::<
                            InternalizedString,
                        >(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>,
                            object,
                            &AccessBuilder::for_thin_string_actual(),
                        );
                    AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::control_flow_helper_goto::<Label<InternalizedString>, *const tuple<V<InternalizedString>>, tuple<V<InternalizedString>>, tuple<V<InternalizedString>>, LabelBase<false, InternalizedString>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, done, &tuple::<V<InternalizedString>>::from_u_2(intern_string));
                } else if iteration == 1
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::control_flow_helper_bind_else(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, &raw mut state) as i32;
                        bound
                    } != 0
                {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::control_flow_helper_goto::<Label<InternalizedString>, *const tuple<V<InternalizedString>>, tuple<V<InternalizedString>>, tuple<V<InternalizedString>>, LabelBase<false, InternalizedString>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, done, &tuple::<V<InternalizedString>>::from_u_2(V::<InternalizedString>::cast::<Object>(object)));
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::control_flow_helper_finish_if_block_turbolev_early_lowering_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        let result =
            AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::control_flow_helper_bind::<
                Label<InternalizedString>,
                TupleInternalizedStringV,
                LabelBase<false, InternalizedString>,
            >(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>,
                done,
                SourceLocation::current_if_debug(),
            )
            .parts()
            .1;
        result
    }

    #[inline]
    pub unsafe fn check_value_equals_string(
        this: *mut Self,
        object: V<Object>,
        value: InternalizedStringRef,
        frame_state: V<EagerFrameState>,
        feedback: *const FeedbackSource,
    ) {
        {
            let mut state = rt::room!(ControlFlowHelperIfState<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::control_flow_helper_end_if_turbolev_early_lowering_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::control_flow_helper_bind_if_not(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::tagged_equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, V::<UnionHeapObject>::from_v_object(object), V::<UnionHeapObject>::from_v_internalized_string(AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::heap_constant::<InternalizedString, (), (), ()>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, InternalizedStringRef::object(&raw const value)))), BranchHint::True), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::deoptimize_if_not_deoptimize_reason(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::object_is_string(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, object), frame_state, DeoptimizeReason::NotAString, feedback);
                    let is_same_string_bool = AssemblerOpInterface::<
                        ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>,
                    >::string_equal(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>,
                        V::<String>::cast::<Object>(object),
                        AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::heap_constant::<
                            String,
                            (),
                            (),
                            (),
                        >(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>,
                            Handle::<String>::from_handle::<InternalizedString>(InternalizedStringRef::object(
                                &raw const value,
                            )),
                        ),
                        StringComparisonOpKind::Equal,
                    );
                    AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::deoptimize_if_deoptimize_reason(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::root_equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, V::<Object>::from_v_boolean(is_same_string_bool), RootIndex::FalseValue, (*this).isolate), frame_state, DeoptimizeReason::WrongValue, feedback);
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::control_flow_helper_finish_if_block_turbolev_early_lowering_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
    }

    #[inline]
    pub unsafe fn check_construct_result(
        this: *mut Self,
        construct_result: V<Object>,
        implicit_receiver: V<Object>,
    ) -> V<Object> {
        // If the result is an object (in the ECMA sense), we should get rid
        // of the receiver and use the result; see ECMA-262 version 5.1
        // section 13.2.2-7 on page 74.
        rt::object!(
            Label<Object>,
            done = Label::<Object>::construct::<Self, AssemblerTurbolevEarlyLoweringReducer>(
                this,
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::control_flow_helper_goto_if::<
            Label<Object>,
            *const tuple<V<Object>>,
            tuple<V<Object>>,
            tuple<V<Object>>,
            LabelBase<false, Object>,
        >(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>,
            ConditionWithHint::new(
                AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::root_equal(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>,
                    construct_result,
                    RootIndex::UndefinedValue,
                    (*this).isolate,
                ),
                BranchHint::None,
            ),
            done,
            &tuple::<V<Object>>::from_u_2(implicit_receiver),
        );
        // If the result is a smi, it is *not* an object in the ECMA sense.
        AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::control_flow_helper_goto_if::<
            Label<Object>,
            *const tuple<V<Object>>,
            tuple<V<Object>>,
            tuple<V<Object>>,
            LabelBase<false, Object>,
        >(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>,
            ConditionWithHint::new(
                AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::is_smi(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>,
                    construct_result,
                ),
                BranchHint::None,
            ),
            done,
            &tuple::<V<Object>>::from_u_2(implicit_receiver),
        );
        // Check if the type of the result is not an object in the ECMA sense.
        AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::control_flow_helper_goto_if::<
            Label<Object>,
            *const tuple<V<Object>>,
            tuple<V<Object>>,
            tuple<V<Object>>,
            LabelBase<false, Object>,
        >(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>,
            ConditionWithHint::new(
                Self::js_any_is_not_primitive(this, V::<HeapObject>::cast::<Object>(construct_result)),
                BranchHint::None,
            ),
            done,
            &tuple::<V<Object>>::from_u_2(construct_result),
        );
        // Throw away the result of the constructor invocation and use the
        // implicit receiver as the result.
        AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::control_flow_helper_goto::<
            Label<Object>,
            *const tuple<V<Object>>,
            tuple<V<Object>>,
            tuple<V<Object>>,
            LabelBase<false, Object>,
        >(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>,
            done,
            &tuple::<V<Object>>::from_u_2(implicit_receiver),
        );
        let result =
            AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::control_flow_helper_bind::<
                Label<Object>,
                TupleObjectV,
                LabelBase<false, Object>,
            >(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>,
                done,
                SourceLocation::current_if_debug(),
            )
            .parts()
            .1;
        result
    }

    #[inline]
    pub unsafe fn check_derived_construct_result(
        this: *mut Self,
        construct_result: V<Object>,
        frame_state: V<LazyFrameState>,
        native_context: V<NativeContext>,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) {
        // The result of a derived construct should be an object (in the ECMA
        // sense).
        rt::object!(
            Label_2,
            do_throw = Label_2::construct::<Self, AssemblerTurbolevEarlyLoweringReducer>(
                this,
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            Label_2,
            end = Label_2::construct::<Self, AssemblerTurbolevEarlyLoweringReducer>(
                this,
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        // If the result is a smi, it is *not* an object in the ECMA sense.
        AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::control_flow_helper_goto_if::<
            Label_2,
            tuple_5,
            tuple_5,
            tuple_5,
            LabelBase_2<false>,
        >(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>,
            ConditionWithHint::new(
                AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::is_smi(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>,
                    construct_result,
                ),
                BranchHint::False,
            ),
            do_throw,
            rt::zeroed!(tuple_5),
        );
        // Check if the type of the result is not an object in the ECMA sense.
        AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::control_flow_helper_goto_if::<
            Label_2,
            tuple_5,
            tuple_5,
            tuple_5,
            LabelBase_2<false>,
        >(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>,
            ConditionWithHint::new(
                Self::js_any_is_not_primitive(this, V::<HeapObject>::cast::<Object>(construct_result)),
                BranchHint::True,
            ),
            end,
            rt::zeroed!(tuple_5),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::control_flow_helper_goto::<
            Label_2,
            tuple_5,
            tuple_5,
            tuple_5,
            LabelBase_2<false>,
        >(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>,
            do_throw,
            rt::zeroed!(tuple_5),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::control_flow_helper_bind::<
            Label_2,
            tuple<bool>,
            LabelBase_2<false>,
        >(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>,
            do_throw,
            SourceLocation::current_if_debug(),
        )
        .parts();
        AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::call_runtime_lazy_frame_state_no_arguments::<Any, { ThrowConstructorReturnedNonObject::FUNCTION as i32 }, ThrowConstructorReturnedNonObject, (), (), ()>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, OptionalV::<LazyFrameState>::from_v(frame_state), V::<Context>::from_v_native_context(native_context), &NoArguments { _empty: 0 }, lazy_deopt_on_throw);
        // ThrowConstructorReturnedNonObject should not return.
        AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::unreachable(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::control_flow_helper_bind::<
            Label_2,
            tuple<bool>,
            LabelBase_2<false>,
        >(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>,
            end,
            SourceLocation::current_if_debug(),
        )
        .parts();
    }

    #[inline]
    pub unsafe fn update_js_array_length(
        this: *mut Self,
        length_raw: V<WordWithBits<32>>,
        object: V<JSArray>,
        index: V<WordWithBits<32>>,
    ) -> V<Smi> {
        rt::object!(
            Label<Smi>,
            done = Label::<Smi>::construct::<Self, AssemblerTurbolevEarlyLoweringReducer>(
                this,
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        {
            let mut state = rt::room!(ControlFlowHelperIfState<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::control_flow_helper_end_if_turbolev_early_lowering_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::control_flow_helper_bind_if(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::uint32_less_than(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, ConstOrVWord32::from_v(index), ConstOrVWord32::from_v(length_raw)), BranchHint::None), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::control_flow_helper_goto::<Label<Smi>, *const TupleSmi, tuple<V<Smi>>, TupleSmi, LabelBase<false, Smi>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, done, &TupleSmi::from_u::<V<Smi>, Smi>(AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::tag_smi(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, ConstOrVWord32::from_v(length_raw))));
                } else if iteration == 1
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::control_flow_helper_bind_else(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, &raw mut state) as i32;
                        bound
                    } != 0
                {
                    let new_length_raw =
                        AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::word32_add(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>,
                            ConstOrVWord32::from_v(index),
                            ConstOrVWord32::new(1),
                        ); // This cannot overflow.
                    let new_length_tagged =
                        AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::tag_smi(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>,
                            ConstOrVWord32::from_v(new_length_raw),
                        );
                    AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::store(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>,
                        object.base,
                        new_length_tagged.base,
                        LoadOpKind::tagged_base(),
                        MemoryRepresentation::tagged_signed(),
                        WriteBarrierKind::NoWriteBarrier,
                        offset_of!(JSArray, length) as i32,
                        false,
                        TRUSTED_POINTER_NULL_TAG,
                    );
                    AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::control_flow_helper_goto::<Label<Smi>, *const TupleSmi, tuple<V<Smi>>, TupleSmi, LabelBase<false, Smi>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, done, &TupleSmi::from_u::<V<Smi>, Smi>(new_length_tagged));
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::control_flow_helper_finish_if_block_turbolev_early_lowering_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        let length_tagged =
            AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::control_flow_helper_bind::<
                Label<Smi>,
                TupleSmiV,
                LabelBase<false, Smi>,
            >(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>,
                done,
                SourceLocation::current_if_debug(),
            )
            .parts()
            .1;
        length_tagged
    }

    #[inline]
    pub unsafe fn transition_multiple_elements_kind(
        this: *mut Self,
        object: V<Object>,
        map: V<Map>,
        transition_sources: *const ZoneVector<MapRef>,
        transition_target: MapRef,
    ) -> V<Map> {
        rt::object!(
            Label<Map>,
            end = Label::<Map>::construct::<Self, AssemblerTurbolevEarlyLoweringReducer>(
                this,
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        Self::transition_elements_kind(this, object, map, transition_sources, transition_target, end);
        AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::control_flow_helper_goto::<
            Label<Map>,
            *const tuple<V<Map>>,
            tuple<V<Map>>,
            tuple<V<Map>>,
            LabelBase<false, Map>,
        >(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>,
            end,
            &tuple::<V<Map>>::from_u_2(map),
        );
        let result =
            AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::control_flow_helper_bind::<
                Label<Map>,
                TupleMapV,
                LabelBase<false, Map>,
            >(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>,
                end,
                SourceLocation::current_if_debug(),
            )
            .parts()
            .1;
        result
    }

    #[inline]
    pub unsafe fn transition_elements_kind(
        this: *mut Self,
        object: V<Object>,
        map: V<Map>,
        transition_sources: *const ZoneVector<MapRef>,
        transition_target: MapRef,
        end: *mut Label<Map>,
    ) {
        // Turboshaft's TransitionElementsKind operation loads the map everytime, so
        // we don't call it to have a single map load (in practice,
        // LateLoadElimination should probably eliminate the subsequent map loads,
        // but let's not risk it).
        let target_map = AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::heap_constant::<
            Map,
            (),
            (),
            (),
        >(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>,
            MapRef::object(&raw const transition_target),
        );
        for transition_source in rt::values(
            ZoneVector::<MapRef>::begin_const(transition_sources),
            ZoneVector::<MapRef>::end_const(transition_sources),
        ) {
            let is_simple = is_simple_map_change_transition(
                MapRef::elements_kind(&raw const transition_source),
                MapRef::elements_kind(&raw const transition_target),
            );
            {
                let mut state =
                    rt::room!(ControlFlowHelperIfState<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>);
                let mut iteration: i32 = 0;
                let mut bound = false as i32;
                while iteration < 3 {
                    if iteration == 2 {
                        AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::control_flow_helper_end_if_turbolev_early_lowering_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, &raw mut state);
                    } else if iteration == 0
                        && {
                            bound = AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::control_flow_helper_bind_if(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::tagged_equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, V::<UnionHeapObject>::from_v_map(map), V::<UnionHeapObject>::from_v_map(AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::heap_constant::<Map, (), (), ()>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, MapRef::object(&raw const transition_source)))), BranchHint::None), &raw mut state) as i32;
                            bound
                        } != 0
                    {
                        if is_simple {
                            AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::store_field::<
                                Object,
                            >(
                                &raw mut (*Self::asm(this)).base_reducer_stack
                                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>,
                                object,
                                &AccessBuilder::for_map(
                                    WriteBarrierKind::MapWriteBarrier,
                                    StrongAlias::<SharedFlagTag, bool>::from_move(false),
                                ),
                                V::<Any>::from_v_map(target_map),
                            );
                        } else {
                            AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::call_runtime::<TransitionElementsKindArguments, Object, { RuntimeTransitionElementsKind::FUNCTION as i32 }, RuntimeTransitionElementsKind>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::no_context_constant(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>), &TransitionElementsKindArguments { object: V::<HeapObject>::cast::<Object>(object), target_map });
                        }
                        AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::control_flow_helper_goto::<Label<Map>, *const tuple<V<Map>>, tuple<V<Map>>, tuple<V<Map>>, LabelBase<false, Map>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, end, &tuple::<V<Map>>::from_u_2(target_map));
                    }
                    if bound != 0 {
                        AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::control_flow_helper_finish_if_block_turbolev_early_lowering_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, &raw mut state);
                    }
                    bound = false as i32;
                    iteration += 1;
                }
            }
        }
    }

    #[inline]
    pub unsafe fn js_any_is_not_primitive(this: *mut Self, heap_object: V<HeapObject>) -> V<WordWithBits<32>> {
        let map = AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::load_map_field(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>,
            V::<Object>::from_v_heap_object(heap_object),
            StrongAlias::<SharedFlagTag, bool>::from_move(false),
        );
        // All primitive object's maps are allocated at the start of the read only
        // heap. Thus JS_RECEIVER's must have maps with larger (compressed)
        // addresses.
        AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::uint32_less_than_or_equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, ConstOrVWord32::new(crate::static_roots::NonJsReceiverMapLimit), ConstOrVWord32::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::truncate_word_ptr_to_word32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, ConstOrVWord64::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::bitcast_tagged_to_word_ptr(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, V::<Object>::from_v_map(map))))))
    }

    #[inline]
    pub unsafe fn has_in_prototype_chain(
        this: *mut Self,
        object: V<Object>,
        target_proto: V<Object>,
        frame_state: V<LazyFrameState>,
        native_context: V<NativeContext>,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> V<Boolean> {
        rt::object!(
            Label<Boolean>,
            done = Label::<Boolean>::construct::<Self, AssemblerTurbolevEarlyLoweringReducer>(
                this,
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        let true_bool = V::<Boolean>::from_v_true(AssemblerOpInterface::<
            ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>,
        >::heap_constant::<True, (), (), ()>(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>,
            FactoryBase::<LocalFactory>::true_value((*this).factory as *mut FactoryBase<LocalFactory>),
        ));
        let false_bool = V::<Boolean>::from_v_false(AssemblerOpInterface::<
            ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>,
        >::heap_constant::<False, (), (), ()>(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>,
            FactoryBase::<LocalFactory>::false_value((*this).factory as *mut FactoryBase<LocalFactory>),
        ));
        AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::control_flow_helper_goto_if::<
            Label<Boolean>,
            *const tuple<V<Boolean>>,
            tuple<V<Boolean>>,
            tuple<V<Boolean>>,
            LabelBase<false, Boolean>,
        >(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>,
            ConditionWithHint::new(
                AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::is_smi(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>,
                    object,
                ),
                BranchHint::None,
            ),
            done,
            &tuple::<V<Boolean>>::from_u_2(false_bool),
        );
        rt::object!(
            LoopLabel_2<Map>,
            loop_ = LoopLabel_2::<Map>::construct::<Self, AssemblerTurbolevEarlyLoweringReducer>(
                this,
                SourceLocation::current_if_debug()
            )
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::control_flow_helper_goto_loop_label_ref::<LoopLabel_2<Map>, *const tuple<V<Map>>, tuple<V<Map>>, tuple<V<Map>>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, loop_, &tuple::<V<Map>>::from_u_2(AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::load_map_field(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, object, StrongAlias::<SharedFlagTag, bool>::from_move(false))));
        let (mut run_loop_284, map) = AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::control_flow_helper_bind_loop::<LoopLabel_2<Map>, TupleMapV>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, loop_, SourceLocation::current_if_debug()).parts();
        while run_loop_284 {
            {
                rt::object!(
                    Label_2,
                    object_is_direct = Label_2::construct::<Self, AssemblerTurbolevEarlyLoweringReducer>(
                        this,
                        LabelBaseLikelyness::Unknown,
                        SourceLocation::current_if_debug()
                    )
                );
                {
                    let mut state =
                        rt::room!(ControlFlowHelperIfState<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::control_flow_helper_end_if_turbolev_early_lowering_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::control_flow_helper_bind_if(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, ConditionWithHint::new(Self::check_instance_type_is_in_range(this, map, instance_types::FIRST_TYPE, instance_types::LAST_SPECIAL_RECEIVER_TYPE), BranchHint::False), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            rt::object!(
                                Label_2,
                                call_runtime = Label_2::construct::<Self, AssemblerTurbolevEarlyLoweringReducer>(
                                    this,
                                    LabelBaseLikelyness::Unknown,
                                    SourceLocation::current_if_debug()
                                )
                            );
                            let instance_type = AssemblerOpInterface::<
                                ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>,
                            >::load_instance_type_field(
                                &raw mut (*Self::asm(this)).base_reducer_stack
                                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>,
                                map,
                            );
                            AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::control_flow_helper_goto_if::<Label_2, tuple_5, tuple_5, tuple_5, LabelBase_2<false>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::word32_equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, ConstOrVWord32::from_v(instance_type), ConstOrVWord32::new(instance_types::JS_PROXY_TYPE as u32)), BranchHint::None), call_runtime, rt::zeroed!(tuple_5));
                            let bitfield = AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::load_field::<WordWithBits<32>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, V::<Object>::from_v_map(map), &AccessBuilder::for_map_bit_field());
                            let mask = BitFieldBool2U8::MASK_BOOL as i32 | BitFieldBool3U8::MASK_BOOL as i32;
                            AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::control_flow_helper_goto_if_not::<Label_2, tuple_5, tuple_5, tuple_5, LabelBase_2<false>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::word32_bitwise_and(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, ConstOrVWord32::from_v(bitfield), ConstOrVWord32::new(mask as u32)), BranchHint::None), object_is_direct, rt::zeroed!(tuple_5));
                            AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::control_flow_helper_goto::<Label_2, tuple_5, tuple_5, tuple_5, LabelBase_2<false>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, call_runtime, rt::zeroed!(tuple_5));
                            AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::control_flow_helper_bind::<Label_2, tuple<bool>, LabelBase_2<false>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, call_runtime, SourceLocation::current_if_debug()).parts();
                            AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::control_flow_helper_goto::<Label<Boolean>, *const tuple<V<Boolean>>, tuple<V<Boolean>>, tuple<V<Boolean>>, LabelBase<false, Boolean>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, done, &tuple::<V<Boolean>>::from_u_2(AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::call_runtime_lazy_frame_state::<HasInPrototypeChainArguments, Boolean, { RuntimeHasInPrototypeChain::FUNCTION as i32 }, RuntimeHasInPrototypeChain, (), (), ()>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, OptionalV::<LazyFrameState>::from_v(frame_state), V::<Context>::from_v_native_context(native_context), &HasInPrototypeChainArguments { object, prototype: target_proto }, lazy_deopt_on_throw)));
                        }
                        if bound != 0 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::control_flow_helper_finish_if_block_turbolev_early_lowering_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, &raw mut state);
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
                AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::control_flow_helper_goto::<
                    Label_2,
                    tuple_5,
                    tuple_5,
                    tuple_5,
                    LabelBase_2<false>,
                >(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>,
                    object_is_direct,
                    rt::zeroed!(tuple_5),
                );
                AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::control_flow_helper_bind::<Label_2, tuple<bool>, LabelBase_2<false>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, object_is_direct, SourceLocation::current_if_debug()).parts();
                let proto = AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::load_field::<
                    HeapObject,
                >(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>,
                    V::<Object>::from_v_map(map),
                    &AccessBuilder::for_map_prototype(),
                );
                AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::control_flow_helper_goto_if::<Label<Boolean>, *const tuple<V<Boolean>>, tuple<V<Boolean>>, tuple<V<Boolean>>, LabelBase<false, Boolean>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::root_equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, V::<Object>::from_v_heap_object(proto), RootIndex::NullValue, (*this).isolate), BranchHint::None), done, &tuple::<V<Boolean>>::from_u_2(false_bool));
                AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::control_flow_helper_goto_if::<Label<Boolean>, *const tuple<V<Boolean>>, tuple<V<Boolean>>, tuple<V<Boolean>>, LabelBase<false, Boolean>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::tagged_equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, V::<UnionHeapObject>::from_v_heap_object(proto), V::<UnionHeapObject>::from_v_object(target_proto)), BranchHint::None), done, &tuple::<V<Boolean>>::from_u_2(true_bool));
                AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::control_flow_helper_goto_loop_label_ref::<LoopLabel_2<Map>, *const tuple<V<Map>>, tuple<V<Map>>, tuple<V<Map>>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, loop_, &tuple::<V<Map>>::from_u_2(AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::load_map_field(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, V::<Object>::from_v_heap_object(proto), StrongAlias::<SharedFlagTag, bool>::from_move(false))));
            }
            AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::control_flow_helper_end_loop::<
                LoopLabel_2<Map>,
            >(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>,
                loop_,
            );
            run_loop_284 = false;
        }
        let result =
            AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::control_flow_helper_bind::<
                Label<Boolean>,
                TupleBooleanV,
                LabelBase<false, Boolean>,
            >(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>,
                done,
                SourceLocation::current_if_debug(),
            )
            .parts()
            .1;
        result
    }

    #[inline]
    pub unsafe fn migrate_map_if_needed(
        this: *mut Self,
        object: V<HeapObject>,
        map: V<Map>,
        frame_state: V<EagerFrameState>,
        feedback: *const FeedbackSource,
    ) -> V<Map> {
        rt::object!(ScopedVar<Map, AssemblerTurbolevEarlyLoweringReducer>, result = ScopedVar::<Map, AssemblerTurbolevEarlyLoweringReducer>::construct::<Self, V<Map>>(this, map));
        let bitfield3 = AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::load_field::<
            WordWithBits<32>,
        >(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>,
            V::<Object>::from_v_map(map),
            &AccessBuilder::for_map_bit_field3(),
        );
        {
            let mut state = rt::room!(ControlFlowHelperIfState<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::control_flow_helper_end_if_turbolev_early_lowering_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::control_flow_helper_bind_if(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::word32_bitwise_and(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, ConstOrVWord32::from_v(bitfield3), ConstOrVWord32::new(BitFieldBool24::MASK_BOOL)), BranchHint::False), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    let object_or_smi = AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::call_runtime::<TryMigrateInstanceArguments, Object, { TryMigrateInstance::FUNCTION as i32 }, TryMigrateInstance>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::no_context_constant(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>), &TryMigrateInstanceArguments { heap_object: object });
                    AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::deoptimize_if_deoptimize_reason(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::object_is_smi(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, object_or_smi), frame_state, DeoptimizeReason::InstanceMigrationFailed, feedback);
                    // Reload the map since TryMigrateInstance might have changed it.
                    Var::<Map, AssemblerTurbolevEarlyLoweringReducer>::assign::<V<Map>>(
                        result as *mut Var<Map, AssemblerTurbolevEarlyLoweringReducer>,
                        AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::load_map_field(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>,
                            V::<Object>::from_v_heap_object(V::<HeapObject>::cast::<Object>(object_or_smi)),
                            StrongAlias::<SharedFlagTag, bool>::from_move(false),
                        ),
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::control_flow_helper_finish_if_block_turbolev_early_lowering_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        Var::<Map, AssemblerTurbolevEarlyLoweringReducer>::to_map_v(
            result as *const Var<Map, AssemblerTurbolevEarlyLoweringReducer>,
        )
    }

    #[inline]
    pub unsafe fn extend_properties_backing_store(
        this: *mut Self,
        old_property_array: V<PropertyArray>,
        object: V<JSObject>,
        old_map: *const MapRef,
        old_length: i32,
        frame_state: V<EagerFrameState>,
        feedback: *const FeedbackSource,
    ) -> V<PropertyArray> {
        let in_object_length = MapRef::get_in_object_properties(old_map);
        // Find the descriptor index corresponding to the first out-of-object
        // property.
        let descs = MapRef::instance_descriptors(old_map, (*this).broker);
        let mut first_out_of_object_descriptor = InternalIndex::new(in_object_length as usize);
        let number_of_descriptors = InternalIndex::new(DescriptorArray::number_of_descriptors(
            DescriptorArrayRef::object(&raw const descs).arrow().arrow(),
        ) as usize);
        let mut i = InternalIndex::new(in_object_length as usize);
        'outer: while i.lt(number_of_descriptors) {
            'next: {
                let mut details = DescriptorArrayRef::get_property_details(&raw const descs, i);
                // Skip over non-field properties.
                if !matches!(details.location(), PropertyLocation::Field) {
                    break 'next;
                }
                // Skip over in-object fields.
                // TODO(leszeks): We could make this smarter, like a binary search.
                if details.is_in_object() {
                    break 'next;
                }
                first_out_of_object_descriptor = i;
                break 'outer;
            }
            InternalIndex::inc(&raw mut i);
        }
        // Allocate new PropertyArray.
        let new_length = old_length.wrapping_add(JSObject::FIELDS_ADDED);
        let mut new_property_array =
            AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::allocate::<PropertyArray>(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>,
                ConstOrVWord64::from_v(
                    AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::int_ptr_constant(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>,
                        PropertyArray::size_for(new_length) as isize,
                    ),
                ),
                AllocationType::Young,
                AllocationAlignment::TaggedAligned,
            );
        AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::initialize_field_field_access::<
            PropertyArray,
        >(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>,
            &raw mut new_property_array,
            &AccessBuilder::for_map(
                WriteBarrierKind::MapWriteBarrier,
                StrongAlias::<SharedFlagTag, bool>::from_move(false),
            ),
            V::<Any>::from_v_map(
                AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::heap_constant::<
                    Map,
                    (),
                    (),
                    (),
                >(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>,
                    FactoryBase::<LocalFactory>::property_array_map::<LocalIsolate>(
                        (*this).factory as *mut FactoryBase<LocalFactory>,
                    ),
                ),
            ),
        );
        // Copy existing properties over.
        let mut descriptor = first_out_of_object_descriptor;
        let mut i: i32 = 0;
        while i < old_length {
            let mut details = DescriptorArrayRef::get_property_details(&raw const descs, descriptor);
            while !matches!(details.location(), PropertyLocation::Field) {
                InternalIndex::inc(&raw mut descriptor);
                details = DescriptorArrayRef::get_property_details(&raw const descs, descriptor);
            }
            let repr = details.representation();
            let field_owner_map = MapRef::find_field_owner(old_map, (*this).broker, descriptor);
            CompilationDependencies::depend_on_field_representation(
                JSHeapBroker::dependencies((*this).broker),
                *old_map,
                field_owner_map,
                descriptor,
                repr,
            );
            let old_value =
                AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::load_field::<Object>(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>,
                    V::<Object>::from_v_property_array(old_property_array),
                    &AccessBuilder::for_property_array_slot(i, repr, true),
                );
            AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::initialize_field_field_access::<PropertyArray>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, &raw mut new_property_array, &AccessBuilder::for_property_array_slot(i, repr, true), V::<Any>::from_v_object(old_value));
            i += 1;
            InternalIndex::inc(&raw mut descriptor);
        }
        // Initialize new properties to undefined.
        let undefined = AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::heap_constant::<
            Undefined,
            (),
            (),
            (),
        >(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>,
            FactoryBase::<LocalFactory>::undefined_value((*this).factory as *mut FactoryBase<LocalFactory>),
        );
        for i in 0..JSObject::FIELDS_ADDED {
            AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::initialize_field_field_access::<PropertyArray>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, &raw mut new_property_array, &AccessBuilder::for_property_array_slot(old_length.wrapping_add(i), Representation::tagged(), true), V::<Any>::from_v_undefined(undefined));
        }
        // Read the hash.
        rt::scoped!(
            ScopedVarTurbolevEarlyLoweringReducerWord32,
            hash = ScopedVarTurbolevEarlyLoweringReducerWord32::new::<Self>(this)
        );
        if old_length == 0 {
            // The object might still have a hash, stored in properties_or_hash. If
            // properties_or_hash is a SMI, then it's the hash. It can also be an
            // empty PropertyArray.
            let hash_obj =
                AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::load_field::<Object>(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>,
                    V::<Object>::from_v_js_object(object),
                    &AccessBuilder::for_js_object_properties_or_hash(),
                );
            {
                let mut state =
                    rt::room!(ControlFlowHelperIfState<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>);
                let mut iteration: i32 = 0;
                let mut bound = false as i32;
                while iteration < 3 {
                    if iteration == 2 {
                        AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::control_flow_helper_end_if_turbolev_early_lowering_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, &raw mut state);
                    } else if iteration == 0
                        && {
                            bound = AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::control_flow_helper_bind_if(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::is_smi(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, hash_obj), BranchHint::None), &raw mut state) as i32;
                            bound
                        } != 0
                    {
                        VarTurbolevEarlyLoweringReducerWord32::assign::<ConstOrVWord32>(
                            &raw mut hash.base,
                            ConstOrVWord32::from_v(AssemblerOpInterface::<
                                ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>,
                            >::word32_shift_left(
                                &raw mut (*Self::asm(this)).base_reducer_stack
                                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>,
                                ConstOrVWord32::from_v(AssemblerOpInterface::<
                                    ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>,
                                >::untag_smi(
                                    &raw mut (*Self::asm(this)).base_reducer_stack
                                        as *mut AssemblerOpInterface<
                                            ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>,
                                        >,
                                    V::<Smi>::cast::<Object>(hash_obj),
                                )),
                                ConstOrVWord32::new(BIT_FIELD_SHIFT_10 as u32),
                            )),
                        );
                    } else if iteration == 1
                        && {
                            bound = AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::control_flow_helper_bind_else(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, &raw mut state) as i32;
                            bound
                        } != 0
                    {
                        VarTurbolevEarlyLoweringReducerWord32::assign::<ConstOrVWord32>(
                            &raw mut hash.base,
                            ConstOrVWord32::from_v(AssemblerOpInterface::<
                                ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>,
                            >::word32_constant_i32(
                                &raw mut (*Self::asm(this)).base_reducer_stack
                                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>,
                                PropertyArray::NO_HASH_SENTINEL,
                            )),
                        );
                    }
                    if bound != 0 {
                        AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::control_flow_helper_finish_if_block_turbolev_early_lowering_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, &raw mut state);
                    }
                    bound = false as i32;
                    iteration += 1;
                }
            }
        } else {
            let hash_smi =
                AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::load_field::<Smi>(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>,
                    V::<Object>::from_v_property_array(old_property_array),
                    &AccessBuilder::for_property_array_length_and_hash(),
                );
            VarTurbolevEarlyLoweringReducerWord32::assign::<ConstOrVWord32>(
                &raw mut hash.base,
                ConstOrVWord32::from_v(
                    AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::word32_bitwise_and(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>,
                        ConstOrVWord32::from_v(AssemblerOpInterface::<
                            ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>,
                        >::untag_smi(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>,
                            hash_smi,
                        )),
                        ConstOrVWord32::new(BitFieldI32_10_20::MASK_I32),
                    ),
                ),
            );
        }
        // Add the new length and write the length-and-hash field.
        let length_and_hash =
            AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::word32_bitwise_or(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>,
                VarTurbolevEarlyLoweringReducerWord32::to_word32_const_or_v(&raw const hash.base),
                ConstOrVWord32::new(new_length as u32),
            );
        AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::initialize_field_field_access::<
            PropertyArray,
        >(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>,
            &raw mut new_property_array,
            &AccessBuilder::for_property_array_length_and_hash(),
            V::<Any>::from_v_smi(
                AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::tag_smi(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>,
                    ConstOrVWord32::from_v(length_and_hash),
                ),
            ),
        );
        let initialized_new_property_array = AssemblerOpInterface::<
            ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>,
        >::finish_initialization::<PropertyArray>(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>,
            &raw mut new_property_array,
        );
        // Replace the old property array in {object}.
        AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::store_field::<JSObject>(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>,
            object,
            &AccessBuilder::for_js_object_properties_or_hash(),
            V::<Any>::from_v_property_array(initialized_new_property_array),
        );
        initialized_new_property_array
    }

    #[inline]
    pub unsafe fn generator_store(
        this: *mut Self,
        context: V<Context>,
        generator: V<JSGeneratorObject>,
        parameters_and_registers: *mut SmallVector<OpIndex, 32>,
        suspend_id: i32,
        bytecode_offset: i32,
    ) {
        let array = AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::load_tagged_field::<
            FixedArray,
        >(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>,
            V::<Object>::from_v_js_generator_object(generator),
            offset_of!(JSGeneratorObject, parameters_and_registers) as i32,
        );
        {
            let mut i: i32 = 0;
            while (i as usize) < <SmallVector<OpIndex, 32>>::size(parameters_and_registers) {
                AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::store(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>,
                    array.base,
                    *<SmallVector<OpIndex, 32>>::index(parameters_and_registers, i as usize),
                    LoadOpKind::tagged_base(),
                    MemoryRepresentation::any_tagged(),
                    WriteBarrierKind::FullWriteBarrier,
                    <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(i),
                    false,
                    TRUSTED_POINTER_NULL_TAG,
                );
                i = i.wrapping_add(1);
            }
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::store(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>,
            generator.base,
            AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::smi_constant(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>,
                Smi::from_int(suspend_id),
            )
            .base,
            LoadOpKind::tagged_base(),
            MemoryRepresentation::tagged_signed(),
            WriteBarrierKind::NoWriteBarrier,
            offset_of!(JSGeneratorObject, continuation) as i32,
            false,
            TRUSTED_POINTER_NULL_TAG,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::store(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>,
            generator.base,
            AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::smi_constant(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>,
                Smi::from_int(bytecode_offset),
            )
            .base,
            LoadOpKind::tagged_base(),
            MemoryRepresentation::tagged_signed(),
            WriteBarrierKind::NoWriteBarrier,
            offset_of!(JSGeneratorObject, input_or_debug_pos) as i32,
            false,
            TRUSTED_POINTER_NULL_TAG,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::store(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>,
            generator.base,
            context.base,
            LoadOpKind::tagged_base(),
            MemoryRepresentation::any_tagged(),
            WriteBarrierKind::FullWriteBarrier,
            offset_of!(JSGeneratorObject, context) as i32,
            false,
            TRUSTED_POINTER_NULL_TAG,
        );
    }

    #[inline]
    pub unsafe fn object_is_array(
        this: *mut Self,
        value: V<Object>,
        frame_state: V<LazyFrameState>,
        native_context: V<NativeContext>,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> V<Boolean> {
        rt::object!(
            Label<Boolean>,
            done = Label::<Boolean>::construct::<Self, AssemblerTurbolevEarlyLoweringReducer>(
                this,
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        let true_bool = V::<Boolean>::from_v_true(AssemblerOpInterface::<
            ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>,
        >::heap_constant::<True, (), (), ()>(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>,
            FactoryBase::<LocalFactory>::true_value((*this).factory as *mut FactoryBase<LocalFactory>),
        ));
        let false_bool = V::<Boolean>::from_v_false(AssemblerOpInterface::<
            ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>,
        >::heap_constant::<False, (), (), ()>(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>,
            FactoryBase::<LocalFactory>::false_value((*this).factory as *mut FactoryBase<LocalFactory>),
        ));
        AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::control_flow_helper_goto_if::<
            Label<Boolean>,
            *const tuple<V<Boolean>>,
            tuple<V<Boolean>>,
            tuple<V<Boolean>>,
            LabelBase<false, Boolean>,
        >(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>,
            ConditionWithHint::new(
                AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::object_is_smi(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>,
                    value,
                ),
                BranchHint::None,
            ),
            done,
            &tuple::<V<Boolean>>::from_u_2(false_bool),
        );
        let map = AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::load_map_field(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>,
            value,
            StrongAlias::<SharedFlagTag, bool>::from_move(false),
        );
        let instance_type =
            AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::load_instance_type_field(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>,
                map,
            );
        // Check if {value} is a JSArray
        AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::control_flow_helper_goto_if::<
            Label<Boolean>,
            *const tuple<V<Boolean>>,
            tuple<V<Boolean>>,
            tuple<V<Boolean>>,
            LabelBase<false, Boolean>,
        >(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>,
            ConditionWithHint::new(
                AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::word32_equal(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>,
                    ConstOrVWord32::from_v(instance_type),
                    ConstOrVWord32::new(instance_types::JS_ARRAY_TYPE as u32),
                ),
                BranchHint::None,
            ),
            done,
            &tuple::<V<Boolean>>::from_u_2(true_bool),
        );
        // Check if {value} is not a JSProxy
        AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::control_flow_helper_goto_if_not::<
            Label<Boolean>,
            *const tuple<V<Boolean>>,
            tuple<V<Boolean>>,
            tuple<V<Boolean>>,
            LabelBase<false, Boolean>,
        >(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>,
            ConditionWithHint::new(
                AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::word32_equal(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>,
                    ConstOrVWord32::from_v(instance_type),
                    ConstOrVWord32::new(instance_types::JS_PROXY_TYPE as u32),
                ),
                BranchHint::None,
            ),
            done,
            &tuple::<V<Boolean>>::from_u_2(false_bool),
        );
        // {value} is a JSProxy, let the %ArrayIsArray runtime function dea with it.
        AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::control_flow_helper_goto::<Label<Boolean>, *const tuple<V<Boolean>>, tuple<V<Boolean>>, tuple<V<Boolean>>, LabelBase<false, Boolean>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, done, &tuple::<V<Boolean>>::from_u_2(AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::call_runtime_lazy_frame_state::<ArrayIsArrayArguments, Boolean, { ArrayIsArray::FUNCTION as i32 }, ArrayIsArray, (), (), ()>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, OptionalV::<LazyFrameState>::from_v(frame_state), V::<Context>::from_v_native_context(native_context), &ArrayIsArrayArguments { input: value }, lazy_deopt_on_throw)));
        let result =
            AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::control_flow_helper_bind::<
                Label<Boolean>,
                TupleBooleanV,
                LabelBase<false, Boolean>,
            >(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>,
                done,
                SourceLocation::current_if_debug(),
            )
            .parts()
            .1;
        result
    }

    #[inline]
    pub unsafe fn check_instance_type_is_in_range(
        this: *mut Self,
        map: V<Map>,
        first_instance_type: InstanceType,
        last_instance_type: InstanceType,
    ) -> V<WordWithBits<32>> {
        let instance_type =
            AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::load_instance_type_field(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>,
                map,
            );
        if first_instance_type == 0 {
            AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::uint32_less_than_or_equal(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>,
                ConstOrVWord32::from_v(instance_type),
                ConstOrVWord32::new(last_instance_type as u32),
            )
        } else {
            AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::uint32_less_than_or_equal(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>,
                ConstOrVWord32::from_v(
                    AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::word32_sub(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>,
                        ConstOrVWord32::from_v(instance_type),
                        ConstOrVWord32::new(first_instance_type as u32),
                    ),
                ),
                ConstOrVWord32::new((last_instance_type as u32).wrapping_sub(first_instance_type as u32)),
            )
        }
    }
}

impl Asm<AssemblerTurbolevEarlyLoweringReducer> for TurbolevEarlyLoweringReducer {
    #[inline(always)]
    unsafe fn asm(this: *mut Self) -> *mut AssemblerTurbolevEarlyLoweringReducer {
        TurbolevEarlyLoweringReducer::asm(this)
    }
}
