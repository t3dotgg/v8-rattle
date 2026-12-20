// Copyright 2015 the V8 project authors. All rights reserved.
// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/graph-assembler.cc, src/compiler/graph-assembler.h

use crate::lib::array::{array, array_0, array_0_2};
use crate::lib::functional::{function_6, swap};
use crate::lib::utility::__empty;
use crate::src::base::logging::check;
use crate::src::base::small_vector::SmallVector;
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::codegen::tnode::{TNode, UintPtrT, Word32T, WordT};
use crate::src::common::globals::BranchHint;
use crate::src::compiler::common_operator::{BranchSemantics, CommonOperatorBuilder};
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::graph_assembler::{
    ArrayBufferViewAccessBuilder, GraphAssembler, GraphAssemblerDynamicLabel, GraphAssemblerHelper,
    GraphAssemblerHelper4294967295, GraphAssemblerLabel, GraphAssemblerLabel0, GraphAssemblerLabelType,
    GraphAssemblerLoopScope, JSGraphAssembler, MaybeRabGsabClosure, RestoreEffectControlScope,
    TryComputeStaticElementShiftClosure, TryComputeStaticElementSizeClosure,
};
use crate::src::compiler::linkage::CallDescriptor;
use crate::src::compiler::node::{Control, Effect, Node};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::simplified_operator::{ElementAccess, FieldAccess};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::use_info::UseInfo;
use crate::src::copies::base::small_vector::INLINE_SIZE_4;
use crate::src::objects::contexts::Context;
use crate::src::objects::elements_kind::{
    ElementsKind, elements_kind_to_byte_size, elements_kind_to_shift_size, is_rab_gsab_typed_array_elements_kind,
};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Boolean;
use crate::src::objects::union::Number;
use crate::src::zone::zone_containers::ZoneVector;

impl GraphAssemblerHelper<0> {
    #[inline]
    pub unsafe fn init_node_array_0(reps: *const array_0<MachineRepresentation, 1>) -> array_0_2<*mut Node> {
        array_0_2::<*mut Node> { __elems: [__empty { _empty: 0 }; 8], _of: std::marker::PhantomData }
    }
}

impl GraphAssemblerLabel0 {
    #[inline]
    pub unsafe fn count(this: *mut Self) -> usize { (*this).representations.size() }
}

impl GraphAssemblerDynamicLabel {
    #[inline]
    pub unsafe fn count(this: *mut Self) -> usize {
        <SmallVector<MachineRepresentation, 4>>::size(&raw const (*this).representations)
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        type_: GraphAssemblerLabelType,
        loop_nesting_level: i32,
        reps: *mut SmallVector<MachineRepresentation, 4>,
    ) {
        (*this).is_bound = false;
        (*this).type_ = type_;
        (*this).loop_nesting_level = loop_nesting_level;
        (*this).merged_count = 0;
        GraphAssemblerHelper4294967295::init_node_array(&raw mut (*this).bindings, reps);
        <SmallVector<MachineRepresentation, 4>>::construct_move::<{ INLINE_SIZE_4 }, 4>(
            &raw mut (*this).representations,
            reps,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <SmallVector<MachineRepresentation, 4>>::destroy(&raw mut (*this).representations);
        <SmallVector<*mut Node, 4>>::destroy(&raw mut (*this).bindings);
    }
}

/// Label with statically known count of incoming branches and phis.
impl rt::Destroy for GraphAssemblerDynamicLabel {
    #[inline(always)]
    unsafe fn destroy(this: *mut GraphAssemblerDynamicLabel) { GraphAssemblerDynamicLabel::destroy(this) }
}

/// The internal scope is only here to increment the graph assembler's
/// nesting level prior to `loop_header_label` creation below.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopScopeInternalTagged {
    pub previous_loop_nesting_level: i32,
    pub gasm: *mut GraphAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopScopeInternal {
    pub previous_loop_nesting_level: i32,
    pub gasm: *mut GraphAssembler,
}

impl LoopScopeInternalTagged {
    #[inline]
    pub unsafe fn new(gasm: *mut GraphAssembler) -> Self {
        let this = Self { previous_loop_nesting_level: (*gasm).loop_nesting_level, gasm };
        (*gasm).loop_nesting_level = (*gasm).loop_nesting_level.wrapping_add(1);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*(*this).gasm).loop_nesting_level = (*(*this).gasm).loop_nesting_level.wrapping_sub(1);
    }
}

impl LoopScopeInternal {
    #[inline]
    pub unsafe fn new(gasm: *mut GraphAssembler) -> Self {
        let this = Self { previous_loop_nesting_level: (*gasm).loop_nesting_level, gasm };
        (*gasm).loop_nesting_level = (*gasm).loop_nesting_level.wrapping_add(1);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*(*this).gasm).loop_nesting_level = (*(*this).gasm).loop_nesting_level.wrapping_sub(1);
    }
}

impl GraphAssemblerLoopScope<LoopScopeInternalTagged, 2> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, gasm: *mut GraphAssembler) {
        (*this).internal_scope = LoopScopeInternalTagged::new(gasm);
        (*this).gasm = gasm;
        GraphAssembler::make_loop_label_machine_representation(
            &raw mut (*this).loop_header_label,
            gasm,
            MachineRepresentation::Tagged,
            MachineRepresentation::Tagged,
        );
        // This feature may only be used if it has been enabled.
        ZoneVector::<*mut *mut Node>::push_back(
            &raw mut (*gasm).loop_headers,
            &mut &raw mut (*this).loop_header_label.control,
        );
    }
}

impl GraphAssemblerLoopScope<LoopScopeInternal, 1> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, gasm: *mut GraphAssembler) {
        (*this).internal_scope = LoopScopeInternal::new(gasm);
        (*this).gasm = gasm;
        GraphAssembler::make_loop_label(&raw mut (*this).loop_header_label, gasm, MachineRepresentation::Tagged);
        // This feature may only be used if it has been enabled.
        ZoneVector::<*mut *mut Node>::push_back(
            &raw mut (*gasm).loop_headers,
            &mut &raw mut (*this).loop_header_label.control,
        );
    }
}

impl GraphAssembler {
    /// Create label.
    #[inline]
    pub unsafe fn make_label_for(ret: *mut GraphAssemblerLabel0, this: *mut Self, type_: GraphAssemblerLabelType) {
        let reps_array =
            array_0::<MachineRepresentation, 1> { __elems: [__empty { _empty: 0 }; 1], _of: std::marker::PhantomData };
        *ret = GraphAssemblerLabel0::new(type_, (*this).loop_nesting_level, reps_array);
    }

    #[inline]
    pub unsafe fn make_label_for_machine_representation_machine_representation(
        ret: *mut GraphAssemblerLabel<3>,
        this: *mut Self,
        type_: GraphAssemblerLabelType,
        reps: MachineRepresentation,
        reps_2: MachineRepresentation,
        reps_3: MachineRepresentation,
    ) {
        let reps_array = array::<MachineRepresentation, 3> { __elems: [reps, reps_2, reps_3] };
        *ret = <GraphAssemblerLabel<3>>::new(type_, (*this).loop_nesting_level, reps_array);
    }

    #[inline]
    pub unsafe fn make_label_for_machine_representation_graph_assembler_label_type(
        ret: *mut GraphAssemblerLabel<2>,
        this: *mut Self,
        type_: GraphAssemblerLabelType,
        reps: MachineRepresentation,
        reps_2: MachineRepresentation,
    ) {
        let reps_array = array::<MachineRepresentation, 2> { __elems: [reps, reps_2] };
        *ret = <GraphAssemblerLabel<2>>::new(type_, (*this).loop_nesting_level, reps_array);
    }

    #[inline]
    pub unsafe fn make_label_for_graph_assembler_label_type(
        ret: *mut GraphAssemblerLabel<1>,
        this: *mut Self,
        type_: GraphAssemblerLabelType,
        reps: MachineRepresentation,
    ) {
        let reps_array = array::<MachineRepresentation, 1> { __elems: [reps] };
        *ret = <GraphAssemblerLabel<1>>::new(type_, (*this).loop_nesting_level, reps_array);
    }

    /// Convenience wrapper for creating non-deferred labels.
    #[inline]
    pub unsafe fn make_label(ret: *mut GraphAssemblerLabel0, this: *mut Self) {
        Self::make_label_for(ret, this, GraphAssemblerLabelType::NonDeferred);
    }

    #[inline]
    pub unsafe fn make_label_machine_representation_small_vector(
        ret: *mut GraphAssemblerDynamicLabel,
        this: *mut Self,
        reps: *mut SmallVector<MachineRepresentation, 4>,
    ) {
        {
            rt::temp!(t, SmallVector<MachineRepresentation, 4>);
            <SmallVector<MachineRepresentation, 4>>::construct_copy_machine_representation(t.p(), reps);
            Self::make_label_for_with_reps(ret, this, GraphAssemblerLabelType::NonDeferred, t.live());
        }
    }

