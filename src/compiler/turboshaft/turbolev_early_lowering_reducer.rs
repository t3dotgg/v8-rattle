// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/turbolev-early-lowering-reducer-inl.h

use crate::instance_types;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::tuple::{TupleBoolV, TupleV};
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_10, BitField};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::{LazyDeoptOnThrow, SharedFlag};
use crate::src::base::template_meta_programming::list::List1RequiredOptimizationReducer;
use crate::src::common::globals::{AllocationAlignment, AllocationType, BranchHint};
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::heap_refs::{InternalizedStringRef, MapRef};
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer, AssemblerTurbolevEarlyLoweringReducer,
    ConditionWithHint, ControlFlowHelperIfStateTurbolevEarlyLoweringReducer, EmitProjectionReducer, Label, LabelBase,
    LabelBaseLikelyness, LabelBase_2, LoopLabelMap, ScopedVar,
};
use crate::src::compiler::turboshaft::call_descriptors_util::NoArguments;
use crate::src::compiler::turboshaft::define_assembler_macros::{
    goto, goto_3, goto_5, goto_if, goto_if_3, goto_if_not, goto_if_not_3,
};
use crate::src::compiler::turboshaft::index::{ConstOrV, EagerFrameState, LazyFrameState, OpIndex, OptionalV, V, Word32};
use crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducerGraphEmitter;
use crate::src::compiler::turboshaft::operations::{LoadOpKind, StringComparisonOpKind};
use crate::src::compiler::turboshaft::representations::MemoryRepresentation;
use crate::src::compiler::turboshaft::required_optimization_reducer::RequiredOptimizationReducer;
use crate::src::compiler::turboshaft::runtime_call_descriptors::{
    ArrayIsArray, ArrayIsArrayArguments, HasInPrototypeChainArguments, RuntimeHasInPrototypeChain,
    RuntimeTransitionElementsKind, ThrowConstructorReturnedNonObject, TransitionElementsKindArguments,
    TryMigrateInstance, TryMigrateInstanceArguments,
};
use crate::src::compiler::turboshaft::simplified_optimization_reducer::SimplifiedOptimizationReducer;
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::Handle_2;
use crate::src::heap::local_factory::LocalFactory;
use crate::src::objects::contexts::{Context, NativeContext};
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
use crate::src::objects::union::MaybeObject;
use crate::src::roots::roots::RootIndex;
use crate::src::sandbox::trusted_pointer_tag::TRUSTED_POINTER_NULL_TAG;
use crate::src::zone::zone_containers::ZoneVector;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurbolevEarlyLoweringReducer {
    pub base: SimplifiedOptimizationReducer<MachineOptimizationReducerGraphEmitter>,
    pub isolate: Ptr<Isolate>,
    pub local_isolate: Ptr<LocalIsolate>,
    pub broker: Ptr<JSHeapBroker>,
    pub factory: Ptr<LocalFactory>,
}

rt::derives!(TurbolevEarlyLoweringReducer, base: SimplifiedOptimizationReducer<MachineOptimizationReducerGraphEmitter>);

impl TurbolevEarlyLoweringReducer {
    #[inline]
    pub unsafe fn construct(&self) {
        SimplifiedOptimizationReducer::<MachineOptimizationReducerGraphEmitter>::construct(self);
        self.m().isolate = self.asm().data().isolate();
        self.m().local_isolate = self.isolate.as_local_isolate();
        self.m().broker = self.asm().data().broker();
        self.m().factory = self.local_isolate.factory();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        SimplifiedOptimizationReducer::<MachineOptimizationReducerGraphEmitter>::destroy(self);
    }

    // This Reducer provides some helpers that are used during
    // TurbolevGraphBuildingPhase to lower some Maglev operators. Depending on
    // what we decide going forward (regarding SimplifiedLowering for instance),
    // we could introduce new Simplified or JS operations instead of using these
    // helpers to lower, and turn the helpers into regular REDUCE methods in the
    // new simplified lowering or in MachineLoweringReducer.

    #[inline]
    pub unsafe fn asm(&self) -> Ptr<AssemblerTurbolevEarlyLoweringReducer> {
        self.p().cast::<u8>().sub(size_of::<AssemblerData>()).cast()
    }

