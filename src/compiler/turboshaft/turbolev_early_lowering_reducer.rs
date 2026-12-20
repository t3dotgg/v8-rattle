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
    Asm_3, AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer, AssemblerTurbolevEarlyLoweringReducer,
    ConditionWithHint, ControlFlowHelperIfStateTurbolevEarlyLoweringReducer, EmitProjectionReducer, GraphEmitter,
    Label, LabelBase, LabelBaseBlockData, LabelBaseLikelyness, LabelBase_2, LoopLabelMap, ReducerBase, ScopedVar,
    StackBottom, Var,
};
use crate::src::compiler::turboshaft::call_descriptors_util::NoArguments;
use crate::src::compiler::turboshaft::index::{
    Any, ConstOrV, EagerFrameState, LazyFrameState, OpIndex, OptionalV, V, Word32, Word64,
};
use crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducerGraphEmitter;
use crate::src::compiler::turboshaft::operations::{LoadOpKind, StringComparisonOpKind};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::representations::MemoryRepresentation;
use crate::src::compiler::turboshaft::required_optimization_reducer::RequiredOptimizationReducer;
use crate::src::compiler::turboshaft::runtime_call_descriptors::{
    ArrayIsArray, ArrayIsArrayArguments, HasInPrototypeChainArguments, RuntimeHasInPrototypeChain,
    RuntimeTransitionElementsKind, ThrowConstructorReturnedNonObject, TransitionElementsKindArguments,
    TryMigrateInstance, TryMigrateInstanceArguments,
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
use crate::src::objects::oddball::{Boolean, False, True, Undefined};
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
        SimplifiedOptimizationReducer::<MachineOptimizationReducerGraphEmitter>::construct::<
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
        SimplifiedOptimizationReducer::<MachineOptimizationReducerGraphEmitter>::destroy(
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
        let map = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::load_map_field(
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
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer::root_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        V::<Object>::from_v::<Map>(map),
                        *optional::<RootIndex>::deref_mut(&raw mut root_index),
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
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::word32_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(instance_type),
                    ConstOrV::<Word32, u32>::new(first_instance_type as u32),
                ),
                frame_state,
                DeoptimizeReason::WrongInstanceType,
                feedback,
            );
        } else {
            let mut map_range = unique_map_range_of_instance_type_range(first_instance_type, last_instance_type);
            if map_range.to_bool_2() {
                let compressed_map = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::truncate_word_ptr_to_word32(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word64, usize>::from_v(
                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::bitcast_heap_object_to_word_ptr::<
                            VariableReducer<
                                RequiredOptimizationReducer<
                                    EmitProjectionReducer<
                                        ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                                    >,
                                >,
                            >,
                            BlockOriginTrackingReducer,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<HeapObject>::from_v::<Map>(map)
                        ),
                    ),
                );
                let map_check: V<Word32> =
                    if (*optional_2::<pair<u32, u32>, OptionalMoveBaseU32Pair>::arrow_mut_2(&raw mut map_range)).first
                        == 0
                    {
                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::uint32_less_than_or_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(compressed_map),
                            ConstOrV::<Word32, u32>::new(
                                (*optional_2::<pair<u32, u32>, OptionalMoveBaseU32Pair>::arrow_mut_2(
                                    &raw mut map_range,
                                ))
                                .second,
                            ),
                        )
                    } else {
                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::uint32_less_than_or_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(
                                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::word32_sub(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Word32, u32>::from_v(compressed_map),
                                    ConstOrV::<Word32, u32>::new(
                                        (*optional_2::<pair<u32, u32>, OptionalMoveBaseU32Pair>::arrow_mut_2(
                                            &raw mut map_range,
                                        ))
                                        .first,
                                    ),
                                ),
                            ),
                            ConstOrV::<Word32, u32>::new(
                                (*optional_2::<pair<u32, u32>, OptionalMoveBaseU32Pair>::arrow_mut_2(
                                    &raw mut map_range,
                                ))
                                .second
                                .wrapping_sub(
                                    (*optional_2::<pair<u32, u32>, OptionalMoveBaseU32Pair>::arrow_mut_2(
                                        &raw mut map_range,
                                    ))
                                    .first,
                                ),
                            ),
                        )
                    };
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::deoptimize_if_not_deoptimize_reason::<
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
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                Self::check_instance_type_is_in_range(this, map, first_instance_type, last_instance_type),
                frame_state,
                DeoptimizeReason::WrongInstanceType,
                feedback,
            );
        }
    }

    #[cfg(not(feature = "libv8.so"))]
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
        let map = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::load_map_field(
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
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_end_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    );
                } else if iteration == 0 && {
                    bound = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_bind_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConditionWithHint::new(
                            AssemblerOpInterfaceTurbolevEarlyLoweringReducer::word32_bitwise_and(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Word32, u32>::from_v(instance_type),
                                ConstOrV::<Word32, u32>::new(IS_NOT_STRING_MASK | IS_NOT_INTERNALIZED_MASK),
                            ),
                            BranchHint::False,
                        ),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    // Deopt if this isn't a string.
                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer::deoptimize_if_deoptimize_reason::<(), ()>(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::word32_bitwise_and(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(instance_type),
                            ConstOrV::<Word32, u32>::new(IS_NOT_STRING_MASK),
                        ),
                        frame_state,
                        DeoptimizeReason::WrongMap,
                        feedback,
                    );
                    // Deopt if this isn't a thin string.
                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer::deoptimize_if_not_deoptimize_reason::<
                        (),
                        (),
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::word32_bitwise_and(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(instance_type),
                            ConstOrV::<Word32, u32>::new(THIN_STRING_TAG_BIT),
                        ),
                        frame_state,
                        DeoptimizeReason::WrongMap,
                        feedback,
                    );
                    // Load internalized string from thin string.
                    let intern_string = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::load_field::<
                        InternalizedString,
                        (),
                        (),
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        object,
                        &AccessBuilder::for_thin_string_actual(),
                    );
                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_goto::<
                        LabelBase<false, InternalizedString>,
                        *const TupleV<V<InternalizedString>>,
                        TupleV<V<InternalizedString>>,
                        TupleV<V<InternalizedString>>,
                        (),
                        (),
                        (),
                        (),
                        List1RequiredOptimizationReducer,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        done,
                        &TupleV::<V<InternalizedString>>::from_u(intern_string),
                    );
                } else if iteration == 1 && {
                    bound = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_bind_else(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_goto::<
                        LabelBase<false, InternalizedString>,
                        *const TupleV<V<InternalizedString>>,
                        TupleV<V<InternalizedString>>,
                        TupleV<V<InternalizedString>>,
                        (),
                        (),
                        (),
                        (),
                        List1RequiredOptimizationReducer,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        done,
                        &TupleV::<V<InternalizedString>>::from_u(V::<InternalizedString>::cast::<Object>(object)),
                    );
                }
                if bound != 0 {
                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_finish_if_block(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    );
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        let result = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_bind::<
            LabelBase<false, InternalizedString>,
            TupleBoolV<V<InternalizedString>>,
            List1RequiredOptimizationReducer,
            (),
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
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_end_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    );
                } else if iteration == 0 && {
                    bound = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_bind_if_not(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConditionWithHint::new(
                            AssemblerOpInterfaceTurbolevEarlyLoweringReducer::tagged_equal(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                V::<MaybeObject>::from_v::<Object>(object),
                                V::<MaybeObject>::from_v::<InternalizedString>(
                                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer::heap_constant::<
                                        InternalizedString,
                                        ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                                        EmitProjectionReducer<
                                            ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                                        >,
                                        BlockOriginTrackingReducer,
                                        AssemblerTurbolevEarlyLoweringReducer,
                                    >(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        InternalizedStringRef::object(&raw const value),
                                    ),
                                ),
                            ),
                            BranchHint::True,
                        ),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer::deoptimize_if_not_deoptimize_reason::<
                        (),
                        (),
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::object_is_string(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            object,
                        ),
                        frame_state,
                        DeoptimizeReason::NotAString,
                        feedback,
                    );
                    let is_same_string_bool = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::string_equal::<
                        ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                        AssemblerTurbolevEarlyLoweringReducer,
                        GraphEmitter<
                            StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>,
                        >,
                        ReducerBase<
                            GraphEmitter<
                                StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>,
                            >,
                        >,
                        BlockOriginTrackingReducer,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        V::<String>::cast::<Object>(object),
                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::heap_constant::<
                            String,
                            ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                            >,
                            BlockOriginTrackingReducer,
                            AssemblerTurbolevEarlyLoweringReducer,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            Handle::<String>::from_handle::<InternalizedString>(InternalizedStringRef::object(
                                &raw const value,
                            )),
                        ),
                        StringComparisonOpKind::Equal,
                    );
                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer::deoptimize_if_deoptimize_reason::<(), ()>(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::root_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            V::<Object>::from_v::<Boolean>(is_same_string_bool),
                            RootIndex::FalseValue,
                            (*this).isolate,
                        ),
                        frame_state,
                        DeoptimizeReason::WrongValue,
                        feedback,
                    );
                }
                if bound != 0 {
                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_finish_if_block(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    );
                }
                bound = false as i32;
                iteration += 1;
            }
        }
    }

    #[cfg(not(feature = "libv8.so"))]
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
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_goto_if::<
            LabelBase<false, Object>,
            *const TupleV<V<Object>>,
            TupleV<V<Object>>,
            TupleV<V<Object>>,
            (),
            (),
            (),
            (),
            List1RequiredOptimizationReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConditionWithHint::new(
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::root_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    construct_result,
                    RootIndex::UndefinedValue,
                    (*this).isolate,
                ),
                BranchHint::None,
            ),
            done,
            &TupleV::<V<Object>>::from_u(implicit_receiver),
        );
        // If the result is a smi, it is *not* an object in the ECMA sense.
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_goto_if::<
            LabelBase<false, Object>,
            *const TupleV<V<Object>>,
            TupleV<V<Object>>,
            TupleV<V<Object>>,
            (),
            (),
            (),
            (),
            List1RequiredOptimizationReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConditionWithHint::new(
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::is_smi(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    construct_result,
                ),
                BranchHint::None,
            ),
            done,
            &TupleV::<V<Object>>::from_u(implicit_receiver),
        );
        // Check if the type of the result is not an object in the ECMA sense.
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_goto_if::<
            LabelBase<false, Object>,
            *const TupleV<V<Object>>,
            TupleV<V<Object>>,
            TupleV<V<Object>>,
            (),
            (),
            (),
            (),
            List1RequiredOptimizationReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConditionWithHint::new(
                Self::js_any_is_not_primitive(this, V::<HeapObject>::cast::<Object>(construct_result)),
                BranchHint::None,
            ),
            done,
            &TupleV::<V<Object>>::from_u(construct_result),
        );
        // Throw away the result of the constructor invocation and use the
        // implicit receiver as the result.
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_goto::<
            LabelBase<false, Object>,
            *const TupleV<V<Object>>,
            TupleV<V<Object>>,
            TupleV<V<Object>>,
            (),
            (),
            (),
            (),
            List1RequiredOptimizationReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            done,
            &TupleV::<V<Object>>::from_u(implicit_receiver),
        );
        let result = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_bind::<
            LabelBase<false, Object>,
            TupleBoolV<V<Object>>,
            List1RequiredOptimizationReducer,
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
        )
        .parts()
        .1;
        result
    }

    #[cfg(not(feature = "libv8.so"))]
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
                Self::js_any_is_not_primitive(this, V::<HeapObject>::cast::<Object>(construct_result)),
                BranchHint::True,
            ),
            end,
            rt::zeroed!(tuple_0),
        );
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_goto::<
            LabelBase_2<false>,
            tuple_0,
            tuple_0,
            tuple_0,
            (),
            (),
            (),
            (),
            (),
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), do_throw, rt::zeroed!(tuple_0));
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_bind::<
            LabelBase_2<false>,
            TupleBool,
            (),
            (),
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), do_throw, SourceLocation::current_if_debug())
        .parts();
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::call_runtime_lazy_frame_state_no_arguments::<
            Any,
            { ThrowConstructorReturnedNonObject::FUNCTION as i32 },
            ThrowConstructorReturnedNonObject,
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            OptionalV::<LazyFrameState>::from_v(frame_state),
            V::<Context>::from_v::<NativeContext>(native_context),
            &NoArguments { _empty: 0 },
            lazy_deopt_on_throw,
        );
        // ThrowConstructorReturnedNonObject should not return.
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::unreachable::<
            ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
            AssemblerTurbolevEarlyLoweringReducer,
            GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            BlockOriginTrackingReducer,
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)));
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_bind::<
            LabelBase_2<false>,
            TupleBool,
            (),
            (),
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), end, SourceLocation::current_if_debug())
        .parts();
    }

    #[cfg(not(feature = "libv8.so"))]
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
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_end_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    );
                } else if iteration == 0 && {
                    bound = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_bind_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConditionWithHint::new(
                            AssemblerOpInterfaceTurbolevEarlyLoweringReducer::uint32_less_than(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Word32, u32>::from_v(index),
                                ConstOrV::<Word32, u32>::from_v(length_raw),
                            ),
                            BranchHint::None,
                        ),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_goto::<
                        LabelBase<false, Smi>,
                        *const TupleConstOrV<ConstOrV<Smi, TaggedSmi>>,
                        TupleV<V<Smi>>,
                        TupleConstOrV<ConstOrV<Smi, TaggedSmi>>,
                        (),
                        (),
                        (),
                        (),
                        List1RequiredOptimizationReducer,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        done,
                        &TupleConstOrV::<ConstOrV<Smi, TaggedSmi>>::new(
                            AssemblerOpInterfaceTurbolevEarlyLoweringReducer::tag_smi::<(), (), (), (), (), ()>(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Word32, u32>::from_v(length_raw),
                            ),
                        ),
                    );
                } else if iteration == 1 && {
                    bound = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_bind_else(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    let new_length_raw = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::word32_add(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word32, u32>::from_v(index),
                        ConstOrV::<Word32, u32>::new(1),
                    ); // This cannot overflow.
                    let new_length_tagged =
                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::tag_smi::<(), (), (), (), (), ()>(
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
                        GraphEmitter<
                            StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>,
                        >,
                        ReducerBase<
                            GraphEmitter<
                                StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>,
                            >,
                        >,
                        BlockOriginTrackingReducer,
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
                        LabelBase<false, Smi>,
                        *const TupleConstOrV<ConstOrV<Smi, TaggedSmi>>,
                        TupleV<V<Smi>>,
                        TupleConstOrV<ConstOrV<Smi, TaggedSmi>>,
                        (),
                        (),
                        (),
                        (),
                        List1RequiredOptimizationReducer,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        done,
                        &TupleConstOrV::<ConstOrV<Smi, TaggedSmi>>::new(new_length_tagged),
                    );
                }
                if bound != 0 {
                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_finish_if_block(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    );
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        let length_tagged =
            AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_bind::<
                LabelBase<false, Smi>,
                TupleBoolV<V<Smi>>,
                List1RequiredOptimizationReducer,
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
            )
            .parts()
            .1;
        length_tagged
    }

    #[cfg(not(feature = "libv8.so"))]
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
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_goto::<
            LabelBase<false, Map>,
            *const TupleV<V<Map>>,
            TupleV<V<Map>>,
            TupleV<V<Map>>,
            (),
            (),
            (),
            (),
            List1RequiredOptimizationReducer,
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), end, &TupleV::<V<Map>>::from_u(map));
        let result = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_bind::<
            LabelBase<false, Map>,
            TupleBoolV<V<Map>>,
            List1RequiredOptimizationReducer,
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), end, SourceLocation::current_if_debug()
        )
        .parts()
        .1;
        result
    }

    #[cfg(not(feature = "libv8.so"))]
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
        let target_map = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::heap_constant::<
            Map,
            ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
            BlockOriginTrackingReducer,
            AssemblerTurbolevEarlyLoweringReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            MapRef::object(&raw const transition_target),
        );
        for transition_source in
            rt::values(ZoneVector::<MapRef>::begin(transition_sources), ZoneVector::<MapRef>::end(transition_sources))
        {
            let is_simple = is_simple_map_change_transition(
                MapRef::elements_kind(&raw const transition_source),
                MapRef::elements_kind(&raw const transition_target),
            );
            {
                let mut state = rt::room!(ControlFlowHelperIfStateTurbolevEarlyLoweringReducer);
                let mut iteration: i32 = 0;
                let mut bound = false as i32;
                while iteration < 3 {
                    if iteration == 2 {
                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_end_if(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            &raw mut state,
                        );
                    } else if iteration == 0 && {
                        bound = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_bind_if(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConditionWithHint::new(
                                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::tagged_equal(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    V::<MaybeObject>::from_v::<Map>(map),
                                    V::<MaybeObject>::from_v::<Map>(
                                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::heap_constant::<
                                            Map,
                                            ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                                            EmitProjectionReducer<
                                                ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                                            >,
                                            BlockOriginTrackingReducer,
                                            AssemblerTurbolevEarlyLoweringReducer,
                                        >(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            MapRef::object(&raw const transition_source),
                                        ),
                                    ),
                                ),
                                BranchHint::None,
                            ),
                            &raw mut state,
                        ) as i32;
                        bound
                    } != 0
                    {
                        if is_simple {
                            AssemblerOpInterfaceTurbolevEarlyLoweringReducer::store_field::<Object>(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                object,
                                &AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false)),
                                V::<Any>::from_v::<Map>(target_map),
                            );
                        } else {
                            AssemblerOpInterfaceTurbolevEarlyLoweringReducer::call_runtime::<
                                TransitionElementsKindArguments,
                                Object,
                                { RuntimeTransitionElementsKind::FUNCTION as i32 },
                                RuntimeTransitionElementsKind,
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::no_context_constant(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ),
                                &TransitionElementsKindArguments {
                                    object: V::<HeapObject>::cast::<Object>(object),
                                    target_map,
                                },
                            );
                        }
                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_goto::<
                            LabelBase<false, Map>,
                            *const TupleV<V<Map>>,
                            TupleV<V<Map>>,
                            TupleV<V<Map>>,
                            (),
                            (),
                            (),
                            (),
                            List1RequiredOptimizationReducer,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            end,
                            &TupleV::<V<Map>>::from_u(target_map),
                        );
                    }
                    if bound != 0 {
                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_finish_if_block(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            &raw mut state,
                        );
                    }
                    bound = false as i32;
                    iteration += 1;
                }
            }
        }
    }

    #[inline]
    pub unsafe fn js_any_is_not_primitive(this: *mut Self, heap_object: V<HeapObject>) -> V<Word32> {
        let map = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::load_map_field(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            V::<Object>::from_v::<HeapObject>(heap_object),
            SharedFlag::new(false),
        );
        // All primitive object's maps are allocated at the start of the read only
        // heap. Thus JS_RECEIVER's must have maps with larger (compressed)
        // addresses.
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::uint32_less_than_or_equal(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word32, u32>::new(crate::static_roots::NonJsReceiverMapLimit),
            ConstOrV::<Word32, u32>::from_v(
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::truncate_word_ptr_to_word32(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word64, usize>::from_v(
                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::bitcast_tagged_to_word_ptr_3::<
                            VariableReducer<
                                RequiredOptimizationReducer<
                                    EmitProjectionReducer<
                                        ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                                    >,
                                >,
                            >,
                            ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                            AssemblerTurbolevEarlyLoweringReducer,
                            GraphEmitter<
                                StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>,
                            >,
                            ReducerBase<
                                GraphEmitter<
                                    StackBottom<
                                        AssemblerTurbolevEarlyLoweringReducer,
                                        List1RequiredOptimizationReducer,
                                    >,
                                >,
                            >,
                            BlockOriginTrackingReducer,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<Object>::from_v::<Map>(map)
                        ),
                    ),
                ),
            ),
        )
    }

    #[cfg(not(feature = "libv8.so"))]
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
        let true_bool =
            V::<Boolean>::from_v::<True>(AssemblerOpInterfaceTurbolevEarlyLoweringReducer::heap_constant::<
                True,
                ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                BlockOriginTrackingReducer,
                AssemblerTurbolevEarlyLoweringReducer,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                FactoryBase::<LocalFactory>::true_value((*this).factory as *mut FactoryBase<LocalFactory>),
            ));
        let false_bool =
            V::<Boolean>::from_v::<False>(AssemblerOpInterfaceTurbolevEarlyLoweringReducer::heap_constant::<
                False,
                ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                BlockOriginTrackingReducer,
                AssemblerTurbolevEarlyLoweringReducer,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                FactoryBase::<LocalFactory>::false_value((*this).factory as *mut FactoryBase<LocalFactory>),
            ));
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_goto_if::<
            LabelBase<false, Boolean>,
            *const TupleV<V<Boolean>>,
            TupleV<V<Boolean>>,
            TupleV<V<Boolean>>,
            (),
            (),
            (),
            (),
            List1RequiredOptimizationReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConditionWithHint::new(
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::is_smi(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    object,
                ),
                BranchHint::None,
            ),
            done,
            &TupleV::<V<Boolean>>::from_u(false_bool),
        );
        rt::object!(
            LoopLabelMap,
            loop_ = LoopLabelMap::construct::<Self, AssemblerTurbolevEarlyLoweringReducer>(
                this,
                SourceLocation::current_if_debug()
            )
        );
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_goto_loop_label_ref::<
            LabelBase<true, Map>,
            LabelBaseBlockData<true, Map>,
            optional_2<TupleV<V<Map>>, OptionalMoveBaseMapV>,
            *const TupleV<V<Map>>,
            TupleV<V<Map>>,
            TupleV<V<Map>>,
            (),
            (),
            (),
            (),
            List1RequiredOptimizationReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            loop_,
            &TupleV::<V<Map>>::from_u(AssemblerOpInterfaceTurbolevEarlyLoweringReducer::load_map_field(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                object,
                SharedFlag::new(false),
            )),
        );
        let (mut run_loop_284, map) =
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
        while run_loop_284 {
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
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_end_if(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                &raw mut state,
                            );
                        } else if iteration == 0 && {
                            bound = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_bind_if(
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
                            ) as i32;
                            bound
                        } != 0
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
                            AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_goto_if::<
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
                                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer::word32_equal(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        ConstOrV::<Word32, u32>::from_v(instance_type),
                                        ConstOrV::<Word32, u32>::new(instance_types::JS_PROXY_TYPE as u32),
                                    ),
                                    BranchHint::None,
                                ),
                                call_runtime,
                                rt::zeroed!(tuple_0),
                            );
                            let bitfield = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::load_field::<
                                Word32,
                                (),
                                (),
                                (),
                                (),
                                (),
                                (),
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                V::<Object>::from_v::<Map>(map),
                                &AccessBuilder::for_map_bit_field(),
                            );
                            let mask = BitField::<bool, 2, 1, u8>::MASK_BOOL as i32
                                | BitField::<bool, 3, 1, u8>::MASK_BOOL as i32;
                            AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_goto_if_not::<
                                LabelBase_2<false>,
                                tuple_0,
                                tuple_0,
                                tuple_0,
                                (),
                                (),
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConditionWithHint::new(
                                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer::word32_bitwise_and(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        ConstOrV::<Word32, u32>::from_v(bitfield),
                                        ConstOrV::<Word32, u32>::new(mask as u32),
                                    ),
                                    BranchHint::None,
                                ),
                                object_is_direct,
                                rt::zeroed!(tuple_0),
                            );
                            AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_goto::<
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
                                call_runtime,
                                rt::zeroed!(tuple_0),
                            );
                            AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_bind::<
                                LabelBase_2<false>,
                                TupleBool,
                                (),
                                (),
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                call_runtime,
                                SourceLocation::current_if_debug(),
                            )
                            .parts();
                            AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_goto::<
                                LabelBase<false, Boolean>,
                                *const TupleV<V<Boolean>>,
                                TupleV<V<Boolean>>,
                                TupleV<V<Boolean>>,
                                (),
                                (),
                                (),
                                (),
                                List1RequiredOptimizationReducer,
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                done,
                                &TupleV::<V<Boolean>>::from_u(
                                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer::call_runtime_lazy_frame_state::<
                                        HasInPrototypeChainArguments,
                                        Boolean,
                                        { RuntimeHasInPrototypeChain::FUNCTION as i32 },
                                        RuntimeHasInPrototypeChain,
                                    >(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        OptionalV::<LazyFrameState>::from_v(frame_state),
                                        V::<Context>::from_v::<NativeContext>(native_context),
                                        &HasInPrototypeChainArguments { object, prototype: target_proto },
                                        lazy_deopt_on_throw,
                                    ),
                                ),
                            );
                        }
                        if bound != 0 {
                            AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_finish_if_block(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                &raw mut state,
                            );
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_goto::<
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
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)), object_is_direct, rt::zeroed!(tuple_0)
                );
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_bind::<
                    LabelBase_2<false>,
                    TupleBool,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    object_is_direct,
                    SourceLocation::current_if_debug(),
                )
                .parts();
                let proto =
                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer::load_field::<HeapObject, (), (), (), (), (), ()>(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        V::<Object>::from_v::<Map>(map),
                        &AccessBuilder::for_map_prototype(),
                    );
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_goto_if::<
                    LabelBase<false, Boolean>,
                    *const TupleV<V<Boolean>>,
                    TupleV<V<Boolean>>,
                    TupleV<V<Boolean>>,
                    (),
                    (),
                    (),
                    (),
                    List1RequiredOptimizationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConditionWithHint::new(
                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::root_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            V::<Object>::from_v::<HeapObject>(proto),
                            RootIndex::NullValue,
                            (*this).isolate,
                        ),
                        BranchHint::None,
                    ),
                    done,
                    &TupleV::<V<Boolean>>::from_u(false_bool),
                );
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_goto_if::<
                    LabelBase<false, Boolean>,
                    *const TupleV<V<Boolean>>,
                    TupleV<V<Boolean>>,
                    TupleV<V<Boolean>>,
                    (),
                    (),
                    (),
                    (),
                    List1RequiredOptimizationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConditionWithHint::new(
                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::tagged_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            V::<MaybeObject>::from_v::<HeapObject>(proto),
                            V::<MaybeObject>::from_v::<Object>(target_proto),
                        ),
                        BranchHint::None,
                    ),
                    done,
                    &TupleV::<V<Boolean>>::from_u(true_bool),
                );
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_goto_loop_label_ref::<
                    LabelBase<true, Map>,
                    LabelBaseBlockData<true, Map>,
                    optional_2<TupleV<V<Map>>, OptionalMoveBaseMapV>,
                    *const TupleV<V<Map>>,
                    TupleV<V<Map>>,
                    TupleV<V<Map>>,
                    (),
                    (),
                    (),
                    (),
                    List1RequiredOptimizationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    loop_,
                    &TupleV::<V<Map>>::from_u(AssemblerOpInterfaceTurbolevEarlyLoweringReducer::load_map_field(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        V::<Object>::from_v::<HeapObject>(proto),
                        SharedFlag::new(false),
                    )),
                );
            }
            AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_end_loop::<
                LabelBase<true, Map>,
                LabelBaseBlockData<true, Map>,
                optional_2<TupleV<V<Map>>, OptionalMoveBaseMapV>,
            >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), loop_);
            run_loop_284 = false;
        }
        let result = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_bind::<
            LabelBase<false, Boolean>,
            TupleBoolV<V<Boolean>>,
            List1RequiredOptimizationReducer,
            (),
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
        let bitfield3 = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::load_field::<Word32, (), (), (), (), (), ()>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            V::<Object>::from_v::<Map>(map),
            &AccessBuilder::for_map_bit_field3(),
        );
        {
            let mut state = rt::room!(ControlFlowHelperIfStateTurbolevEarlyLoweringReducer);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_end_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    );
                } else if iteration == 0 && {
                    bound = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_bind_if(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConditionWithHint::new(
                            AssemblerOpInterfaceTurbolevEarlyLoweringReducer::word32_bitwise_and(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConstOrV::<Word32, u32>::from_v(bitfield3),
                                ConstOrV::<Word32, u32>::new(<BitField<bool, 24, 1>>::MASK_BOOL),
                            ),
                            BranchHint::False,
                        ),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    let object_or_smi = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::call_runtime::<
                        TryMigrateInstanceArguments,
                        Object,
                        { TryMigrateInstance::FUNCTION as i32 },
                        TryMigrateInstance,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::no_context_constant(rt::base_after::<
                            AssemblerData,
                            _,
                            _,
                        >(
                            Self::asm(this)
                        )),
                        &TryMigrateInstanceArguments { heap_object: object },
                    );
                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer::deoptimize_if_deoptimize_reason::<(), ()>(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::object_is_smi(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            object_or_smi,
                        ),
                        frame_state,
                        DeoptimizeReason::InstanceMigrationFailed,
                        feedback,
                    );
                    // Reload the map since TryMigrateInstance might have changed it.
                    Var::<Map, AssemblerTurbolevEarlyLoweringReducer>::assign::<
                        V<Map>,
                        RequiredOptimizationReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                            >,
                        >,
                        List1RequiredOptimizationReducer,
                    >(
                        result as *mut Var<Map, AssemblerTurbolevEarlyLoweringReducer>,
                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::load_map_field(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            V::<Object>::from_v::<HeapObject>(V::<HeapObject>::cast::<Object>(object_or_smi)),
                            SharedFlag::new(false),
                        ),
                    );
                }
                if bound != 0 {
                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_finish_if_block(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        &raw mut state,
                    );
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        Var::<Map, AssemblerTurbolevEarlyLoweringReducer>::to_map_v(
            result as *const Var<Map, AssemblerTurbolevEarlyLoweringReducer>,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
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
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
            AssemblerTurbolevEarlyLoweringReducer,
            GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            ReducerBase<
                GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            >,
            BlockOriginTrackingReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceTurbolevEarlyLoweringReducer::int_ptr_constant(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                PropertyArray::size_for(new_length) as isize,
            )),
            AllocationType::Young,
            AllocationAlignment::TaggedAligned,
        );
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::initialize_field_field_access::<PropertyArray>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            &raw mut new_property_array,
            &AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false)),
            V::<Any>::from_v::<Map>(AssemblerOpInterfaceTurbolevEarlyLoweringReducer::heap_constant::<
                Map,
                ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                BlockOriginTrackingReducer,
                AssemblerTurbolevEarlyLoweringReducer,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                FactoryBase::<LocalFactory>::property_array_map::<LocalIsolate>(
                    (*this).factory as *mut FactoryBase<LocalFactory>,
                ),
            )),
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
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::load_field::<Object, (), (), (), (), (), ()>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Object>::from_v::<PropertyArray>(old_property_array),
                    &AccessBuilder::for_property_array_slot(i, repr, true),
                );
            AssemblerOpInterfaceTurbolevEarlyLoweringReducer::initialize_field_field_access::<PropertyArray>(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                &raw mut new_property_array,
                &AccessBuilder::for_property_array_slot(i, repr, true),
                V::<Any>::from_v::<Object>(old_value),
            );
            i += 1;
            InternalIndex::inc(&raw mut descriptor);
        }
        // Initialize new properties to undefined.
        let undefined = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::heap_constant::<
            Undefined,
            ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
            BlockOriginTrackingReducer,
            AssemblerTurbolevEarlyLoweringReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            FactoryBase::<LocalFactory>::undefined_value((*this).factory as *mut FactoryBase<LocalFactory>),
        );
        for i in 0..JSObject::FIELDS_ADDED {
            AssemblerOpInterfaceTurbolevEarlyLoweringReducer::initialize_field_field_access::<PropertyArray>(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                &raw mut new_property_array,
                &AccessBuilder::for_property_array_slot(old_length.wrapping_add(i), Representation::tagged(), true),
                V::<Any>::from_v::<Undefined>(undefined),
            );
        }
        // Read the hash.
        rt::scoped!(ScopedVar<Word32, AssemblerTurbolevEarlyLoweringReducer>, hash = ScopedVar::<Word32, AssemblerTurbolevEarlyLoweringReducer>::new::<Self, RequiredOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>>>(this));
        if old_length == 0 {
            // The object might still have a hash, stored in properties_or_hash. If
            // properties_or_hash is a SMI, then it's the hash. It can also be an
            // empty PropertyArray.
            let hash_obj = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::load_field::<Object, (), (), (), (), (), ()>(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                V::<Object>::from_v::<JSObject>(object),
                &AccessBuilder::for_js_object_properties_or_hash(),
            );
            {
                let mut state = rt::room!(ControlFlowHelperIfStateTurbolevEarlyLoweringReducer);
                let mut iteration: i32 = 0;
                let mut bound = false as i32;
                while iteration < 3 {
                    if iteration == 2 {
                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_end_if(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            &raw mut state,
                        );
                    } else if iteration == 0 && {
                        bound = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_bind_if(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConditionWithHint::new(
                                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::is_smi(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    hash_obj,
                                ),
                                BranchHint::None,
                            ),
                            &raw mut state,
                        ) as i32;
                        bound
                    } != 0
                    {
                        Var::<Word32, AssemblerTurbolevEarlyLoweringReducer>::assign::<
                            ConstOrV<Word32, u32>,
                            RequiredOptimizationReducer<
                                EmitProjectionReducer<
                                    ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                                >,
                            >,
                            List1RequiredOptimizationReducer,
                        >(
                            &raw mut hash.base,
                            ConstOrV::<Word32, u32>::from_v(
                                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::word32_shift_left(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Word32, u32>::from_v(
                                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::untag_smi::<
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
                                            ReducerBase<
                                                GraphEmitter<
                                                    StackBottom<
                                                        AssemblerTurbolevEarlyLoweringReducer,
                                                        List1RequiredOptimizationReducer,
                                                    >,
                                                >,
                                            >,
                                            BlockOriginTrackingReducer,
                                        >(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            V::<Smi>::cast::<Object>(hash_obj),
                                        ),
                                    ),
                                    ConstOrV::<Word32, u32>::new(BIT_FIELD_SHIFT_10 as u32),
                                ),
                            ),
                        );
                    } else if iteration == 1 && {
                        bound = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_bind_else(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            &raw mut state,
                        ) as i32;
                        bound
                    } != 0
                    {
                        Var::<Word32, AssemblerTurbolevEarlyLoweringReducer>::assign::<ConstOrV<Word32, u32>, RequiredOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>>, List1RequiredOptimizationReducer>(&raw mut hash.base, ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceTurbolevEarlyLoweringReducer::word32_constant_i32_block_origin_tracking_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), PropertyArray::NO_HASH_SENTINEL)));
                    }
                    if bound != 0 {
                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_finish_if_block(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            &raw mut state,
                        );
                    }
                    bound = false as i32;
                    iteration += 1;
                }
            }
        } else {
            let hash_smi = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::load_field::<Smi, (), (), (), (), (), ()>(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                V::<Object>::from_v::<PropertyArray>(old_property_array),
                &AccessBuilder::for_property_array_length_and_hash(),
            );
            Var::<Word32, AssemblerTurbolevEarlyLoweringReducer>::assign::<
                ConstOrV<Word32, u32>,
                RequiredOptimizationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                >,
                List1RequiredOptimizationReducer,
            >(
                &raw mut hash.base,
                ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceTurbolevEarlyLoweringReducer::word32_bitwise_and(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceTurbolevEarlyLoweringReducer::untag_smi::<
                        VariableReducer<
                            RequiredOptimizationReducer<
                                EmitProjectionReducer<
                                    ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                                >,
                            >,
                        >,
                        ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                        AssemblerTurbolevEarlyLoweringReducer,
                        GraphEmitter<
                            StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>,
                        >,
                        ReducerBase<
                            GraphEmitter<
                                StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>,
                            >,
                        >,
                        BlockOriginTrackingReducer,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), hash_smi
                    )),
                    ConstOrV::<Word32, u32>::new(<BitField<i32, 10, 20>>::MASK_I32),
                )),
            );
        }
        // Add the new length and write the length-and-hash field.
        let length_and_hash = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::word32_bitwise_or(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            Var::<Word32, AssemblerTurbolevEarlyLoweringReducer>::to_word32_const_or_v::<
                RequiredOptimizationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                >,
            >(&raw const hash.base),
            ConstOrV::<Word32, u32>::new(new_length as u32),
        );
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::initialize_field_field_access::<PropertyArray>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            &raw mut new_property_array,
            &AccessBuilder::for_property_array_length_and_hash(),
            V::<Any>::from_v::<Smi>(
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::tag_smi::<(), (), (), (), (), ()>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(length_and_hash),
                ),
            ),
        );
        let initialized_new_property_array =
            AssemblerOpInterfaceTurbolevEarlyLoweringReducer::finish_initialization::<PropertyArray>(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                &raw mut new_property_array,
            );
        // Replace the old property array in {object}.
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::store_field::<JSObject>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            object,
            &AccessBuilder::for_js_object_properties_or_hash(),
            V::<Any>::from_v::<PropertyArray>(initialized_new_property_array),
        );
        initialized_new_property_array
    }

    #[cfg(not(feature = "libv8.so"))]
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
            V::<Object>::from_v::<JSGeneratorObject>(generator),
            offset_of!(JSGeneratorObject, parameters_and_registers) as i32,
        );
        {
            let mut i: i32 = 0;
            while (i as usize) < <SmallVector<OpIndex, 32>>::size(parameters_and_registers) {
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
                    ReducerBase<
                        GraphEmitter<
                            StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>,
                        >,
                    >,
                    BlockOriginTrackingReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    array.base,
                    *<SmallVector<OpIndex, 32>>::index_mut(parameters_and_registers, i as usize),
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
            ReducerBase<
                GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            >,
            BlockOriginTrackingReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            generator.base,
            AssemblerOpInterfaceTurbolevEarlyLoweringReducer::smi_constant_block_origin_tracking_reducer(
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
            ReducerBase<
                GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            >,
            BlockOriginTrackingReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            generator.base,
            AssemblerOpInterfaceTurbolevEarlyLoweringReducer::smi_constant_block_origin_tracking_reducer(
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
            ReducerBase<
                GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>,
            >,
            BlockOriginTrackingReducer,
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

    #[cfg(not(feature = "libv8.so"))]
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
        let true_bool =
            V::<Boolean>::from_v::<True>(AssemblerOpInterfaceTurbolevEarlyLoweringReducer::heap_constant::<
                True,
                ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                BlockOriginTrackingReducer,
                AssemblerTurbolevEarlyLoweringReducer,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                FactoryBase::<LocalFactory>::true_value((*this).factory as *mut FactoryBase<LocalFactory>),
            ));
        let false_bool =
            V::<Boolean>::from_v::<False>(AssemblerOpInterfaceTurbolevEarlyLoweringReducer::heap_constant::<
                False,
                ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                BlockOriginTrackingReducer,
                AssemblerTurbolevEarlyLoweringReducer,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                FactoryBase::<LocalFactory>::false_value((*this).factory as *mut FactoryBase<LocalFactory>),
            ));
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_goto_if::<
            LabelBase<false, Boolean>,
            *const TupleV<V<Boolean>>,
            TupleV<V<Boolean>>,
            TupleV<V<Boolean>>,
            (),
            (),
            (),
            (),
            List1RequiredOptimizationReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConditionWithHint::new(
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::object_is_smi(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    value,
                ),
                BranchHint::None,
            ),
            done,
            &TupleV::<V<Boolean>>::from_u(false_bool),
        );
        let map = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::load_map_field(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            value,
            SharedFlag::new(false),
        );
        let instance_type = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::load_instance_type_field(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            map,
        );
        // Check if {value} is a JSArray
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_goto_if::<
            LabelBase<false, Boolean>,
            *const TupleV<V<Boolean>>,
            TupleV<V<Boolean>>,
            TupleV<V<Boolean>>,
            (),
            (),
            (),
            (),
            List1RequiredOptimizationReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConditionWithHint::new(
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::word32_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(instance_type),
                    ConstOrV::<Word32, u32>::new(instance_types::JS_ARRAY_TYPE as u32),
                ),
                BranchHint::None,
            ),
            done,
            &TupleV::<V<Boolean>>::from_u(true_bool),
        );
        // Check if {value} is not a JSProxy
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_goto_if_not::<
            LabelBase<false, Boolean>,
            *const TupleV<V<Boolean>>,
            TupleV<V<Boolean>>,
            TupleV<V<Boolean>>,
            (),
            List1RequiredOptimizationReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConditionWithHint::new(
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::word32_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(instance_type),
                    ConstOrV::<Word32, u32>::new(instance_types::JS_PROXY_TYPE as u32),
                ),
                BranchHint::None,
            ),
            done,
            &TupleV::<V<Boolean>>::from_u(false_bool),
        );
        // {value} is a JSProxy, let the %ArrayIsArray runtime function dea with it.
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_goto::<
            LabelBase<false, Boolean>,
            *const TupleV<V<Boolean>>,
            TupleV<V<Boolean>>,
            TupleV<V<Boolean>>,
            (),
            (),
            (),
            (),
            List1RequiredOptimizationReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            done,
            &TupleV::<V<Boolean>>::from_u(
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::call_runtime_lazy_frame_state::<
                    ArrayIsArrayArguments,
                    Boolean,
                    { ArrayIsArray::FUNCTION as i32 },
                    ArrayIsArray,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    OptionalV::<LazyFrameState>::from_v(frame_state),
                    V::<Context>::from_v::<NativeContext>(native_context),
                    &ArrayIsArrayArguments { input: value },
                    lazy_deopt_on_throw,
                ),
            ),
        );
        let result = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_bind::<
            LabelBase<false, Boolean>,
            TupleBoolV<V<Boolean>>,
            List1RequiredOptimizationReducer,
            (),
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
            AssemblerOpInterfaceTurbolevEarlyLoweringReducer::uint32_less_than_or_equal(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConstOrV::<Word32, u32>::from_v(instance_type),
                ConstOrV::<Word32, u32>::new(last_instance_type as u32),
            )
        } else {
            AssemblerOpInterfaceTurbolevEarlyLoweringReducer::uint32_less_than_or_equal(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceTurbolevEarlyLoweringReducer::word32_sub(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(instance_type),
                    ConstOrV::<Word32, u32>::new(first_instance_type as u32),
                )),
                ConstOrV::<Word32, u32>::new((last_instance_type as u32).wrapping_sub(first_instance_type as u32)),
            )
        }
    }
}

rt::forward!(TurbolevEarlyLoweringReducer as Asm_3<AssemblerTurbolevEarlyLoweringReducer>: asm(this: *mut Self) -> *mut AssemblerTurbolevEarlyLoweringReducer = Self::asm);

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/compiler/turboshaft/turbolev_early_lowering_reducer.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