    #[inline]
    pub unsafe fn make_label_machine_representation_machine_representation_machine_representation(
        ret: *mut GraphAssemblerLabel<3>,
        this: *mut Self,
        reps: MachineRepresentation,
        reps_2: MachineRepresentation,
        reps_3: MachineRepresentation,
    ) {
        Self::make_label_for_machine_representation_machine_representation(
            ret,
            this,
            GraphAssemblerLabelType::NonDeferred,
            reps,
            reps_2,
            reps_3,
        );
    }

    #[inline]
    pub unsafe fn make_label_machine_representation_machine_representation(
        ret: *mut GraphAssemblerLabel<2>,
        this: *mut Self,
        reps: MachineRepresentation,
        reps_2: MachineRepresentation,
    ) {
        Self::make_label_for_machine_representation_graph_assembler_label_type(
            ret,
            this,
            GraphAssemblerLabelType::NonDeferred,
            reps,
            reps_2,
        );
    }

    #[inline]
    pub unsafe fn make_label_machine_representation(
        ret: *mut GraphAssemblerLabel<1>,
        this: *mut Self,
        reps: MachineRepresentation,
    ) {
        Self::make_label_for_graph_assembler_label_type(ret, this, GraphAssemblerLabelType::NonDeferred, reps);
    }

    /// Convenience wrapper for creating loop labels.
    #[inline]
    pub unsafe fn make_loop_label_machine_representation_machine_representation(
        ret: *mut GraphAssemblerLabel<3>,
        this: *mut Self,
        reps: MachineRepresentation,
        reps_2: MachineRepresentation,
        reps_3: MachineRepresentation,
    ) {
        Self::make_label_for_machine_representation_machine_representation(
            ret,
            this,
            GraphAssemblerLabelType::Loop,
            reps,
            reps_2,
            reps_3,
        );
    }

    #[inline]
    pub unsafe fn make_loop_label_machine_representation(
        ret: *mut GraphAssemblerLabel<2>,
        this: *mut Self,
        reps: MachineRepresentation,
        reps_2: MachineRepresentation,
    ) {
        Self::make_label_for_machine_representation_graph_assembler_label_type(
            ret,
            this,
            GraphAssemblerLabelType::Loop,
            reps,
            reps_2,
        );
    }

    #[inline]
    pub unsafe fn make_loop_label(ret: *mut GraphAssemblerLabel<1>, this: *mut Self, reps: MachineRepresentation) {
        Self::make_label_for_graph_assembler_label_type(ret, this, GraphAssemblerLabelType::Loop, reps);
    }

    /// Convenience wrapper for creating deferred labels.
    #[inline]
    pub unsafe fn make_deferred_label(ret: *mut GraphAssemblerLabel0, this: *mut Self) {
        Self::make_label_for(ret, this, GraphAssemblerLabelType::Deferred);
    }

    #[inline]
    pub unsafe fn make_deferred_label_machine_representation(
        ret: *mut GraphAssemblerLabel<1>,
        this: *mut Self,
        reps: MachineRepresentation,
    ) {
        Self::make_label_for_graph_assembler_label_type(ret, this, GraphAssemblerLabelType::Deferred, reps);
    }

    pub unsafe fn merge_state_graph_assembler_label(this: *mut Self, label: *mut GraphAssemblerLabel0) {
        let _restore_effect_control_scope = rt::scoped(RestoreEffectControlScope::new(this));
        let merged_count = (*label).merged_count as i32;
        let var_count = GraphAssemblerLabel0::count(label);
        let mut var_array =
            array_0_2::<*mut Node> { __elems: [__empty { _empty: 0 }; 8], _of: std::marker::PhantomData };
        let is_loop_exit = (*label).loop_nesting_level != (*this).loop_nesting_level;
        if is_loop_exit {
            // This feature may only be used if it has been enabled.
            // Jumping from loops to loops not supported.
            // Currently only the simple case of jumping one level is supported.
            // Mark this exit to enable loop peeling.
            Self::add_node(
                this,
                TFGraph::new_node_node_operator_control(
                    Self::graph(this),
                    CommonOperatorBuilder::loop_exit(Self::common(this)),
                    Self::control(this),
                    **ZoneVector::<*mut *mut Node>::back_mut(&raw mut (*this).loop_headers),
                ),
            );
            Self::add_node(
                this,
                TFGraph::new_node_control_effect(
                    Self::graph(this),
                    CommonOperatorBuilder::loop_exit_effect(Self::common(this)),
                    Self::effect(this),
                    Self::control(this),
                ),
            );
            for i in 0..var_count {
                *array_0_2::<*mut Node>::index(&raw mut var_array, i) = Self::add_node(
                    this,
                    TFGraph::new_node_control_node(
                        Self::graph(this),
                        CommonOperatorBuilder::loop_exit_value(Self::common(this), MachineRepresentation::Tagged),
                        *array_0_2::<*mut Node>::index(&raw mut var_array, i),
                        Self::control(this),
                    ),
                );
            }
        }
        if GraphAssemblerLabel0::is_loop(label) {
            if merged_count == 0 {
                (*label).control = TFGraph::new_node_control_control(
                    Self::graph(this),
                    CommonOperatorBuilder::loop_(Self::common(this), 2, &FeedbackSource::new()),
                    Self::control(this),
                    Self::control(this),
                );
                (*label).effect = TFGraph::new_node_effect_effect(
                    Self::graph(this),
                    CommonOperatorBuilder::effect_phi(Self::common(this), 2),
                    Self::effect(this),
                    Self::effect(this),
                    (*label).control,
                );
                let terminate = TFGraph::new_node_node_operator_node(
                    Self::graph(this),
                    CommonOperatorBuilder::terminate(Self::common(this)),
                    (*label).effect,
                    (*label).control,
                );
                NodeProperties::merge_control_to_end(Self::graph(this), Self::common(this), terminate);
                for i in 0..var_count {
                    *array_0_2::<*mut Node>::index(&raw mut (*label).bindings, i) =
                        TFGraph::new_node_node_node_operator_3(
                            Self::graph(this),
                            CommonOperatorBuilder::phi(Self::common(this), *(*label).representations.index(i), 2),
                            *array_0_2::<*mut Node>::index(&raw mut var_array, i),
                            *array_0_2::<*mut Node>::index(&raw mut var_array, i),
                            (*label).control,
                        );
                }
            } else {
                Node::replace_input((*label).control, 1, Self::control(this).base.to_node_ptr());
                Node::replace_input((*label).effect, 1, Self::effect(this).base.to_node_ptr());
                for i in 0..var_count {
                    Node::replace_input(
                        *array_0_2::<*mut Node>::index(&raw mut (*label).bindings, i),
                        1,
                        *array_0_2::<*mut Node>::index(&raw mut var_array, i),
                    );
                    check!(!NodeProperties::is_typed(*array_0_2::<*mut Node>::index(&raw mut var_array, i)));
                }
            }
        } else if merged_count == 0 {
            // Just set the control, effect and variables directly.
            (*label).control = Self::control(this).base.to_node_ptr();
            (*label).effect = Self::effect(this).base.to_node_ptr();
            for i in 0..var_count {
                *array_0_2::<*mut Node>::index(&raw mut (*label).bindings, i) =
                    *array_0_2::<*mut Node>::index(&raw mut var_array, i);
            }
        } else if merged_count == 1 {
            // Create merge, effect phi and a phi for each variable.
            (*label).control = TFGraph::new_node_control_node(
                Self::graph(this),
                CommonOperatorBuilder::merge(Self::common(this), 2),
                (*label).control,
                Self::control(this),
            );
            (*label).effect = TFGraph::new_node_effect_node_node(
                Self::graph(this),
                CommonOperatorBuilder::effect_phi(Self::common(this), 2),
                (*label).effect,
                Self::effect(this),
                (*label).control,
            );
            for i in 0..var_count {
                *array_0_2::<*mut Node>::index(&raw mut (*label).bindings, i) = TFGraph::new_node_node_node_operator_3(
                    Self::graph(this),
                    CommonOperatorBuilder::phi(Self::common(this), *(*label).representations.index(i), 2),
                    *array_0_2::<*mut Node>::index(&raw mut (*label).bindings, i),
                    *array_0_2::<*mut Node>::index(&raw mut var_array, i),
                    (*label).control,
                );
            }
        } else {
            // Append to the merge, effect phi and phis.
            Node::append_input(
                (*label).control,
                TFGraph::zone(Self::graph(this)),
                Self::control(this).base.to_node_ptr(),
            );
            NodeProperties::change_op(
                (*label).control,
                CommonOperatorBuilder::merge(Self::common(this), merged_count.wrapping_add(1)),
            );
            Node::replace_input((*label).effect, merged_count, Self::effect(this).base.to_node_ptr());
            Node::append_input((*label).effect, TFGraph::zone(Self::graph(this)), (*label).control);
            NodeProperties::change_op(
                (*label).effect,
                CommonOperatorBuilder::effect_phi(Self::common(this), merged_count.wrapping_add(1)),
            );
            for i in 0..var_count {
                Node::replace_input(
                    *array_0_2::<*mut Node>::index(&raw mut (*label).bindings, i),
                    merged_count,
                    *array_0_2::<*mut Node>::index(&raw mut var_array, i),
                );
                Node::append_input(
                    *array_0_2::<*mut Node>::index(&raw mut (*label).bindings, i),
                    TFGraph::zone(Self::graph(this)),
                    (*label).control,
                );
                NodeProperties::change_op(
                    *array_0_2::<*mut Node>::index(&raw mut (*label).bindings, i),
                    CommonOperatorBuilder::phi(
                        Self::common(this),
                        *(*label).representations.index(i),
                        merged_count.wrapping_add(1),
                    ),
                );
                if NodeProperties::is_typed(*array_0_2::<*mut Node>::index(&raw mut (*label).bindings, i)) {
                    check!(
                        NodeProperties::is_typed(*array_0_2::<*mut Node>::index(&raw mut var_array, i)),
                        c"NodeProperties::IsTyped(var_array[i])"
                    );
                    let old_type =
                        NodeProperties::get_type(*array_0_2::<*mut Node>::index(&raw mut (*label).bindings, i));
                    let new_type = Type::union_(
                        old_type,
                        NodeProperties::get_type(*array_0_2::<*mut Node>::index(&raw mut var_array, i)),
                        TFGraph::zone(Self::graph(this)),
                    );
                    NodeProperties::set_type(*array_0_2::<*mut Node>::index(&raw mut (*label).bindings, i), new_type);
                }
            }
        }
        (*label).merged_count = (*label).merged_count.wrapping_add(1);
    }