    #[inline]
    pub unsafe fn check_instance_type(
        &self,
        input: V<Object>,
        frame_state: V<EagerFrameState>,
        feedback: Ptr<FeedbackSource>,
        first_instance_type: InstanceType,
        last_instance_type: InstanceType,
        check_smi: bool,
    ) {
        if check_smi {
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .deoptimize_if_deoptimize_reason(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .is_smi(input),
                    frame_state,
                    DeoptimizeReason::WrongInstanceType,
                    feedback,
                );
        }
        let map = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .load_map_field(input, SharedFlag::new(false));
        if first_instance_type == last_instance_type {
            let root_index = unique_map_of_instance_type(first_instance_type);
            if root_index.to_bool() {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .deoptimize_if_not_deoptimize_reason(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .root_equal(V::from_v_map(map), *root_index.deref_mut(), self.isolate),
                        frame_state,
                        DeoptimizeReason::WrongInstanceType,
                        feedback,
                    );
                return;
            }
            let instance_type =
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .load_instance_type_field(map);
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .deoptimize_if_not_deoptimize_reason(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .word32_equal(
                            ConstOrV::from_v(instance_type),
                            <ConstOrV<Word32, u32>>::new(first_instance_type as u32),
                        ),
                    frame_state,
                    DeoptimizeReason::WrongInstanceType,
                    feedback,
                );
        } else {
            let map_range = unique_map_range_of_instance_type_range(first_instance_type, last_instance_type);
            if map_range.to_bool_2() {
                let compressed_map =
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .truncate_word_ptr_to_word32(ConstOrV::from_v(
                            rt::base_after!(
                                self.asm(),
                                AssemblerData,
                                AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                            )
                            .bitcast_heap_object_to_word_ptr(V::from_v_map(map)),
                        ));
                let map_check: V<Word32> = if map_range.arrow_mut_2().first == 0 {
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .uint32_less_than_or_equal(
                            ConstOrV::from_v(compressed_map),
                            <ConstOrV<Word32, u32>>::new(map_range.arrow_mut_2().second),
                        )
                } else {
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .uint32_less_than_or_equal(
                            ConstOrV::from_v(
                                rt::base_after!(
                                    self.asm(),
                                    AssemblerData,
                                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                                )
                                .word32_sub(
                                    ConstOrV::from_v(compressed_map),
                                    <ConstOrV<Word32, u32>>::new(map_range.arrow_mut_2().first),
                                ),
                            ),
                            <ConstOrV<Word32, u32>>::new(
                                map_range.arrow_mut_2().second.wrapping_sub(map_range.arrow_mut_2().first),
                            ),
                        )
                };
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .deoptimize_if_not_deoptimize_reason(
                        map_check,
                        frame_state,
                        DeoptimizeReason::WrongInstanceType,
                        feedback,
                    );
                return;
            }
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .deoptimize_if_not_deoptimize_reason(
                    self.check_instance_type_is_in_range(map, first_instance_type, last_instance_type),
                    frame_state,
                    DeoptimizeReason::WrongInstanceType,
                    feedback,
                );
        }
    }

    #[inline]
    pub unsafe fn checked_internalized_string(
        &self,
        object: V<Object>,
        frame_state: V<EagerFrameState>,
        check_smi: bool,
        feedback: Ptr<FeedbackSource>,
    ) -> V<InternalizedString> {
        if check_smi {
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .deoptimize_if_deoptimize_reason(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .is_smi(object),
                    frame_state,
                    DeoptimizeReason::Smi,
                    feedback,
                );
        }
        rt::object!(done = Label::<LabelBase<false, InternalizedString>>::construct_emit_projection_reducer_required_optimization_reducer(self.p(), LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()));
        let map = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .load_map_field(object, SharedFlag::new(false));
        let instance_type =
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .load_instance_type_field(map);
        // Go to the slow path if this is a non-string, or a non-internalised
        // string.
        {
            let mut state = rt::room!(ControlFlowHelperIfStateTurbolevEarlyLoweringReducer);
            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_bind_if(
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .word32_bitwise_and(
                                <ConstOrV<Word32, u32>>::from_v(instance_type),
                                <ConstOrV<Word32, u32>>::new(IS_NOT_STRING_MASK | IS_NOT_INTERNALIZED_MASK),
                            ),
                        BranchHint::False,
                    ),
                    state.p(),
                )
            {
                // Deopt if this isn't a string.
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .deoptimize_if_deoptimize_reason(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .word32_bitwise_and(
                                ConstOrV::from_v(instance_type),
                                <ConstOrV<Word32, u32>>::new(IS_NOT_STRING_MASK),
                            ),
                        frame_state,
                        DeoptimizeReason::WrongMap,
                        feedback,
                    );
                // Deopt if this isn't a thin string.
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .deoptimize_if_not_deoptimize_reason(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .word32_bitwise_and(
                                ConstOrV::from_v(instance_type),
                                <ConstOrV<Word32, u32>>::new(THIN_STRING_TAG_BIT),
                            ),
                        frame_state,
                        DeoptimizeReason::WrongMap,
                        feedback,
                    );
                // Load internalized string from thin string.
                let intern_string = rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                )
                .load_field::<InternalizedString>(object, Ptr::to(&mut AccessBuilder::for_thin_string_actual()));
                goto!(self, done, intern_string, AssemblerOpInterfaceTurbolevEarlyLoweringReducer);
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_bind_else(state.p())
            {
                goto!(
                    self,
                    done,
                    V::<InternalizedString>::cast(object),
                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                );
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_end_if(state.p());
        }
        let result = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .control_flow_helper_bind(done, SourceLocation::current_if_debug())
            .parts()
            .1;
        result
    }

