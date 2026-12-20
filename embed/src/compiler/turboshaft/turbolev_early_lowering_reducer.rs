// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/turbolev-early-lowering-reducer-inl.h
// What libv8.so has in another form than src/compiler/turboshaft/turbolev_early_lowering_reducer.rs, or alone.

use super::*;

impl TurbolevEarlyLoweringReducer {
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
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
        )
        .parts()
        .1;
        result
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
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_goto_if::<
            LabelBase<false, Object>,
            *const TupleV<V<Object>>,
            TupleV<V<Object>>,
            TupleV<V<Object>>,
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
            (),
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
            LabelBase_2<false>,
            tuple_0,
            tuple_0,
            tuple_0,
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
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), do_throw, rt::zeroed!(tuple_0));
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_bind::<
            LabelBase_2<false>,
            TupleBool,
            (),
            (),
            (),
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), do_throw, SourceLocation::current_if_debug())
        .parts();
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::call_runtime_lazy_frame_state_no_arguments::<
            Any,
            { ThrowConstructorReturnedNonObject::FUNCTION as i32 },
            (),
            ThrowConstructorReturnedNonObject,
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
            (),
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), end, SourceLocation::current_if_debug())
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
                        (),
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
                (),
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
        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_goto::<
            LabelBase<false, Map>,
            *const TupleV<V<Map>>,
            TupleV<V<Map>>,
            TupleV<V<Map>>,
            (),
            List1RequiredOptimizationReducer,
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), end, &TupleV::<V<Map>>::from_u(map));
        let result = AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_bind::<
            LabelBase<false, Map>,
            TupleBoolV<V<Map>>,
            List1RequiredOptimizationReducer,
            (),
            (),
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
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)), object_is_direct, rt::zeroed!(tuple_0)
                );
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_bind::<
                    LabelBase_2<false>,
                    TupleBool,
                    (),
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
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
        )
        .parts()
        .1;
        result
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
                                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::word32_shift_left_3::<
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
                    (),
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
            (),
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
            (),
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
            (),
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
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
        )
        .parts()
        .1;
        result
    }
}