    pub unsafe fn merge_state_node_small_vector(
        this: *mut Self,
        label: *mut GraphAssemblerDynamicLabel,
        vars: *mut SmallVector<*mut Node, 4>,
    ) {
        let _restore_effect_control_scope = rt::scoped(RestoreEffectControlScope::new(this));
        let merged_count = (*label).merged_count as i32;
        let var_count = GraphAssemblerDynamicLabel::count(label);
        rt::object!(
            SmallVector<*mut Node, 4>,
            var_array = <SmallVector<*mut Node, 4>>::construct_copy::<{ INLINE_SIZE_4 }>(vars)
        );
        let is_loop_exit = (*label).loop_nesting_level != (*this).loop_nesting_level;
        if is_loop_exit {
            // This feature may only be used if it has been enabled.
            // Jumping from loops to loops not supported.
            // Currently only the simple case of jumping one level is supported.
            // Mark this exit to enable loop peeling.
            Self::add_node(
                this,
                TFGraph::new_node_node_operator_control(
                    Self::graph(this),
                    CommonOperatorBuilder::loop_exit(Self::common(this)),
                    Self::control(this),
                    **ZoneVector::<*mut *mut Node>::back_mut(&raw mut (*this).loop_headers),
                ),
            );
            Self::add_node(
                this,
                TFGraph::new_node_control_effect(
                    Self::graph(this),
                    CommonOperatorBuilder::loop_exit_effect(Self::common(this)),
                    Self::effect(this),
                    Self::control(this),
                ),
            );
            for i in 0..var_count {
                *<SmallVector<*mut Node, 4>>::index_mut(var_array, i) = Self::add_node(
                    this,
                    TFGraph::new_node_control_node(
                        Self::graph(this),
                        CommonOperatorBuilder::loop_exit_value(Self::common(this), MachineRepresentation::Tagged),
                        *<SmallVector<*mut Node, 4>>::index_mut(var_array, i),
                        Self::control(this),
                    ),
                );
            }
        }
        if GraphAssemblerDynamicLabel::is_loop(label) {
            if merged_count == 0 {
                (*label).control = TFGraph::new_node_control_control(
                    Self::graph(this),
                    CommonOperatorBuilder::loop_(Self::common(this), 2, &FeedbackSource::new()),
                    Self::control(this),
                    Self::control(this),
                );
                (*label).effect = TFGraph::new_node_effect_effect(
                    Self::graph(this),
                    CommonOperatorBuilder::effect_phi(Self::common(this), 2),
                    Self::effect(this),
                    Self::effect(this),
                    (*label).control,
                );
                let terminate = TFGraph::new_node_node_operator_node(
                    Self::graph(this),
                    CommonOperatorBuilder::terminate(Self::common(this)),
                    (*label).effect,
                    (*label).control,
                );
                NodeProperties::merge_control_to_end(Self::graph(this), Self::common(this), terminate);
                for i in 0..var_count {
                    *<SmallVector<*mut Node, 4>>::index_mut(&raw mut (*label).bindings, i) =
                        TFGraph::new_node_node_node_operator_3(
                            Self::graph(this),
                            CommonOperatorBuilder::phi(
                                Self::common(this),
                                *<SmallVector<MachineRepresentation, 4>>::index(&raw const (*label).representations, i),
                                2,
                            ),
                            *<SmallVector<*mut Node, 4>>::index_mut(var_array, i),
                            *<SmallVector<*mut Node, 4>>::index_mut(var_array, i),
                            (*label).control,
                        );
                }
            } else {
                Node::replace_input((*label).control, 1, Self::control(this).base.to_node_ptr());
                Node::replace_input((*label).effect, 1, Self::effect(this).base.to_node_ptr());
                for i in 0..var_count {
                    Node::replace_input(
                        *<SmallVector<*mut Node, 4>>::index_mut(&raw mut (*label).bindings, i),
                        1,
                        *<SmallVector<*mut Node, 4>>::index_mut(var_array, i),
                    );
                    check!(!NodeProperties::is_typed(*<SmallVector<*mut Node, 4>>::index_mut(var_array, i)));
                }
            }
        } else if merged_count == 0 {
            // Just set the control, effect and variables directly.
            (*label).control = Self::control(this).base.to_node_ptr();
            (*label).effect = Self::effect(this).base.to_node_ptr();
            for i in 0..var_count {
                *<SmallVector<*mut Node, 4>>::index_mut(&raw mut (*label).bindings, i) =
                    *<SmallVector<*mut Node, 4>>::index_mut(var_array, i);
            }
        } else if merged_count == 1 {
            // Create merge, effect phi and a phi for each variable.
            (*label).control = TFGraph::new_node_control_node(
                Self::graph(this),
                CommonOperatorBuilder::merge(Self::common(this), 2),
                (*label).control,
                Self::control(this),
            );
            (*label).effect = TFGraph::new_node_effect_node_node(
                Self::graph(this),
                CommonOperatorBuilder::effect_phi(Self::common(this), 2),
                (*label).effect,
                Self::effect(this),
                (*label).control,
            );
            for i in 0..var_count {
                *<SmallVector<*mut Node, 4>>::index_mut(&raw mut (*label).bindings, i) =
                    TFGraph::new_node_node_node_operator_3(
                        Self::graph(this),
                        CommonOperatorBuilder::phi(
                            Self::common(this),
                            *<SmallVector<MachineRepresentation, 4>>::index(&raw const (*label).representations, i),
                            2,
                        ),
                        *<SmallVector<*mut Node, 4>>::index_mut(&raw mut (*label).bindings, i),
                        *<SmallVector<*mut Node, 4>>::index_mut(var_array, i),
                        (*label).control,
                    );
            }
        } else {
            // Append to the merge, effect phi and phis.
            Node::append_input(
                (*label).control,
                TFGraph::zone(Self::graph(this)),
                Self::control(this).base.to_node_ptr(),
            );
            NodeProperties::change_op(
                (*label).control,
                CommonOperatorBuilder::merge(Self::common(this), merged_count.wrapping_add(1)),
            );
            Node::replace_input((*label).effect, merged_count, Self::effect(this).base.to_node_ptr());
            Node::append_input((*label).effect, TFGraph::zone(Self::graph(this)), (*label).control);
            NodeProperties::change_op(
                (*label).effect,
                CommonOperatorBuilder::effect_phi(Self::common(this), merged_count.wrapping_add(1)),
            );
            for i in 0..var_count {
                Node::replace_input(
                    *<SmallVector<*mut Node, 4>>::index_mut(&raw mut (*label).bindings, i),
                    merged_count,
                    *<SmallVector<*mut Node, 4>>::index_mut(var_array, i),
                );
                Node::append_input(
                    *<SmallVector<*mut Node, 4>>::index_mut(&raw mut (*label).bindings, i),
                    TFGraph::zone(Self::graph(this)),
                    (*label).control,
                );
                NodeProperties::change_op(
                    *<SmallVector<*mut Node, 4>>::index_mut(&raw mut (*label).bindings, i),
                    CommonOperatorBuilder::phi(
                        Self::common(this),
                        *<SmallVector<MachineRepresentation, 4>>::index(&raw const (*label).representations, i),
                        merged_count.wrapping_add(1),
                    ),
                );
                if NodeProperties::is_typed(*<SmallVector<*mut Node, 4>>::index_mut(&raw mut (*label).bindings, i)) {
                    check!(
                        NodeProperties::is_typed(*<SmallVector<*mut Node, 4>>::index_mut(var_array, i)),
                        c"NodeProperties::IsTyped(var_array[i])"
                    );
                    let old_type = NodeProperties::get_type(*<SmallVector<*mut Node, 4>>::index_mut(
                        &raw mut (*label).bindings,
                        i,
                    ));
                    let new_type = Type::union_(
                        old_type,
                        NodeProperties::get_type(*<SmallVector<*mut Node, 4>>::index_mut(var_array, i)),
                        TFGraph::zone(Self::graph(this)),
                    );
                    NodeProperties::set_type(
                        *<SmallVector<*mut Node, 4>>::index_mut(&raw mut (*label).bindings, i),
                        new_type,
                    );
                }
            }
        }
        (*label).merged_count = (*label).merged_count.wrapping_add(1);
    }

