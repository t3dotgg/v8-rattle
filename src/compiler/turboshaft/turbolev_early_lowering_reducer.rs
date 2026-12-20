// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/turbolev-early-lowering-reducer-inl.h

use crate::instance_types;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::optional::{OptionalMoveBaseMapV, OptionalMoveBaseU32Pair, optional, optional_2};
use crate::lib::tuple::{TupleBoolV, TupleConstOrV, TupleV, tuple_0};
use crate::lib::utility::pair;
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_10, BitField};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::{LazyDeoptOnThrow, SharedFlag};
use crate::src::base::template_meta_programming::list::List1RequiredOptimizationReducer;
use crate::src::common::globals::{AllocationAlignment, AllocationType, BranchHint};
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::compilation_dependencies::CompilationDependencies;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::heap_refs::{DescriptorArrayRef, InternalizedStringRef, MapRef};
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::turboshaft::assembler::{
    Asm, AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer, AssemblerTurbolevEarlyLoweringReducer,
    ConditionWithHint, ControlFlowHelperIfStateTurbolevEarlyLoweringReducer, EmitProjectionReducer, GraphEmitter,
    Label, LabelBase, LabelBaseBlockData, LabelBaseLikelyness, LabelBase_2, LoopLabelMap, ReducerBase, ScopedVar,
    StackBottom, Var,
};
use crate::src::compiler::turboshaft::call_descriptors_util::NoArguments;
use crate::src::compiler::turboshaft::define_assembler_macros::{goto_3, goto_if};
use crate::src::compiler::turboshaft::index::{
    Any, ConstOrV, EagerFrameState, LazyFrameState, OpIndex, OptionalV, V, Word32, Word64,
};
use crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducerGraphEmitter;
use crate::src::compiler::turboshaft::operations::{ConstantOp, LoadOpKind, StringComparisonOpKind, UnreachableOp};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::representations::MemoryRepresentation;
use crate::src::compiler::turboshaft::required_optimization_reducer::RequiredOptimizationReducer;
use crate::src::compiler::turboshaft::runtime_call_descriptors::{
    ArrayIsArrayArguments, HasInPrototypeChainArguments, RuntimeDescriptor, RuntimeTransitionElementsKind,
    ThrowConstructorReturnedNonObject, TransitionElementsKindArguments, TryMigrateInstance,
    TryMigrateInstanceArguments,
};
use crate::src::compiler::turboshaft::simplified_optimization_reducer::SimplifiedOptimizationReducer;
use crate::src::compiler::turboshaft::turbolev_graph_builder::BlockOriginTrackingReducer;
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer;
use crate::src::compiler::turboshaft::variable_reducer::VariableReducer;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::lib::tuple::TupleBool;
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
use crate::src::objects::oddball::Boolean;
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::property_details::{PropertyLocation, Representation};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, String};
use crate::src::objects::tagged::TaggedSmi;
use crate::src::objects::union::MaybeObject;
use crate::src::roots::roots::RootIndex;
use crate::src::sandbox::trusted_pointer_tag::TRUSTED_POINTER_NULL_TAG;
use crate::src::zone::zone_containers::ZoneVector;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurbolevEarlyLoweringReducer {
    pub base: SimplifiedOptimizationReducer<MachineOptimizationReducerGraphEmitter>,
    pub isolate: *mut Isolate,
    pub local_isolate: *mut LocalIsolate,
    pub broker: *mut JSHeapBroker,
    pub factory: *mut LocalFactory,
}

