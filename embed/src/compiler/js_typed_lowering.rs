// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/js-typed-lowering.cc, src/compiler/js-typed-lowering.h
// What libv8.so has in another form than src/compiler/js_typed_lowering.rs, or alone.

use super::*;
use crate::lib::functional::__policy_func;
use crate::lib::optional::OptionalFnFunction_18;

impl JSTypedLowering {
    pub unsafe fn reduce_js_equal(this: *mut Self, node: *mut Node) -> Reduction {
        let mut r = JSBinopReduction::new(this, node);
        if JSBinopReduction::both_inputs_are(&raw mut r, Type::unique_name()) {
            return JSBinopReduction::change_to_pure_operator(
                &raw mut r,
                SimplifiedOperatorBuilder::reference_equal(Self::simplified(this)),
                Type::any(),
            );
        }
        if JSBinopReduction::is_internalized_string_compare_operation(&raw mut r) {
            JSBinopReduction::check_inputs_to_internalized_string(&raw mut r);
            return JSBinopReduction::change_to_pure_operator(
                &raw mut r,
                SimplifiedOperatorBuilder::reference_equal(Self::simplified(this)),
                Type::any(),
            );
        }
        if JSBinopReduction::both_inputs_are(&raw mut r, Type::string()) {
            return JSBinopReduction::change_to_pure_operator(
                &raw mut r,
                SimplifiedOperatorBuilder::string_equal(Self::simplified(this)),
                Type::any(),
            );
        }
        if JSBinopReduction::both_inputs_are(&raw mut r, Type::boolean()) {
            return JSBinopReduction::change_to_pure_operator(
                &raw mut r,
                SimplifiedOperatorBuilder::reference_equal(Self::simplified(this)),
                Type::any(),
            );
        }
        if JSBinopReduction::both_inputs_are(&raw mut r, Type::receiver()) {
            return JSBinopReduction::change_to_pure_operator(
                &raw mut r,
                SimplifiedOperatorBuilder::reference_equal(Self::simplified(this)),
                Type::any(),
            );
        }
        if JSBinopReduction::one_input_is(&raw mut r, Type::null_or_undefined()) {
            AdvancedReducer::relax_effects_and_controls(this as *mut AdvancedReducer, node);
            Node::remove_input(
                node,
                if JSBinopReduction::left_input_is(&raw mut r, Type::null_or_undefined()) { 0 } else { 1 },
            );
            Node::trim_input_count(node, 1);
            NodeProperties::change_op(node, SimplifiedOperatorBuilder::object_is_undetectable(Self::simplified(this)));
            return Reducer::changed(node);
        }
        if JSBinopReduction::both_inputs_are(&raw mut r, Type::signed32())
            || JSBinopReduction::both_inputs_are(&raw mut r, Type::unsigned32())
        {
            return JSBinopReduction::change_to_pure_operator(
                &raw mut r,
                SimplifiedOperatorBuilder::number_equal(Self::simplified(this)),
                Type::any(),
            );
        } else if JSBinopReduction::both_inputs_are(&raw mut r, Type::number()) {
            return JSBinopReduction::change_to_pure_operator(
                &raw mut r,
                SimplifiedOperatorBuilder::number_equal(Self::simplified(this)),
                Type::any(),
            );
        } else if JSBinopReduction::is_receiver_compare_operation(&raw mut r) {
            JSBinopReduction::check_inputs_to_receiver(&raw mut r);
            return JSBinopReduction::change_to_pure_operator(
                &raw mut r,
                SimplifiedOperatorBuilder::reference_equal(Self::simplified(this)),
                Type::any(),
            );
        } else if JSBinopReduction::is_receiver_or_null_or_undefined_compare_operation(&raw mut r) {
            // Check that both inputs are Receiver, Null or Undefined.
            JSBinopReduction::check_inputs_to_receiver_or_null_or_undefined(&raw mut r);
            // If one side is known to be a detectable receiver now, we
            // can simply perform reference equality here, since this
            // known detectable receiver is going to only match itself.
            if JSBinopReduction::one_input_is(&raw mut r, Type::detectable_receiver()) {
                return JSBinopReduction::change_to_pure_operator(
                    &raw mut r,
                    SimplifiedOperatorBuilder::reference_equal(Self::simplified(this)),
                    Type::any(),
                );
            }
            // Known that both sides are Receiver, Null or Undefined, the
            // abstract equality operation can be performed like this:
            //
            // if left == undefined || left == null
            //    then object_is_undetectable(right)
            // else if right == undefined || right == null
            //    then object_is_undetectable(left)
            // else reference_equal(left, right)

            rt::object!(
                gasm = JSGraphAssembler::construct(
                    Self::broker(this),
                    Self::jsgraph(this),
                    MachineGraph::zone(Self::jsgraph(this) as *const MachineGraph),
                    BranchSemantics::JS,
                    &mut rt::scoped(OptionalFnFunction_18::from_nullopt_t(NULLOPT)).0,
                    false
                )
            );
            GraphAssembler::initialize_effect_control(
                gasm as *mut GraphAssembler,
                JSBinopReduction::effect(&raw mut r),
                JSBinopReduction::control(&raw mut r),
            );
            let lhs = TNode::<Object>::unchecked_cast(JSBinopReduction::left(&raw mut r));
            let rhs = TNode::<Object>::unchecked_cast(JSBinopReduction::right(&raw mut r));
            let mut done = rt::room!(GraphAssemblerLabel<1>);
            GraphAssembler::make_label_with_rep(
                &raw mut done,
                gasm as *mut GraphAssembler,
                MachineRepresentation::Tagged,
            );
            let mut check_undetectable = rt::room!(GraphAssemblerLabel<1>);
            GraphAssembler::make_label_with_rep(
                &raw mut check_undetectable,
                gasm as *mut GraphAssembler,
                MachineRepresentation::Tagged,
            );
            GraphAssembler::goto_if(
                gasm as *mut GraphAssembler,
                JSGraphAssembler::reference_equal(
                    gasm,
                    lhs,
                    TNode::from_t_node_undefined(JSGraphAssembler::undefined_constant(gasm)),
                )
                .to_node_ptr(),
                &raw mut check_undetectable,
                rhs,
            );
            GraphAssembler::goto_if(
                gasm as *mut GraphAssembler,
                JSGraphAssembler::reference_equal(
                    gasm,
                    lhs,
                    TNode::<Object>::from_t_node_null(JSGraphAssembler::null_constant(gasm)),
                )
                .to_node_ptr(),
                &raw mut check_undetectable,
                rhs,
            );
            GraphAssembler::goto_if(
                gasm as *mut GraphAssembler,
                JSGraphAssembler::reference_equal(
                    gasm,
                    rhs,
                    TNode::from_t_node_undefined(JSGraphAssembler::undefined_constant(gasm)),
                )
                .to_node_ptr(),
                &raw mut check_undetectable,
                lhs,
            );
            GraphAssembler::goto_if(
                gasm as *mut GraphAssembler,
                JSGraphAssembler::reference_equal(
                    gasm,
                    rhs,
                    TNode::<Object>::from_t_node_null(JSGraphAssembler::null_constant(gasm)),
                )
                .to_node_ptr(),
                &raw mut check_undetectable,
                lhs,
            );
            GraphAssembler::goto(
                gasm as *mut GraphAssembler,
                &raw mut done,
                JSGraphAssembler::reference_equal(gasm, lhs, rhs),
            );
            GraphAssembler::bind(gasm as *mut GraphAssembler, &raw mut check_undetectable);
            GraphAssembler::goto(
                gasm as *mut GraphAssembler,
                &raw mut done,
                JSGraphAssembler::object_is_undetectable(
                    gasm,
                    GraphAssemblerLabel::phi_at_as(&raw mut check_undetectable, 0),
                ),
            );
            GraphAssembler::bind(gasm as *mut GraphAssembler, &raw mut done);
            let value = GraphAssemblerLabel::phi_at(&raw mut done, 0);
            AdvancedReducer::replace_with_value(
                this as *mut AdvancedReducer,
                node,
                value,
                GraphAssembler::effect(gasm as *const GraphAssembler).base.to_node_ptr(),
                GraphAssembler::control(gasm as *const GraphAssembler).base.to_node_ptr(),
            );
            return AdvancedReducer::replace(value);
        } else if JSBinopReduction::is_string_compare_operation(&raw mut r) {
            JSBinopReduction::check_inputs_to_string(&raw mut r);
            return JSBinopReduction::change_to_pure_operator(
                &raw mut r,
                SimplifiedOperatorBuilder::string_equal(Self::simplified(this)),
                Type::any(),
            );
        } else if JSBinopReduction::is_symbol_compare_operation(&raw mut r) {
            JSBinopReduction::check_inputs_to_symbol(&raw mut r);
            return JSBinopReduction::change_to_pure_operator(
                &raw mut r,
                SimplifiedOperatorBuilder::reference_equal(Self::simplified(this)),
                Type::any(),
            );
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_js_has_context_extension(this: *mut Self, node: *mut Node) -> Reduction {
        let depth = *op_parameter::<usize, OpEqualTo<usize>, OpHash<usize>>(Node::op(node));
        let effect = NodeProperties::get_effect_input(node, 0);
        let mut context = TNode::<Context>::unchecked_cast(NodeProperties::get_context_input(node));
        let control = NodeProperties::get_control_input(node, 0);
        rt::object!(
            gasm = JSGraphAssembler::construct(
                Self::broker(this),
                (*this).jsgraph,
                MachineGraph::zone((*this).jsgraph as *const MachineGraph),
                BranchSemantics::JS,
                &mut rt::scoped(OptionalFnFunction_18::from_nullopt_t(NULLOPT)).0,
                false
            )
        );
        GraphAssembler::initialize_effect_control(gasm as *mut GraphAssembler, effect, control);
        for _ in 0..depth {
            context = JSGraphAssembler::load_field::<Context>(
                gasm,
                &AccessBuilder::for_context_slot_known_pointer(ContextField::PREVIOUS_INDEX as usize),
                TNode::from_t_node_context(context),
            );
        }
        let scope_info = JSGraphAssembler::load_field::<ScopeInfo>(
            gasm,
            &AccessBuilder::for_context_slot(ContextField::SCOPE_INFO_INDEX as usize),
            TNode::from_t_node_context(context),
        );
        let scope_info_flags = JSGraphAssembler::enter_machine_graph::<Word32T, _>(
            gasm,
            JSGraphAssembler::load_field::<Word32T>(
                gasm,
                &AccessBuilder::for_scope_info_flags(),
                TNode::from_t_node_scope_info(scope_info),
            ),
            UseInfo::truncating_word32(),
        );
        let flags_masked = GraphAssembler::word32_and(
            gasm as *mut GraphAssembler,
            SloppyTNode::from_t_node(scope_info_flags),
            SloppyTNode::from_t_node_2(GraphAssembler::uint32_constant(
                gasm as *mut GraphAssembler,
                <BitField<bool, 25, 1>>::MASK_BOOL,
            )),
        );
        let no_extension = TNode::<Word32T>::from_t_node(GraphAssembler::word32_equal(
            gasm as *mut GraphAssembler,
            SloppyTNode::from_t_node(flags_masked),
            SloppyTNode::from_t_node_2(GraphAssembler::uint32_constant(gasm as *mut GraphAssembler, 0)),
        ));
        let has_extension = TNode::<Word32T>::from_t_node(GraphAssembler::word32_equal(
            gasm as *mut GraphAssembler,
            SloppyTNode::from_t_node(no_extension),
            SloppyTNode::from_t_node_2(GraphAssembler::uint32_constant(gasm as *mut GraphAssembler, 0)),
        ));
        let has_extension_boolean = JSGraphAssembler::exit_machine_graph::<Boolean, _>(
            gasm,
            has_extension,
            MachineRepresentation::Bit,
            Type::boolean(),
        );
        AdvancedReducer::replace_with_value(
            this as *mut AdvancedReducer,
            node,
            has_extension_boolean.to_node_ptr(),
            GraphAssembler::effect(gasm as *const GraphAssembler).base.to_node_ptr(),
            GraphAssembler::control(gasm as *const GraphAssembler).base.to_node_ptr(),
        );
        Reducer::changed(node)
    }

    pub unsafe fn reduce_js_load_context(this: *mut Self, node: *mut Node) -> Reduction {
        let access = context_access_of(Node::op(node));
        let effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        rt::object!(
            gasm = JSGraphAssembler::construct(
                Self::broker(this),
                Self::jsgraph(this),
                MachineGraph::zone(Self::jsgraph(this) as *const MachineGraph),
                BranchSemantics::JS,
                &mut rt::scoped(OptionalFnFunction_18::from_nullopt_t(NULLOPT)).0,
                false
            )
        );
        GraphAssembler::initialize_effect_control(gasm as *mut GraphAssembler, effect, control);
        let mut context = TNode::<Context>::unchecked_cast(NodeProperties::get_context_input(node));
        let mut i: usize = 0;
        while i < (*access).depth() {
            context = JSGraphAssembler::load_field::<Context>(
                gasm,
                &AccessBuilder::for_context_slot_known_pointer(ContextField::PREVIOUS_INDEX as usize),
                TNode::from_t_node_context(context),
            );
            i += 1;
        }
        let mut value = JSGraphAssembler::load_field::<Object>(
            gasm,
            &AccessBuilder::for_context_slot((*access).index()),
            TNode::from_t_node_context(context),
        );
        let result: TNode<Object> = {
            rt::temp!(t, IfBuilder1<Object, Boolean>);
            rt::temp!(t_2, function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>>>);
            rt::temp!(t_3, function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>>>);
            JSGraphAssembler::select_if::<Object>(t.p(), gasm, JSGraphAssembler::object_is_smi(gasm, value));
            IfBuilder1::<Object, Boolean>::value::<{ PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 }>(IfBuilder1::else_(
                IfBuilder1::<Object, Boolean>::then(t.live(), {
                    function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>>>::construct(
                        t_2.p(),
                        JSTypedLoweringReduceJSLoadContextClosure_2 { value: &raw mut value },
                    );
                    t_2.live()
                }),
                {
                    function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>>>::construct(
                        t_3.p(),
                        JSTypedLoweringReduceJSLoadContextClosure_3 { gasm, value: &raw mut value },
                    );
                    t_3.live()
                },
            ))
        };
        AdvancedReducer::replace_with_value(
            this as *mut AdvancedReducer,
            node,
            result.to_node_ptr(),
            GraphAssembler::effect(gasm as *const GraphAssembler).base.to_node_ptr(),
            GraphAssembler::control(gasm as *const GraphAssembler).base.to_node_ptr(),
        );
        Reducer::changed(node)
    }
}

impl JSTypedLoweringReduceJSLoadContextClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Object> {
        let value_map = JSGraphAssembler::load_map((*this).gasm, TNode::unchecked_cast((*(*this).value).to_node_ptr()));
        {
            rt::temp!(t, IfBuilder1<Object, Boolean>);
            rt::temp!(t_2, function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>>>);
            rt::temp!(t_3, function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>>>);
            JSGraphAssembler::select_if::<Object>(
                t.p(),
                (*this).gasm,
                JSGraphAssembler::is_context_cell_map((*this).gasm, TNode::from_t_node_map(value_map)),
            );
            IfBuilder1::<Object, Boolean>::value::<{ PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 }>(
                IfBuilder1::expect_false(IfBuilder1::else_(
                    IfBuilder1::<Object, Boolean>::then(t.live(), {
                        function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>>>::construct(
                            t_2.p(),
                            JSTypedLoweringReduceJSLoadContextClosure_4 { value: (*this).value, gasm: (*this).gasm },
                        );
                        t_2.live()
                    }),
                    {
                        function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>>>::construct(
                            t_3.p(),
                            JSTypedLoweringReduceJSLoadContextClosure_6 { value: (*this).value },
                        );
                        t_3.live()
                    },
                )),
            )
        }
    }
}

impl JSTypedLoweringReduceJSLoadContextClosure_4 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Object> {
        let mut heap_value = TNode::<HeapObject>::unchecked_cast((*(*this).value).to_node_ptr());
        let mut state =
            JSGraphAssembler::load_field::<Int32T>((*this).gasm, &AccessBuilder::for_context_cell_state(), heap_value);
        const { assert!(ContextCellState::Const as i32 == 0) };
        const { assert!(ContextCellState::Smi as i32 == 1) };
        {
            rt::temp!(t, IfBuilder1<Object, Word32T>);
            rt::temp!(t_2, function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>>>);
            rt::temp!(t_3, function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>>>);
            JSGraphAssembler::machine_select_if::<Object>(
                t.p(),
                (*this).gasm,
                TNode::from_t_node(GraphAssembler::int32_less_than_or_equal(
                    (*this).gasm as *mut GraphAssembler,
                    SloppyTNode::from_t_node(state),
                    SloppyTNode::new(GraphAssembler::int32_constant(
                        (*this).gasm as *mut GraphAssembler,
                        ContextCellState::Smi as i32,
                    )),
                )),
            );
            IfBuilder1::<Object, Word32T>::value::<{ PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 }>(IfBuilder1::else_(
                IfBuilder1::<Object, Word32T>::then(t.live(), {
                    function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>>>::construct(
                        t_2.p(),
                        JSTypedLoweringReduceJSLoadContextClosure_5 {
                            gasm: (*this).gasm,
                            heap_value: &raw mut heap_value,
                        },
                    );
                    t_2.live()
                }),
                {
                    function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>>>::construct(
                        t_3.p(),
                        JSTypedLoweringReduceJSLoadContextClosure {
                            gasm: (*this).gasm,
                            state: &raw mut state,
                            heap_value: &raw mut heap_value,
                        },
                    );
                    t_3.live()
                },
            ))
        }
    }
}

impl JSTypedLoweringReduceJSLoadContextClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Object> {
        rt::temp!(t, IfBuilder1<Object, Word32T>);
        rt::temp!(t_2, function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>>>);
        rt::temp!(t_3, function_2<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>>>);
        JSGraphAssembler::machine_select_if::<Object>(
            t.p(),
            (*this).gasm,
            TNode::from_t_node(GraphAssembler::word32_equal(
                (*this).gasm as *mut GraphAssembler,
                SloppyTNode::from_t_node_2(*(*this).state),
                SloppyTNode::new(GraphAssembler::int32_constant(
                    (*this).gasm as *mut GraphAssembler,
                    ContextCellState::Int32 as i32,
                )),
            )),
        );
        IfBuilder1::<Object, Word32T>::value::<{ PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 }>(IfBuilder1::else_(
            IfBuilder1::<Object, Word32T>::then(t.live(), {
                function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>>>::construct(
                    t_2.p(),
                    JSTypedLoweringReduceJSLoadContextClosure_7 { gasm: (*this).gasm, heap_value: (*this).heap_value },
                );
                t_2.live()
            }),
            {
                function_2::<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>>>::construct(
                    t_3.p(),
                    JSTypedLoweringReduceJSLoadContextClosure_8 { gasm: (*this).gasm, heap_value: (*this).heap_value },
                );
                t_3.live()
            },
        ))
    }
}