    pub unsafe fn merge_state_number(
        this: *mut Self,
        label: *mut GraphAssemblerLabel<2>,
        vars: TNode<Number>,
        vars_2: TNode<Object>,
    ) {
        let _restore_effect_control_scope = rt::scoped(RestoreEffectControlScope::new(this));
        let merged_count = (*label).merged_count as i32;
        let var_count = <GraphAssemblerLabel<2>>::count(label);
        let mut var_array = array::<*mut Node, 2> { __elems: [vars.to_node_ptr(), vars_2.to_node_ptr()] };
        let is_loop_exit = (*label).loop_nesting_level != (*this).loop_nesting_level;
        if is_loop_exit {
            // This feature may only be used if it has been enabled.
            // Jumping from loops to loops not supported.
            // Currently only the simple case of jumping one level is supported.
            // Mark this exit to enable loop peeling.
            Self::add_node(
                this,
                TFGraph::new_node_node_operator_control(
                    Self::graph(this),
                    CommonOperatorBuilder::loop_exit(Self::common(this)),
                    Self::control(this),
                    **ZoneVector::<*mut *mut Node>::back_mut(&raw mut (*this).loop_headers),
                ),
            );
            Self::add_node(
                this,
                TFGraph::new_node_control_effect(
                    Self::graph(this),
                    CommonOperatorBuilder::loop_exit_effect(Self::common(this)),
                    Self::effect(this),
                    Self::control(this),
                ),
            );
            for i in 0..var_count {
                *array::<*mut Node, 2>::index_mut(&raw mut var_array, i) = Self::add_node(
                    this,
                    TFGraph::new_node_control_node(
                        Self::graph(this),
                        CommonOperatorBuilder::loop_exit_value(Self::common(this), MachineRepresentation::Tagged),
                        *array::<*mut Node, 2>::index_mut(&raw mut var_array, i),
                        Self::control(this),
                    ),
                );
            }
        }
        if <GraphAssemblerLabel<2>>::is_loop(label) {
            if merged_count == 0 {
                (*label).control = TFGraph::new_node_control_control(
                    Self::graph(this),
                    CommonOperatorBuilder::loop_(Self::common(this), 2, &FeedbackSource::new()),
                    Self::control(this),
                    Self::control(this),
                );
                (*label).effect = TFGraph::new_node_effect_effect(
                    Self::graph(this),
                    CommonOperatorBuilder::effect_phi(Self::common(this), 2),
                    Self::effect(this),
                    Self::effect(this),
                    (*label).control,
                );
                let terminate = TFGraph::new_node_node_operator_node(
                    Self::graph(this),
                    CommonOperatorBuilder::terminate(Self::common(this)),
                    (*label).effect,
                    (*label).control,
                );
                NodeProperties::merge_control_to_end(Self::graph(this), Self::common(this), terminate);
                for i in 0..var_count {
                    *array::<*mut Node, 2>::index_mut(&raw mut (*label).bindings, i) =
                        TFGraph::new_node_node_node_operator_3(
                            Self::graph(this),
                            CommonOperatorBuilder::phi(
                                Self::common(this),
                                *array::<MachineRepresentation, 2>::index(&raw const (*label).representations, i),
                                2,
                            ),
                            *array::<*mut Node, 2>::index_mut(&raw mut var_array, i),
                            *array::<*mut Node, 2>::index_mut(&raw mut var_array, i),
                            (*label).control,
                        );
                }
            } else {
                Node::replace_input((*label).control, 1, Self::control(this).base.to_node_ptr());
                Node::replace_input((*label).effect, 1, Self::effect(this).base.to_node_ptr());
                for i in 0..var_count {
                    Node::replace_input(
                        *array::<*mut Node, 2>::index_mut(&raw mut (*label).bindings, i),
                        1,
                        *array::<*mut Node, 2>::index_mut(&raw mut var_array, i),
                    );
                    check!(!NodeProperties::is_typed(*array::<*mut Node, 2>::index_mut(&raw mut var_array, i)));
                }
            }
        } else if merged_count == 0 {
            // Just set the control, effect and variables directly.
            (*label).control = Self::control(this).base.to_node_ptr();
            (*label).effect = Self::effect(this).base.to_node_ptr();
            for i in 0..var_count {
                *array::<*mut Node, 2>::index_mut(&raw mut (*label).bindings, i) =
                    *array::<*mut Node, 2>::index_mut(&raw mut var_array, i);
            }
        } else if merged_count == 1 {
            // Create merge, effect phi and a phi for each variable.
            (*label).control = TFGraph::new_node_control_node(
                Self::graph(this),
                CommonOperatorBuilder::merge(Self::common(this), 2),
                (*label).control,
                Self::control(this),
            );
            (*label).effect = TFGraph::new_node_effect_node_node(
                Self::graph(this),
                CommonOperatorBuilder::effect_phi(Self::common(this), 2),
                (*label).effect,
                Self::effect(this),
                (*label).control,
            );
            for i in 0..var_count {
                *array::<*mut Node, 2>::index_mut(&raw mut (*label).bindings, i) =
                    TFGraph::new_node_node_node_operator_3(
                        Self::graph(this),
                        CommonOperatorBuilder::phi(
                            Self::common(this),
                            *array::<MachineRepresentation, 2>::index(&raw const (*label).representations, i),
                            2,
                        ),
                        *array::<*mut Node, 2>::index_mut(&raw mut (*label).bindings, i),
                        *array::<*mut Node, 2>::index_mut(&raw mut var_array, i),
                        (*label).control,
                    );
            }
        } else {
            // Append to the merge, effect phi and phis.
            Node::append_input(
                (*label).control,
                TFGraph::zone(Self::graph(this)),
                Self::control(this).base.to_node_ptr(),
            );
            NodeProperties::change_op(
                (*label).control,
                CommonOperatorBuilder::merge(Self::common(this), merged_count.wrapping_add(1)),
            );
            Node::replace_input((*label).effect, merged_count, Self::effect(this).base.to_node_ptr());
            Node::append_input((*label).effect, TFGraph::zone(Self::graph(this)), (*label).control);
            NodeProperties::change_op(
                (*label).effect,
                CommonOperatorBuilder::effect_phi(Self::common(this), merged_count.wrapping_add(1)),
            );
            for i in 0..var_count {
                Node::replace_input(
                    *array::<*mut Node, 2>::index_mut(&raw mut (*label).bindings, i),
                    merged_count,
                    *array::<*mut Node, 2>::index_mut(&raw mut var_array, i),
                );
                Node::append_input(
                    *array::<*mut Node, 2>::index_mut(&raw mut (*label).bindings, i),
                    TFGraph::zone(Self::graph(this)),
                    (*label).control,
                );
                NodeProperties::change_op(
                    *array::<*mut Node, 2>::index_mut(&raw mut (*label).bindings, i),
                    CommonOperatorBuilder::phi(
                        Self::common(this),
                        *array::<MachineRepresentation, 2>::index(&raw const (*label).representations, i),
                        merged_count.wrapping_add(1),
                    ),
                );
                if NodeProperties::is_typed(*array::<*mut Node, 2>::index_mut(&raw mut (*label).bindings, i)) {
                    check!(
                        NodeProperties::is_typed(*array::<*mut Node, 2>::index_mut(&raw mut var_array, i)),
                        c"NodeProperties::IsTyped(var_array[i])"
                    );
                    let old_type =
                        NodeProperties::get_type(*array::<*mut Node, 2>::index_mut(&raw mut (*label).bindings, i));
                    let new_type = Type::union_(
                        old_type,
                        NodeProperties::get_type(*array::<*mut Node, 2>::index_mut(&raw mut var_array, i)),
                        TFGraph::zone(Self::graph(this)),
                    );
                    NodeProperties::set_type(
                        *array::<*mut Node, 2>::index_mut(&raw mut (*label).bindings, i),
                        new_type,
                    );
                }
            }
        }
        (*label).merged_count = (*label).merged_count.wrapping_add(1);
    }