    #[inline]
    pub unsafe fn check_value_equals_string(
        &self,
        object: V<Object>,
        value: InternalizedStringRef,
        frame_state: V<EagerFrameState>,
        feedback: Ptr<FeedbackSource>,
    ) {
        let mut state = rt::room!(ControlFlowHelperIfStateTurbolevEarlyLoweringReducer);
        if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .control_flow_helper_bind_if_not(
                ConditionWithHint::new(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .tagged_equal(
                            V::<MaybeObject>::from_v_object(object),
                            V::<MaybeObject>::from_v_internalized_string(
                                rt::base_after!(
                                    self.asm(),
                                    AssemblerData,
                                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                                )
                                .heap_constant::<InternalizedString, Handle_2<InternalizedString>>(value.object()),
                            ),
                        ),
                    BranchHint::True,
                ),
                state.p(),
            )
        {
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .deoptimize_if_not_deoptimize_reason(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .object_is_string(object),
                    frame_state,
                    DeoptimizeReason::NotAString,
                    feedback,
                );
            let is_same_string_bool =
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .string_equal(
                        V::cast(object),
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .heap_constant(Handle_2::<String>::from_handle(value.object())),
                        StringComparisonOpKind::Equal,
                    );
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .deoptimize_if_deoptimize_reason(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .root_equal(V::from_v_boolean(is_same_string_bool), RootIndex::FalseValue, self.isolate),
                    frame_state,
                    DeoptimizeReason::WrongValue,
                    feedback,
                );
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_finish_if_block(state.p());
        }
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .control_flow_helper_end_if(state.p());
    }