impl JSTypedLowering {
    pub unsafe fn reduce_js_store_context(this: *mut Self, node: *mut Node) -> Reduction {
        let access = context_access_of(Node::op(node));
        let effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        let mut frame_state = FrameState::new(NodeProperties::get_frame_state_input(node));
        rt::object!(
            gasm = JSGraphAssembler::construct(
                Self::broker(this),
                Self::jsgraph(this),
                MachineGraph::zone(Self::jsgraph(this) as *const MachineGraph),
                BranchSemantics::JS,
                &mut rt::scoped(OptionalFnFunction_18::from_nullopt_t(NULLOPT)).0,
                false
            )
        );
        GraphAssembler::initialize_effect_control(gasm as *mut GraphAssembler, effect, control);
        let mut context = TNode::<Context>::unchecked_cast(NodeProperties::get_context_input(node));
        let mut i: usize = 0;
        while i < (*access).depth() {
            context = JSGraphAssembler::load_field::<Context>(
                gasm,
                &AccessBuilder::for_context_slot_known_pointer(ContextField::PREVIOUS_INDEX as usize),
                TNode::from_t_node_context(context),
            );
            i += 1;
        }
        let mut old_value = JSGraphAssembler::load_field::<Object>(
            gasm,
            &AccessBuilder::for_context_slot((*access).index()),
            TNode::from_t_node_context(context),
        );
        let mut new_value = TNode::<Object>::unchecked_cast(NodeProperties::get_value_input(node, 0));
        {
            rt::temp!(t, IfBuilder0);
            rt::temp!(t_2, function_6);
            rt::temp!(t_3, function_6);
            JSGraphAssembler::if_(t.p(), gasm, JSGraphAssembler::object_is_smi(gasm, old_value));
            IfBuilder0::else_(
                IfBuilder0::then(t.live(), {
                    function_6::construct(
                        t_2.p(),
                        JSTypedLoweringReduceJSStoreContextClosure {
                            gasm,
                            access,
                            context: &raw mut context,
                            new_value: &raw mut new_value,
                        },
                    );
                    t_2.live()
                }),
                {
                    function_6::construct(
                        t_3.p(),
                        JSTypedLoweringReduceJSStoreContextClosure_2 {
                            gasm,
                            old_value: &raw mut old_value,
                            context: &raw mut context,
                            new_value: &raw mut new_value,
                            access,
                            frame_state: &raw mut frame_state,
                        },
                    );
                    t_3.live()
                },
            );
        }
        AdvancedReducer::replace_with_value(
            this as *mut AdvancedReducer,
            node,
            GraphAssembler::effect(gasm as *const GraphAssembler).base.to_node_ptr(),
            GraphAssembler::effect(gasm as *const GraphAssembler).base.to_node_ptr(),
            GraphAssembler::control(gasm as *const GraphAssembler).base.to_node_ptr(),
        );
        Reducer::changed(node)
    }
}