    pub unsafe fn merge_state_node_node(
        this: *mut Self,
        label: *mut GraphAssemblerLabel<3>,
        vars: *mut Node,
        vars_2: *mut Node,
        vars_3: *mut Node,
    ) {
        let _restore_effect_control_scope = rt::scoped(RestoreEffectControlScope::new(this));
        let merged_count = (*label).merged_count as i32;
        let var_count = <GraphAssemblerLabel<3>>::count(label);
        let mut var_array = array::<*mut Node, 3> { __elems: [vars, vars_2, vars_3] };
        let is_loop_exit = (*label).loop_nesting_level != (*this).loop_nesting_level;
        if is_loop_exit {
            // This feature may only be used if it has been enabled.
            // Jumping from loops to loops not supported.
            // Currently only the simple case of jumping one level is supported.
            // Mark this exit to enable loop peeling.
            Self::add_node(
                this,
                TFGraph::new_node_node_operator_control(
                    Self::graph(this),
                    CommonOperatorBuilder::loop_exit(Self::common(this)),
                    Self::control(this),
                    **ZoneVector::<*mut *mut Node>::back_mut(&raw mut (*this).loop_headers),
                ),
            );
            Self::add_node(
                this,
                TFGraph::new_node_control_effect(
                    Self::graph(this),
                    CommonOperatorBuilder::loop_exit_effect(Self::common(this)),
                    Self::effect(this),
                    Self::control(this),
                ),
            );
            for i in 0..var_count {
                *array::<*mut Node, 3>::index_mut(&raw mut var_array, i) = Self::add_node(
                    this,
                    TFGraph::new_node_control_node(
                        Self::graph(this),
                        CommonOperatorBuilder::loop_exit_value(Self::common(this), MachineRepresentation::Tagged),
                        *array::<*mut Node, 3>::index_mut(&raw mut var_array, i),
                        Self::control(this),
                    ),
                );
            }
        }
        if <GraphAssemblerLabel<3>>::is_loop(label) {
            if merged_count == 0 {
                (*label).control = TFGraph::new_node_control_control(
                    Self::graph(this),
                    CommonOperatorBuilder::loop_(Self::common(this), 2, &FeedbackSource::new()),
                    Self::control(this),
                    Self::control(this),
                );
                (*label).effect = TFGraph::new_node_effect_effect(
                    Self::graph(this),
                    CommonOperatorBuilder::effect_phi(Self::common(this), 2),
                    Self::effect(this),
                    Self::effect(this),
                    (*label).control,
                );
                let terminate = TFGraph::new_node_node_operator_node(
                    Self::graph(this),
                    CommonOperatorBuilder::terminate(Self::common(this)),
                    (*label).effect,
                    (*label).control,
                );
                NodeProperties::merge_control_to_end(Self::graph(this), Self::common(this), terminate);
                for i in 0..var_count {
                    *array::<*mut Node, 3>::index_mut(&raw mut (*label).bindings, i) =
                        TFGraph::new_node_node_node_operator_3(
                            Self::graph(this),
                            CommonOperatorBuilder::phi(
                                Self::common(this),
                                *array::<MachineRepresentation, 3>::index(&raw const (*label).representations, i),
                                2,
                            ),
                            *array::<*mut Node, 3>::index_mut(&raw mut var_array, i),
                            *array::<*mut Node, 3>::index_mut(&raw mut var_array, i),
                            (*label).control,
                        );
                }
            } else {
                Node::replace_input((*label).control, 1, Self::control(this).base.to_node_ptr());
                Node::replace_input((*label).effect, 1, Self::effect(this).base.to_node_ptr());
                for i in 0..var_count {
                    Node::replace_input(
                        *array::<*mut Node, 3>::index_mut(&raw mut (*label).bindings, i),
                        1,
                        *array::<*mut Node, 3>::index_mut(&raw mut var_array, i),
                    );
                    check!(!NodeProperties::is_typed(*array::<*mut Node, 3>::index_mut(&raw mut var_array, i)));
                }
            }
        } else if merged_count == 0 {
            // Just set the control, effect and variables directly.
            (*label).control = Self::control(this).base.to_node_ptr();
            (*label).effect = Self::effect(this).base.to_node_ptr();
            for i in 0..var_count {
                *array::<*mut Node, 3>::index_mut(&raw mut (*label).bindings, i) =
                    *array::<*mut Node, 3>::index_mut(&raw mut var_array, i);
            }
        } else if merged_count == 1 {
            // Create merge, effect phi and a phi for each variable.
            (*label).control = TFGraph::new_node_control_node(
                Self::graph(this),
                CommonOperatorBuilder::merge(Self::common(this), 2),
                (*label).control,
                Self::control(this),
            );
            (*label).effect = TFGraph::new_node_effect_node_node(
                Self::graph(this),
                CommonOperatorBuilder::effect_phi(Self::common(this), 2),
                (*label).effect,
                Self::effect(this),
                (*label).control,
            );
            for i in 0..var_count {
                *array::<*mut Node, 3>::index_mut(&raw mut (*label).bindings, i) =
                    TFGraph::new_node_node_node_operator_3(
                        Self::graph(this),
                        CommonOperatorBuilder::phi(
                            Self::common(this),
                            *array::<MachineRepresentation, 3>::index(&raw const (*label).representations, i),
                            2,
                        ),
                        *array::<*mut Node, 3>::index_mut(&raw mut (*label).bindings, i),
                        *array::<*mut Node, 3>::index_mut(&raw mut var_array, i),
                        (*label).control,
                    );
            }
        } else {
            // Append to the merge, effect phi and phis.
            Node::append_input(
                (*label).control,
                TFGraph::zone(Self::graph(this)),
                Self::control(this).base.to_node_ptr(),
            );
            NodeProperties::change_op(
                (*label).control,
                CommonOperatorBuilder::merge(Self::common(this), merged_count.wrapping_add(1)),
            );
            Node::replace_input((*label).effect, merged_count, Self::effect(this).base.to_node_ptr());
            Node::append_input((*label).effect, TFGraph::zone(Self::graph(this)), (*label).control);
            NodeProperties::change_op(
                (*label).effect,
                CommonOperatorBuilder::effect_phi(Self::common(this), merged_count.wrapping_add(1)),
            );
            for i in 0..var_count {
                Node::replace_input(
                    *array::<*mut Node, 3>::index_mut(&raw mut (*label).bindings, i),
                    merged_count,
                    *array::<*mut Node, 3>::index_mut(&raw mut var_array, i),
                );
                Node::append_input(
                    *array::<*mut Node, 3>::index_mut(&raw mut (*label).bindings, i),
                    TFGraph::zone(Self::graph(this)),
                    (*label).control,
                );
                NodeProperties::change_op(
                    *array::<*mut Node, 3>::index_mut(&raw mut (*label).bindings, i),
                    CommonOperatorBuilder::phi(
                        Self::common(this),
                        *array::<MachineRepresentation, 3>::index(&raw const (*label).representations, i),
                        merged_count.wrapping_add(1),
                    ),
                );
                if NodeProperties::is_typed(*array::<*mut Node, 3>::index_mut(&raw mut (*label).bindings, i)) {
                    check!(
                        NodeProperties::is_typed(*array::<*mut Node, 3>::index_mut(&raw mut var_array, i)),
                        c"NodeProperties::IsTyped(var_array[i])"
                    );
                    let old_type =
                        NodeProperties::get_type(*array::<*mut Node, 3>::index_mut(&raw mut (*label).bindings, i));
                    let new_type = Type::union_(
                        old_type,
                        NodeProperties::get_type(*array::<*mut Node, 3>::index_mut(&raw mut var_array, i)),
                        TFGraph::zone(Self::graph(this)),
                    );
                    NodeProperties::set_type(
                        *array::<*mut Node, 3>::index_mut(&raw mut (*label).bindings, i),
                        new_type,
                    );
                }
            }
        }
        (*label).merged_count = (*label).merged_count.wrapping_add(1);
    }