    #[inline]
    pub unsafe fn check_construct_result(
        &self,
        construct_result: V<Object>,
        implicit_receiver: V<Object>,
    ) -> V<Object> {
        // If the result is an object (in the ECMA sense), we should get rid
        // of the receiver and use the result; see ECMA-262 version 5.1
        // section 13.2.2-7 on page 74.
        rt::object!(
            done = Label::<LabelBase<false, Object>>::construct_emit_projection_reducer_required_optimization_reducer(
                self.p(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        goto_if_3!(
            self,
            ConditionWithHint::new(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .root_equal(construct_result, RootIndex::UndefinedValue, self.isolate),
                BranchHint::None
            ),
            done,
            implicit_receiver,
            AssemblerOpInterfaceTurbolevEarlyLoweringReducer
        );
        // If the result is a smi, it is *not* an object in the ECMA sense.
        goto_if_3!(
            self,
            ConditionWithHint::new(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .is_smi(construct_result),
                BranchHint::None
            ),
            done,
            implicit_receiver,
            AssemblerOpInterfaceTurbolevEarlyLoweringReducer
        );
        // Check if the type of the result is not an object in the ECMA sense.
        goto_if_3!(
            self,
            ConditionWithHint::new(self.js_any_is_not_primitive(V::cast(construct_result)), BranchHint::None),
            done,
            construct_result,
            AssemblerOpInterfaceTurbolevEarlyLoweringReducer
        );
        // Throw away the result of the constructor invocation and use the
        // implicit receiver as the result.
        goto!(self, done, implicit_receiver, AssemblerOpInterfaceTurbolevEarlyLoweringReducer);
        let result = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .control_flow_helper_bind(done, SourceLocation::current_if_debug())
            .parts()
            .1;
        result
    }

    #[inline]
    pub unsafe fn check_derived_construct_result(
        &self,
        construct_result: V<Object>,
        frame_state: V<LazyFrameState>,
        native_context: V<NativeContext>,
        lazy_deopt_on_throw: LazyDeoptOnThrow,
    ) {
        // The result of a derived construct should be an object (in the ECMA
        // sense).
        rt::object!(
            do_throw = Label::<LabelBase_2<false>>::construct_emit_projection_reducer_required_optimization_reducer(
                self.p(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            end = Label::<LabelBase_2<false>>::construct_emit_projection_reducer_required_optimization_reducer(
                self.p(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        // If the result is a smi, it is *not* an object in the ECMA sense.
        goto_if!(
            self,
            ConditionWithHint::new(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .is_smi(construct_result),
                BranchHint::False
            ),
            do_throw,
            AssemblerOpInterfaceTurbolevEarlyLoweringReducer
        );
        // Check if the type of the result is not an object in the ECMA sense.
        goto_if!(
            self,
            ConditionWithHint::new(self.js_any_is_not_primitive(V::cast(construct_result)), BranchHint::True),
            end,
            AssemblerOpInterfaceTurbolevEarlyLoweringReducer
        );
        goto_3!(self, do_throw, AssemblerOpInterfaceTurbolevEarlyLoweringReducer);
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .control_flow_helper_bind_label(do_throw, SourceLocation::current_if_debug())
            .parts();
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).call_runtime_lazy_frame_state_no_arguments::<ThrowConstructorReturnedNonObject, { ThrowConstructorReturnedNonObject::FUNCTION as i32 }, { ThrowConstructorReturnedNonObject::CAN_TRIGGER_LAZY_DEOPT }>(OptionalV::from_v(frame_state), V::from_v_native_context(native_context), Ptr::to(&mut NoArguments { _empty: 0 }), lazy_deopt_on_throw);
        // ThrowConstructorReturnedNonObject should not return.
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).unreachable();
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .control_flow_helper_bind_label(end, SourceLocation::current_if_debug())
            .parts();
    }

    #[inline]
    pub unsafe fn update_js_array_length(&self, length_raw: V<Word32>, object: V<JSArray>, index: V<Word32>) -> V<Smi> {
        rt::object!(
            done = Label::<LabelBase<false, Smi>>::construct_emit_projection_reducer_required_optimization_reducer(
                self.p(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        {
            let mut state = rt::room!(ControlFlowHelperIfStateTurbolevEarlyLoweringReducer);
            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_bind_if(
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .uint32_less_than(
                                <ConstOrV<Word32, u32>>::from_v(index),
                                <ConstOrV<Word32, u32>>::from_v(length_raw),
                            ),
                        BranchHint::None,
                    ),
                    state.p(),
                )
            {
                goto_5!(
                    self,
                    done,
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .tag_smi(<ConstOrV<Word32, u32>>::from_v(length_raw)),
                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                );
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_bind_else(state.p())
            {
                let new_length_raw =
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .word32_add(ConstOrV::from_v(index), <ConstOrV<Word32, u32>>::new(1)); // This cannot overflow.
                let new_length_tagged =
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .tag_smi(ConstOrV::from_v(new_length_raw));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).store(
                    object.base,
                    new_length_tagged.base,
                    LoadOpKind::tagged_base(),
                    MemoryRepresentation::tagged_signed(),
                    WriteBarrierKind::NoWriteBarrier,
                    offset_of!(JSArray, length) as i32,
                    false,
                    TRUSTED_POINTER_NULL_TAG,
                );
                goto_5!(self, done, new_length_tagged, AssemblerOpInterfaceTurbolevEarlyLoweringReducer);
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_end_if(state.p());
        }
        let length_tagged =
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_bind(done, SourceLocation::current_if_debug())
                .parts()
                .1;
        length_tagged
    }

    #[inline]
    pub unsafe fn transition_multiple_elements_kind(
        &self,
        object: V<Object>,
        map: V<Map>,
        transition_sources: Ptr<ZoneVector<MapRef>>,
        transition_target: MapRef,
    ) -> V<Map> {
        rt::object!(
            end = Label::<LabelBase<false, Map>>::construct_emit_projection_reducer_required_optimization_reducer(
                self.p(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        self.transition_elements_kind(object, map, transition_sources, transition_target, end);
        goto!(self, end, map, AssemblerOpInterfaceTurbolevEarlyLoweringReducer);
        let result = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .control_flow_helper_bind(end, SourceLocation::current_if_debug())
            .parts()
            .1;
        result
    }

    #[inline]
    pub unsafe fn transition_elements_kind(
        &self,
        object: V<Object>,
        map: V<Map>,
        transition_sources: Ptr<ZoneVector<MapRef>>,
        transition_target: MapRef,
        end: Ptr<Label<LabelBase<false, Map>>>,
    ) {
        // Turboshaft's TransitionElementsKind operation loads the map everytime, so
        // we don't call it to have a single map load (in practice,
        // LateLoadElimination should probably eliminate the subsequent map loads,
        // but let's not risk it).
        let target_map = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .heap_constant(transition_target.object());
        for transition_source in rt::values(transition_sources.begin(), transition_sources.end()) {
            let is_simple =
                is_simple_map_change_transition(transition_source.elements_kind(), transition_target.elements_kind());
            let mut state = rt::room!(ControlFlowHelperIfStateTurbolevEarlyLoweringReducer);
            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_bind_if(
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .tagged_equal(
                                V::<MaybeObject>::from_v_map(map),
                                V::<MaybeObject>::from_v_map(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                                    )
                                    .heap_constant::<Map, Handle_2<Map>>(transition_source.object()),
                                ),
                            ),
                        BranchHint::None,
                    ),
                    state.p(),
                )
            {
                if is_simple {
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .store_field(
                            object,
                            Ptr::to(&mut AccessBuilder::for_map(
                                WriteBarrierKind::MapWriteBarrier,
                                SharedFlag::new(false),
                            )),
                            V::from_v_map(target_map),
                        );
                } else {
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).call_runtime::<RuntimeTransitionElementsKind, _, Object, { RuntimeTransitionElementsKind::FUNCTION as i32 }, { RuntimeTransitionElementsKind::CAN_TRIGGER_LAZY_DEOPT }, ()>(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).no_context_constant(), Ptr::to(&mut TransitionElementsKindArguments { object: V::cast(object), target_map }));
                }
                goto!(self, end, target_map, AssemblerOpInterfaceTurbolevEarlyLoweringReducer);
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_end_if(state.p());
        }
    }

    #[inline]
    pub unsafe fn js_any_is_not_primitive(&self, heap_object: V<HeapObject>) -> V<Word32> {
        let map = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .load_map_field(V::from_v_heap_object(heap_object), SharedFlag::new(false));
        // All primitive object's maps are allocated at the start of the read only
        // heap. Thus JS_RECEIVER's must have maps with larger (compressed)
        // addresses.
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .uint32_less_than_or_equal(
                <ConstOrV<Word32, u32>>::new(crate::static_roots::NonJsReceiverMapLimit),
                ConstOrV::from_v(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .truncate_word_ptr_to_word32(ConstOrV::from_v(
                            rt::base_after!(
                                self.asm(),
                                AssemblerData,
                                AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                            )
                            .bitcast_tagged_to_word_ptr(V::from_v_map(map)),
                        )),
                ),
            )
    }

    #[inline]
    pub unsafe fn has_in_prototype_chain(
        &self,
        object: V<Object>,
        target_proto: V<Object>,
        frame_state: V<LazyFrameState>,
        native_context: V<NativeContext>,
        lazy_deopt_on_throw: LazyDeoptOnThrow,
    ) -> V<Boolean> {
        rt::object!(
            done = Label::<LabelBase<false, Boolean>>::construct_emit_projection_reducer_required_optimization_reducer(
                self.p(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        let true_bool = V::<Boolean>::from_v_true(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .heap_constant(self.factory.true_value()),
        );
        let false_bool = V::<Boolean>::from_v_false(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .heap_constant(self.factory.false_value()),
        );
        goto_if_3!(
            self,
            ConditionWithHint::new(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .is_smi(object),
                BranchHint::None
            ),
            done,
            false_bool,
            AssemblerOpInterfaceTurbolevEarlyLoweringReducer
        );
        rt::object!(loop_ = LoopLabelMap::construct_map(self.p(), SourceLocation::current_if_debug()));
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).control_flow_helper_goto_2::<_, _, _, Ptr<TupleV<V<Map>>>, TupleV<V<Map>>, TupleV<V<Map>>, List1RequiredOptimizationReducer>(loop_, Ptr::to(&mut TupleV::from_value(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).load_map_field(object, SharedFlag::new(false)))));
        let (run_loop_284, map) =
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_bind_loop::<_, _, _, TupleBoolV<V<Map>>>(loop_, SourceLocation::current_if_debug())
                .parts();
        if run_loop_284 {
            {
                rt::object!(
                    object_is_direct =
                        Label::<LabelBase_2<false>>::construct_emit_projection_reducer_required_optimization_reducer(
                            self.p(),
                            LabelBaseLikelyness::Unknown,
                            SourceLocation::current_if_debug()
                        )
                );
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateTurbolevEarlyLoweringReducer);
                    if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .control_flow_helper_bind_if(
                            ConditionWithHint::new(
                                self.check_instance_type_is_in_range(
                                    map,
                                    instance_types::FIRST_TYPE,
                                    instance_types::LAST_SPECIAL_RECEIVER_TYPE,
                                ),
                                BranchHint::False,
                            ),
                            state.p(),
                        )
                    {
                        {
                            rt::object!(call_runtime = Label::<LabelBase_2<false>>::construct_emit_projection_reducer_required_optimization_reducer(self.p(), LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()));
                            let instance_type = rt::base_after!(
                                self.asm(),
                                AssemblerData,
                                AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                            )
                            .load_instance_type_field(map);
                            goto_if!(
                                self,
                                ConditionWithHint::new(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                                    )
                                    .word32_equal(
                                        ConstOrV::from_v(instance_type),
                                        <ConstOrV<Word32, u32>>::new(instance_types::JS_PROXY_TYPE as u32)
                                    ),
                                    BranchHint::None
                                ),
                                call_runtime,
                                AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                            );
                            let bitfield = rt::base_after!(
                                self.asm(),
                                AssemblerData,
                                AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                            )
                            .load_field::<Word32>(V::from_v_map(map), Ptr::to(&mut AccessBuilder::for_map_bit_field()));
                            let mask = BitField::<bool, 2, 1, u8>::MASK_BOOL as i32
                                | BitField::<bool, 3, 1, u8>::MASK_BOOL as i32;
                            goto_if_not!(
                                self,
                                ConditionWithHint::new(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                                    )
                                    .word32_bitwise_and(
                                        ConstOrV::from_v(bitfield),
                                        <ConstOrV<Word32, u32>>::new(mask as u32)
                                    ),
                                    BranchHint::None
                                ),
                                object_is_direct,
                                AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                            );
                            goto_3!(self, call_runtime, AssemblerOpInterfaceTurbolevEarlyLoweringReducer);
                            rt::base_after!(
                                self.asm(),
                                AssemblerData,
                                AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                            )
                            .control_flow_helper_bind_label(call_runtime, SourceLocation::current_if_debug())
                            .parts();
                            goto!(self, done, rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).call_runtime_lazy_frame_state::<RuntimeHasInPrototypeChain, HasInPrototypeChainArguments, Boolean, { RuntimeHasInPrototypeChain::FUNCTION as i32 }, { RuntimeHasInPrototypeChain::CAN_TRIGGER_LAZY_DEOPT }, ()>(OptionalV::from_v(frame_state), V::<Context>::from_v_native_context(native_context), Ptr::to(&mut HasInPrototypeChainArguments { object, prototype: target_proto }), lazy_deopt_on_throw), AssemblerOpInterfaceTurbolevEarlyLoweringReducer);
                        }
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .control_flow_helper_finish_if_block(state.p());
                    }
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .control_flow_helper_end_if(state.p());
                }
                goto_3!(self, object_is_direct, AssemblerOpInterfaceTurbolevEarlyLoweringReducer);
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .control_flow_helper_bind_label(object_is_direct, SourceLocation::current_if_debug())
                    .parts();
                let proto =
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .load_field::<HeapObject>(V::from_v_map(map), Ptr::to(&mut AccessBuilder::for_map_prototype()));
                goto_if_3!(
                    self,
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .root_equal(V::from_v_heap_object(proto), RootIndex::NullValue, self.isolate),
                        BranchHint::None
                    ),
                    done,
                    false_bool,
                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                );
                goto_if_3!(
                    self,
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .tagged_equal(V::from_v_heap_object(proto), V::from_v_object(target_proto)),
                        BranchHint::None
                    ),
                    done,
                    true_bool,
                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                );
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).control_flow_helper_goto_2::<_, _, _, Ptr<TupleV<V<Map>>>, TupleV<V<Map>>, TupleV<V<Map>>, List1RequiredOptimizationReducer>(loop_, Ptr::to(&mut TupleV::from_value(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).load_map_field(V::<Object>::from_v_heap_object(proto), SharedFlag::new(false)))));
            }
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_end_loop(loop_);
        }
        let result = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .control_flow_helper_bind(done, SourceLocation::current_if_debug())
            .parts()
            .1;
        result
    }

    #[inline]
    pub unsafe fn migrate_map_if_needed(
        &self,
        object: V<HeapObject>,
        map: V<Map>,
        frame_state: V<EagerFrameState>,
        feedback: Ptr<FeedbackSource>,
    ) -> V<Map> {
        rt::object!(ScopedVar<Map, AssemblerTurbolevEarlyLoweringReducer>, result = ScopedVar::<Map, AssemblerTurbolevEarlyLoweringReducer>::construct::<Self, V<Map>, (), RequiredOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>>, List1RequiredOptimizationReducer>(self.p(), map));
        let bitfield3 = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .load_field::<Word32>(V::from_v_map(map), Ptr::to(&mut AccessBuilder::for_map_bit_field3()));
        {
            let mut state = rt::room!(ControlFlowHelperIfStateTurbolevEarlyLoweringReducer);
            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_bind_if(
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .word32_bitwise_and(
                                <ConstOrV<Word32, u32>>::from_v(bitfield3),
                                <ConstOrV<Word32, u32>>::new(<BitField<bool, 24, 1>>::MASK_BOOL),
                            ),
                        BranchHint::False,
                    ),
                    state.p(),
                )
            {
                let object_or_smi = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).call_runtime::<TryMigrateInstance, _, Object, { TryMigrateInstance::FUNCTION as i32 }, { TryMigrateInstance::CAN_TRIGGER_LAZY_DEOPT }, ()>(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).no_context_constant(), Ptr::to(&mut TryMigrateInstanceArguments { heap_object: object }));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .deoptimize_if_deoptimize_reason(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .object_is_smi(object_or_smi),
                        frame_state,
                        DeoptimizeReason::InstanceMigrationFailed,
                        feedback,
                    );
                // Reload the map since TryMigrateInstance might have changed it.
                result.assign::<V<Map>, RequiredOptimizationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                >, List1RequiredOptimizationReducer>(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .load_map_field(V::from_v_heap_object(V::cast(object_or_smi)), SharedFlag::new(false)),
                );
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_end_if(state.p());
        }
        result.to_v::<RequiredOptimizationReducer<
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
        >>()
    }

    #[inline]
    pub unsafe fn extend_properties_backing_store(
        &self,
        old_property_array: V<PropertyArray>,
        object: V<JSObject>,
        old_map: Ptr<MapRef>,
        old_length: i32,
        frame_state: V<EagerFrameState>,
        feedback: Ptr<FeedbackSource>,
    ) -> V<PropertyArray> {
        let in_object_length = old_map.get_in_object_properties();
        // Find the descriptor index corresponding to the first out-of-object
        // property.
        let descs = old_map.instance_descriptors(self.broker);
        let mut first_out_of_object_descriptor = InternalIndex::new(in_object_length as usize);
        let number_of_descriptors = InternalIndex::new(descs.object().number_of_descriptors() as usize);
        let mut i = InternalIndex::new(in_object_length as usize);
        'outer: while i.lt(number_of_descriptors) {
            'next: {
                let mut details = descs.get_property_details(i);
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
            i.inc();
        }
        // Allocate new PropertyArray.
        let new_length = old_length.wrapping_add(JSObject::FIELDS_ADDED);
        let mut new_property_array =
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .allocate::<PropertyArray>(
                    ConstOrV::from_v(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .int_ptr_constant(PropertyArray::size_for(new_length) as isize),
                    ),
                    AllocationType::Young,
                    AllocationAlignment::TaggedAligned,
                );
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .initialize_field_field_access(
                new_property_array.p(),
                Ptr::to(&mut AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false))),
                V::from_v_map(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .heap_constant(self.factory.property_array_map()),
                ),
            );
        // Copy existing properties over.
        let descriptor = first_out_of_object_descriptor;
        let mut i: i32 = 0;
        while i < old_length {
            let mut details = descs.get_property_details(descriptor);
            while !matches!(details.location(), PropertyLocation::Field) {
                descriptor.inc();
                details = descs.get_property_details(descriptor);
            }
            // DCHECK(!details.is_in_object());
            // DCHECK_EQ(i, PropertyArray::offset_in_words_to_index(details.field_offset()));
            let repr = details.representation();
            let field_owner_map = old_map.find_field_owner(self.broker, descriptor);
            self.broker.dependencies().depend_on_field_representation(*old_map, field_owner_map, descriptor, repr);
            let old_value =
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .load_field::<Object>(
                        V::from_v_property_array(old_property_array),
                        Ptr::to(&mut AccessBuilder::for_property_array_slot(i, repr, true)),
                    );
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .initialize_field_field_access(
                    new_property_array.p(),
                    Ptr::to(&mut AccessBuilder::for_property_array_slot(i, repr, true)),
                    V::from_v_object(old_value),
                );
            i += 1;
            descriptor.inc();
        }
        // Initialize new properties to undefined.
        let undefined = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .heap_constant(self.factory.undefined_value());
        for i in 0..JSObject::FIELDS_ADDED {
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .initialize_field_field_access(
                    new_property_array.p(),
                    Ptr::to(&mut AccessBuilder::for_property_array_slot(
                        old_length.wrapping_add(i),
                        Representation::tagged(),
                        true,
                    )),
                    V::from_v_undefined(undefined),
                );
        }
        // Read the hash.
        rt::scoped!(ScopedVar<Word32, AssemblerTurbolevEarlyLoweringReducer>, hash = ScopedVar::<Word32, AssemblerTurbolevEarlyLoweringReducer>::new::<_, ()>(self.p()));
        if old_length == 0 {
            // The object might still have a hash, stored in properties_or_hash. If
            // properties_or_hash is a SMI, then it's the hash. It can also be an
            // empty PropertyArray.
            let hash_obj = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .load_field::<Object>(
                    V::<Object>::from_v_js_object(object),
                    Ptr::to(&mut AccessBuilder::for_js_object_properties_or_hash()),
                );
            let mut state = rt::room!(ControlFlowHelperIfStateTurbolevEarlyLoweringReducer);
            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_bind_if(
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .is_smi(hash_obj),
                        BranchHint::None,
                    ),
                    state.p(),
                )
            {
                hash.assign::<ConstOrV<Word32, u32>, RequiredOptimizationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                >, List1RequiredOptimizationReducer>(<ConstOrV<Word32, u32>>::from_v(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .word32_shift_left(
                            ConstOrV::from_v(
                                rt::base_after!(
                                    self.asm(),
                                    AssemblerData,
                                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                                )
                                .untag_smi(V::cast(hash_obj)),
                            ),
                            <ConstOrV<Word32, u32>>::new(BIT_FIELD_SHIFT_10 as u32),
                        ),
                ));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_bind_else(state.p())
            {
                hash.assign::<ConstOrV<Word32, u32>, RequiredOptimizationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                >, List1RequiredOptimizationReducer>(<ConstOrV<Word32, u32>>::from_v(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .word32_constant_i32(PropertyArray::NO_HASH_SENTINEL),
                ));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .control_flow_helper_end_if(state.p());
        } else {
            let hash_smi = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .load_field::<Smi>(
                    V::from_v_property_array(old_property_array),
                    Ptr::to(&mut AccessBuilder::for_property_array_length_and_hash()),
                );
            hash.assign::<ConstOrV<Word32, u32>, RequiredOptimizationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
            >, List1RequiredOptimizationReducer>(<ConstOrV<Word32, u32>>::from_v(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .word32_bitwise_and(
                        ConstOrV::from_v(
                            rt::base_after!(
                                self.asm(),
                                AssemblerData,
                                AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                            )
                            .untag_smi(hash_smi),
                        ),
                        <ConstOrV<Word32, u32>>::new(<BitField<i32, 10, 20>>::MASK_I32),
                    ),
            ));
        }
        // Add the new length and write the length-and-hash field.
        let length_and_hash =
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .word32_bitwise_or(
                    hash.to_const_or_v::<u32, RequiredOptimizationReducer<
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                    >>(),
                    <ConstOrV<Word32, u32>>::new(new_length as u32),
                );
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .initialize_field_field_access(
                new_property_array.p(),
                Ptr::to(&mut AccessBuilder::for_property_array_length_and_hash()),
                V::from_v_smi(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                        .tag_smi(ConstOrV::from_v(length_and_hash)),
                ),
            );
        let initialized_new_property_array =
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .finish_initialization(new_property_array.p());
        // Replace the old property array in {object}.
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).store_field(
            object,
            Ptr::to(&mut AccessBuilder::for_js_object_properties_or_hash()),
            V::from_v_property_array(initialized_new_property_array),
        );
        initialized_new_property_array
    }

    #[inline]
    pub unsafe fn generator_store(
        &self,
        context: V<Context>,
        generator: V<JSGeneratorObject>,
        parameters_and_registers: Ptr<SmallVector<OpIndex, 32>>,
        suspend_id: i32,
        bytecode_offset: i32,
    ) {
        let array = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .load_tagged_field::<FixedArray>(
            V::<Object>::from_v_js_generator_object(generator),
            offset_of!(JSGeneratorObject, parameters_and_registers) as i32,
        );
        {
            let mut i: i32 = 0;
            while (i as usize) < parameters_and_registers.size() {
                'next: {
                    // Dead registers aren't stored.
                    if !parameters_and_registers.index_mut(i as usize).valid() {
                        break 'next;
                    }
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).store(
                        array.base,
                        *parameters_and_registers.index_mut(i as usize),
                        LoadOpKind::tagged_base(),
                        MemoryRepresentation::any_tagged(),
                        WriteBarrierKind::FullWriteBarrier,
                        <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(i),
                        false,
                        TRUSTED_POINTER_NULL_TAG,
                    );
                }
                i = i.wrapping_add(1);
            }
        }
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).store(
            generator.base,
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .smi_constant(Smi::from_int(suspend_id))
                .base,
            LoadOpKind::tagged_base(),
            MemoryRepresentation::tagged_signed(),
            WriteBarrierKind::NoWriteBarrier,
            offset_of!(JSGeneratorObject, continuation) as i32,
            false,
            TRUSTED_POINTER_NULL_TAG,
        );
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).store(
            generator.base,
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .smi_constant(Smi::from_int(bytecode_offset))
                .base,
            LoadOpKind::tagged_base(),
            MemoryRepresentation::tagged_signed(),
            WriteBarrierKind::NoWriteBarrier,
            offset_of!(JSGeneratorObject, input_or_debug_pos) as i32,
            false,
            TRUSTED_POINTER_NULL_TAG,
        );
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).store(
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
        &self,
        value: V<Object>,
        frame_state: V<LazyFrameState>,
        native_context: V<NativeContext>,
        lazy_deopt_on_throw: LazyDeoptOnThrow,
    ) -> V<Boolean> {
        rt::object!(
            done = Label::<LabelBase<false, Boolean>>::construct_emit_projection_reducer_required_optimization_reducer(
                self.p(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        let true_bool = V::<Boolean>::from_v_true(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .heap_constant(self.factory.true_value()),
        );
        let false_bool = V::<Boolean>::from_v_false(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .heap_constant(self.factory.false_value()),
        );
        goto_if_3!(
            self,
            ConditionWithHint::new(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .object_is_smi(value),
                BranchHint::None
            ),
            done,
            false_bool,
            AssemblerOpInterfaceTurbolevEarlyLoweringReducer
        );
        let map = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .load_map_field(value, SharedFlag::new(false));
        let instance_type =
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .load_instance_type_field(map);
        // Check if {value} is a JSArray
        goto_if_3!(
            self,
            ConditionWithHint::new(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .word32_equal(
                        ConstOrV::from_v(instance_type),
                        <ConstOrV<Word32, u32>>::new(instance_types::JS_ARRAY_TYPE as u32)
                    ),
                BranchHint::None
            ),
            done,
            true_bool,
            AssemblerOpInterfaceTurbolevEarlyLoweringReducer
        );
        // Check if {value} is not a JSProxy
        goto_if_not_3!(
            self,
            ConditionWithHint::new(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                    .word32_equal(
                        ConstOrV::from_v(instance_type),
                        <ConstOrV<Word32, u32>>::new(instance_types::JS_PROXY_TYPE as u32)
                    ),
                BranchHint::None
            ),
            done,
            false_bool,
            AssemblerOpInterfaceTurbolevEarlyLoweringReducer
        );
        // {value} is a JSProxy, let the %ArrayIsArray runtime function dea with it.
        goto!(self, done, rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).call_runtime_lazy_frame_state::<ArrayIsArray, ArrayIsArrayArguments, Boolean, { ArrayIsArray::FUNCTION as i32 }, { ArrayIsArray::CAN_TRIGGER_LAZY_DEOPT }, ()>(OptionalV::from_v(frame_state), V::<Context>::from_v_native_context(native_context), Ptr::to(&mut ArrayIsArrayArguments { input: value }), lazy_deopt_on_throw), AssemblerOpInterfaceTurbolevEarlyLoweringReducer);
        let result = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
            .control_flow_helper_bind(done, SourceLocation::current_if_debug())
            .parts()
            .1;
        result
    }

    #[inline]
    pub unsafe fn check_instance_type_is_in_range(
        &self,
        map: V<Map>,
        first_instance_type: InstanceType,
        last_instance_type: InstanceType,
    ) -> V<Word32> {
        let instance_type =
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .load_instance_type_field(map);
        if first_instance_type == 0 {
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .uint32_less_than_or_equal(
                    ConstOrV::from_v(instance_type),
                    <ConstOrV<Word32, u32>>::new(last_instance_type as u32),
                )
        } else {
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                .uint32_less_than_or_equal(
                    ConstOrV::from_v(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer)
                            .word32_sub(
                                ConstOrV::from_v(instance_type),
                                <ConstOrV<Word32, u32>>::new(first_instance_type as u32),
                            ),
                    ),
                    <ConstOrV<Word32, u32>>::new((last_instance_type as u32).wrapping_sub(first_instance_type as u32)),
                )
        }
    }
}
