// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/js-native-context-specialization.cc, src/compiler/js-native-context-specialization.h
// What libv8.so has in another form than src/compiler/js_native_context_specialization.rs, or alone.

use super::*;
use crate::lib::functional::__policy_func;
use crate::lib::optional::OptionalFnFunction_18;
use crate::src::base::logging::unreachable;

impl JSNativeContextSpecialization {
    pub unsafe fn build_element_access_for_typed_array_or_rab_gsab_typed_array(
        this: *mut Self,
        receiver: *mut Node,
        mut index: *mut Node,
        mut value: *mut Node,
        mut effect: *mut Node,
        mut control: *mut Node,
        context: *mut Node,
        elements_kind: ElementsKind,
        keyed_mode: *const KeyedAccessMode,
    ) -> ValueEffectControl {
        // AccessMode::Define is not handled here. Optimization should be skipped by
        // caller.
        let mut buffer_or_receiver = receiver;
        // Check if we can constant-fold information about the {receiver} (e.g.
        // for asm.js-like code patterns).
        let typed_array = get_typed_array_constant(Self::broker(this), receiver);
        // TODO(v8:11111): Add support for rab/gsab here.
        let length: *mut Node;
        let base_pointer: *mut Node;
        let external_pointer: *mut Node;
        if typed_array.has_value() && !is_rab_gsab_typed_array_elements_kind(elements_kind) {
            if MapRef::elements_kind(&HeapObjectRef::map(
                ArrowOperatorHelper::arrow(&mut typed_array.arrow()) as *const HeapObjectRef,
                Self::broker(this),
            )) != elements_kind
            {
                // This case should never be reachable at runtime.
                rt::local!(assembler, JSGraphAssembler);
                {
                    let mut t = rt::room!(
                        JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure
                    );
                    rt::temp!(t_2, OptionalFnFunction_18);
                    JSGraphAssembler::construct(
                        assembler,
                        Self::broker(this),
                        (*this).jsgraph,
                        Self::zone(this),
                        BranchSemantics::JS,
                        {
                            OptionalFnFunction_18::construct_from_value_2::<
                                JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure,
                            >(t_2.p(), {
                                t = JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure { this_: this };
                                &raw mut t
                            });
                            t_2.live()
                        },
                        false,
                    );
                }
                let _assembler = rt::guard(assembler);
                GraphAssembler::initialize_effect_control(assembler as *mut GraphAssembler, effect, control);
                GraphAssembler::unreachable(assembler as *mut GraphAssembler);
                Self::release_effect_and_control_from_assembler(this, assembler);
                let dead = MachineGraph::dead((*this).jsgraph as *mut MachineGraph);
                return ValueEffectControl::new(dead, dead, dead);
            } else {
                length = JSGraph::constant_no_hole(
                    Self::jsgraph(this),
                    JSTypedArrayRef::byte_length(ArrowOperatorHelper::arrow(&mut typed_array.arrow()))
                        .wrapping_shr(elements_kind_to_shift_size(elements_kind) as u32) as f64,
                );
                // Load the (known) data pointer for the {receiver} and set
                // {base_pointer} and {external_pointer} to the values that will allow
                // to generate typed element accesses using the known data pointer. The
                // data pointer might be invalid if the {buffer} was detached, so we
                // need to make sure that any access is properly guarded.
                base_pointer = JSGraph::zero_constant(Self::jsgraph(this)).to_node_ptr();
                external_pointer = MachineGraph::pointer_constant(
                    Self::jsgraph(this) as *mut MachineGraph,
                    JSTypedArrayRef::data_ptr(ArrowOperatorHelper::arrow(&mut typed_array.arrow())),
                );
            }
        } else {
            // Load the {receiver}s length.
            rt::local!(assembler, JSGraphAssembler);
            {
                let mut t =
                    rt::room!(JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_2);
                rt::temp!(t_2, OptionalFnFunction_18);
                JSGraphAssembler::construct(
                    assembler,
                    Self::broker(this),
                    (*this).jsgraph,
                    Self::zone(this),
                    BranchSemantics::JS,
                    {
                        OptionalFnFunction_18::construct_from_value_2::<
                            JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_2,
                        >(t_2.p(), {
                            t = JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_2 { this_: this };
                            &raw mut t
                        });
                        t_2.live()
                    },
                    false,
                );
            }
            let _assembler = rt::guard(assembler);
            GraphAssembler::initialize_effect_control(assembler as *mut GraphAssembler, effect, control);
            {
                let mut t = rt::room!([ElementsKind; 1]);
                rt::temp!(t_2, SetElementsKind);
                length = JSGraphAssembler::typed_array_length(
                    assembler,
                    TNode::unchecked_cast(receiver),
                    {
                        SetElementsKind::construct_with_il_less(
                            t_2.p(),
                            initializer_list::<ElementsKind>::of({
                                t = [elements_kind];
                                &raw const t
                            }),
                            rt::zeroed!(less<ElementsKind>),
                        );
                        t_2.live()
                    },
                    TNode::unchecked_cast(context),
                )
                .to_node_ptr();
            }
            pair { first: effect, second: control } = Self::release_effect_and_control_from_assembler(this, assembler);
            // Load the base pointer for the {receiver}. This will always be Smi
            // zero unless we allow on-heap TypedArrays, which is only the case
            // for Chrome. Node and Electron both set this limit to 0. Setting
            // the base to Smi zero here allows the MachineLoweringReducer to
            // optimize away the tricky part of the access later.
            if JSTypedArray::MAX_SIZE_IN_HEAP == 0 {
                base_pointer = JSGraph::zero_constant(Self::jsgraph(this)).to_node_ptr();
            } else {
                effect = TFGraph::new_node_with_3_nodes(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::load_field(
                        Self::simplified(this),
                        &AccessBuilder::for_js_typed_array_base_pointer(),
                    ),
                    receiver,
                    effect,
                    control,
                );
                base_pointer = effect;
            }
            // Load the external pointer for the {receiver}.
            effect = TFGraph::new_node_with_3_nodes(
                Self::graph(this),
                SimplifiedOperatorBuilder::load_field(
                    Self::simplified(this),
                    &AccessBuilder::for_js_typed_array_external_pointer(),
                ),
                receiver,
                effect,
                control,
            );
            external_pointer = effect;
        }
        // See if we can skip the detaching check.
        let is_store = KeyedAccessMode::is_store(keyed_mode);
        let depend_on_detaching =
            CompilationDependencies::depend_on_array_buffer_detaching_protector(Self::dependencies(this));
        let depend_on_mutable: bool = if is_store {
            CompilationDependencies::depend_on_array_buffer_mutable_protector(Self::dependencies(this))
        } else {
            true
        };
        if !depend_on_mutable || !depend_on_detaching {
            // Load the buffer for the {receiver}.
            let buffer: *mut Node = if typed_array.has_value() {
                JSGraph::constant_no_hole_object_ref(
                    Self::jsgraph(this),
                    JSTypedArrayRef::buffer(ArrowOperatorHelper::arrow(&mut typed_array.arrow()), Self::broker(this))
                        .base,
                    Self::broker(this),
                )
            } else {
                effect = TFGraph::new_node_with_3_nodes(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::load_field(
                        Self::simplified(this),
                        &AccessBuilder::for_js_array_buffer_view_buffer(),
                    ),
                    receiver,
                    effect,
                    control,
                );
                effect
            };
            // Deopt if the {buffer} was detached or immutable.
            // Note: A detached buffer leads to megamorphic feedback.
            effect = TFGraph::new_node_with_3_nodes(
                Self::graph(this),
                SimplifiedOperatorBuilder::load_field(
                    Self::simplified(this),
                    &AccessBuilder::for_js_array_buffer_bit_field(),
                ),
                buffer,
                effect,
                control,
            );
            let buffer_bit_field = effect;
            let mut check = TFGraph::new_node(
                Self::graph(this),
                SimplifiedOperatorBuilder::number_equal(Self::simplified(this)),
                TFGraph::new_node_with_2_nodes(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::number_bitwise_and(Self::simplified(this)),
                    buffer_bit_field,
                    JSGraph::constant_no_hole(
                        Self::jsgraph(this),
                        JSArrayBuffer::not_valid_mask(if is_store {
                            TypedArrayAccessMode::Write
                        } else {
                            TypedArrayAccessMode::Read
                        }) as f64,
                    ),
                ),
                JSGraph::zero_constant(Self::jsgraph(this)),
            );
            effect = TFGraph::new_node_with_3_nodes(
                Self::graph(this),
                SimplifiedOperatorBuilder::check_if(
                    Self::simplified(this),
                    DeoptimizeReason::ArrayBufferWasDetached,
                    &FeedbackSource::new(),
                ),
                check,
                effect,
                control,
            );
            // Retain the {buffer} instead of {receiver} to reduce live ranges, unless
            // {receiver} is a constant JSTypedArray (which must stay retained too).
            if !typed_array.has_value() {
                buffer_or_receiver = buffer;
            }
        }
        let mut situation = BuildElementAccessForTypedArrayOrRabGsabTypedArraySituation::BoundsCheckDone;
        let mut check = TNode::<BoolT>::new();
        if (KeyedAccessMode::is_load(keyed_mode) && load_mode_handles_oob(KeyedAccessMode::load_mode(keyed_mode)))
            || (KeyedAccessMode::is_store(keyed_mode)
                && store_mode_ignores_type_array_oob(KeyedAccessMode::store_mode(keyed_mode)))
        {
            // Only check that the {index} is in signed_small range. We do the actual
            // bounds check below and just skip the property access if it's out of
            // bounds for the {receiver}.
            effect = TFGraph::new_node_with_3_nodes(
                Self::graph(this),
                SimplifiedOperatorBuilder::check_smi(Self::simplified(this), &FeedbackSource::new()),
                index,
                effect,
                control,
            );
            index = effect;
            let compare_length = TNode::<Boolean>::unchecked_cast(TFGraph::new_node_with_2_nodes(
                Self::graph(this),
                SimplifiedOperatorBuilder::number_less_than(Self::simplified(this)),
                index,
                length,
            ));
            rt::local!(assembler, JSGraphAssembler);
            {
                let mut t =
                    rt::room!(JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_3);
                rt::temp!(t_2, OptionalFnFunction_18);
                JSGraphAssembler::construct(
                    assembler,
                    Self::broker(this),
                    (*this).jsgraph,
                    Self::zone(this),
                    BranchSemantics::JS,
                    {
                        OptionalFnFunction_18::construct_from_value_2::<
                            JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_3,
                        >(t_2.p(), {
                            t = JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_3 { this_: this };
                            &raw mut t
                        });
                        t_2.live()
                    },
                    false,
                );
            }
            let _assembler = rt::guard(assembler);
            GraphAssembler::initialize_effect_control(assembler as *mut GraphAssembler, effect, control);
            let check_less_than_length =
                JSGraphAssembler::enter_machine_graph::<BoolT, _>(assembler, compare_length, UseInfo::bool());
            let index_int32 = JSGraphAssembler::enter_machine_graph::<Int32T, _>(
                assembler,
                TNode::<Smi>::unchecked_cast(index),
                UseInfo::truncating_word32(),
            );
            let check_non_negative = GraphAssembler::int32_less_than_or_equal(
                assembler as *mut GraphAssembler,
                SloppyTNode::new(GraphAssembler::int32_constant(assembler as *mut GraphAssembler, 0)),
                SloppyTNode::from_t_node(index_int32),
            );
            check = TNode::<BoolT>::unchecked_cast(
                GraphAssembler::word32_and(
                    assembler as *mut GraphAssembler,
                    SloppyTNode::from_t_node_2(check_less_than_length),
                    SloppyTNode::from_t_node_2(check_non_negative),
                )
                .to_node_ptr(),
            );
            pair { first: effect, second: control } = Self::release_effect_and_control_from_assembler(this, assembler);
            situation = BuildElementAccessForTypedArrayOrRabGsabTypedArraySituation::HandleOOB_SmiAndRangeCheckComputed;
        } else {
            // Check that the {index} is in the valid range for the {receiver}.
            effect = TFGraph::new_node_with_4_nodes(
                Self::graph(this),
                SimplifiedOperatorBuilder::check_bounds(
                    Self::simplified(this),
                    &FeedbackSource::new(),
                    bitor(check_bounds_flag::CONVERT_STRING_AND_MINUS_ZERO, check_bounds_flag::ALLOW64_BIT_BOUNDS),
                ),
                index,
                length,
                effect,
                control,
            );
            index = effect;
            situation = BuildElementAccessForTypedArrayOrRabGsabTypedArraySituation::BoundsCheckDone;
        }
        // Access the actual element.
        let external_array_type = get_array_type_from_elements_kind(elements_kind);
        match KeyedAccessMode::access_mode(keyed_mode) {
            AccessMode::Load => {
                // Check if we can return undefined for out-of-bounds loads.
                if matches!(
                    situation,
                    BuildElementAccessForTypedArrayOrRabGsabTypedArraySituation::HandleOOB_SmiAndRangeCheckComputed
                ) {
                    let branch = TFGraph::new_node_node_operator_t_node(
                        Self::graph(this),
                        CommonOperatorBuilder::branch(Self::common(this), BranchHint::True, BranchSemantics::Machine),
                        check,
                        control,
                    );
                    let if_true = TFGraph::new_node_with_node(
                        Self::graph(this),
                        CommonOperatorBuilder::if_true(Self::common(this)),
                        branch,
                    );
                    let mut etrue = effect;
                    // Do a real bounds check against {length}. This is in order to
                    // protect against a potential typer bug leading to the elimination
                    // of the number_less_than above.
                    if FlagValues::TURBO_TYPER_HARDENING.to_value() {
                        etrue = TFGraph::new_node_with_4_nodes(
                            Self::graph(this),
                            SimplifiedOperatorBuilder::check_bounds(
                                Self::simplified(this),
                                &FeedbackSource::new(),
                                flags::bitor(
                                    bitor(
                                        check_bounds_flag::CONVERT_STRING_AND_MINUS_ZERO,
                                        check_bounds_flag::ABORT_ON_OUT_OF_BOUNDS,
                                    ),
                                    check_bounds_flag::ALLOW64_BIT_BOUNDS,
                                ),
                            ),
                            index,
                            length,
                            etrue,
                            if_true,
                        );
                        index = etrue;
                    }
                    // Perform the actual load
                    etrue = TFGraph::new_node_with_6_nodes(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::load_typed_element(
                            Self::simplified(this),
                            &raw const external_array_type,
                        ),
                        buffer_or_receiver,
                        base_pointer,
                        external_pointer,
                        index,
                        etrue,
                        if_true,
                    );
                    let vtrue = etrue;
                    let if_false = TFGraph::new_node_with_node(
                        Self::graph(this),
                        CommonOperatorBuilder::if_false(Self::common(this)),
                        branch,
                    );
                    let efalse = effect;
                    // Materialize undefined for out-of-bounds loads.
                    let vfalse = JSGraph::undefined_constant(Self::jsgraph(this)).to_node_ptr();
                    control = TFGraph::new_node_with_2_nodes(
                        Self::graph(this),
                        CommonOperatorBuilder::merge(Self::common(this), 2),
                        if_true,
                        if_false,
                    );
                    effect = TFGraph::new_node_with_3_nodes(
                        Self::graph(this),
                        CommonOperatorBuilder::effect_phi(Self::common(this), 2),
                        etrue,
                        efalse,
                        control,
                    );
                    value = TFGraph::new_node_with_3_nodes(
                        Self::graph(this),
                        CommonOperatorBuilder::phi(Self::common(this), MachineRepresentation::Tagged, 2),
                        vtrue,
                        vfalse,
                        control,
                    );
                } else {
                    // Perform the actual load.
                    effect = TFGraph::new_node_with_6_nodes(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::load_typed_element(
                            Self::simplified(this),
                            &raw const external_array_type,
                        ),
                        buffer_or_receiver,
                        base_pointer,
                        external_pointer,
                        index,
                        effect,
                        control,
                    );
                    value = effect;
                }
            }
            AccessMode::StoreInLiteral | AccessMode::Define => {
                unreachable!();
            }
            AccessMode::Store => {
                if external_array_type == EXTERNAL_BIGINT64_ARRAY || external_array_type == EXTERNAL_BIG_UINT64_ARRAY {
                    effect = TFGraph::new_node_with_3_nodes(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::speculative_to_bigint(
                            Self::simplified(this),
                            BigIntOperationHint::BigInt,
                            &FeedbackSource::new(),
                        ),
                        value,
                        effect,
                        control,
                    );
                    value = effect;
                } else {
                    // Ensure that the {value} is actually a Number or an Oddball,
                    // and truncate it to a Number appropriately.
                    // TODO(panq): Eliminate the deopt loop introduced by the speculation.
                    effect = TFGraph::new_node_with_3_nodes(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::speculative_to_number(
                            Self::simplified(this),
                            NumberOperationHint::NumberOrOddball,
                            &FeedbackSource::new(),
                        ),
                        value,
                        effect,
                        control,
                    );
                    value = effect;
                }
                // Introduce the appropriate truncation for {value}. Currently we
                // only need to do this for ClamedUint8Array {receiver}s, as the
                // other truncations are implicit in the store_typed_element, but we
                // might want to change that at some point.
                if external_array_type == EXTERNAL_UINT8_CLAMPED_ARRAY {
                    value = TFGraph::new_node_with_node(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::number_to_uint8_clamped(Self::simplified(this)),
                        value,
                    );
                }
                if matches!(
                    situation,
                    BuildElementAccessForTypedArrayOrRabGsabTypedArraySituation::HandleOOB_SmiAndRangeCheckComputed
                ) {
                    // We have to detect OOB stores and handle them without deopt (by
                    // simply not performing them).
                    let branch = TFGraph::new_node_node_operator_t_node(
                        Self::graph(this),
                        CommonOperatorBuilder::branch(Self::common(this), BranchHint::True, BranchSemantics::Machine),
                        check,
                        control,
                    );
                    let if_true = TFGraph::new_node_with_node(
                        Self::graph(this),
                        CommonOperatorBuilder::if_true(Self::common(this)),
                        branch,
                    );
                    let mut etrue = effect;
                    // Do a real bounds check against {length}. This is in order to
                    // protect against a potential typer bug leading to the elimination
                    // of the number_less_than above.
                    if FlagValues::TURBO_TYPER_HARDENING.to_value() {
                        etrue = TFGraph::new_node_with_4_nodes(
                            Self::graph(this),
                            SimplifiedOperatorBuilder::check_bounds(
                                Self::simplified(this),
                                &FeedbackSource::new(),
                                flags::bitor(
                                    bitor(
                                        check_bounds_flag::CONVERT_STRING_AND_MINUS_ZERO,
                                        check_bounds_flag::ABORT_ON_OUT_OF_BOUNDS,
                                    ),
                                    check_bounds_flag::ALLOW64_BIT_BOUNDS,
                                ),
                            ),
                            index,
                            length,
                            etrue,
                            if_true,
                        );
                        index = etrue;
                    }
                    // Perform the actual store.
                    etrue = TFGraph::new_node_with_7_nodes(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::store_typed_element(
                            Self::simplified(this),
                            &raw const external_array_type,
                        ),
                        buffer_or_receiver,
                        base_pointer,
                        external_pointer,
                        index,
                        value,
                        etrue,
                        if_true,
                    );
                    let if_false = TFGraph::new_node_with_node(
                        Self::graph(this),
                        CommonOperatorBuilder::if_false(Self::common(this)),
                        branch,
                    );
                    let efalse = effect;
                    // Just ignore the out-of-bounds write.
                    control = TFGraph::new_node_with_2_nodes(
                        Self::graph(this),
                        CommonOperatorBuilder::merge(Self::common(this), 2),
                        if_true,
                        if_false,
                    );
                    effect = TFGraph::new_node_with_3_nodes(
                        Self::graph(this),
                        CommonOperatorBuilder::effect_phi(Self::common(this), 2),
                        etrue,
                        efalse,
                        control,
                    );
                } else {
                    // Perform the actual store
                    effect = TFGraph::new_node_with_7_nodes(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::store_typed_element(
                            Self::simplified(this),
                            &raw const external_array_type,
                        ),
                        buffer_or_receiver,
                        base_pointer,
                        external_pointer,
                        index,
                        value,
                        effect,
                        control,
                    );
                }
            }
            AccessMode::Has => {
                if matches!(
                    situation,
                    BuildElementAccessForTypedArrayOrRabGsabTypedArraySituation::HandleOOB_SmiAndRangeCheckComputed
                ) {
                    rt::local!(assembler, JSGraphAssembler);
                    {
                        let mut t = rt::room!(
                            JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_4
                        );
                        rt::temp!(t_2, OptionalFnFunction_18);
                        JSGraphAssembler::construct(
                            assembler,
                            Self::broker(this),
                            (*this).jsgraph,
                            Self::zone(this),
                            BranchSemantics::JS,
                            {
                                OptionalFnFunction_18::construct_from_value_2::<JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_4>(t_2.p(), {
                                t = JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_4 { this_: this };
                                &raw mut t
                            });
                                t_2.live()
                            },
                            false,
                        );
                    }
                    let _assembler = rt::guard(assembler);
                    GraphAssembler::initialize_effect_control(assembler as *mut GraphAssembler, effect, control);
                    {
                        rt::temp!(t, IfBuilder1<Boolean, Word32T>);
                        rt::temp!(t_2, function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Boolean>>>);
                        rt::temp!(t_3, function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Boolean>>>);
                        JSGraphAssembler::machine_select_if::<Boolean>(t.p(), assembler, TNode::from_t_node(check));
                        value = IfBuilder1::<Boolean, Word32T>::value::<{ PHI_MACHINE_REPRESENTATION_OF_BOOLEAN as u8 }>(IfBuilder1::expect_true(IfBuilder1::else_(IfBuilder1::<Boolean, Word32T>::then(t.live(), {
                            function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Boolean>>>::construct(t_2.p(), JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_5 { assembler });
                            t_2.live()
                        }), {
                            function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Boolean>>>::construct(t_3.p(), JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_6 { assembler });
                            t_3.live()
                        }))).to_node_ptr();
                    }
                    pair { first: effect, second: control } =
                        Self::release_effect_and_control_from_assembler(this, assembler);
                } else {
                    // For has-property on a typed array, all we need is a bounds check.
                    value = JSGraph::true_constant(Self::jsgraph(this)).to_node_ptr();
                }
            }
        }
        ValueEffectControl::new(value, effect, control)
    }
}