    pub unsafe fn merge_state_node_graph_assembler_label(
        this: *mut Self,
        label: *mut GraphAssemblerLabel<1>,
        vars: *mut Node,
    ) {
        let _restore_effect_control_scope = rt::scoped(RestoreEffectControlScope::new(this));
        let merged_count = (*label).merged_count as i32;
        let var_count = <GraphAssemblerLabel<1>>::count(label);
        let mut var_array = array::<*mut Node, 1> { __elems: [vars] };
        let is_loop_exit = (*label).loop_nesting_level != (*this).loop_nesting_level;
        if is_loop_exit {
            // This feature may only be used if it has been enabled.
            // Jumping from loops to loops not supported.
            // Currently only the simple case of jumping one level is supported.
            // Mark this exit to enable loop peeling.
            Self::add_node(
                this,
                TFGraph::new_node_node_operator_control(
                    Self::graph(this),
                    CommonOperatorBuilder::loop_exit(Self::common(this)),
                    Self::control(this),
                    **ZoneVector::<*mut *mut Node>::back_mut(&raw mut (*this).loop_headers),
                ),
            );
            Self::add_node(
                this,
                TFGraph::new_node_control_effect(
                    Self::graph(this),
                    CommonOperatorBuilder::loop_exit_effect(Self::common(this)),
                    Self::effect(this),
                    Self::control(this),
                ),
            );
            for i in 0..var_count {
                *array::<*mut Node, 1>::index_mut(&raw mut var_array, i) = Self::add_node(
                    this,
                    TFGraph::new_node_control_node(
                        Self::graph(this),
                        CommonOperatorBuilder::loop_exit_value(Self::common(this), MachineRepresentation::Tagged),
                        *array::<*mut Node, 1>::index_mut(&raw mut var_array, i),
                        Self::control(this),
                    ),
                );
            }
        }
        if <GraphAssemblerLabel<1>>::is_loop(label) {
            if merged_count == 0 {
                (*label).control = TFGraph::new_node_control_control(
                    Self::graph(this),
                    CommonOperatorBuilder::loop_(Self::common(this), 2, &FeedbackSource::new()),
                    Self::control(this),
                    Self::control(this),
                );
                (*label).effect = TFGraph::new_node_effect_effect(
                    Self::graph(this),
                    CommonOperatorBuilder::effect_phi(Self::common(this), 2),
                    Self::effect(this),
                    Self::effect(this),
                    (*label).control,
                );
                let terminate = TFGraph::new_node_node_operator_node(
                    Self::graph(this),
                    CommonOperatorBuilder::terminate(Self::common(this)),
                    (*label).effect,
                    (*label).control,
                );
                NodeProperties::merge_control_to_end(Self::graph(this), Self::common(this), terminate);
                for i in 0..var_count {
                    *array::<*mut Node, 1>::index_mut(&raw mut (*label).bindings, i) =
                        TFGraph::new_node_node_node_operator_3(
                            Self::graph(this),
                            CommonOperatorBuilder::phi(
                                Self::common(this),
                                *array::<MachineRepresentation, 1>::index(&raw const (*label).representations, i),
                                2,
                            ),
                            *array::<*mut Node, 1>::index_mut(&raw mut var_array, i),
                            *array::<*mut Node, 1>::index_mut(&raw mut var_array, i),
                            (*label).control,
                        );
                }
            } else {
                Node::replace_input((*label).control, 1, Self::control(this).base.to_node_ptr());
                Node::replace_input((*label).effect, 1, Self::effect(this).base.to_node_ptr());
                for i in 0..var_count {
                    Node::replace_input(
                        *array::<*mut Node, 1>::index_mut(&raw mut (*label).bindings, i),
                        1,
                        *array::<*mut Node, 1>::index_mut(&raw mut var_array, i),
                    );
                    check!(!NodeProperties::is_typed(*array::<*mut Node, 1>::index_mut(&raw mut var_array, i)));
                }
            }
        } else if merged_count == 0 {
            // Just set the control, effect and variables directly.
            (*label).control = Self::control(this).base.to_node_ptr();
            (*label).effect = Self::effect(this).base.to_node_ptr();
            for i in 0..var_count {
                *array::<*mut Node, 1>::index_mut(&raw mut (*label).bindings, i) =
                    *array::<*mut Node, 1>::index_mut(&raw mut var_array, i);
            }
        } else if merged_count == 1 {
            // Create merge, effect phi and a phi for each variable.
            (*label).control = TFGraph::new_node_control_node(
                Self::graph(this),
                CommonOperatorBuilder::merge(Self::common(this), 2),
                (*label).control,
                Self::control(this),
            );
            (*label).effect = TFGraph::new_node_effect_node_node(
                Self::graph(this),
                CommonOperatorBuilder::effect_phi(Self::common(this), 2),
                (*label).effect,
                Self::effect(this),
                (*label).control,
            );
            for i in 0..var_count {
                *array::<*mut Node, 1>::index_mut(&raw mut (*label).bindings, i) =
                    TFGraph::new_node_node_node_operator_3(
                        Self::graph(this),
                        CommonOperatorBuilder::phi(
                            Self::common(this),
                            *array::<MachineRepresentation, 1>::index(&raw const (*label).representations, i),
                            2,
                        ),
                        *array::<*mut Node, 1>::index_mut(&raw mut (*label).bindings, i),
                        *array::<*mut Node, 1>::index_mut(&raw mut var_array, i),
                        (*label).control,
                    );
            }
        } else {
            // Append to the merge, effect phi and phis.
            Node::append_input(
                (*label).control,
                TFGraph::zone(Self::graph(this)),
                Self::control(this).base.to_node_ptr(),
            );
            NodeProperties::change_op(
                (*label).control,
                CommonOperatorBuilder::merge(Self::common(this), merged_count.wrapping_add(1)),
            );
            Node::replace_input((*label).effect, merged_count, Self::effect(this).base.to_node_ptr());
            Node::append_input((*label).effect, TFGraph::zone(Self::graph(this)), (*label).control);
            NodeProperties::change_op(
                (*label).effect,
                CommonOperatorBuilder::effect_phi(Self::common(this), merged_count.wrapping_add(1)),
            );
            for i in 0..var_count {
                Node::replace_input(
                    *array::<*mut Node, 1>::index_mut(&raw mut (*label).bindings, i),
                    merged_count,
                    *array::<*mut Node, 1>::index_mut(&raw mut var_array, i),
                );
                Node::append_input(
                    *array::<*mut Node, 1>::index_mut(&raw mut (*label).bindings, i),
                    TFGraph::zone(Self::graph(this)),
                    (*label).control,
                );
                NodeProperties::change_op(
                    *array::<*mut Node, 1>::index_mut(&raw mut (*label).bindings, i),
                    CommonOperatorBuilder::phi(
                        Self::common(this),
                        *array::<MachineRepresentation, 1>::index(&raw const (*label).representations, i),
                        merged_count.wrapping_add(1),
                    ),
                );
                if NodeProperties::is_typed(*array::<*mut Node, 1>::index_mut(&raw mut (*label).bindings, i)) {
                    check!(
                        NodeProperties::is_typed(*array::<*mut Node, 1>::index_mut(&raw mut var_array, i)),
                        c"NodeProperties::IsTyped(var_array[i])"
                    );
                    let old_type =
                        NodeProperties::get_type(*array::<*mut Node, 1>::index_mut(&raw mut (*label).bindings, i));
                    let new_type = Type::union_(
                        old_type,
                        NodeProperties::get_type(*array::<*mut Node, 1>::index_mut(&raw mut var_array, i)),
                        TFGraph::zone(Self::graph(this)),
                    );
                    NodeProperties::set_type(
                        *array::<*mut Node, 1>::index_mut(&raw mut (*label).bindings, i),
                        new_type,
                    );
                }
            }
        }
        (*label).merged_count = (*label).merged_count.wrapping_add(1);
    }

    /// Branch hints are inferred from if_true/if_false deferred states.
    pub unsafe fn branch(
        this: *mut Self,
        condition: *mut Node,
        if_true: *mut GraphAssemblerLabel0,
        if_false: *mut GraphAssemblerLabel0,
    ) {
        let mut hint = BranchHint::None;
        if GraphAssemblerLabel0::is_deferred(if_true) != GraphAssemblerLabel0::is_deferred(if_false) {
            hint = if GraphAssemblerLabel0::is_deferred(if_false) { BranchHint::True } else { BranchHint::False };
        }
        Self::branch_impl_branch_semantics(this, (*this).default_branch_semantics, condition, if_true, if_false, hint);
    }

    pub unsafe fn branch_with_hint_node(
        this: *mut Self,
        condition: *mut Node,
        if_true: *mut GraphAssemblerLabel0,
        if_false: *mut GraphAssemblerLabel0,
        hint: BranchHint,
    ) {
        Self::branch_impl_branch_semantics(this, (*this).default_branch_semantics, condition, if_true, if_false, hint);
    }

    pub unsafe fn machine_branch(
        this: *mut Self,
        condition: TNode<Word32T>,
        if_true: *mut GraphAssemblerLabel0,
        if_false: *mut GraphAssemblerLabel0,
        hint: BranchHint,
    ) {
        Self::branch_impl_branch_semantics(
            this,
            BranchSemantics::Machine,
            condition.to_node_ptr(),
            if_true,
            if_false,
            hint,
        );
    }