impl TurbolevEarlyLoweringReducer {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SimplifiedOptimizationReducer::construct::<
            AssemblerTurbolevEarlyLoweringReducer,
            List1RequiredOptimizationReducer,
            AssemblerTurbolevEarlyLoweringReducer,
            List1RequiredOptimizationReducer,
            AssemblerTurbolevEarlyLoweringReducer,
        >(this as *mut SimplifiedOptimizationReducer<MachineOptimizationReducerGraphEmitter>);
        (*this).isolate = PipelineData::isolate(AssemblerTurbolevEarlyLoweringReducer::data(Self::asm(this)));
        (*this).local_isolate = Isolate::as_local_isolate((*this).isolate);
        (*this).broker = PipelineData::broker(AssemblerTurbolevEarlyLoweringReducer::data(Self::asm(this)));
        (*this).factory = LocalIsolate::factory((*this).local_isolate);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SimplifiedOptimizationReducer::destroy(
            this as *mut SimplifiedOptimizationReducer<MachineOptimizationReducerGraphEmitter>,
        );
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
            AssemblerOpInterfaceTurbolevEarlyLoweringReducer::deoptimize_if_deoptimize_reason::<(), ()>(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::is_smi(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    input,
                ),
                frame_state,
                DeoptimizeReason::WrongInstanceType,
                feedback,
            );
        }
        let map = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::load_map_field_turbolev_early_lowering_reducer(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            input,
            SharedFlag::new(false),
        );
        if first_instance_type == last_instance_type {
            let mut root_index = unique_map_of_instance_type(first_instance_type);
            if root_index.to_bool() {
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::deoptimize_if_not_deoptimize_reason::<
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer::root_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        V::from_v(map),
                        *optional::deref_mut(&raw mut root_index),
                        (*this).isolate,
                    ),
                    frame_state,
                    DeoptimizeReason::WrongInstanceType,
                    feedback,
                );
                return;
            }
            let instance_type = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::load_instance_type_field(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                map,
            );
            AssemblerOpInterfaceTurbolevEarlyLoweringReducer::deoptimize_if_not_deoptimize_reason::<
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::word32_equal_machine_optimization_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(instance_type),
                    ConstOrV::new(first_instance_type as u32),
                ),
                frame_state,
                DeoptimizeReason::WrongInstanceType,
                feedback,
            );
        } else {
            let mut map_range = unique_map_range_of_instance_type_range(first_instance_type, last_instance_type);
            if map_range.to_bool_2() {
                let compressed_map = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::truncate_word_ptr_to_word32_turbolev_early_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceTurbolevEarlyLoweringReducer::bitcast_heap_object_to_word_ptr_heap_object::<VariableReducer<RequiredOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>>>, BlockOriginTrackingReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_v(map))));
                let map_check: V<Word32> = if (*optional_2::<pair<u32, u32>, OptionalMoveBaseU32Pair>::arrow_mut_2(
                    &raw mut map_range,
                ))
                .first
                    == 0
                {
                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer::uint32_less_than_or_equal_turbolev_early_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(compressed_map), ConstOrV::new((*optional_2::<pair<u32, u32>, OptionalMoveBaseU32Pair>::arrow_mut_2(&raw mut map_range)).second))
                } else {
                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer::uint32_less_than_or_equal_turbolev_early_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceTurbolevEarlyLoweringReducer::word32_sub(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(compressed_map), ConstOrV::new((*optional_2::<pair<u32, u32>, OptionalMoveBaseU32Pair>::arrow_mut_2(&raw mut map_range)).first))), ConstOrV::new((*optional_2::<pair<u32, u32>, OptionalMoveBaseU32Pair>::arrow_mut_2(&raw mut map_range)).second.wrapping_sub((*optional_2::<pair<u32, u32>, OptionalMoveBaseU32Pair>::arrow_mut_2(&raw mut map_range)).first)))
                };
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::deoptimize_if_not_deoptimize_reason::<
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    map_check,
                    frame_state,
                    DeoptimizeReason::WrongInstanceType,
                    feedback,
                );
                return;
            }
            AssemblerOpInterfaceTurbolevEarlyLoweringReducer::deoptimize_if_not_deoptimize_reason::<
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                Self::check_instance_type_is_in_range(this, map, first_instance_type, last_instance_type),
                frame_state,
                DeoptimizeReason::WrongInstanceType,
                feedback,
            );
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
            AssemblerOpInterfaceTurbolevEarlyLoweringReducer::deoptimize_if_deoptimize_reason::<(), ()>(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::is_smi(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    object,
                ),
                frame_state,
                DeoptimizeReason::Smi,
                feedback,
            );
        }
        rt::object!(
            Label<LabelBase<false, InternalizedString>>,
            done = Label::<LabelBase<false, InternalizedString>>::construct::<
                Self,
                AssemblerTurbolevEarlyLoweringReducer,
            >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        let map = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::load_map_field_turbolev_early_lowering_reducer(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            object,
            SharedFlag::new(false),
        );
        let instance_type = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::load_instance_type_field(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            map,
        );
        // Go to the slow path if this is a non-string, or a non-internalised
        // string.
        {
            let mut state = rt::room!(ControlFlowHelperIfStateTurbolevEarlyLoweringReducer);
            if AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceTurbolevEarlyLoweringReducer::word32_bitwise_and_turbolev_early_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(instance_type), ConstOrV::<Word32, u32>::new(IS_NOT_STRING_MASK | IS_NOT_INTERNALIZED_MASK)), BranchHint::False), &raw mut state) {
                // Deopt if this isn't a string.
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::deoptimize_if_deoptimize_reason::<(), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceTurbolevEarlyLoweringReducer::word32_bitwise_and_turbolev_early_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(instance_type), ConstOrV::new(IS_NOT_STRING_MASK)), frame_state, DeoptimizeReason::WrongMap, feedback);
                // Deopt if this isn't a thin string.
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::deoptimize_if_not_deoptimize_reason::<(), (), (), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceTurbolevEarlyLoweringReducer::word32_bitwise_and_turbolev_early_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(instance_type), ConstOrV::new(THIN_STRING_TAG_BIT)), frame_state, DeoptimizeReason::WrongMap, feedback);
                // Load internalized string from thin string.
                let intern_string = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::load_field::<InternalizedString, (), (), (), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), object, &AccessBuilder::for_thin_string_actual());
                goto_3!(this, done, intern_string, *const TupleV<V<InternalizedString>>, TupleV<V<InternalizedString>>);
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
            }
            if AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_bind_else(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                &raw mut state,
            ) {
                goto_3!(
                    this,
                    done,
                    V::<InternalizedString>::cast(object),
                    *const TupleV<V<InternalizedString>>,
                    TupleV<V<InternalizedString>>
                );
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_finish_if_block(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    &raw mut state,
                );
            }
            AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_end_if(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                &raw mut state,
            );
        }
        let result = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_bind::<
            _,
            TupleBoolV<V<InternalizedString>>,
            List1RequiredOptimizationReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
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
            let mut state = rt::room!(ControlFlowHelperIfStateTurbolevEarlyLoweringReducer);
            if AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_bind_if_not(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceTurbolevEarlyLoweringReducer::tagged_equal_required_optimization_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<MaybeObject>::from_v(object), V::<MaybeObject>::from_v(AssemblerOpInterfaceTurbolevEarlyLoweringReducer::heap_constant_turbolev_early_lowering_reducer_internalized_string(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), InternalizedStringRef::object(&raw const value)))), BranchHint::True), &raw mut state) {
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::deoptimize_if_not_deoptimize_reason::<(), (), (), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceTurbolevEarlyLoweringReducer::object_is_string(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), object), frame_state, DeoptimizeReason::NotAString, feedback);
                let is_same_string_bool = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::string_equal::<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>, BlockOriginTrackingReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::cast(object), AssemblerOpInterfaceTurbolevEarlyLoweringReducer::heap_constant::<_, ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>, AssemblerTurbolevEarlyLoweringReducer, ConstantOp, BlockOriginTrackingReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), Handle::<String>::from_handle(InternalizedStringRef::object(&raw const value))), StringComparisonOpKind::Equal);
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::deoptimize_if_deoptimize_reason::<(), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceTurbolevEarlyLoweringReducer::root_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_v(is_same_string_bool), RootIndex::FalseValue, (*this).isolate), frame_state, DeoptimizeReason::WrongValue, feedback);
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
            }
            AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_end_if(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                &raw mut state,
            );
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
            Label<LabelBase<false, Object>>,
            done = Label::<LabelBase<false, Object>>::construct::<Self, AssemblerTurbolevEarlyLoweringReducer>(
                this,
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        goto_if!(
            this,
            ConditionWithHint::new(
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::root_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    construct_result,
                    RootIndex::UndefinedValue,
                    (*this).isolate
                ),
                BranchHint::None
            ),
            done,
            implicit_receiver,
            *const TupleV<V<Object>>,
            TupleV<V<Object>>
        );
        // If the result is a smi, it is *not* an object in the ECMA sense.
        goto_if!(
            this,
            ConditionWithHint::new(
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::is_smi(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    construct_result
                ),
                BranchHint::None
            ),
            done,
            implicit_receiver,
            *const TupleV<V<Object>>,
            TupleV<V<Object>>
        );
        // Check if the type of the result is not an object in the ECMA sense.
        goto_if!(
            this,
            ConditionWithHint::new(Self::js_any_is_not_primitive(this, V::cast(construct_result)), BranchHint::None),
            done,
            construct_result,
            *const TupleV<V<Object>>,
            TupleV<V<Object>>
        );
        // Throw away the result of the constructor invocation and use the
        // implicit receiver as the result.
        goto_3!(this, done, implicit_receiver, *const TupleV<V<Object>>, TupleV<V<Object>>);
        let result = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_bind::<
            _,
            TupleBoolV<V<Object>>,
            List1RequiredOptimizationReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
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
        lazy_deopt_on_throw: LazyDeoptOnThrow,
    ) {
        // The result of a derived construct should be an object (in the ECMA
        // sense).
        rt::object!(
            Label<LabelBase_2<false>>,
            do_throw = Label::<LabelBase_2<false>>::construct::<Self, AssemblerTurbolevEarlyLoweringReducer>(
                this,
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            Label<LabelBase_2<false>>,
            end = Label::<LabelBase_2<false>>::construct::<Self, AssemblerTurbolevEarlyLoweringReducer>(
                this,
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        // If the result is a smi, it is *not* an object in the ECMA sense.
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_goto_if::<
            _,
            tuple_0,
            tuple_0,
            tuple_0,
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConditionWithHint::new(
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::is_smi(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    construct_result,
                ),
                BranchHint::False,
            ),
            do_throw,
            rt::zeroed!(tuple_0),
        );
        // Check if the type of the result is not an object in the ECMA sense.
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_goto_if::<
            _,
            tuple_0,
            tuple_0,
            tuple_0,
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConditionWithHint::new(Self::js_any_is_not_primitive(this, V::cast(construct_result)), BranchHint::True),
            end,
            rt::zeroed!(tuple_0),
        );
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_goto::<
            _,
            tuple_0,
            tuple_0,
            tuple_0,
            (),
            (),
            (),
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), do_throw, rt::zeroed!(tuple_0));
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_bind::<_, TupleBool, ()>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            do_throw,
            SourceLocation::current_if_debug(),
        )
        .parts();
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::call_runtime_lazy_frame_state::<
            ThrowConstructorReturnedNonObject,
            Any,
            { ThrowConstructorReturnedNonObject::FUNCTION as i32 },
            { ThrowConstructorReturnedNonObject::CAN_TRIGGER_LAZY_DEOPT },
            (),
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            OptionalV::from_v(frame_state),
            V::from_v(native_context),
            &NoArguments { _empty: 0 },
            lazy_deopt_on_throw,
        );
        // ThrowConstructorReturnedNonObject should not return.
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::unreachable::<
            ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
            AssemblerTurbolevEarlyLoweringReducer,
            UnreachableOp,
            AssemblerTurbolevEarlyLoweringReducer,
            GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            BlockOriginTrackingReducer,
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)));
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_bind::<_, TupleBool, ()>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            end,
            SourceLocation::current_if_debug(),
        )
        .parts();
    }

    #[inline]
    pub unsafe fn update_js_array_length(
        this: *mut Self,
        length_raw: V<Word32>,
        object: V<JSArray>,
        index: V<Word32>,
    ) -> V<Smi> {
        rt::object!(
            Label<LabelBase<false, Smi>>,
            done = Label::<LabelBase<false, Smi>>::construct::<Self, AssemblerTurbolevEarlyLoweringReducer>(
                this,
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        {
            let mut state = rt::room!(ControlFlowHelperIfStateTurbolevEarlyLoweringReducer);
            if AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_bind_if(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConditionWithHint::new(
                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer::uint32_less_than_simplified_optimization_reducer(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(index),
                        ConstOrV::<Word32, u32>::from_v(length_raw),
                    ),
                    BranchHint::None,
                ),
                &raw mut state,
            ) {
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_goto::<
                    _,
                    *const TupleConstOrV<ConstOrV<Smi, TaggedSmi>>,
                    TupleV<V<Smi>>,
                    TupleConstOrV<ConstOrV<Smi, TaggedSmi>>,
                    (),
                    List1RequiredOptimizationReducer,
                    List1RequiredOptimizationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    done,
                    &TupleConstOrV::<ConstOrV<Smi, TaggedSmi>>::new(
                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::tag_smi_machine_optimization_reducer(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(length_raw),
                        ),
                    ),
                );
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_finish_if_block(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    &raw mut state,
                );
            }
            if AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_bind_else(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                &raw mut state,
            ) {
                let new_length_raw = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::word32_add(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(index),
                    ConstOrV::new(1),
                ); // This cannot overflow.
                let new_length_tagged =
                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer::tag_smi_machine_optimization_reducer(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(new_length_raw),
                    );
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::store_i32::<
                    VariableReducer<
                        RequiredOptimizationReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                            >,
                        >,
                    >,
                    ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                    AssemblerTurbolevEarlyLoweringReducer,
                    GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
                    BlockOriginTrackingReducer,
                    ReducerBase<
                        GraphEmitter<
                            StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>,
                        >,
                    >,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    object.base,
                    new_length_tagged.base,
                    LoadOpKind::tagged_base(),
                    MemoryRepresentation::tagged_signed(),
                    WriteBarrierKind::NoWriteBarrier,
                    offset_of!(JSArray, length) as i32,
                    false,
                    TRUSTED_POINTER_NULL_TAG,
                );
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_goto::<
                    _,
                    *const TupleConstOrV<ConstOrV<Smi, TaggedSmi>>,
                    TupleV<V<Smi>>,
                    TupleConstOrV<ConstOrV<Smi, TaggedSmi>>,
                    (),
                    List1RequiredOptimizationReducer,
                    List1RequiredOptimizationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    done,
                    &TupleConstOrV::<ConstOrV<Smi, TaggedSmi>>::new(new_length_tagged),
                );
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_finish_if_block(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    &raw mut state,
                );
            }
            AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_end_if(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                &raw mut state,
            );
        }
        let length_tagged =
            AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_bind::<
                _,
                TupleBoolV<V<Smi>>,
                List1RequiredOptimizationReducer,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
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
            Label<LabelBase<false, Map>>,
            end = Label::<LabelBase<false, Map>>::construct::<Self, AssemblerTurbolevEarlyLoweringReducer>(
                this,
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        Self::transition_elements_kind(this, object, map, transition_sources, transition_target, end);
        goto_3!(this, end, map, *const TupleV<V<Map>>, TupleV<V<Map>>);
        let result = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_bind::<
            _,
            TupleBoolV<V<Map>>,
            List1RequiredOptimizationReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), end, SourceLocation::current_if_debug()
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
        end: *mut Label<LabelBase<false, Map>>,
    ) {
        // Turboshaft's TransitionElementsKind operation loads the map everytime, so
        // we don't call it to have a single map load (in practice,
        // LateLoadElimination should probably eliminate the subsequent map loads,
        // but let's not risk it).
        let target_map =
            AssemblerOpInterfaceTurbolevEarlyLoweringReducer::heap_constant_turbolev_early_lowering_reducer_map(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                MapRef::object(&raw const transition_target),
            );
        for transition_source in rt::values(ZoneVector::begin(transition_sources), ZoneVector::end(transition_sources))
        {
            let is_simple = is_simple_map_change_transition(
                MapRef::elements_kind(&raw const transition_source),
                MapRef::elements_kind(&raw const transition_target),
            );
            {
                let mut state = rt::room!(ControlFlowHelperIfStateTurbolevEarlyLoweringReducer);
                if AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceTurbolevEarlyLoweringReducer::tagged_equal_required_optimization_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<MaybeObject>::from_v(map), V::<MaybeObject>::from_v(AssemblerOpInterfaceTurbolevEarlyLoweringReducer::heap_constant_turbolev_early_lowering_reducer_map(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), MapRef::object(&raw const transition_source)))), BranchHint::None), &raw mut state) {
                    if is_simple {
                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::store_field(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), object, &AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false)), V::from_v(target_map));
                    } else {
                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::call_runtime::<RuntimeTransitionElementsKind, _, Object, { RuntimeTransitionElementsKind::FUNCTION as i32 }, { RuntimeTransitionElementsKind::CAN_TRIGGER_LAZY_DEOPT }, RuntimeDescriptor<RuntimeTransitionElementsKind>>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceTurbolevEarlyLoweringReducer::no_context_constant(rt::base_after::<AssemblerData, _, _>(Self::asm(this))), &TransitionElementsKindArguments { object: V::cast(object), target_map });
                    }
                    goto_3!(this, end, target_map, *const TupleV<V<Map>>, TupleV<V<Map>>);
                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                }
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_end_if(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    &raw mut state,
                );
            }
        }
    }

    #[inline]
    pub unsafe fn js_any_is_not_primitive(this: *mut Self, heap_object: V<HeapObject>) -> V<Word32> {
        let map = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::load_map_field_turbolev_early_lowering_reducer(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            V::from_v(heap_object),
            SharedFlag::new(false),
        );
        // All primitive object's maps are allocated at the start of the read only
        // heap. Thus JS_RECEIVER's must have maps with larger (compressed)
        // addresses.
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::uint32_less_than_or_equal_turbolev_early_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::new(crate::static_roots::NonJsReceiverMapLimit), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceTurbolevEarlyLoweringReducer::truncate_word_ptr_to_word32_turbolev_early_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceTurbolevEarlyLoweringReducer::bitcast_tagged_to_word_ptr_3::<VariableReducer<RequiredOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>>>, ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>, AssemblerTurbolevEarlyLoweringReducer, GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>, BlockOriginTrackingReducer, ReducerBase<GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>>>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_v(map))))))
    }

    #[inline]
    pub unsafe fn has_in_prototype_chain(
        this: *mut Self,
        object: V<Object>,
        target_proto: V<Object>,
        frame_state: V<LazyFrameState>,
        native_context: V<NativeContext>,
        lazy_deopt_on_throw: LazyDeoptOnThrow,
    ) -> V<Boolean> {
        rt::object!(
            Label<LabelBase<false, Boolean>>,
            done = Label::<LabelBase<false, Boolean>>::construct::<Self, AssemblerTurbolevEarlyLoweringReducer>(
                this,
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        let true_bool = V::<Boolean>::from_v(AssemblerOpInterfaceTurbolevEarlyLoweringReducer::heap_constant::<
            _,
            ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
            AssemblerTurbolevEarlyLoweringReducer,
            ConstantOp,
            BlockOriginTrackingReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            FactoryBase::<LocalFactory>::true_value((*this).factory as *mut FactoryBase<LocalFactory>),
        ));
        let false_bool = V::<Boolean>::from_v(AssemblerOpInterfaceTurbolevEarlyLoweringReducer::heap_constant::<
            _,
            ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
            AssemblerTurbolevEarlyLoweringReducer,
            ConstantOp,
            BlockOriginTrackingReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            FactoryBase::<LocalFactory>::false_value((*this).factory as *mut FactoryBase<LocalFactory>),
        ));
        goto_if!(
            this,
            ConditionWithHint::new(
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::is_smi(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    object
                ),
                BranchHint::None
            ),
            done,
            false_bool,
            *const TupleV<V<Boolean>>,
            TupleV<V<Boolean>>
        );
        rt::object!(
            LoopLabelMap,
            loop_ = LoopLabelMap::construct::<Self, AssemblerTurbolevEarlyLoweringReducer>(
                this,
                SourceLocation::current_if_debug()
            )
        );
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_goto_loop_label_ref::<
            _,
            _,
            _,
            *const TupleV<V<Map>>,
            TupleV<V<Map>>,
            TupleV<V<Map>>,
            (),
            (),
            List1RequiredOptimizationReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            loop_,
            &TupleV::from_value(
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::load_map_field_turbolev_early_lowering_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    object,
                    SharedFlag::new(false),
                ),
            ),
        );
        let (run_loop_284, map) =
            AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_bind_loop::<
                LabelBase<true, Map>,
                LabelBaseBlockData<true, Map>,
                optional_2<TupleV<V<Map>>, OptionalMoveBaseMapV>,
                TupleBoolV<V<Map>>,
                List1RequiredOptimizationReducer,
                (),
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)), loop_, SourceLocation::current_if_debug()
            )
            .parts();
        if run_loop_284 {
            {
                rt::object!(
                    Label<LabelBase_2<false>>,
                    object_is_direct = Label::<LabelBase_2<false>>::construct::<
                        Self,
                        AssemblerTurbolevEarlyLoweringReducer,
                    >(
                        this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                    )
                );
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateTurbolevEarlyLoweringReducer);
                    if AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_bind_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConditionWithHint::new(
                            Self::check_instance_type_is_in_range(
                                this,
                                map,
                                instance_types::FIRST_TYPE,
                                instance_types::LAST_SPECIAL_RECEIVER_TYPE,
                            ),
                            BranchHint::False,
                        ),
                        &raw mut state,
                    ) {
                        {
                            rt::object!(
                                Label<LabelBase_2<false>>,
                                call_runtime = Label::<LabelBase_2<false>>::construct::<
                                    Self,
                                    AssemblerTurbolevEarlyLoweringReducer,
                                >(
                                    this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                                )
                            );
                            let instance_type =
                                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::load_instance_type_field(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    map,
                                );
                            AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_goto_if::<_, tuple_0, tuple_0, tuple_0, (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceTurbolevEarlyLoweringReducer::word32_equal_machine_optimization_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(instance_type), ConstOrV::new(instance_types::JS_PROXY_TYPE as u32)), BranchHint::None), call_runtime, rt::zeroed!(tuple_0));
                            let bitfield = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::load_field::<
                                Word32,
                                (),
                                (),
                                (),
                                (),
                                (),
                                (),
                                (),
                                (),
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                V::from_v(map),
                                &AccessBuilder::for_map_bit_field(),
                            );
                            let mask = BitField::<bool, 2, 1, u8>::MASK_BOOL as i32
                                | BitField::<bool, 3, 1, u8>::MASK_BOOL as i32;
                            AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_goto_if_not::<_, tuple_0, tuple_0, tuple_0, (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceTurbolevEarlyLoweringReducer::word32_bitwise_and_turbolev_early_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(bitfield), ConstOrV::new(mask as u32)), BranchHint::None), object_is_direct, rt::zeroed!(tuple_0));
                            AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_goto::<
                                _,
                                tuple_0,
                                tuple_0,
                                tuple_0,
                                (),
                                (),
                                (),
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                call_runtime,
                                rt::zeroed!(tuple_0),
                            );
                            AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_bind::<
                                _,
                                TupleBool,
                                (),
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                call_runtime,
                                SourceLocation::current_if_debug(),
                            )
                            .parts();
                            goto_3!(this, done, AssemblerOpInterfaceTurbolevEarlyLoweringReducer::call_runtime_lazy_frame_state_has_in_prototype_chain(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), OptionalV::from_v(frame_state), V::<Context>::from_v(native_context), &HasInPrototypeChainArguments { object, prototype: target_proto }, lazy_deopt_on_throw), *const TupleV<V<Boolean>>, TupleV<V<Boolean>>);
                        }
                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_finish_if_block(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            &raw mut state,
                        );
                    }
                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_end_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    );
                }
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_goto::<
                    _,
                    tuple_0,
                    tuple_0,
                    tuple_0,
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)), object_is_direct, rt::zeroed!(tuple_0)
                );
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_bind::<_, TupleBool, ()>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    object_is_direct,
                    SourceLocation::current_if_debug(),
                )
                .parts();
                let proto = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::load_field::<
                    HeapObject,
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::from_v(map),
                    &AccessBuilder::for_map_prototype(),
                );
                goto_if!(
                    this,
                    ConditionWithHint::new(
                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::root_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            V::from_v(proto),
                            RootIndex::NullValue,
                            (*this).isolate
                        ),
                        BranchHint::None
                    ),
                    done,
                    false_bool,
                    *const TupleV<V<Boolean>>,
                    TupleV<V<Boolean>>
                );
                goto_if!(
                    this,
                    ConditionWithHint::new(
                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::tagged_equal_required_optimization_reducer(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            V::from_v(proto),
                            V::from_v(target_proto)
                        ),
                        BranchHint::None
                    ),
                    done,
                    true_bool,
                    *const TupleV<V<Boolean>>,
                    TupleV<V<Boolean>>
                );
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_goto_loop_label_ref::<_, _, _, *const TupleV<V<Map>>, TupleV<V<Map>>, TupleV<V<Map>>, (), (), List1RequiredOptimizationReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), loop_, &TupleV::from_value(AssemblerOpInterfaceTurbolevEarlyLoweringReducer::load_map_field_turbolev_early_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<Object>::from_v(proto), SharedFlag::new(false))));
            }
            AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_end_loop::<_, _, _, ()>(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                loop_,
            );
        }
        let result = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_bind::<
            _,
            TupleBoolV<V<Boolean>>,
            List1RequiredOptimizationReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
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
        rt::object!(ScopedVar<Map, AssemblerTurbolevEarlyLoweringReducer>, result = ScopedVar::<Map, AssemblerTurbolevEarlyLoweringReducer>::construct::<Self, V<Map>, RequiredOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>>, List1RequiredOptimizationReducer>(this, map));
        let bitfield3 =
            AssemblerOpInterfaceTurbolevEarlyLoweringReducer::load_field::<Word32, (), (), (), (), (), (), (), ()>(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                V::from_v(map),
                &AccessBuilder::for_map_bit_field3(),
            );
        {
            let mut state = rt::room!(ControlFlowHelperIfStateTurbolevEarlyLoweringReducer);
            if AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceTurbolevEarlyLoweringReducer::word32_bitwise_and_turbolev_early_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(bitfield3), ConstOrV::<Word32, u32>::new(<BitField<bool, 24, 1>>::MASK_BOOL)), BranchHint::False), &raw mut state) {
                let object_or_smi = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::call_runtime::<TryMigrateInstance, _, Object, { TryMigrateInstance::FUNCTION as i32 }, { TryMigrateInstance::CAN_TRIGGER_LAZY_DEOPT }, RuntimeDescriptor<TryMigrateInstance>>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceTurbolevEarlyLoweringReducer::no_context_constant(rt::base_after::<AssemblerData, _, _>(Self::asm(this))), &TryMigrateInstanceArguments { heap_object: object });
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::deoptimize_if_deoptimize_reason::<(), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceTurbolevEarlyLoweringReducer::object_is_smi(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), object_or_smi), frame_state, DeoptimizeReason::InstanceMigrationFailed, feedback);
                // Reload the map since TryMigrateInstance might have changed it.
                Var::assign::<_, RequiredOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>>, List1RequiredOptimizationReducer, (), (), (), (), ()>(result as *mut Var<Map, AssemblerTurbolevEarlyLoweringReducer>, AssemblerOpInterfaceTurbolevEarlyLoweringReducer::load_map_field_turbolev_early_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_v(V::<HeapObject>::cast(object_or_smi)), SharedFlag::new(false)));
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
            }
            AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_end_if(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                &raw mut state,
            );
        }
        Var::to_v::<
            RequiredOptimizationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
            >,
        >(result as *const Var<Map, AssemblerTurbolevEarlyLoweringReducer>)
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
        let mut new_property_array = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::allocate::<
            PropertyArray,
            ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
            AssemblerTurbolevEarlyLoweringReducer,
            GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            BlockOriginTrackingReducer,
            ReducerBase<
                GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            >,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceTurbolevEarlyLoweringReducer::int_ptr_constant(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                PropertyArray::size_for(new_length) as isize,
            )),
            AllocationType::Young,
            AllocationAlignment::TaggedAligned,
        );
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::initialize_field_field_access(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            &raw mut new_property_array,
            &AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false)),
            V::from_v(
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::heap_constant_turbolev_early_lowering_reducer_map(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    FactoryBase::property_array_map::<LocalIsolate>((*this).factory as *mut FactoryBase<LocalFactory>),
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
            // DCHECK(!details.is_in_object());
            // DCHECK_EQ(i, PropertyArray::offset_in_words_to_index(details.field_offset()));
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
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::load_field::<Object, (), (), (), (), (), (), (), ()>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::from_v(old_property_array),
                    &AccessBuilder::for_property_array_slot(i, repr, true),
                );
            AssemblerOpInterfaceTurbolevEarlyLoweringReducer::initialize_field_field_access(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                &raw mut new_property_array,
                &AccessBuilder::for_property_array_slot(i, repr, true),
                V::from_v(old_value),
            );
            i += 1;
            InternalIndex::inc(&raw mut descriptor);
        }
        // Initialize new properties to undefined.
        let undefined = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::heap_constant::<
            _,
            ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
            AssemblerTurbolevEarlyLoweringReducer,
            ConstantOp,
            BlockOriginTrackingReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            FactoryBase::<LocalFactory>::undefined_value((*this).factory as *mut FactoryBase<LocalFactory>),
        );
        for i in 0..JSObject::FIELDS_ADDED {
            AssemblerOpInterfaceTurbolevEarlyLoweringReducer::initialize_field_field_access(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                &raw mut new_property_array,
                &AccessBuilder::for_property_array_slot(old_length.wrapping_add(i), Representation::tagged(), true),
                V::from_v(undefined),
            );
        }
        // Read the hash.
        rt::scoped!(ScopedVar<Word32, AssemblerTurbolevEarlyLoweringReducer>, hash = ScopedVar::<Word32, AssemblerTurbolevEarlyLoweringReducer>::new::<_, RequiredOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>>>(this));
        if old_length == 0 {
            // The object might still have a hash, stored in properties_or_hash. If
            // properties_or_hash is a SMI, then it's the hash. It can also be an
            // empty PropertyArray.
            let hash_obj =
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::load_field::<Object, (), (), (), (), (), (), (), ()>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::from_v(object),
                    &AccessBuilder::for_js_object_properties_or_hash(),
                );
            {
                let mut state = rt::room!(ControlFlowHelperIfStateTurbolevEarlyLoweringReducer);
                if AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_bind_if(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConditionWithHint::new(
                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::is_smi(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            hash_obj,
                        ),
                        BranchHint::None,
                    ),
                    &raw mut state,
                ) {
                    Var::assign::<
                        _,
                        RequiredOptimizationReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                            >,
                        >,
                        List1RequiredOptimizationReducer,
                        (),
                        (),
                        (),
                        (),
                        (),
                    >(
                        &raw mut hash.base,
                        ConstOrV::<Word32, u32>::from_v(
                            AssemblerOpInterfaceTurbolevEarlyLoweringReducer::word32_shift_left(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Word32, u32>::from_v(
                                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer::untag_smi_2::<
                                        VariableReducer<
                                            RequiredOptimizationReducer<
                                                EmitProjectionReducer<
                                                    ValueNumberingReducer<
                                                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer,
                                                    >,
                                                >,
                                            >,
                                        >,
                                        ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                                        AssemblerTurbolevEarlyLoweringReducer,
                                        GraphEmitter<
                                            StackBottom<
                                                AssemblerTurbolevEarlyLoweringReducer,
                                                List1RequiredOptimizationReducer,
                                            >,
                                        >,
                                        BlockOriginTrackingReducer,
                                        ReducerBase<
                                            GraphEmitter<
                                                StackBottom<
                                                    AssemblerTurbolevEarlyLoweringReducer,
                                                    List1RequiredOptimizationReducer,
                                                >,
                                            >,
                                        >,
                                    >(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::cast(hash_obj)
                                    ),
                                ),
                                ConstOrV::new(BIT_FIELD_SHIFT_10 as u32),
                            ),
                        ),
                    );
                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_finish_if_block(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    );
                }
                if AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_bind_else(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    &raw mut state,
                ) {
                    Var::assign::<
                        _,
                        RequiredOptimizationReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                            >,
                        >,
                        List1RequiredOptimizationReducer,
                        (),
                        (),
                        (),
                        (),
                        (),
                    >(
                        &raw mut hash.base,
                        ConstOrV::<Word32, u32>::from_v(
                            AssemblerOpInterfaceTurbolevEarlyLoweringReducer::word32_constant_i32(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                PropertyArray::NO_HASH_SENTINEL,
                            ),
                        ),
                    );
                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_finish_if_block(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    );
                }
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_end_if(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    &raw mut state,
                );
            }
        } else {
            let hash_smi =
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::load_field::<Smi, (), (), (), (), (), (), (), ()>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::from_v(old_property_array),
                    &AccessBuilder::for_property_array_length_and_hash(),
                );
            Var::assign::<_, RequiredOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>>, List1RequiredOptimizationReducer, (), (), (), (), ()>(&raw mut hash.base, ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceTurbolevEarlyLoweringReducer::word32_bitwise_and_turbolev_early_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceTurbolevEarlyLoweringReducer::untag_smi_2::<VariableReducer<RequiredOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>>>, ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>, AssemblerTurbolevEarlyLoweringReducer, GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>, BlockOriginTrackingReducer, ReducerBase<GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>>>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), hash_smi)), ConstOrV::new(<BitField<i32, 10, 20>>::MASK_I32))));
        }
        // Add the new length and write the length-and-hash field.
        let length_and_hash = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::word32_bitwise_or(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            Var::to_const_or_v::<
                _,
                RequiredOptimizationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                >,
            >(&raw const hash.base),
            ConstOrV::new(new_length as u32),
        );
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::initialize_field_field_access(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            &raw mut new_property_array,
            &AccessBuilder::for_property_array_length_and_hash(),
            V::from_v(AssemblerOpInterfaceTurbolevEarlyLoweringReducer::tag_smi_machine_optimization_reducer(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConstOrV::<Word32, u32>::from_v(length_and_hash),
            )),
        );
        let initialized_new_property_array = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::finish_initialization(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            &raw mut new_property_array,
        );
        // Replace the old property array in {object}.
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::store_field(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            object,
            &AccessBuilder::for_js_object_properties_or_hash(),
            V::from_v(initialized_new_property_array),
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
        let array = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::load_tagged_field::<FixedArray>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            V::from_v(generator),
            offset_of!(JSGeneratorObject, parameters_and_registers) as i32,
        );
        {
            let mut i: i32 = 0;
            while (i as usize) < SmallVector::size(parameters_and_registers) {
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::store_i32::<
                    VariableReducer<
                        RequiredOptimizationReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                            >,
                        >,
                    >,
                    ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                    AssemblerTurbolevEarlyLoweringReducer,
                    GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
                    BlockOriginTrackingReducer,
                    ReducerBase<
                        GraphEmitter<
                            StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>,
                        >,
                    >,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    array.base,
                    *SmallVector::index_mut(parameters_and_registers, i as usize),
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
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::store_i32::<
            VariableReducer<
                RequiredOptimizationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                >,
            >,
            ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
            AssemblerTurbolevEarlyLoweringReducer,
            GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            BlockOriginTrackingReducer,
            ReducerBase<
                GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            >,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            generator.base,
            AssemblerOpInterfaceTurbolevEarlyLoweringReducer::smi_constant_variable_reducer(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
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
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::store_i32::<
            VariableReducer<
                RequiredOptimizationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                >,
            >,
            ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
            AssemblerTurbolevEarlyLoweringReducer,
            GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            BlockOriginTrackingReducer,
            ReducerBase<
                GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            >,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            generator.base,
            AssemblerOpInterfaceTurbolevEarlyLoweringReducer::smi_constant_variable_reducer(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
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
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::store_i32::<
            VariableReducer<
                RequiredOptimizationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                >,
            >,
            ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
            AssemblerTurbolevEarlyLoweringReducer,
            GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            BlockOriginTrackingReducer,
            ReducerBase<
                GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            >,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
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
        lazy_deopt_on_throw: LazyDeoptOnThrow,
    ) -> V<Boolean> {
        rt::object!(
            Label<LabelBase<false, Boolean>>,
            done = Label::<LabelBase<false, Boolean>>::construct::<Self, AssemblerTurbolevEarlyLoweringReducer>(
                this,
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        let true_bool = V::<Boolean>::from_v(AssemblerOpInterfaceTurbolevEarlyLoweringReducer::heap_constant::<
            _,
            ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
            AssemblerTurbolevEarlyLoweringReducer,
            ConstantOp,
            BlockOriginTrackingReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            FactoryBase::<LocalFactory>::true_value((*this).factory as *mut FactoryBase<LocalFactory>),
        ));
        let false_bool = V::<Boolean>::from_v(AssemblerOpInterfaceTurbolevEarlyLoweringReducer::heap_constant::<
            _,
            ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
            AssemblerTurbolevEarlyLoweringReducer,
            ConstantOp,
            BlockOriginTrackingReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            FactoryBase::<LocalFactory>::false_value((*this).factory as *mut FactoryBase<LocalFactory>),
        ));
        goto_if!(
            this,
            ConditionWithHint::new(
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::object_is_smi(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    value
                ),
                BranchHint::None
            ),
            done,
            false_bool,
            *const TupleV<V<Boolean>>,
            TupleV<V<Boolean>>
        );
        let map = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::load_map_field_turbolev_early_lowering_reducer(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            value,
            SharedFlag::new(false),
        );
        let instance_type = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::load_instance_type_field(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            map,
        );
        // Check if {value} is a JSArray
        goto_if!(
            this,
            ConditionWithHint::new(
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::word32_equal_machine_optimization_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(instance_type),
                    ConstOrV::new(instance_types::JS_ARRAY_TYPE as u32)
                ),
                BranchHint::None
            ),
            done,
            true_bool,
            *const TupleV<V<Boolean>>,
            TupleV<V<Boolean>>
        );
        // Check if {value} is not a JSProxy
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_goto_if_not::<
            _,
            *const TupleV<V<Boolean>>,
            TupleV<V<Boolean>>,
            TupleV<V<Boolean>>,
            (),
            (),
            List1RequiredOptimizationReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConditionWithHint::new(
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::word32_equal_machine_optimization_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(instance_type),
                    ConstOrV::new(instance_types::JS_PROXY_TYPE as u32),
                ),
                BranchHint::None,
            ),
            done,
            &TupleV::from_value(false_bool),
        );
        // {value} is a JSProxy, let the %ArrayIsArray runtime function dea with it.
        goto_3!(
            this,
            done,
            AssemblerOpInterfaceTurbolevEarlyLoweringReducer::call_runtime_lazy_frame_state_array_is_array(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                OptionalV::from_v(frame_state),
                V::<Context>::from_v(native_context),
                &ArrayIsArrayArguments { input: value },
                lazy_deopt_on_throw
            ),
            *const TupleV<V<Boolean>>,
            TupleV<V<Boolean>>
        );
        let result = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_bind::<
            _,
            TupleBoolV<V<Boolean>>,
            List1RequiredOptimizationReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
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
    ) -> V<Word32> {
        let instance_type = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::load_instance_type_field(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            map,
        );
        if first_instance_type == 0 {
            AssemblerOpInterfaceTurbolevEarlyLoweringReducer::uint32_less_than_or_equal_turbolev_early_lowering_reducer(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConstOrV::<Word32, u32>::from_v(instance_type),
                ConstOrV::new(last_instance_type as u32),
            )
        } else {
            AssemblerOpInterfaceTurbolevEarlyLoweringReducer::uint32_less_than_or_equal_turbolev_early_lowering_reducer(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceTurbolevEarlyLoweringReducer::word32_sub(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(instance_type),
                    ConstOrV::new(first_instance_type as u32),
                )),
                ConstOrV::new((last_instance_type as u32).wrapping_sub(first_instance_type as u32)),
            )
        }
    }
}

rt::forward!(TurbolevEarlyLoweringReducer as Asm<AssemblerTurbolevEarlyLoweringReducer>: asm(this: *mut Self) -> *mut AssemblerTurbolevEarlyLoweringReducer = Self::asm);