    pub unsafe fn branch_impl_branch_semantics(
        this: *mut Self,
        semantics: BranchSemantics,
        condition: *mut Node,
        if_true: *mut GraphAssemblerLabel0,
        if_false: *mut GraphAssemblerLabel0,
        hint: BranchHint,
    ) {
        let branch = TFGraph::new_node_control_node(
            Self::graph(this),
            CommonOperatorBuilder::branch(Self::common(this), hint, semantics),
            condition,
            Self::control(this),
        );
        (*this).control = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_true(Self::common(this)),
            branch,
        );
        Self::merge_state_graph_assembler_label(this, if_true);
        (*this).control = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_false(Self::common(this)),
            branch,
        );
        Self::merge_state_graph_assembler_label(this, if_false);
        (*this).control = std::ptr::null_mut::<Node>();
        (*this).effect = std::ptr::null_mut::<Node>();
    }

    pub unsafe fn goto_graph_assembler_label(this: *mut Self, label: *mut GraphAssemblerLabel0) {
        Self::merge_state_graph_assembler_label(this, label);
        (*this).control = std::ptr::null_mut::<Node>();
        (*this).effect = std::ptr::null_mut::<Node>();
    }

    pub unsafe fn goto_node_small_vector(
        this: *mut Self,
        label: *mut GraphAssemblerDynamicLabel,
        vars: *mut SmallVector<*mut Node, 4>,
    ) {
        {
            rt::temp!(t, SmallVector<*mut Node, 4>);
            <SmallVector<*mut Node, 4>>::construct_copy::<{ INLINE_SIZE_4 }>(t.p(), vars);
            Self::merge_state_node_small_vector(this, label, t.live());
        }
        (*this).control = std::ptr::null_mut::<Node>();
        (*this).effect = std::ptr::null_mut::<Node>();
    }

    pub unsafe fn goto_number(
        this: *mut Self,
        label: *mut GraphAssemblerLabel<2>,
        vars: TNode<Number>,
        vars_2: TNode<Object>,
    ) {
        Self::merge_state_number(this, label, vars, vars_2);
        (*this).control = std::ptr::null_mut::<Node>();
        (*this).effect = std::ptr::null_mut::<Node>();
    }

    pub unsafe fn goto_node(
        this: *mut Self,
        label: *mut GraphAssemblerLabel<3>,
        vars: *mut Node,
        vars_2: *mut Node,
        vars_3: *mut Node,
    ) {
        Self::merge_state_node_node(this, label, vars, vars_2, vars_3);
        (*this).control = std::ptr::null_mut::<Node>();
        (*this).effect = std::ptr::null_mut::<Node>();
    }

    // Control helpers.

    /// {GotoIf(c, l, h)} is equivalent to {branch_with_hint(c, l, templ, h);
    /// Bind(templ)}.
    pub unsafe fn goto_if_with_hint_branch_hint(
        this: *mut Self,
        condition: *mut Node,
        label: *mut GraphAssemblerLabel0,
        hint: BranchHint,
    ) {
        let branch = TFGraph::new_node_control_node(
            Self::graph(this),
            CommonOperatorBuilder::branch(Self::common(this), hint, (*this).default_branch_semantics),
            condition,
            Self::control(this),
        );
        (*this).control = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_true(Self::common(this)),
            branch,
        );
        Self::merge_state_graph_assembler_label(this, label);
        (*this).control = Self::add_node(
            this,
            TFGraph::new_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::if_false(Self::common(this)),
                branch,
            ),
        );
    }

    pub unsafe fn goto_if_with_hint_graph_assembler_dynamic_label(
        this: *mut Self,
        condition: *mut Node,
        label: *mut GraphAssemblerDynamicLabel,
        hint: BranchHint,
        vars: *mut SmallVector<*mut Node, 4>,
    ) {
        let branch = TFGraph::new_node_control_node(
            Self::graph(this),
            CommonOperatorBuilder::branch(Self::common(this), hint, (*this).default_branch_semantics),
            condition,
            Self::control(this),
        );
        (*this).control = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_true(Self::common(this)),
            branch,
        );
        {
            rt::temp!(t, SmallVector<*mut Node, 4>);
            <SmallVector<*mut Node, 4>>::construct_copy::<{ INLINE_SIZE_4 }>(t.p(), vars);
            Self::merge_state_node_small_vector(this, label, t.live());
        }
        (*this).control = Self::add_node(
            this,
            TFGraph::new_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::if_false(Self::common(this)),
                branch,
            ),
        );
    }

    pub unsafe fn goto_if_with_hint_node(
        this: *mut Self,
        condition: *mut Node,
        label: *mut GraphAssemblerLabel<3>,
        hint: BranchHint,
        vars: *mut Node,
        vars_2: *mut Node,
        vars_3: *mut Node,
    ) {
        let branch = TFGraph::new_node_control_node(
            Self::graph(this),
            CommonOperatorBuilder::branch(Self::common(this), hint, (*this).default_branch_semantics),
            condition,
            Self::control(this),
        );
        (*this).control = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_true(Self::common(this)),
            branch,
        );
        Self::merge_state_node_node(this, label, vars, vars_2, vars_3);
        (*this).control = Self::add_node(
            this,
            TFGraph::new_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::if_false(Self::common(this)),
                branch,
            ),
        );
    }

    /// {GotoIfNot(c, l, h)} is equivalent to {branch_with_hint(c, templ, l, h);
    /// Bind(templ)}.
    /// The branch hint refers to the expected outcome of the provided condition,
    /// so {GotoIfNot(..., BranchHint::kTrue)} means "optimize for the case where
    /// the branch is *not* taken".
    pub unsafe fn goto_if_not_with_hint_node(
        this: *mut Self,
        condition: *mut Node,
        label: *mut GraphAssemblerLabel0,
        hint: BranchHint,
    ) {
        let branch = TFGraph::new_node_control_node(
            Self::graph(this),
            CommonOperatorBuilder::branch(Self::common(this), hint, (*this).default_branch_semantics),
            condition,
            Self::control(this),
        );
        (*this).control = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_false(Self::common(this)),
            branch,
        );
        Self::merge_state_graph_assembler_label(this, label);
        (*this).control = Self::add_node(
            this,
            TFGraph::new_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::if_true(Self::common(this)),
                branch,
            ),
        );
    }

    /// {GotoIf(c, l)} is equivalent to {Branch(c, l, templ);Bind(templ)}.
    pub unsafe fn goto_if_2(this: *mut Self, condition: *mut Node, label: *mut GraphAssemblerLabel0) {
        let hint: BranchHint =
            if GraphAssemblerLabel0::is_deferred(label) { BranchHint::False } else { BranchHint::None };
        Self::goto_if_with_hint_branch_hint(this, condition, label, hint);
    }

    pub unsafe fn goto_if_graph_assembler_dynamic_label(
        this: *mut Self,
        condition: *mut Node,
        label: *mut GraphAssemblerDynamicLabel,
        vars: *mut SmallVector<*mut Node, 4>,
    ) {
        let hint: BranchHint =
            if GraphAssemblerDynamicLabel::is_deferred(label) { BranchHint::False } else { BranchHint::None };
        {
            rt::temp!(t, SmallVector<*mut Node, 4>);
            <SmallVector<*mut Node, 4>>::construct_copy::<{ INLINE_SIZE_4 }>(t.p(), vars);
            Self::goto_if_with_hint_graph_assembler_dynamic_label(this, condition, label, hint, t.live());
        }
    }

    pub unsafe fn goto_if_node(
        this: *mut Self,
        condition: *mut Node,
        label: *mut GraphAssemblerLabel<3>,
        vars: *mut Node,
        vars_2: *mut Node,
        vars_3: *mut Node,
    ) {
        let hint: BranchHint =
            if <GraphAssemblerLabel<3>>::is_deferred(label) { BranchHint::False } else { BranchHint::None };
        Self::goto_if_with_hint_node(this, condition, label, hint, vars, vars_2, vars_3);
    }

    /// {GotoIfNot(c, l)} is equivalent to {Branch(c, templ, l);Bind(templ)}.
    pub unsafe fn goto_if_not_node(this: *mut Self, condition: *mut Node, label: *mut GraphAssemblerLabel0) {
        let hint: BranchHint =
            if GraphAssemblerLabel0::is_deferred(label) { BranchHint::True } else { BranchHint::None };
        Self::goto_if_not_with_hint_node(this, condition, label, hint);
    }

    pub unsafe fn call_object(
        this: *mut Self,
        call_descriptor: *const CallDescriptor,
        first_arg: *mut Node,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Context>,
    ) -> TNode<Object> {
        let op = CommonOperatorBuilder::call(Self::common(this), call_descriptor);
        Self::call_operator_object(this, op, first_arg, args, args_2, args_3, args_4, args_5)
    }

    pub unsafe fn call_node(
        this: *mut Self,
        call_descriptor: *const CallDescriptor,
        first_arg: *mut Node,
        args: *mut Node,
    ) -> TNode<Object> {
        let op = CommonOperatorBuilder::call(Self::common(this), call_descriptor);
        Self::call_operator_node(this, op, first_arg, args)
    }

    pub unsafe fn call_operator_object(
        this: *mut Self,
        op: *const Operator,
        first_arg: *mut Node,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Context>,
    ) -> TNode<Object> {
        let mut args_array: [*mut Node; 8] = [
            first_arg,
            args.to_node_ptr(),
            args_2.to_node_ptr(),
            args_3.to_node_ptr(),
            args_4.to_node_ptr(),
            args_5.to_node_ptr(),
            Self::effect(this).base.to_node_ptr(),
            Self::control(this).base.to_node_ptr(),
        ];
        let size = ((1usize + 5) as i32)
            .wrapping_add(Operator::effect_input_count(op))
            .wrapping_add(Operator::control_input_count(op));
        Self::call_operator_i32(this, op, size, &raw mut args_array as *mut *mut Node)
    }

    pub unsafe fn call_operator_node(
        this: *mut Self,
        op: *const Operator,
        first_arg: *mut Node,
        args: *mut Node,
    ) -> TNode<Object> {
        let mut args_array: [*mut Node; 4] =
            [first_arg, args, Self::effect(this).base.to_node_ptr(), Self::control(this).base.to_node_ptr()];
        let size = ((1usize + 1) as i32)
            .wrapping_add(Operator::effect_input_count(op))
            .wrapping_add(Operator::control_input_count(op));
        Self::call_operator_i32(this, op, size, &raw mut args_array as *mut *mut Node)
    }
}

/// TODO(jgruber): Currently IfBuilder0 and IfBuilder1 are implemented as
/// separate classes. If, in the future, we encounter additional use cases that
/// return more than 1 value, we should merge these back into a single variadic
/// implementation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IfBuilder0 {
    pub gasm: *mut JSGraphAssembler,
    pub cond: TNode<Boolean>,
    pub negate_cond: bool,
    pub initial_effect: Effect,
    pub initial_control: Control,
    pub hint: BranchHint,
    pub then_body: function_6,
    pub else_body: function_6,
}

impl IfBuilder0 {
    #[inline]
    pub unsafe fn new(gasm: *mut JSGraphAssembler, cond: TNode<Boolean>, negate_cond: bool) -> Self {
        Self {
            gasm,
            cond,
            negate_cond,
            initial_effect: GraphAssembler::effect(gasm as *const GraphAssembler),
            initial_control: GraphAssembler::control(gasm as *const GraphAssembler),
            hint: BranchHint::None,
            then_body: function_6::new(),
            else_body: function_6::new(),
        }
    }

    #[inline]
    pub unsafe fn expect_true(this: *mut Self) -> *mut Self {
        (*this).hint = BranchHint::True;
        this
    }

    #[inline]
    pub unsafe fn expect_false(this: *mut Self) -> *mut Self {
        (*this).hint = BranchHint::False;
        this
    }

    #[inline]
    pub unsafe fn then(this: *mut Self, body: *const function_6) -> *mut Self {
        function_6::assign(&raw mut (*this).then_body, body);
        this
    }

    #[inline]
    pub unsafe fn else_(this: *mut Self, body: *const function_6) -> *mut Self {
        function_6::assign(&raw mut (*this).else_body, body);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        {
            // Ensure correct usage: effect/control must not have been modified while
            // the IfBuilder0 instance is alive.
            // Unlike IfBuilder1, this supports an empty then or else body. This is
            // possible since the merge does not take any value inputs.
            if (*this).negate_cond {
                swap::<function_6>(&raw mut (*this).then_body, &raw mut (*this).else_body);
            }
            rt::local!(if_true, GraphAssemblerLabel0);
            if matches!((*this).hint, BranchHint::False) {
                GraphAssembler::make_deferred_label(if_true, (*this).gasm as *mut GraphAssembler);
            } else {
                GraphAssembler::make_label(if_true, (*this).gasm as *mut GraphAssembler);
            }
            rt::local!(if_false, GraphAssemblerLabel0);
            if matches!((*this).hint, BranchHint::True) {
                GraphAssembler::make_deferred_label(if_false, (*this).gasm as *mut GraphAssembler);
            } else {
                GraphAssembler::make_label(if_false, (*this).gasm as *mut GraphAssembler);
            }
            rt::local!(GraphAssemblerLabel0, merge = GraphAssembler::make_label((*this).gasm as *mut GraphAssembler));
            if !matches!((*this).hint, BranchHint::None) {
                GraphAssembler::branch_with_hint_node(
                    (*this).gasm as *mut GraphAssembler,
                    (*this).cond.to_node_ptr(),
                    if_true,
                    if_false,
                    (*this).hint,
                );
            } else {
                GraphAssembler::branch(
                    (*this).gasm as *mut GraphAssembler,
                    (*this).cond.to_node_ptr(),
                    if_true,
                    if_false,
                );
            }
            GraphAssembler::bind::<0, array_0_2<*mut Node>, array_0<MachineRepresentation, 1>>(
                (*this).gasm as *mut GraphAssembler,
                if_true,
            );
            if function_6::to_bool(&raw const (*this).then_body) {
                function_6::call(&raw const (*this).then_body);
            }
            if GraphAssembler::has_active_block((*this).gasm as *const GraphAssembler) {
                GraphAssembler::goto_graph_assembler_label((*this).gasm as *mut GraphAssembler, merge);
            }
            GraphAssembler::bind::<0, array_0_2<*mut Node>, array_0<MachineRepresentation, 1>>(
                (*this).gasm as *mut GraphAssembler,
                if_false,
            );
            if function_6::to_bool(&raw const (*this).else_body) {
                function_6::call(&raw const (*this).else_body);
            }
            if GraphAssembler::has_active_block((*this).gasm as *const GraphAssembler) {
                GraphAssembler::goto_graph_assembler_label((*this).gasm as *mut GraphAssembler, merge);
            }
            GraphAssembler::bind::<0, array_0_2<*mut Node>, array_0<MachineRepresentation, 1>>(
                (*this).gasm as *mut GraphAssembler,
                merge,
            );
        }
        function_6::destroy(&raw mut (*this).else_body);
        function_6::destroy(&raw mut (*this).then_body);
    }
}

impl rt::Destroy for IfBuilder0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut IfBuilder0) { IfBuilder0::destroy(this) }
}

impl JSGraphAssembler {
    #[inline]
    pub unsafe fn load_element(
        this: *mut Self,
        access: *const ElementAccess,
        object: TNode<HeapObject>,
        index: TNode<Number>,
    ) -> TNode<Object> {
        // TODO(jgruber): Investigate issues on ptr compression bots and enable.
        // DCHECK(IsMachineRepresentationOf<T>(
        //     access.machine_type.representation()));
        TNode::unchecked_cast(Self::load_element_node(this, access, object.to_node_ptr(), index.to_node_ptr()))
    }

    #[inline]
    pub unsafe fn machine_select(
        this: *mut Self,
        cond: TNode<Word32T>,
        true_value: TNode<UintPtrT>,
        false_value: TNode<UintPtrT>,
        hint: BranchHint,
    ) -> TNode<UintPtrT> {
        TNode::<UintPtrT>::unchecked_cast(GraphAssembler::add_node(
            this as *mut GraphAssembler,
            TFGraph::new_node_uint_ptr_t(
                GraphAssembler::graph(this as *const GraphAssembler),
                CommonOperatorBuilder::select(
                    GraphAssembler::common(this as *const GraphAssembler),
                    WordT::MACHINE_REPRESENTATION,
                    hint,
                    BranchSemantics::Machine,
                ),
                cond,
                true_value,
                false_value,
            ),
        ))
    }
}

impl MaybeRabGsabClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, e: ElementsKind) -> bool { !is_rab_gsab_typed_array_elements_kind(e) }
}

impl TryComputeStaticElementShiftClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, e: ElementsKind) -> bool { elements_kind_to_shift_size(e) == (*this).shift }
}

impl TryComputeStaticElementSizeClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, e: ElementsKind) -> bool { elements_kind_to_byte_size(e) == (*this).size }
}

impl ArrayBufferViewAccessBuilder {
    #[inline]
    pub unsafe fn machine_load_field(
        this: *mut Self,
        access: *const FieldAccess,
        object: TNode<HeapObject>,
        use_info: *const UseInfo,
    ) -> TNode<UintPtrT> {
        JSGraphAssembler::enter_machine_graph::<UintPtrT, UintPtrT>(
            (*this).assembler,
            JSGraphAssembler::load_field::<UintPtrT>((*this).assembler, access, object),
            *use_info,
        )
    }
}
